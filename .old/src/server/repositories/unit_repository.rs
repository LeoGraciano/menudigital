//! Unit Repository
//!
//! Database operations for units (branches/locations).
//! All queries are scoped by tenant_id for multi-tenant isolation.

use sqlx::PgPool;
use uuid::Uuid;

use crate::server::error::AppResult;
use crate::server::models::unit::Unit;

/// Create a new unit for a tenant
pub async fn create(
    pool: &PgPool,
    tenant_id: Uuid,
    name: &str,
    full_address: Option<&str>,
    city: Option<&str>,
    state: Option<&str>,
    zip_code: Option<&str>,
    phone: Option<&str>,
    operating_hours: Option<serde_json::Value>,
) -> AppResult<Unit> {
    let unit = sqlx::query_as::<_, Unit>(
        r#"
        INSERT INTO units (tenant_id, name, full_address, city, state, zip_code, phone, operating_hours)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
        RETURNING *
        "#,
    )
    .bind(tenant_id)
    .bind(name)
    .bind(full_address)
    .bind(city)
    .bind(state)
    .bind(zip_code)
    .bind(phone)
    .bind(operating_hours)
    .fetch_one(pool)
    .await?;

    Ok(unit)
}

/// Find a unit by ID (scoped by tenant)
pub async fn find_by_id(pool: &PgPool, tenant_id: Uuid, id: Uuid) -> AppResult<Option<Unit>> {
    let unit = sqlx::query_as::<_, Unit>(
        r#"
        SELECT * FROM units WHERE id = $1 AND tenant_id = $2
        "#,
    )
    .bind(id)
    .bind(tenant_id)
    .fetch_optional(pool)
    .await?;

    Ok(unit)
}

/// Find a unit by ID (without tenant scope - for super admin)
pub async fn find_by_id_any_tenant(pool: &PgPool, id: Uuid) -> AppResult<Option<Unit>> {
    let unit = sqlx::query_as::<_, Unit>(
        r#"
        SELECT * FROM units WHERE id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;

    Ok(unit)
}

/// Find all units for a tenant with pagination
pub async fn find_all_by_tenant(
    pool: &PgPool,
    tenant_id: Uuid,
    limit: i64,
    offset: i64,
) -> AppResult<Vec<Unit>> {
    let units = sqlx::query_as::<_, Unit>(
        r#"
        SELECT * FROM units
        WHERE tenant_id = $1
        ORDER BY name ASC
        LIMIT $2 OFFSET $3
        "#,
    )
    .bind(tenant_id)
    .bind(limit)
    .bind(offset)
    .fetch_all(pool)
    .await?;

    Ok(units)
}

/// Find only active units for a tenant
pub async fn find_active_by_tenant(pool: &PgPool, tenant_id: Uuid) -> AppResult<Vec<Unit>> {
    let units = sqlx::query_as::<_, Unit>(
        r#"
        SELECT * FROM units
        WHERE tenant_id = $1 AND is_active = true
        ORDER BY name ASC
        "#,
    )
    .bind(tenant_id)
    .fetch_all(pool)
    .await?;

    Ok(units)
}

/// Count units for a tenant
pub async fn count_by_tenant(pool: &PgPool, tenant_id: Uuid) -> AppResult<i64> {
    let (count,): (i64,) = sqlx::query_as(
        r#"
        SELECT COUNT(*) FROM units WHERE tenant_id = $1
        "#,
    )
    .bind(tenant_id)
    .fetch_one(pool)
    .await?;

    Ok(count)
}

/// Count active units for a tenant (for billing purposes)
pub async fn count_active_by_tenant(pool: &PgPool, tenant_id: Uuid) -> AppResult<i64> {
    let (count,): (i64,) = sqlx::query_as(
        r#"
        SELECT COUNT(*) FROM units WHERE tenant_id = $1 AND is_active = true
        "#,
    )
    .bind(tenant_id)
    .fetch_one(pool)
    .await?;

    Ok(count)
}

/// Update a unit
pub async fn update(
    pool: &PgPool,
    tenant_id: Uuid,
    id: Uuid,
    name: &str,
    full_address: Option<&str>,
    city: Option<&str>,
    state: Option<&str>,
    zip_code: Option<&str>,
    phone: Option<&str>,
    operating_hours: Option<serde_json::Value>,
    settings: Option<serde_json::Value>,
) -> AppResult<Unit> {
    let unit = sqlx::query_as::<_, Unit>(
        r#"
        UPDATE units
        SET name = $3, full_address = $4, city = $5, state = $6, zip_code = $7,
            phone = $8, operating_hours = $9, settings = $10, updated_at = NOW()
        WHERE id = $1 AND tenant_id = $2
        RETURNING *
        "#,
    )
    .bind(id)
    .bind(tenant_id)
    .bind(name)
    .bind(full_address)
    .bind(city)
    .bind(state)
    .bind(zip_code)
    .bind(phone)
    .bind(operating_hours)
    .bind(settings)
    .fetch_one(pool)
    .await?;

    Ok(unit)
}

/// Update unit status (activate/deactivate)
pub async fn update_status(
    pool: &PgPool,
    tenant_id: Uuid,
    id: Uuid,
    is_active: bool,
) -> AppResult<Unit> {
    let unit = sqlx::query_as::<_, Unit>(
        r#"
        UPDATE units
        SET is_active = $3, updated_at = NOW()
        WHERE id = $1 AND tenant_id = $2
        RETURNING *
        "#,
    )
    .bind(id)
    .bind(tenant_id)
    .bind(is_active)
    .fetch_one(pool)
    .await?;

    Ok(unit)
}

/// Update unit settings only
pub async fn update_settings(
    pool: &PgPool,
    tenant_id: Uuid,
    id: Uuid,
    settings: serde_json::Value,
) -> AppResult<Unit> {
    let unit = sqlx::query_as::<_, Unit>(
        r#"
        UPDATE units
        SET settings = $3, updated_at = NOW()
        WHERE id = $1 AND tenant_id = $2
        RETURNING *
        "#,
    )
    .bind(id)
    .bind(tenant_id)
    .bind(settings)
    .fetch_one(pool)
    .await?;

    Ok(unit)
}

/// Check if a unit name already exists for a tenant
pub async fn name_exists(
    pool: &PgPool,
    tenant_id: Uuid,
    name: &str,
    exclude_id: Option<Uuid>,
) -> AppResult<bool> {
    let exists: (bool,) = match exclude_id {
        Some(id) => {
            sqlx::query_as(
                r#"
                SELECT EXISTS(SELECT 1 FROM units WHERE tenant_id = $1 AND name = $2 AND id != $3)
                "#,
            )
            .bind(tenant_id)
            .bind(name)
            .bind(id)
            .fetch_one(pool)
            .await?
        }
        None => {
            sqlx::query_as(
                r#"
                SELECT EXISTS(SELECT 1 FROM units WHERE tenant_id = $1 AND name = $2)
                "#,
            )
            .bind(tenant_id)
            .bind(name)
            .fetch_one(pool)
            .await?
        }
    };

    Ok(exists.0)
}

// Note: Units can be deactivated but not deleted to preserve data integrity
// (orders, tabs, tables, etc. reference units)
