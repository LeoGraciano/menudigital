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

use crate::server::config::Config;
use crate::server::error::{AppError, AppResult};
use crate::server::models::user::{LoginRequest, User};
use crate::server::repositories::{user_persona_repository, user_repository};
use crate::server::services::jwt_service;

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
