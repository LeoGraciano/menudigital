use sqlx::PgPool;
use uuid::Uuid;

use crate::server::error::{AppError, AppResult};
use crate::server::models::tenant::Tenant;
use crate::server::models::tenant_config::TenantSettings;
use crate::server::repositories::tenant_repository;

pub async fn create_tenant(
    pool: &PgPool,
    slug: &str,
    name: &str,
    business_type: &str,
    cnpj: Option<&str>,
    contact_email: &str,
    phone: Option<&str>,
) -> AppResult<Tenant> {
    // Validate business type
    validate_business_type(business_type)?;

    // Check if slug already exists
    if tenant_repository::slug_exists(pool, slug, None).await? {
        return Err(AppError::Conflict("Slug already in use".to_string()));
    }

    // Check if CNPJ already exists (if provided)
    if let Some(cnpj_value) = cnpj
        && tenant_repository::cnpj_exists(pool, cnpj_value, None).await?
    {
        return Err(AppError::Conflict("CNPJ already registered".to_string()));
    }

    // Create default settings for the tenant
    let default_settings = TenantSettings::default();
    let settings_json = serde_json::to_value(&default_settings)
        .map_err(|e| AppError::Internal(format!("Failed to serialize settings: {}", e)))?;

    let tenant = tenant_repository::create(
        pool,
        slug,
        name,
        business_type,
        cnpj,
        contact_email,
        phone,
        Some(settings_json),
    )
    .await?;

    Ok(tenant)
}

pub async fn get_tenant_by_id(pool: &PgPool, id: Uuid) -> AppResult<Tenant> {
    tenant_repository::find_by_id(pool, id)
        .await?
        .ok_or_else(|| AppError::NotFound("Tenant not found".to_string()))
}

pub async fn get_tenant_by_slug(pool: &PgPool, slug: &str) -> AppResult<Tenant> {
    tenant_repository::find_by_slug(pool, slug)
        .await?
        .ok_or_else(|| AppError::NotFound("Tenant not found".to_string()))
}

pub async fn list_tenants(pool: &PgPool, limit: i64, offset: i64) -> AppResult<(Vec<Tenant>, i64)> {
    let tenants = tenant_repository::find_all(pool, limit, offset).await?;
    let total = tenant_repository::count(pool).await?;

    Ok((tenants, total))
}

pub async fn update_tenant(
    pool: &PgPool,
    id: Uuid,
    name: &str,
    business_type: &str,
    cnpj: Option<&str>,
    contact_email: &str,
    phone: Option<&str>,
    logo_url: Option<&str>,
) -> AppResult<Tenant> {
    // Validate business type
    validate_business_type(business_type)?;

    // Check if tenant exists
    tenant_repository::find_by_id(pool, id)
        .await?
        .ok_or_else(|| AppError::NotFound("Tenant not found".to_string()))?;

    // Check if CNPJ already exists (if provided)
    if let Some(cnpj_value) = cnpj
        && tenant_repository::cnpj_exists(pool, cnpj_value, Some(id)).await?
    {
        return Err(AppError::Conflict("CNPJ already registered".to_string()));
    }

    let tenant = tenant_repository::update(
        pool,
        id,
        name,
        business_type,
        cnpj,
        contact_email,
        phone,
        logo_url,
    )
    .await?;

    Ok(tenant)
}

pub async fn update_tenant_settings(
    pool: &PgPool,
    id: Uuid,
    settings: TenantSettings,
) -> AppResult<Tenant> {
    // Check if tenant exists
    tenant_repository::find_by_id(pool, id)
        .await?
        .ok_or_else(|| AppError::NotFound("Tenant not found".to_string()))?;

    let settings_json = serde_json::to_value(&settings)
        .map_err(|e| AppError::Internal(format!("Failed to serialize settings: {}", e)))?;

    let tenant = tenant_repository::update_settings(pool, id, settings_json).await?;

    Ok(tenant)
}

pub async fn update_tenant_status(pool: &PgPool, id: Uuid, status: &str) -> AppResult<Tenant> {
    // Validate status
    validate_status(status)?;

    // Check if tenant exists
    tenant_repository::find_by_id(pool, id)
        .await?
        .ok_or_else(|| AppError::NotFound("Tenant not found".to_string()))?;

    let tenant = tenant_repository::update_status(pool, id, status).await?;

    Ok(tenant)
}

pub async fn update_tenant_subscription(
    pool: &PgPool,
    id: Uuid,
    subscription_plan: &str,
    billing_type: &str,
    payment_mode: &str,
) -> AppResult<Tenant> {
    // Validate billing type
    validate_billing_type(billing_type)?;

    // Validate payment mode
    validate_payment_mode(payment_mode)?;

    // Check if tenant exists
    tenant_repository::find_by_id(pool, id)
        .await?
        .ok_or_else(|| AppError::NotFound("Tenant not found".to_string()))?;

    let tenant = tenant_repository::update_subscription(
        pool,
        id,
        subscription_plan,
        billing_type,
        payment_mode,
    )
    .await?;

    Ok(tenant)
}

// Note: Tenants cannot be deleted once created.
// Use update_tenant_status with "suspended" or "cancelled" instead.

fn validate_business_type(business_type: &str) -> AppResult<()> {
    match business_type {
        "restaurant" | "bar" | "pub" | "hybrid" => Ok(()),
        _ => Err(AppError::Validation(
            "Invalid business type. Must be one of: restaurant, bar, pub, hybrid".to_string(),
        )),
    }
}

fn validate_status(status: &str) -> AppResult<()> {
    match status {
        "active" | "suspended" | "cancelled" | "trial" => Ok(()),
        _ => Err(AppError::Validation(
            "Invalid status. Must be one of: active, suspended, cancelled, trial".to_string(),
        )),
    }
}

fn validate_billing_type(billing_type: &str) -> AppResult<()> {
    match billing_type {
        "per_unit" | "per_order" => Ok(()),
        _ => Err(AppError::Validation(
            "Invalid billing type. Must be one of: per_unit, per_order".to_string(),
        )),
    }
}

fn validate_payment_mode(payment_mode: &str) -> AppResult<()> {
    match payment_mode {
        "manual" | "integrated" => Ok(()),
        _ => Err(AppError::Validation(
            "Invalid payment mode. Must be one of: manual, integrated".to_string(),
        )),
    }
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    mod validate_business_type {
        use super::*;

        #[test]
        fn test_valid_business_types() {
            let valid_types = ["restaurant", "bar", "pub", "hybrid"];
            for business_type in valid_types {
                assert!(validate_business_type(business_type).is_ok());
            }
        }

        #[test]
        fn test_invalid_business_type() {
            let result = validate_business_type("invalid");
            assert!(result.is_err());
            if let Err(AppError::Validation(msg)) = result {
                assert!(msg.contains("Invalid business type"));
            } else {
                panic!("Expected Validation error");
            }
        }
    }

    mod validate_status {
        use super::*;

        #[test]
        fn test_valid_statuses() {
            let valid_statuses = ["active", "suspended", "cancelled", "trial"];
            for status in valid_statuses {
                assert!(validate_status(status).is_ok());
            }
        }

        #[test]
        fn test_invalid_status() {
            let result = validate_status("invalid");
            assert!(result.is_err());
            if let Err(AppError::Validation(msg)) = result {
                assert!(msg.contains("Invalid status"));
            } else {
                panic!("Expected Validation error");
            }
        }
    }

    mod validate_billing_type {
        use super::*;

        #[test]
        fn test_valid_billing_types() {
            assert!(validate_billing_type("per_unit").is_ok());
            assert!(validate_billing_type("per_order").is_ok());
        }

        #[test]
        fn test_invalid_billing_type() {
            let result = validate_billing_type("invalid");
            assert!(result.is_err());
            if let Err(AppError::Validation(msg)) = result {
                assert!(msg.contains("Invalid billing type"));
            } else {
                panic!("Expected Validation error");
            }
        }
    }

    mod validate_payment_mode {
        use super::*;

        #[test]
        fn test_valid_payment_modes() {
            assert!(validate_payment_mode("manual").is_ok());
            assert!(validate_payment_mode("integrated").is_ok());
        }

        #[test]
        fn test_invalid_payment_mode() {
            let result = validate_payment_mode("invalid");
            assert!(result.is_err());
            if let Err(AppError::Validation(msg)) = result {
                assert!(msg.contains("Invalid payment mode"));
            } else {
                panic!("Expected Validation error");
            }
        }
    }
}
