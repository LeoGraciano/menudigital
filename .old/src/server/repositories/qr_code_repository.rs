//! QR Code Repository
//!
//! Operacoes de banco de dados para QR Codes.
//!
//! Regras:
//! - Codigo unico por unit (excluindo soft deleted)
//! - qr_hash unico globalmente
//! - Sempre filtrar por tenant_id (multi-tenant)
//! - Sempre filtrar deleted_at IS NULL (soft delete)

use sqlx::PgPool;
use uuid::Uuid;

use crate::server::error::{AppError, AppResult};
use crate::server::models::qr_code::{QrCode, QrCodeFilters, QrCodeUsageLog};

// ============================================================================
// Create Operations
// ============================================================================

/// Cria um novo QR Code
pub async fn create(
    pool: &PgPool,
    tenant_id: Uuid,
    unit_id: Uuid,
    code: &str,
    qr_hash: &str,
    qr_type: &str,
    category: Option<&str>,
    batch: Option<&str>,
) -> AppResult<QrCode> {
    let qr_code = sqlx::query_as::<_, QrCode>(
        r#"
        INSERT INTO qr_codes (tenant_id, unit_id, code, qr_hash, type, category, batch, status)
        VALUES ($1, $2, $3, $4, $5, $6, $7, 'inactive')
        RETURNING *
        "#,
    )
    .bind(tenant_id)
    .bind(unit_id)
    .bind(code)
    .bind(qr_hash)
    .bind(qr_type)
    .bind(category)
    .bind(batch)
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = e.to_string();
        if err_msg.contains("idx_qr_codes_unit_code") {
            AppError::Conflict(format!("Codigo '{}' ja existe nesta unidade", code))
        } else if err_msg.contains("qr_codes_qr_hash_key") {
            AppError::Conflict("Erro ao gerar QR code hash. Tente novamente.".to_string())
        } else {
            AppError::Database(e)
        }
    })?;

    Ok(qr_code)
}

/// Cria multiplos QR Codes em lote
pub async fn create_batch(
    pool: &PgPool,
    tenant_id: Uuid,
    unit_id: Uuid,
    codes: Vec<(String, String)>, // (code, qr_hash)
    qr_type: &str,
    category: Option<&str>,
    batch: Option<&str>,
) -> AppResult<Vec<QrCode>> {
    let mut qr_codes = Vec::new();

    for (code, qr_hash) in codes {
        let qr_code = sqlx::query_as::<_, QrCode>(
            r#"
            INSERT INTO qr_codes (tenant_id, unit_id, code, qr_hash, type, category, batch, status)
            VALUES ($1, $2, $3, $4, $5, $6, $7, 'inactive')
            RETURNING *
            "#,
        )
        .bind(tenant_id)
        .bind(unit_id)
        .bind(&code)
        .bind(&qr_hash)
        .bind(qr_type)
        .bind(category)
        .bind(batch)
        .fetch_one(pool)
        .await
        .map_err(|e| {
            let err_msg = e.to_string();
            if err_msg.contains("idx_qr_codes_unit_code") {
                AppError::Conflict(format!("Codigo '{}' ja existe nesta unidade", code))
            } else {
                AppError::Database(e)
            }
        })?;

        qr_codes.push(qr_code);
    }

    Ok(qr_codes)
}

// ============================================================================
// Read Operations
// ============================================================================

/// Busca QR Code por ID (exclui soft deleted)
pub async fn find_by_id(pool: &PgPool, id: Uuid) -> AppResult<Option<QrCode>> {
    let qr_code =
        sqlx::query_as::<_, QrCode>("SELECT * FROM qr_codes WHERE id = $1 AND deleted_at IS NULL")
            .bind(id)
            .fetch_optional(pool)
            .await?;

    Ok(qr_code)
}

/// Busca QR Code por ID com validacao de tenant (exclui soft deleted)
pub async fn find_by_id_and_tenant(
    pool: &PgPool,
    id: Uuid,
    tenant_id: Uuid,
) -> AppResult<Option<QrCode>> {
    let qr_code = sqlx::query_as::<_, QrCode>(
        "SELECT * FROM qr_codes WHERE id = $1 AND tenant_id = $2 AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(tenant_id)
    .fetch_optional(pool)
    .await?;

    Ok(qr_code)
}

/// Busca QR Code por ID e unit (exclui soft deleted)
pub async fn find_by_id_and_unit(
    pool: &PgPool,
    id: Uuid,
    tenant_id: Uuid,
    unit_id: Uuid,
) -> AppResult<Option<QrCode>> {
    let qr_code = sqlx::query_as::<_, QrCode>(
        "SELECT * FROM qr_codes WHERE id = $1 AND tenant_id = $2 AND unit_id = $3 AND deleted_at IS NULL",
    )
    .bind(id)
    .bind(tenant_id)
    .bind(unit_id)
    .fetch_optional(pool)
    .await?;

    Ok(qr_code)
}

/// Busca QR Code por hash (lookup ao escanear) - exclui soft deleted
pub async fn find_by_qr_hash(pool: &PgPool, qr_hash: &str) -> AppResult<Option<QrCode>> {
    let qr_code = sqlx::query_as::<_, QrCode>(
        "SELECT * FROM qr_codes WHERE qr_hash = $1 AND deleted_at IS NULL",
    )
    .bind(qr_hash)
    .fetch_optional(pool)
    .await?;

    Ok(qr_code)
}

/// Busca QR Code por codigo na unit (exclui soft deleted)
pub async fn find_by_code_and_unit(
    pool: &PgPool,
    unit_id: Uuid,
    code: &str,
) -> AppResult<Option<QrCode>> {
    let qr_code = sqlx::query_as::<_, QrCode>(
        "SELECT * FROM qr_codes WHERE unit_id = $1 AND code = $2 AND deleted_at IS NULL",
    )
    .bind(unit_id)
    .bind(code)
    .fetch_optional(pool)
    .await?;

    Ok(qr_code)
}

/// Lista QR Codes por unit com filtros e paginacao (exclui soft deleted)
pub async fn find_by_unit(
    pool: &PgPool,
    tenant_id: Uuid,
    unit_id: Uuid,
    filters: &QrCodeFilters,
) -> AppResult<(Vec<QrCode>, i64)> {
    // Base query com soft delete filter
    let base_where = "tenant_id = $1 AND unit_id = $2 AND deleted_at IS NULL";

    // Query de contagem
    let mut count_query = format!("SELECT COUNT(*) FROM qr_codes WHERE {}", base_where);

    // Query principal
    let mut query = format!("SELECT * FROM qr_codes WHERE {}", base_where);

    let mut param_count = 2;

    if filters.status.is_some() {
        param_count += 1;
        let condition = format!(" AND status = ${}", param_count);
        count_query.push_str(&condition);
        query.push_str(&condition);
    }

    if filters.category.is_some() {
        param_count += 1;
        let condition = format!(" AND category = ${}", param_count);
        count_query.push_str(&condition);
        query.push_str(&condition);
    }

    if filters.batch.is_some() {
        param_count += 1;
        let condition = format!(" AND batch = ${}", param_count);
        count_query.push_str(&condition);
        query.push_str(&condition);
    }

    if filters.qr_type.is_some() {
        param_count += 1;
        let condition = format!(" AND type = ${}", param_count);
        count_query.push_str(&condition);
        query.push_str(&condition);
    }

    query.push_str(" ORDER BY code ASC");
    query.push_str(&format!(
        " LIMIT {} OFFSET {}",
        filters.limit, filters.offset
    ));

    // Executar count
    let mut count_sql = sqlx::query_as::<_, (i64,)>(&count_query)
        .bind(tenant_id)
        .bind(unit_id);

    if let Some(ref status) = filters.status {
        count_sql = count_sql.bind(status);
    }
    if let Some(ref category) = filters.category {
        count_sql = count_sql.bind(category);
    }
    if let Some(ref batch) = filters.batch {
        count_sql = count_sql.bind(batch);
    }
    if let Some(ref qr_type) = filters.qr_type {
        count_sql = count_sql.bind(qr_type);
    }

    let (total,) = count_sql.fetch_one(pool).await?;

    // Executar query principal
    let mut sql_query = sqlx::query_as::<_, QrCode>(&query)
        .bind(tenant_id)
        .bind(unit_id);

    if let Some(ref status) = filters.status {
        sql_query = sql_query.bind(status);
    }
    if let Some(ref category) = filters.category {
        sql_query = sql_query.bind(category);
    }
    if let Some(ref batch) = filters.batch {
        sql_query = sql_query.bind(batch);
    }
    if let Some(ref qr_type) = filters.qr_type {
        sql_query = sql_query.bind(qr_type);
    }

    let qr_codes = sql_query.fetch_all(pool).await?;

    Ok((qr_codes, total))
}

/// Busca QR Codes por range de codigos (exclui soft deleted)
pub async fn find_by_code_range(
    pool: &PgPool,
    tenant_id: Uuid,
    unit_id: Uuid,
    start_code: &str,
    end_code: &str,
) -> AppResult<Vec<QrCode>> {
    let qr_codes = sqlx::query_as::<_, QrCode>(
        r#"
        SELECT * FROM qr_codes
        WHERE tenant_id = $1 AND unit_id = $2 AND code >= $3 AND code <= $4 AND deleted_at IS NULL
        ORDER BY code ASC
        "#,
    )
    .bind(tenant_id)
    .bind(unit_id)
    .bind(start_code)
    .bind(end_code)
    .fetch_all(pool)
    .await?;

    Ok(qr_codes)
}

/// Busca QR Codes por lista de IDs (exclui soft deleted)
pub async fn find_by_ids(
    pool: &PgPool,
    tenant_id: Uuid,
    unit_id: Uuid,
    ids: &[Uuid],
) -> AppResult<Vec<QrCode>> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }

    let qr_codes = sqlx::query_as::<_, QrCode>(
        r#"
        SELECT * FROM qr_codes
        WHERE tenant_id = $1 AND unit_id = $2 AND id = ANY($3) AND deleted_at IS NULL
        ORDER BY code ASC
        "#,
    )
    .bind(tenant_id)
    .bind(unit_id)
    .bind(ids)
    .fetch_all(pool)
    .await?;

    Ok(qr_codes)
}

/// Busca todos QR Codes ready na unit (exclui soft deleted)
pub async fn find_all_ready(
    pool: &PgPool,
    tenant_id: Uuid,
    unit_id: Uuid,
) -> AppResult<Vec<QrCode>> {
    let qr_codes = sqlx::query_as::<_, QrCode>(
        "SELECT * FROM qr_codes WHERE tenant_id = $1 AND unit_id = $2 AND status = 'ready' AND deleted_at IS NULL ORDER BY code ASC",
    )
    .bind(tenant_id)
    .bind(unit_id)
    .fetch_all(pool)
    .await?;

    Ok(qr_codes)
}

// ============================================================================
// Update Operations
// ============================================================================

/// Ativa QR Codes (inactive -> ready) - exclui soft deleted
pub async fn activate(
    pool: &PgPool,
    tenant_id: Uuid,
    unit_id: Uuid,
    ids: &[Uuid],
) -> AppResult<Vec<Uuid>> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }

    let result = sqlx::query_as::<_, (Uuid,)>(
        r#"
        UPDATE qr_codes
        SET status = 'ready', activated_at = NOW(), updated_at = NOW()
        WHERE tenant_id = $1 AND unit_id = $2 AND id = ANY($3) AND status = 'inactive' AND deleted_at IS NULL
        RETURNING id
        "#,
    )
    .bind(tenant_id)
    .bind(unit_id)
    .bind(ids)
    .fetch_all(pool)
    .await?;

    Ok(result.into_iter().map(|(id,)| id).collect())
}

/// Ativa QR Codes por range de codigos (exclui soft deleted)
pub async fn activate_by_range(
    pool: &PgPool,
    tenant_id: Uuid,
    unit_id: Uuid,
    start_code: &str,
    end_code: &str,
) -> AppResult<Vec<Uuid>> {
    let result = sqlx::query_as::<_, (Uuid,)>(
        r#"
        UPDATE qr_codes
        SET status = 'ready', activated_at = NOW(), updated_at = NOW()
        WHERE tenant_id = $1 AND unit_id = $2 AND code >= $3 AND code <= $4 AND status = 'inactive' AND deleted_at IS NULL
        RETURNING id
        "#,
    )
    .bind(tenant_id)
    .bind(unit_id)
    .bind(start_code)
    .bind(end_code)
    .fetch_all(pool)
    .await?;

    Ok(result.into_iter().map(|(id,)| id).collect())
}

/// Desativa QR Codes (ready -> inactive) - exclui soft deleted
pub async fn deactivate(
    pool: &PgPool,
    tenant_id: Uuid,
    unit_id: Uuid,
    ids: &[Uuid],
) -> AppResult<usize> {
    if ids.is_empty() {
        return Ok(0);
    }

    let result = sqlx::query(
        r#"
        UPDATE qr_codes
        SET status = 'inactive', deactivated_at = NOW(), updated_at = NOW()
        WHERE tenant_id = $1 AND unit_id = $2 AND id = ANY($3) AND status = 'ready' AND deleted_at IS NULL
        "#,
    )
    .bind(tenant_id)
    .bind(unit_id)
    .bind(ids)
    .execute(pool)
    .await?;

    Ok(result.rows_affected() as usize)
}

/// Desativa todos QR Codes ready (exclui soft deleted)
pub async fn deactivate_all_ready(
    pool: &PgPool,
    tenant_id: Uuid,
    unit_id: Uuid,
) -> AppResult<usize> {
    let result = sqlx::query(
        r#"
        UPDATE qr_codes
        SET status = 'inactive', deactivated_at = NOW(), updated_at = NOW()
        WHERE tenant_id = $1 AND unit_id = $2 AND status = 'ready' AND deleted_at IS NULL
        "#,
    )
    .bind(tenant_id)
    .bind(unit_id)
    .execute(pool)
    .await?;

    Ok(result.rows_affected() as usize)
}

/// Vincula QR Code a Tab (ready -> in_use) - exclui soft deleted
pub async fn bind_to_tab(
    pool: &PgPool,
    id: Uuid,
    tenant_id: Uuid,
    tab_id: Uuid,
) -> AppResult<QrCode> {
    let qr_code = sqlx::query_as::<_, QrCode>(
        r#"
        UPDATE qr_codes
        SET status = 'in_use', current_tab_id = $3, updated_at = NOW()
        WHERE id = $1 AND tenant_id = $2 AND status = 'ready' AND deleted_at IS NULL
        RETURNING *
        "#,
    )
    .bind(id)
    .bind(tenant_id)
    .bind(tab_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::BadRequest("QR Code nao esta pronto para vincular".to_string()))?;

    Ok(qr_code)
}

/// Desvincula QR Code de Tab (in_use -> ready) - exclui soft deleted
pub async fn unbind_from_tab(pool: &PgPool, id: Uuid, tenant_id: Uuid) -> AppResult<QrCode> {
    let qr_code = sqlx::query_as::<_, QrCode>(
        r#"
        UPDATE qr_codes
        SET status = 'ready', current_tab_id = NULL, updated_at = NOW()
        WHERE id = $1 AND tenant_id = $2 AND status = 'in_use' AND deleted_at IS NULL
        RETURNING *
        "#,
    )
    .bind(id)
    .bind(tenant_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::BadRequest("QR Code nao esta em uso".to_string()))?;

    Ok(qr_code)
}

/// Atualiza status do QR Code (lost, damaged, retired) - exclui soft deleted
pub async fn update_status(
    pool: &PgPool,
    id: Uuid,
    tenant_id: Uuid,
    status: &str,
    notes: Option<&str>,
) -> AppResult<QrCode> {
    let qr_code = sqlx::query_as::<_, QrCode>(
        r#"
        UPDATE qr_codes
        SET status = $3, notes = COALESCE($4, notes), updated_at = NOW()
        WHERE id = $1 AND tenant_id = $2 AND deleted_at IS NULL
        RETURNING *
        "#,
    )
    .bind(id)
    .bind(tenant_id)
    .bind(status)
    .bind(notes)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("QR Code nao encontrado".to_string()))?;

    Ok(qr_code)
}

// ============================================================================
// Statistics
// ============================================================================

/// Estatisticas de QR Codes por unit (exclui soft deleted)
pub async fn get_stats(
    pool: &PgPool,
    tenant_id: Uuid,
    unit_id: Uuid,
) -> AppResult<(i64, Vec<(String, i64)>, Vec<(String, i64)>)> {
    // Total (exclui soft deleted)
    let (total,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM qr_codes WHERE tenant_id = $1 AND unit_id = $2 AND deleted_at IS NULL",
    )
    .bind(tenant_id)
    .bind(unit_id)
    .fetch_one(pool)
    .await?;

    // Por status (exclui soft deleted)
    let by_status = sqlx::query_as::<_, (String, i64)>(
        "SELECT status, COUNT(*) FROM qr_codes WHERE tenant_id = $1 AND unit_id = $2 AND deleted_at IS NULL GROUP BY status",
    )
    .bind(tenant_id)
    .bind(unit_id)
    .fetch_all(pool)
    .await?;

    // Por categoria (exclui soft deleted)
    let by_category = sqlx::query_as::<_, (String, i64)>(
        "SELECT COALESCE(category, 'sem_categoria'), COUNT(*) FROM qr_codes WHERE tenant_id = $1 AND unit_id = $2 AND deleted_at IS NULL GROUP BY category",
    )
    .bind(tenant_id)
    .bind(unit_id)
    .fetch_all(pool)
    .await?;

    Ok((total, by_status, by_category))
}

// ============================================================================
// Usage Logs
// ============================================================================

/// Registra log de uso
pub async fn create_usage_log(
    pool: &PgPool,
    qr_code_id: Uuid,
    tab_id: Option<Uuid>,
    action: &str,
    performed_by: Uuid,
    customer_document: Option<&str>,
    notes: Option<&str>,
) -> AppResult<QrCodeUsageLog> {
    let log = sqlx::query_as::<_, QrCodeUsageLog>(
        r#"
        INSERT INTO qr_code_usage_logs (qr_code_id, tab_id, action, performed_by, customer_document, notes)
        VALUES ($1, $2, $3, $4, $5, $6)
        RETURNING *
        "#,
    )
    .bind(qr_code_id)
    .bind(tab_id)
    .bind(action)
    .bind(performed_by)
    .bind(customer_document)
    .bind(notes)
    .fetch_one(pool)
    .await?;

    Ok(log)
}

/// Busca historico de uso de um QR Code
pub async fn find_usage_logs(pool: &PgPool, qr_code_id: Uuid) -> AppResult<Vec<QrCodeUsageLog>> {
    let logs = sqlx::query_as::<_, QrCodeUsageLog>(
        "SELECT * FROM qr_code_usage_logs WHERE qr_code_id = $1 ORDER BY performed_at DESC",
    )
    .bind(qr_code_id)
    .fetch_all(pool)
    .await?;

    Ok(logs)
}

// ============================================================================
// Soft Delete Operations
// ============================================================================

/// Soft delete de QR Code (marca deleted_at)
/// QR Codes com historico de uso nao podem ser hard deleted, apenas soft deleted
pub async fn soft_delete(
    pool: &PgPool,
    id: Uuid,
    tenant_id: Uuid,
    user_id: Uuid,
) -> AppResult<QrCode> {
    // Verificar se QR code existe e nao esta em uso
    let qr_code = find_by_id_and_tenant(pool, id, tenant_id)
        .await?
        .ok_or_else(|| AppError::NotFound("QR Code nao encontrado".to_string()))?;

    if qr_code.status == "in_use" {
        return Err(AppError::BadRequest(
            "Nao e possivel deletar QR Code em uso. Desvincule primeiro.".to_string(),
        ));
    }

    // Soft delete
    let deleted_qr = sqlx::query_as::<_, QrCode>(
        r#"
        UPDATE qr_codes
        SET deleted_at = NOW(), updated_at = NOW()
        WHERE id = $1 AND tenant_id = $2 AND deleted_at IS NULL
        RETURNING *
        "#,
    )
    .bind(id)
    .bind(tenant_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("QR Code nao encontrado".to_string()))?;

    // Registrar log de delete
    create_usage_log(pool, id, None, "deleted", user_id, None, None).await?;

    Ok(deleted_qr)
}

/// Verifica se codigo ja existe na unit (exclui soft deleted)
pub async fn code_exists_in_unit(pool: &PgPool, unit_id: Uuid, code: &str) -> AppResult<bool> {
    let (count,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM qr_codes WHERE unit_id = $1 AND code = $2 AND deleted_at IS NULL",
    )
    .bind(unit_id)
    .bind(code)
    .fetch_one(pool)
    .await?;

    Ok(count > 0)
}
