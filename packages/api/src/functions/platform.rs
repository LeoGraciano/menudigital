//! Platform Admin Server Functions
//!
//! Only accessible to users with the `platform_admin` role.
//! These functions manage tenants (companies) in the system.

use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

#[cfg(feature = "server")]
use crate::middleware::auth::extract_auth;

// ============================================================================
// DTOs
// ============================================================================

/// Tenant summary for platform admin listing
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlatformTenant {
    pub id: String,
    pub slug: String,
    pub name: String,
    pub business_type: String,
    pub contact_email: String,
    pub phone: Option<String>,
    pub subscription_plan: String,
    pub status: String,
    pub created_at: String,
}

/// Input to create a new tenant
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateTenantInput {
    pub slug: String,
    pub name: String,
    pub business_type: String,
    pub cnpj: Option<String>,
    pub contact_email: String,
    pub phone: Option<String>,
}

/// Platform-level stats
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlatformStats {
    pub total_tenants: i64,
    pub active_tenants: i64,
    pub suspended_tenants: i64,
}

// ============================================================================
// Server Functions
// ============================================================================

/// List all tenants (platform_admin only)
#[server]
pub async fn list_tenants(
    limit: i32,
    offset: i32,
) -> Result<Vec<PlatformTenant>, ServerFnError> {
    #[cfg(feature = "server")]
    use crate::{
        db::get_pool,
        repositories::tenant_repository,
    };

    let auth = extract_auth().await?;

    // Only platform_admin can list all tenants
    if auth.role != "platform_admin" {
        return Err(ServerFnError::new("Acesso negado: apenas platform_admin"));
    }

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    let tenants = tenant_repository::find_all(pool, limit as i64, offset as i64)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    let result = tenants
        .into_iter()
        .map(|t| PlatformTenant {
            id: t.id.to_string(),
            slug: t.slug,
            name: t.name,
            business_type: t.business_type,
            contact_email: t.contact_email,
            phone: t.phone,
            subscription_plan: t.subscription_plan,
            status: t.status,
            created_at: t.created_at.to_rfc3339(),
        })
        .collect();

    Ok(result)
}

/// Get platform-level stats (platform_admin only)
#[server]
pub async fn get_platform_stats() -> Result<PlatformStats, ServerFnError> {
    #[cfg(feature = "server")]
    use crate::{
        db::get_pool,
        repositories::tenant_repository,
    };

    let auth = extract_auth().await?;

    if auth.role != "platform_admin" {
        return Err(ServerFnError::new("Acesso negado: apenas platform_admin"));
    }

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    let total_tenants = tenant_repository::count(pool)
        .await
        .unwrap_or(0);

    let active = tenant_repository::find_by_status(pool, "active")
        .await
        .map(|v| v.len() as i64)
        .unwrap_or(0);

    let suspended = tenant_repository::find_by_status(pool, "suspended")
        .await
        .map(|v| v.len() as i64)
        .unwrap_or(0);

    Ok(PlatformStats {
        total_tenants,
        active_tenants: active,
        suspended_tenants: suspended,
    })
}

/// Create a new tenant (platform_admin only)
#[server]
pub async fn create_tenant(input: CreateTenantInput) -> Result<PlatformTenant, ServerFnError> {
    #[cfg(feature = "server")]
    use crate::{
        db::get_pool,
        repositories::tenant_repository,
    };

    let auth = extract_auth().await?;

    if auth.role != "platform_admin" {
        return Err(ServerFnError::new("Acesso negado: apenas platform_admin"));
    }

    if input.slug.trim().is_empty() || input.name.trim().is_empty() {
        return Err(ServerFnError::new("Slug e nome são obrigatórios"));
    }

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    if tenant_repository::slug_exists(pool, input.slug.trim(), None).await? {
        return Err(ServerFnError::new("Slug já está em uso"));
    }

    let tenant = tenant_repository::create(
        pool,
        input.slug.trim(),
        input.name.trim(),
        input.business_type.trim(),
        input.cnpj.as_deref(),
        input.contact_email.trim(),
        input.phone.as_deref(),
        None,
    )
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(PlatformTenant {
        id: tenant.id.to_string(),
        slug: tenant.slug,
        name: tenant.name,
        business_type: tenant.business_type,
        contact_email: tenant.contact_email,
        phone: tenant.phone,
        subscription_plan: tenant.subscription_plan,
        status: tenant.status,
        created_at: tenant.created_at.to_rfc3339(),
    })
}

/// Update tenant status (activate / suspend / trial) - platform_admin only
#[server]
pub async fn update_tenant_status(
    tenant_id: String,
    status: String,
) -> Result<PlatformTenant, ServerFnError> {
    use uuid::Uuid;
    #[cfg(feature = "server")]
    use crate::{
        db::get_pool,
        repositories::tenant_repository,
    };

    let auth = extract_auth().await?;

    if auth.role != "platform_admin" {
        return Err(ServerFnError::new("Acesso negado: apenas platform_admin"));
    }

    let allowed = ["active", "suspended", "trial", "inactive"];
    if !allowed.contains(&status.as_str()) {
        return Err(ServerFnError::new("Status inválido"));
    }

    let tenant_uuid = Uuid::parse_str(&tenant_id)
        .map_err(|_| ServerFnError::new("Invalid tenant ID"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    let tenant = tenant_repository::update_status(pool, tenant_uuid, &status)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(PlatformTenant {
        id: tenant.id.to_string(),
        slug: tenant.slug,
        name: tenant.name,
        business_type: tenant.business_type,
        contact_email: tenant.contact_email,
        phone: tenant.phone,
        subscription_plan: tenant.subscription_plan,
        status: tenant.status,
        created_at: tenant.created_at.to_rfc3339(),
    })
}
