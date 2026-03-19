//! Persona Service
//!
//! Business logic for tenant personas management.

use sqlx::PgPool;
use uuid::Uuid;

use crate::server::error::{AppError, AppResult};
use crate::server::models::tenant_persona::TenantPersona;
use crate::server::repositories::tenant_persona_repository;

/// Create a new persona for a tenant
pub async fn create_persona(
    pool: &PgPool,
    tenant_id: Uuid,
    name: &str,
    display_name: &str,
    description: Option<&str>,
    permissions: Option<Vec<String>>,
) -> AppResult<TenantPersona> {
    // Validate name is not empty
    if name.trim().is_empty() {
        return Err(AppError::Validation("Name cannot be empty".to_string()));
    }

    // Check if name already exists
    if tenant_persona_repository::name_exists_in_tenant(pool, name, tenant_id, None).await? {
        return Err(AppError::Conflict(format!(
            "Persona with name '{}' already exists",
            name
        )));
    }

    let permissions_json = permissions.map(|p| serde_json::to_value(p).unwrap_or_default());

    tenant_persona_repository::create(
        pool,
        tenant_id,
        name,
        display_name,
        description,
        permissions_json,
    )
    .await
}

/// Get a persona by ID
pub async fn get_persona(pool: &PgPool, tenant_id: Uuid, id: Uuid) -> AppResult<TenantPersona> {
    tenant_persona_repository::find_by_id_and_tenant(pool, id, tenant_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Persona not found".to_string()))
}

/// List all personas for a tenant
pub async fn list_personas(pool: &PgPool, tenant_id: Uuid) -> AppResult<Vec<TenantPersona>> {
    tenant_persona_repository::find_by_tenant(pool, tenant_id).await
}

/// List active personas for a tenant
pub async fn list_active_personas(pool: &PgPool, tenant_id: Uuid) -> AppResult<Vec<TenantPersona>> {
    tenant_persona_repository::find_active_by_tenant(pool, tenant_id).await
}

/// Update a persona
pub async fn update_persona(
    pool: &PgPool,
    tenant_id: Uuid,
    id: Uuid,
    display_name: &str,
    description: Option<&str>,
    permissions: Option<Vec<String>>,
    is_active: bool,
) -> AppResult<TenantPersona> {
    // Check if persona exists
    tenant_persona_repository::find_by_id_and_tenant(pool, id, tenant_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Persona not found".to_string()))?;

    let permissions_json = permissions.map(|p| serde_json::to_value(p).unwrap_or_default());

    tenant_persona_repository::update(
        pool,
        id,
        display_name,
        description,
        permissions_json,
        is_active,
    )
    .await
}

/// Update persona status
pub async fn update_persona_status(
    pool: &PgPool,
    tenant_id: Uuid,
    id: Uuid,
    is_active: bool,
) -> AppResult<TenantPersona> {
    // Check if persona exists
    tenant_persona_repository::find_by_id_and_tenant(pool, id, tenant_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Persona not found".to_string()))?;

    tenant_persona_repository::update_status(pool, id, is_active).await
}

/// Delete a persona
pub async fn delete_persona(pool: &PgPool, tenant_id: Uuid, id: Uuid) -> AppResult<()> {
    // Check if persona exists
    tenant_persona_repository::find_by_id_and_tenant(pool, id, tenant_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Persona not found".to_string()))?;

    tenant_persona_repository::delete(pool, id).await
}

/// Create default personas for a new tenant
pub async fn create_default_personas(
    pool: &PgPool,
    tenant_id: Uuid,
) -> AppResult<Vec<TenantPersona>> {
    tenant_persona_repository::create_default_personas(pool, tenant_id).await
}
