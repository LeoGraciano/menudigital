//! Print Job Repository
//!
//! Database operations for print jobs.

use chrono::Utc;
use sqlx::PgPool;
use uuid::Uuid;

use crate::server::error::AppResult;
use crate::server::models::print_job::{CreatePrintJobRequest, PrintJob, PrintJobQuery, PrintJobStatus};

/// Create a new print job
pub async fn create(
    pool: &PgPool,
    tenant_id: Uuid,
    payload: &CreatePrintJobRequest,
) -> AppResult<PrintJob> {
    let job = sqlx::query_as::<_, PrintJob>(
        r#"
        INSERT INTO print_jobs (
            tenant_id, unit_id, order_id, tab_id,
            printer_name, content, status, attempts
        )
        VALUES ($1, $2, $3, $4, $5, $6, 'pending', 0)
        RETURNING *
        "#,
    )
    .bind(tenant_id)
    .bind(payload.unit_id)
    .bind(payload.order_id)
    .bind(payload.tab_id)
    .bind(&payload.printer_name)
    .bind(&payload.content)
    .fetch_one(pool)
    .await?;

    Ok(job)
}

/// Find print job by ID
pub async fn find_by_id(pool: &PgPool, id: Uuid) -> AppResult<Option<PrintJob>> {
    let job = sqlx::query_as::<_, PrintJob>(
        r#"
        SELECT * FROM print_jobs WHERE id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;

    Ok(job)
}

/// Find print job by ID scoped to tenant
pub async fn find_by_id_and_tenant(
    pool: &PgPool,
    id: Uuid,
    tenant_id: Uuid,
) -> AppResult<Option<PrintJob>> {
    let job = sqlx::query_as::<_, PrintJob>(
        r#"
        SELECT * FROM print_jobs WHERE id = $1 AND tenant_id = $2
        "#,
    )
    .bind(id)
    .bind(tenant_id)
    .fetch_optional(pool)
    .await?;

    Ok(job)
}

/// List print jobs for a tenant with optional filters
pub async fn find_by_tenant(
    pool: &PgPool,
    tenant_id: Uuid,
    query: &PrintJobQuery,
) -> AppResult<Vec<PrintJob>> {
    let mut sql = String::from(
        r#"
        SELECT * FROM print_jobs
        WHERE tenant_id = $1
        "#,
    );

    let mut param_count = 1;

    if query.unit_id.is_some() {
        param_count += 1;
        sql.push_str(&format!(" AND unit_id = ${}", param_count));
    }

    if query.order_id.is_some() {
        param_count += 1;
        sql.push_str(&format!(" AND order_id = ${}", param_count));
    }

    if query.tab_id.is_some() {
        param_count += 1;
        sql.push_str(&format!(" AND tab_id = ${}", param_count));
    }

    if query.printer_name.is_some() {
        param_count += 1;
        sql.push_str(&format!(" AND printer_name = ${}", param_count));
    }

    if query.status.is_some() {
        param_count += 1;
        sql.push_str(&format!(" AND status = ${}", param_count));
    }

    sql.push_str(" ORDER BY created_at DESC");

    if let Some(limit) = query.limit {
        param_count += 1;
        sql.push_str(&format!(" LIMIT ${}", param_count));
    }

    if let Some(offset) = query.offset {
        param_count += 1;
        sql.push_str(&format!(" OFFSET ${}", param_count));
    }

    let mut query_builder = sqlx::query_as::<_, PrintJob>(&sql).bind(tenant_id);

    if let Some(unit_id) = query.unit_id {
        query_builder = query_builder.bind(unit_id);
    }

    if let Some(order_id) = query.order_id {
        query_builder = query_builder.bind(order_id);
    }

    if let Some(tab_id) = query.tab_id {
        query_builder = query_builder.bind(tab_id);
    }

    if let Some(ref printer_name) = query.printer_name {
        query_builder = query_builder.bind(printer_name);
    }

    if let Some(ref status) = query.status {
        query_builder = query_builder.bind(status);
    }

    if let Some(limit) = query.limit {
        query_builder = query_builder.bind(limit);
    }

    if let Some(offset) = query.offset {
        query_builder = query_builder.bind(offset);
    }

    let jobs = query_builder.fetch_all(pool).await?;

    Ok(jobs)
}

/// Find pending print jobs for a unit
pub async fn find_pending_by_unit(
    pool: &PgPool,
    tenant_id: Uuid,
    unit_id: Uuid,
) -> AppResult<Vec<PrintJob>> {
    let jobs = sqlx::query_as::<_, PrintJob>(
        r#"
        SELECT * FROM print_jobs
        WHERE tenant_id = $1 AND unit_id = $2 AND status = 'pending'
        ORDER BY created_at ASC
        "#,
    )
    .bind(tenant_id)
    .bind(unit_id)
    .fetch_all(pool)
    .await?;

    Ok(jobs)
}

/// Find print jobs by order
pub async fn find_by_order(
    pool: &PgPool,
    tenant_id: Uuid,
    order_id: Uuid,
) -> AppResult<Vec<PrintJob>> {
    let jobs = sqlx::query_as::<_, PrintJob>(
        r#"
        SELECT * FROM print_jobs
        WHERE tenant_id = $1 AND order_id = $2
        ORDER BY created_at DESC
        "#,
    )
    .bind(tenant_id)
    .bind(order_id)
    .fetch_all(pool)
    .await?;

    Ok(jobs)
}

/// Update print job status
pub async fn update_status(
    pool: &PgPool,
    id: Uuid,
    tenant_id: Uuid,
    status: &PrintJobStatus,
    error_message: Option<&str>,
) -> AppResult<PrintJob> {
    let printed_at = if *status == PrintJobStatus::Printed {
        Some(Utc::now())
    } else {
        None
    };

    let job = sqlx::query_as::<_, PrintJob>(
        r#"
        UPDATE print_jobs SET
            status = $3,
            error_message = $4,
            printed_at = COALESCE($5, printed_at),
            attempts = attempts + 1
        WHERE id = $1 AND tenant_id = $2
        RETURNING *
        "#,
    )
    .bind(id)
    .bind(tenant_id)
    .bind(status.to_string())
    .bind(error_message)
    .bind(printed_at)
    .fetch_one(pool)
    .await?;

    Ok(job)
}

/// Mark job as printing
pub async fn mark_as_printing(pool: &PgPool, id: Uuid, tenant_id: Uuid) -> AppResult<PrintJob> {
    update_status(pool, id, tenant_id, &PrintJobStatus::Printing, None).await
}

/// Mark job as printed
pub async fn mark_as_printed(pool: &PgPool, id: Uuid, tenant_id: Uuid) -> AppResult<PrintJob> {
    update_status(pool, id, tenant_id, &PrintJobStatus::Printed, None).await
}

/// Mark job as failed
pub async fn mark_as_failed(
    pool: &PgPool,
    id: Uuid,
    tenant_id: Uuid,
    error_message: &str,
) -> AppResult<PrintJob> {
    update_status(
        pool,
        id,
        tenant_id,
        &PrintJobStatus::Failed,
        Some(error_message),
    )
    .await
}

/// Retry a failed job
pub async fn retry(pool: &PgPool, id: Uuid, tenant_id: Uuid) -> AppResult<PrintJob> {
    let job = sqlx::query_as::<_, PrintJob>(
        r#"
        UPDATE print_jobs SET
            status = 'pending',
            error_message = NULL
        WHERE id = $1 AND tenant_id = $2 AND status = 'failed'
        RETURNING *
        "#,
    )
    .bind(id)
    .bind(tenant_id)
    .fetch_one(pool)
    .await?;

    Ok(job)
}

/// Delete a print job
pub async fn delete(pool: &PgPool, id: Uuid, tenant_id: Uuid) -> AppResult<()> {
    sqlx::query(
        r#"
        DELETE FROM print_jobs WHERE id = $1 AND tenant_id = $2
        "#,
    )
    .bind(id)
    .bind(tenant_id)
    .execute(pool)
    .await?;

    Ok(())
}

/// Count print jobs by status
pub async fn count_by_status(
    pool: &PgPool,
    tenant_id: Uuid,
    unit_id: Uuid,
    status: &str,
) -> AppResult<i64> {
    let count: (i64,) = sqlx::query_as(
        r#"
        SELECT COUNT(*) FROM print_jobs
        WHERE tenant_id = $1 AND unit_id = $2 AND status = $3
        "#,
    )
    .bind(tenant_id)
    .bind(unit_id)
    .bind(status)
    .fetch_one(pool)
    .await?;

    Ok(count.0)
}

/// Count total print jobs for tenant
pub async fn count_by_tenant(pool: &PgPool, tenant_id: Uuid) -> AppResult<i64> {
    let count: (i64,) = sqlx::query_as(
        r#"
        SELECT COUNT(*) FROM print_jobs WHERE tenant_id = $1
        "#,
    )
    .bind(tenant_id)
    .fetch_one(pool)
    .await?;

    Ok(count.0)
}

/// Delete old printed jobs (cleanup)
pub async fn delete_old_printed(pool: &PgPool, days: i32) -> AppResult<u64> {
    let result = sqlx::query(
        r#"
        DELETE FROM print_jobs
        WHERE status = 'printed' AND printed_at < NOW() - INTERVAL '1 day' * $1
        "#,
    )
    .bind(days)
    .execute(pool)
    .await?;

    Ok(result.rows_affected())
}
