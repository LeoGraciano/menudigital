//! User Service
//!
//! Business logic for user management.
//! Note: User creation is handled via invites (see invite_service).

use argon2::{
    Argon2,
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString, rand_core::OsRng},
};
use sqlx::PgPool;
use uuid::Uuid;

use crate::server::error::{AppError, AppResult};
use crate::server::models::user::{PersonaInfo, User, UserRole};
use crate::server::repositories::{unit_repository, user_persona_repository, user_repository};

/// Get a user by ID within a tenant
pub async fn get_user_by_id(pool: &PgPool, tenant_id: Uuid, id: Uuid) -> AppResult<User> {
    user_repository::find_by_id_and_tenant(pool, id, tenant_id)
        .await?
        .ok_or_else(|| AppError::NotFound("User not found".to_string()))
}

/// Get a user by ID (any tenant - for platform admins)
pub async fn get_user_by_id_any_tenant(pool: &PgPool, id: Uuid) -> AppResult<User> {
    user_repository::find_by_id(pool, id)
        .await?
        .ok_or_else(|| AppError::NotFound("User not found".to_string()))
}

/// Get user with personas
pub async fn get_user_with_personas(
    pool: &PgPool,
    tenant_id: Uuid,
    id: Uuid,
) -> AppResult<(User, Vec<PersonaInfo>)> {
    let user = get_user_by_id(pool, tenant_id, id).await?;
    let personas = user_persona_repository::find_persona_info_by_user(pool, id).await?;
    Ok((user, personas))
}

/// List users for a tenant with pagination
pub async fn list_users(
    pool: &PgPool,
    tenant_id: Uuid,
    limit: i64,
    offset: i64,
) -> AppResult<(Vec<User>, i64)> {
    let users = user_repository::find_all_by_tenant(pool, tenant_id, limit, offset).await?;
    let total = user_repository::count_by_tenant(pool, tenant_id).await?;

    Ok((users, total))
}

/// List users by unit
pub async fn list_users_by_unit(pool: &PgPool, unit_id: Uuid) -> AppResult<Vec<User>> {
    user_repository::find_by_unit(pool, unit_id).await
}

/// List users by role within a tenant
pub async fn list_users_by_role(
    pool: &PgPool,
    tenant_id: Uuid,
    role: &str,
) -> AppResult<Vec<User>> {
    validate_role(role)?;
    user_repository::find_by_role_and_tenant(pool, tenant_id, role).await
}

/// Update a user's basic info
pub async fn update_user(
    pool: &PgPool,
    tenant_id: Uuid,
    id: Uuid,
    name: &str,
    phone: Option<&str>,
    avatar_url: Option<&str>,
    unit_id: Option<Uuid>,
) -> AppResult<User> {
    // Check if user exists in tenant
    let existing = user_repository::find_by_id_and_tenant(pool, id, tenant_id)
        .await?
        .ok_or_else(|| AppError::NotFound("User not found".to_string()))?;

    // Validate unit if provided
    if let Some(uid) = unit_id {
        let role = UserRole::from_str(&existing.role)
            .ok_or_else(|| AppError::Internal("Invalid role in database".to_string()))?;

        if !role.can_have_unit() {
            return Err(AppError::Validation(
                "This role cannot be assigned to a specific unit".to_string(),
            ));
        }
        // Verify unit belongs to tenant
        unit_repository::find_by_id(pool, tenant_id, uid)
            .await?
            .ok_or_else(|| AppError::NotFound("Unit not found".to_string()))?;
    }

    let user =
        user_repository::update_with_unit(pool, id, name, phone, avatar_url, unit_id).await?;

    Ok(user)
}

/// Update user role
pub async fn update_user_role(
    pool: &PgPool,
    tenant_id: Uuid,
    id: Uuid,
    role: &str,
    unit_id: Option<Uuid>,
    persona_ids: Option<Vec<Uuid>>,
) -> AppResult<User> {
    // Validate role
    let user_role = validate_role(role)?;

    // Cannot change to platform roles
    if user_role.is_platform_role() {
        return Err(AppError::Forbidden(
            "Cannot assign platform roles".to_string(),
        ));
    }

    // Check if user exists in tenant
    user_repository::find_by_id_and_tenant(pool, id, tenant_id)
        .await?
        .ok_or_else(|| AppError::NotFound("User not found".to_string()))?;

    // Validate unit if provided
    if let Some(uid) = unit_id {
        if !user_role.can_have_unit() {
            return Err(AppError::Validation(
                "This role cannot be assigned to a specific unit".to_string(),
            ));
        }
        unit_repository::find_by_id(pool, tenant_id, uid)
            .await?
            .ok_or_else(|| AppError::NotFound("Unit not found".to_string()))?;
    }

    // Update role
    let user = user_repository::update_role(pool, id, role, unit_id).await?;

    // Update personas if provided and role is employee
    if user_role.can_have_personas() {
        if let Some(pids) = persona_ids {
            user_persona_repository::assign_many(pool, id, &pids).await?;
        }
    } else {
        // Remove all personas if role doesn't support them
        user_persona_repository::remove_all(pool, id).await?;
    }

    Ok(user)
}

/// Update user personas (for employees)
pub async fn update_user_personas(
    pool: &PgPool,
    tenant_id: Uuid,
    id: Uuid,
    persona_ids: Vec<Uuid>,
) -> AppResult<Vec<PersonaInfo>> {
    // Check if user exists in tenant
    let user = user_repository::find_by_id_and_tenant(pool, id, tenant_id)
        .await?
        .ok_or_else(|| AppError::NotFound("User not found".to_string()))?;

    // Check if user can have personas
    let role = UserRole::from_str(&user.role)
        .ok_or_else(|| AppError::Internal("Invalid role in database".to_string()))?;

    if !role.can_have_personas() {
        return Err(AppError::Validation(
            "This user's role does not support personas".to_string(),
        ));
    }

    // Assign personas
    user_persona_repository::assign_many(pool, id, &persona_ids).await?;

    // Return updated personas
    user_persona_repository::find_persona_info_by_user(pool, id).await
}

/// Update user status (activate/deactivate)
pub async fn update_user_status(
    pool: &PgPool,
    tenant_id: Uuid,
    id: Uuid,
    is_active: bool,
) -> AppResult<User> {
    // Check if user exists in tenant
    user_repository::find_by_id_and_tenant(pool, id, tenant_id)
        .await?
        .ok_or_else(|| AppError::NotFound("User not found".to_string()))?;

    let user = user_repository::update_status(pool, id, is_active).await?;

    Ok(user)
}

/// Change user password (user changing their own password)
pub async fn change_password(
    pool: &PgPool,
    id: Uuid,
    current_password: &str,
    new_password: &str,
) -> AppResult<()> {
    // Get user
    let user = user_repository::find_by_id(pool, id)
        .await?
        .ok_or_else(|| AppError::NotFound("User not found".to_string()))?;

    // Verify current password
    verify_password(current_password, &user.password_hash)?;

    // Validate new password
    validate_password(new_password)?;

    // Hash and update
    let password_hash = hash_password(new_password)?;
    user_repository::update_password(pool, id, &password_hash).await?;

    Ok(())
}

/// Reset user password (admin action)
pub async fn reset_password(
    pool: &PgPool,
    tenant_id: Uuid,
    id: Uuid,
    new_password: &str,
) -> AppResult<()> {
    // Check if user exists in tenant
    user_repository::find_by_id_and_tenant(pool, id, tenant_id)
        .await?
        .ok_or_else(|| AppError::NotFound("User not found".to_string()))?;

    // Validate new password
    validate_password(new_password)?;

    // Hash and update
    let password_hash = hash_password(new_password)?;
    user_repository::update_password(pool, id, &password_hash).await?;

    Ok(())
}

/// Get count of active users for a tenant
pub async fn get_active_user_count(pool: &PgPool, tenant_id: Uuid) -> AppResult<i64> {
    user_repository::count_active_by_tenant(pool, tenant_id).await
}

/// Get all permissions for a user (aggregated from personas)
pub async fn get_user_permissions(pool: &PgPool, user_id: Uuid) -> AppResult<Vec<String>> {
    user_persona_repository::get_user_permissions(pool, user_id).await
}

// ============================================================================
// Helper Functions
// ============================================================================

fn validate_role(role: &str) -> AppResult<UserRole> {
    UserRole::from_str(role).ok_or_else(|| {
        AppError::Validation(format!(
            "Invalid role: {}. Must be one of: platform_admin, tenant_admin, tenant_staff, manager, employee",
            role
        ))
    })
}

pub fn validate_password(password: &str) -> AppResult<()> {
    if password.len() < 8 {
        return Err(AppError::Validation(
            "Password must be at least 8 characters long".to_string(),
        ));
    }

    let has_uppercase = password.chars().any(|c| c.is_uppercase());
    let has_lowercase = password.chars().any(|c| c.is_lowercase());
    let has_digit = password.chars().any(|c| c.is_ascii_digit());

    if !has_uppercase || !has_lowercase || !has_digit {
        return Err(AppError::Validation(
            "Password must contain at least one uppercase letter, one lowercase letter, and one digit".to_string(),
        ));
    }

    Ok(())
}

fn hash_password(password: &str) -> AppResult<String> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();

    let hash = argon2
        .hash_password(password.as_bytes(), &salt)
        .map_err(|e| AppError::Internal(format!("Failed to hash password: {}", e)))?;

    Ok(hash.to_string())
}

fn verify_password(password: &str, hash: &str) -> AppResult<()> {
    let parsed_hash = PasswordHash::new(hash)
        .map_err(|e| AppError::Internal(format!("Invalid password hash: {}", e)))?;

    Argon2::default()
        .verify_password(password.as_bytes(), &parsed_hash)
        .map_err(|_| AppError::Unauthorized("Invalid current password".to_string()))?;

    Ok(())
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    mod validate_password {
        use super::*;

        #[test]
        fn test_validate_password_too_short() {
            let result = validate_password("Short1");
            assert!(result.is_err());
            if let Err(AppError::Validation(msg)) = result {
                assert!(msg.contains("8 characters"));
            } else {
                panic!("Expected Validation error");
            }
        }

        #[test]
        fn test_validate_password_no_uppercase() {
            let result = validate_password("lowercase123");
            assert!(result.is_err());
            if let Err(AppError::Validation(msg)) = result {
                assert!(msg.contains("uppercase"));
            } else {
                panic!("Expected Validation error");
            }
        }

        #[test]
        fn test_validate_password_no_lowercase() {
            let result = validate_password("UPPERCASE123");
            assert!(result.is_err());
            if let Err(AppError::Validation(msg)) = result {
                assert!(msg.contains("lowercase"));
            } else {
                panic!("Expected Validation error");
            }
        }

        #[test]
        fn test_validate_password_no_digit() {
            let result = validate_password("NoDigitsHere");
            assert!(result.is_err());
            if let Err(AppError::Validation(msg)) = result {
                assert!(msg.contains("digit"));
            } else {
                panic!("Expected Validation error");
            }
        }

        #[test]
        fn test_validate_password_valid() {
            let result = validate_password("ValidPass123");
            assert!(result.is_ok());
        }

        #[test]
        fn test_validate_password_valid_with_special() {
            let result = validate_password("ValidPass123!");
            assert!(result.is_ok());
        }

        #[test]
        fn test_validate_password_exactly_8_chars() {
            let result = validate_password("Pass1234");
            assert!(result.is_ok());
        }
    }

    mod validate_role {
        use super::*;

        #[test]
        fn test_validate_role_valid_roles() {
            let valid_roles = [
                "platform_admin",
                "tenant_admin",
                "tenant_staff",
                "manager",
                "employee",
            ];
            for role in valid_roles {
                let result = validate_role(role);
                assert!(result.is_ok(), "Role {} should be valid", role);
            }
        }

        #[test]
        fn test_validate_role_invalid() {
            let result = validate_role("invalid_role");
            assert!(result.is_err());
            if let Err(AppError::Validation(msg)) = result {
                assert!(msg.contains("Invalid role"));
            } else {
                panic!("Expected Validation error");
            }
        }

        #[test]
        fn test_validate_role_empty() {
            let result = validate_role("");
            assert!(result.is_err());
        }
    }
}
