//! Tenant Persona Repository
//!
//! Database operations for tenant personas.

use sqlx::PgPool;
use uuid::Uuid;

use crate::server::error::AppResult;
use crate::server::models::tenant_persona::TenantPersona;

/// Create a new persona
pub async fn create(
    pool: &PgPool,
    tenant_id: Uuid,
    name: &str,
    display_name: &str,
    description: Option<&str>,
    permissions: Option<serde_json::Value>,
) -> AppResult<TenantPersona> {
    let persona = sqlx::query_as::<_, TenantPersona>(
        r#"
        INSERT INTO tenant_personas (tenant_id, name, display_name, description, permissions)
        VALUES ($1, $2, $3, $4, $5)
        RETURNING *
        "#,
    )
    .bind(tenant_id)
    .bind(name)
    .bind(display_name)
    .bind(description)
    .bind(permissions)
    .fetch_one(pool)
    .await?;

    Ok(persona)
}

/// Create default personas for a new tenant
pub async fn create_default_personas(
    pool: &PgPool,
    tenant_id: Uuid,
) -> AppResult<Vec<TenantPersona>> {
    let defaults = crate::server::models::tenant_persona::get_default_personas();
    let mut personas = Vec::new();

    for (name, display_name, description, permissions) in defaults {
        let permissions_json = serde_json::to_value(&permissions).ok();
        let persona = create(
            pool,
            tenant_id,
            &name,
            &display_name,
            Some(&description),
            permissions_json,
        )
        .await?;
        personas.push(persona);
    }

    Ok(personas)
}

/// Find a persona by ID
pub async fn find_by_id(pool: &PgPool, id: Uuid) -> AppResult<Option<TenantPersona>> {
    let persona = sqlx::query_as::<_, TenantPersona>(
        r#"
        SELECT * FROM tenant_personas WHERE id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;

    Ok(persona)
}

/// Find a persona by ID within a tenant
pub async fn find_by_id_and_tenant(
    pool: &PgPool,
    id: Uuid,
    tenant_id: Uuid,
) -> AppResult<Option<TenantPersona>> {
    let persona = sqlx::query_as::<_, TenantPersona>(
        r#"
        SELECT * FROM tenant_personas WHERE id = $1 AND tenant_id = $2
        "#,
    )
    .bind(id)
    .bind(tenant_id)
    .fetch_optional(pool)
    .await?;

    Ok(persona)
}

/// Find a persona by name within a tenant
pub async fn find_by_name_and_tenant(
    pool: &PgPool,
    name: &str,
    tenant_id: Uuid,
) -> AppResult<Option<TenantPersona>> {
    let persona = sqlx::query_as::<_, TenantPersona>(
        r#"
        SELECT * FROM tenant_personas WHERE name = $1 AND tenant_id = $2
        "#,
    )
    .bind(name)
    .bind(tenant_id)
    .fetch_optional(pool)
    .await?;

    Ok(persona)
}

/// Find all personas for a tenant
pub async fn find_by_tenant(pool: &PgPool, tenant_id: Uuid) -> AppResult<Vec<TenantPersona>> {
    let personas = sqlx::query_as::<_, TenantPersona>(
        r#"
        SELECT * FROM tenant_personas
        WHERE tenant_id = $1
        ORDER BY display_name ASC
        "#,
    )
    .bind(tenant_id)
    .fetch_all(pool)
    .await?;

    Ok(personas)
}

/// Find active personas for a tenant
pub async fn find_active_by_tenant(
    pool: &PgPool,
    tenant_id: Uuid,
) -> AppResult<Vec<TenantPersona>> {
    let personas = sqlx::query_as::<_, TenantPersona>(
        r#"
        SELECT * FROM tenant_personas
        WHERE tenant_id = $1 AND is_active = true
        ORDER BY display_name ASC
        "#,
    )
    .bind(tenant_id)
    .fetch_all(pool)
    .await?;

    Ok(personas)
}

/// Find personas by IDs
pub async fn find_by_ids(pool: &PgPool, ids: &[Uuid]) -> AppResult<Vec<TenantPersona>> {
    let personas = sqlx::query_as::<_, TenantPersona>(
        r#"
        SELECT * FROM tenant_personas
        WHERE id = ANY($1)
        ORDER BY display_name ASC
        "#,
    )
    .bind(ids)
    .fetch_all(pool)
    .await?;

    Ok(personas)
}

/// Update a persona
pub async fn update(
    pool: &PgPool,
    id: Uuid,
    display_name: &str,
    description: Option<&str>,
    permissions: Option<serde_json::Value>,
    is_active: bool,
) -> AppResult<TenantPersona> {
    let persona = sqlx::query_as::<_, TenantPersona>(
        r#"
        UPDATE tenant_personas
        SET display_name = $2, description = $3, permissions = $4, is_active = $5, updated_at = NOW()
        WHERE id = $1
        RETURNING *
        "#,
    )
    .bind(id)
    .bind(display_name)
    .bind(description)
    .bind(permissions)
    .bind(is_active)
    .fetch_one(pool)
    .await?;

    Ok(persona)
}

/// Update persona status
pub async fn update_status(pool: &PgPool, id: Uuid, is_active: bool) -> AppResult<TenantPersona> {
    let persona = sqlx::query_as::<_, TenantPersona>(
        r#"
        UPDATE tenant_personas
        SET is_active = $2, updated_at = NOW()
        WHERE id = $1
        RETURNING *
        "#,
    )
    .bind(id)
    .bind(is_active)
    .fetch_one(pool)
    .await?;

    Ok(persona)
}

/// Check if persona name exists in tenant
pub async fn name_exists_in_tenant(
    pool: &PgPool,
    name: &str,
    tenant_id: Uuid,
    exclude_id: Option<Uuid>,
) -> AppResult<bool> {
    let exists: (bool,) = match exclude_id {
        Some(id) => {
            sqlx::query_as(
                r#"
                SELECT EXISTS(SELECT 1 FROM tenant_personas WHERE name = $1 AND tenant_id = $2 AND id != $3)
                "#,
            )
            .bind(name)
            .bind(tenant_id)
            .bind(id)
            .fetch_one(pool)
            .await?
        }
        None => {
            sqlx::query_as(
                r#"
                SELECT EXISTS(SELECT 1 FROM tenant_personas WHERE name = $1 AND tenant_id = $2)
                "#,
            )
            .bind(name)
            .bind(tenant_id)
            .fetch_one(pool)
            .await?
        }
    };

    Ok(exists.0)
}

/// Delete a persona
pub async fn delete(pool: &PgPool, id: Uuid) -> AppResult<()> {
    sqlx::query(
        r#"
        DELETE FROM tenant_personas WHERE id = $1
        "#,
    )
    .bind(id)
    .execute(pool)
    .await?;

    Ok(())
}
