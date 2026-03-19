//! Unit Service
//!
//! Business logic for unit (branch/location) management.
//! Handles validation and orchestrates repository calls.

use sqlx::PgPool;
use uuid::Uuid;

use crate::server::error::{AppError, AppResult};
use crate::server::models::unit::Unit;
use crate::server::repositories::{tenant_repository, unit_repository};

/// Create a new unit for a tenant
pub async fn create_unit(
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
    // Verify tenant exists and is active
    let tenant = tenant_repository::find_by_id(pool, tenant_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Tenant not found".to_string()))?;

    if tenant.status != "active" && tenant.status != "trial" {
        return Err(AppError::Forbidden(
            "Cannot create units for inactive tenants".to_string(),
        ));
    }

    // Check if unit name already exists for this tenant
    if unit_repository::name_exists(pool, tenant_id, name, None).await? {
        return Err(AppError::Conflict(
            "Unit name already exists for this tenant".to_string(),
        ));
    }

    // Validate state if provided (Brazilian states - 2 letter code)
    if let Some(state_value) = state {
        validate_state(state_value)?;
    }

    let unit = unit_repository::create(
        pool,
        tenant_id,
        name,
        full_address,
        city,
        state,
        zip_code,
        phone,
        operating_hours,
    )
    .await?;

    Ok(unit)
}

/// Get a unit by ID (scoped by tenant)
pub async fn get_unit_by_id(pool: &PgPool, tenant_id: Uuid, id: Uuid) -> AppResult<Unit> {
    unit_repository::find_by_id(pool, tenant_id, id)
        .await?
        .ok_or_else(|| AppError::NotFound("Unit not found".to_string()))
}

/// Get an ACTIVE unit by ID (scoped by tenant)
/// Returns 404 if unit doesn't exist OR is inactive
pub async fn get_active_unit_by_id(pool: &PgPool, tenant_id: Uuid, id: Uuid) -> AppResult<Unit> {
    let unit = unit_repository::find_by_id(pool, tenant_id, id)
        .await?
        .ok_or_else(|| AppError::NotFound("Unit not found".to_string()))?;

    if !unit.is_active {
        return Err(AppError::NotFound("Unit not found".to_string()));
    }

    Ok(unit)
}

/// Get a unit by ID (for super admin - any tenant)
pub async fn get_unit_by_id_any_tenant(pool: &PgPool, id: Uuid) -> AppResult<Unit> {
    unit_repository::find_by_id_any_tenant(pool, id)
        .await?
        .ok_or_else(|| AppError::NotFound("Unit not found".to_string()))
}

/// List all units for a tenant with pagination
pub async fn list_units(
    pool: &PgPool,
    tenant_id: Uuid,
    limit: i64,
    offset: i64,
) -> AppResult<(Vec<Unit>, i64)> {
    let units = unit_repository::find_all_by_tenant(pool, tenant_id, limit, offset).await?;
    let total = unit_repository::count_by_tenant(pool, tenant_id).await?;

    Ok((units, total))
}

/// List only active units for a tenant
pub async fn list_active_units(pool: &PgPool, tenant_id: Uuid) -> AppResult<Vec<Unit>> {
    unit_repository::find_active_by_tenant(pool, tenant_id).await
}

/// Update a unit
pub async fn update_unit(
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
    // Check if unit exists
    unit_repository::find_by_id(pool, tenant_id, id)
        .await?
        .ok_or_else(|| AppError::NotFound("Unit not found".to_string()))?;

    // Check if new name conflicts with existing units
    if unit_repository::name_exists(pool, tenant_id, name, Some(id)).await? {
        return Err(AppError::Conflict(
            "Unit name already exists for this tenant".to_string(),
        ));
    }

    // Validate state if provided
    if let Some(state_value) = state {
        validate_state(state_value)?;
    }

    let unit = unit_repository::update(
        pool,
        tenant_id,
        id,
        name,
        full_address,
        city,
        state,
        zip_code,
        phone,
        operating_hours,
        settings,
    )
    .await?;

    Ok(unit)
}

/// Update unit status (activate/deactivate)
pub async fn update_unit_status(
    pool: &PgPool,
    tenant_id: Uuid,
    id: Uuid,
    is_active: bool,
) -> AppResult<Unit> {
    // Check if unit exists
    unit_repository::find_by_id(pool, tenant_id, id)
        .await?
        .ok_or_else(|| AppError::NotFound("Unit not found".to_string()))?;

    let unit = unit_repository::update_status(pool, tenant_id, id, is_active).await?;

    Ok(unit)
}

/// Update unit settings
pub async fn update_unit_settings(
    pool: &PgPool,
    tenant_id: Uuid,
    id: Uuid,
    settings: serde_json::Value,
) -> AppResult<Unit> {
    // Check if unit exists
    unit_repository::find_by_id(pool, tenant_id, id)
        .await?
        .ok_or_else(|| AppError::NotFound("Unit not found".to_string()))?;

    let unit = unit_repository::update_settings(pool, tenant_id, id, settings).await?;

    Ok(unit)
}

/// Get count of active units for billing
pub async fn get_active_unit_count(pool: &PgPool, tenant_id: Uuid) -> AppResult<i64> {
    unit_repository::count_active_by_tenant(pool, tenant_id).await
}

/// Validate Brazilian state code
fn validate_state(state: &str) -> AppResult<()> {
    const VALID_STATES: [&str; 27] = [
        "AC", "AL", "AP", "AM", "BA", "CE", "DF", "ES", "GO", "MA", "MT", "MS", "MG", "PA", "PB",
        "PR", "PE", "PI", "RJ", "RN", "RS", "RO", "RR", "SC", "SP", "SE", "TO",
    ];

    if state.len() != 2 {
        return Err(AppError::Validation(
            "State must be a 2-letter code".to_string(),
        ));
    }

    if !VALID_STATES.contains(&state.to_uppercase().as_str()) {
        return Err(AppError::Validation(format!(
            "Invalid state code: {}. Must be a valid Brazilian state",
            state
        )));
    }

    Ok(())
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    mod validate_state {
        use super::*;

        #[test]
        fn test_validate_state_valid_states() {
            let valid_states = [
                "AC", "AL", "AP", "AM", "BA", "CE", "DF", "ES", "GO", "MA", "MT", "MS", "MG", "PA",
                "PB", "PR", "PE", "PI", "RJ", "RN", "RS", "RO", "RR", "SC", "SP", "SE", "TO",
            ];
            for state in valid_states {
                let result = validate_state(state);
                assert!(result.is_ok(), "State {} should be valid", state);
            }
        }

        #[test]
        fn test_validate_state_case_insensitive() {
            let result = validate_state("sp");
            assert!(result.is_ok());
            let result = validate_state("SP");
            assert!(result.is_ok());
            let result = validate_state("Sp");
            assert!(result.is_ok());
        }

        #[test]
        fn test_validate_state_too_short() {
            let result = validate_state("S");
            assert!(result.is_err());
            if let Err(AppError::Validation(msg)) = result {
                assert!(msg.contains("2-letter"));
            } else {
                panic!("Expected Validation error");
            }
        }

        #[test]
        fn test_validate_state_too_long() {
            let result = validate_state("ABC");
            assert!(result.is_err());
        }

        #[test]
        fn test_validate_state_invalid() {
            let result = validate_state("XX");
            assert!(result.is_err());
            if let Err(AppError::Validation(msg)) = result {
                assert!(msg.contains("Invalid state code"));
            } else {
                panic!("Expected Validation error");
            }
        }

        #[test]
        fn test_validate_state_empty() {
            let result = validate_state("");
            assert!(result.is_err());
        }
    }
}
