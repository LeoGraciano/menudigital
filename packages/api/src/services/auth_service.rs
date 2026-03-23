//! Authentication Service
//!
//! Handles login, token refresh, and password operations.
//! Note: User registration is handled via invites (see invite_service).
//!
//! JWT expiration varies by role/persona for better UX:
//! - Admin/Manager: 15min access (security)
//! - Waiter/Reception/Cashier: 8h access (shift worker)
//! - Kitchen/Bar/Expeditor (KDS): 24h access (fixed display panel)

use argon2::{
    Argon2,
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString, rand_core::OsRng},
};
use sqlx::PgPool;

use crate::config::Config;
use crate::error::{AppError, AppResult};
use crate::models::user::{LoginRequest, User};
use crate::repositories::{user_persona_repository, user_repository};
use crate::services::jwt_service;

/// Password validation error
#[derive(Debug, PartialEq)]
pub struct PasswordValidationError {
    pub message: String,
}

/// Minimum password requirements
const MIN_PASSWORD_LENGTH: usize = 8;

/// Validate password complexity requirements:
/// - At least 8 characters
/// - At least one uppercase letter
/// - At least one lowercase letter
/// - At least one digit
/// - At least one special character
pub fn validate_password_strength(password: &str) -> Result<(), PasswordValidationError> {
    if password.len() < MIN_PASSWORD_LENGTH {
        return Err(PasswordValidationError {
            message: format!("Password must be at least {} characters", MIN_PASSWORD_LENGTH),
        });
    }

    let has_uppercase = password.chars().any(|c| c.is_ascii_uppercase());
    let has_lowercase = password.chars().any(|c| c.is_ascii_lowercase());
    let has_digit = password.chars().any(|c| c.is_ascii_digit());
    let has_special = password.chars().any(|c| !c.is_alphanumeric());

    let mut errors = Vec::new();
    if !has_uppercase {
        errors.push("one uppercase letter");
    }
    if !has_lowercase {
        errors.push("one lowercase letter");
    }
    if !has_digit {
        errors.push("one digit");
    }
    if !has_special {
        errors.push("one special character");
    }

    if !errors.is_empty() {
        Err(PasswordValidationError {
            message: format!("Password must contain {}", errors.join(", ")),
        })
    } else {
        Ok(())
    }
}

/// Login with email and password
pub async fn login(
    pool: &PgPool,
    config: &Config,
    payload: LoginRequest,
) -> AppResult<(User, String, String)> {
    // Find user by email
    let user = user_repository::find_by_email(pool, &payload.email)
        .await?
        .ok_or_else(|| AppError::Unauthorized("Invalid credentials".to_string()))?;

    // Check if user is active
    if !user.is_active {
        return Err(AppError::Unauthorized(
            "User account is disabled".to_string(),
        ));
    }

    // Verify password
    verify_password(&payload.password, &user.password_hash)?;

    // Update last access
    user_repository::update_last_access(pool, user.id).await?;

    // Get user personas for JWT expiration calculation
    let personas = user_persona_repository::get_user_persona_names(pool, user.id).await?;

    // Get expiration config based on role and personas
    let exp_config = config.get_jwt_expiration_for_role(&user.role, &personas);

    // Generate tokens with role-based expiration
    let access_token = jwt_service::generate_access_token_with_expiration(
        config,
        user.id,
        user.tenant_id,
        user.unit_id,
        &user.role,
        &exp_config,
    )?;

    let refresh_token = jwt_service::generate_refresh_token_with_expiration(
        config,
        user.id,
        user.tenant_id,
        &user.role,
        &exp_config,
    )?;

    Ok((user, access_token, refresh_token))
}

/// Refresh access and refresh tokens
pub async fn refresh_tokens(
    pool: &PgPool,
    config: &Config,
    refresh_token: &str,
) -> AppResult<(User, String, String)> {
    // Verify refresh token
    let claims = jwt_service::verify_refresh_token(config, refresh_token)?;

    // Find user
    let user = user_repository::find_by_id(pool, claims.sub)
        .await?
        .ok_or_else(|| AppError::Unauthorized("User not found".to_string()))?;

    // Check if user is active
    if !user.is_active {
        return Err(AppError::Unauthorized(
            "User account is disabled".to_string(),
        ));
    }

    // Get user personas for JWT expiration calculation
    let personas = user_persona_repository::get_user_persona_names(pool, user.id).await?;

    // Get expiration config based on role and personas
    let exp_config = config.get_jwt_expiration_for_role(&user.role, &personas);

    // Generate new tokens with role-based expiration
    let new_access_token = jwt_service::generate_access_token_with_expiration(
        config,
        user.id,
        user.tenant_id,
        user.unit_id,
        &user.role,
        &exp_config,
    )?;

    let new_refresh_token = jwt_service::generate_refresh_token_with_expiration(
        config,
        user.id,
        user.tenant_id,
        &user.role,
        &exp_config,
    )?;

    Ok((user, new_access_token, new_refresh_token))
}

/// Hash a password using Argon2
pub fn hash_password(password: &str) -> AppResult<String> {
    let salt = SaltString::generate(&mut OsRng);
    let argon2 = Argon2::default();

    let hash = argon2
        .hash_password(password.as_bytes(), &salt)
        .map_err(|e| AppError::Internal(format!("Failed to hash password: {}", e)))?;

    Ok(hash.to_string())
}

/// Verify a password against a hash
pub fn verify_password(password: &str, hash: &str) -> AppResult<()> {
    let parsed_hash = PasswordHash::new(hash)
        .map_err(|e| AppError::Internal(format!("Invalid password hash: {}", e)))?;

    Argon2::default()
        .verify_password(password.as_bytes(), &parsed_hash)
        .map_err(|_| AppError::Unauthorized("Invalid credentials".to_string()))?;

    Ok(())
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    mod password_hashing {
        use super::*;

        #[test]
        fn test_hash_password_produces_valid_hash() {
            let password = "SecurePassword123!";
            let hash = hash_password(password).unwrap();

            // Hash should be non-empty
            assert!(!hash.is_empty());

            // Hash should start with Argon2 identifier
            assert!(hash.starts_with("$argon2"));
        }

        #[test]
        fn test_hash_password_produces_different_hashes() {
            let password = "SamePassword123!";

            let hash1 = hash_password(password).unwrap();
            let hash2 = hash_password(password).unwrap();

            // Same password should produce different hashes (due to random salt)
            assert_ne!(hash1, hash2);
        }

        #[test]
        fn test_verify_password_correct() {
            let password = "CorrectPassword123!";
            let hash = hash_password(password).unwrap();

            let result = verify_password(password, &hash);
            assert!(result.is_ok());
        }

        #[test]
        fn test_verify_password_incorrect() {
            let password = "CorrectPassword123!";
            let wrong_password = "WrongPassword456!";
            let hash = hash_password(password).unwrap();

            let result = verify_password(wrong_password, &hash);
            assert!(result.is_err());
        }

        #[test]
        fn test_verify_password_empty_password() {
            let password = "SomePassword123!";
            let hash = hash_password(password).unwrap();

            let result = verify_password("", &hash);
            assert!(result.is_err());
        }

        #[test]
        fn test_hash_empty_password() {
            // Empty passwords should still hash (validation should be done elsewhere)
            let hash = hash_password("").unwrap();
            assert!(!hash.is_empty());

            // And verify should work
            assert!(verify_password("", &hash).is_ok());
        }

        #[test]
        fn test_verify_invalid_hash_format() {
            let result = verify_password("password", "invalid_hash_format");
            assert!(result.is_err());
        }

        #[test]
        fn test_hash_unicode_password() {
            let password = "Senha@Segura123!áéíóú中文";
            let hash = hash_password(password).unwrap();

            assert!(verify_password(password, &hash).is_ok());
            assert!(verify_password("wrong", &hash).is_err());
        }

        #[test]
        fn test_hash_long_password() {
            // Test with a very long password
            let password = "a".repeat(1000);
            let hash = hash_password(&password).unwrap();

            assert!(verify_password(&password, &hash).is_ok());
        }

        #[test]
        fn test_hash_special_characters() {
            let password = r#"!@#$%^&*()_+-=[]{}|;':",.<>?/`~"#;
            let hash = hash_password(password).unwrap();

            assert!(verify_password(password, &hash).is_ok());
        }
    }

    mod password_validation {
        use super::*;

        #[test]
        fn test_valid_password() {
            let result = validate_password_strength("SecurePass123!");
            assert!(result.is_ok());
        }

        #[test]
        fn test_password_too_short() {
            let result = validate_password_strength("Ab1!");
            assert!(result.is_err());
            assert!(result.unwrap_err().message.contains("at least 8"));
        }

        #[test]
        fn test_password_missing_uppercase() {
            let result = validate_password_strength("securepass123!");
            assert!(result.is_err());
            assert!(result.unwrap_err().message.contains("uppercase"));
        }

        #[test]
        fn test_password_missing_lowercase() {
            let result = validate_password_strength("SECUREPASS123!");
            assert!(result.is_err());
            assert!(result.unwrap_err().message.contains("lowercase"));
        }

        #[test]
        fn test_password_missing_digit() {
            let result = validate_password_strength("SecurePass!!");
            assert!(result.is_err());
            assert!(result.unwrap_err().message.contains("digit"));
        }

        #[test]
        fn test_password_missing_special() {
            let result = validate_password_strength("SecurePass123");
            assert!(result.is_err());
            assert!(result.unwrap_err().message.contains("special"));
        }

        #[test]
        fn test_password_minimum_length() {
            // Exactly 8 characters with all requirements
            let result = validate_password_strength("Ab1!abcd");
            assert!(result.is_ok());
        }
    }
}
