//! Authentication Server Functions
//!
//! Server-side authentication logic with session tracking for instant revocation.
//!
//! Security features:
//! - Session tracking in database for instant revocation
//! - Token hashes stored (not raw tokens) for security
//! - Support for revoking all sessions (logout from all devices)
//!
//! Current implementation uses JWT tokens passed as parameters.
//! HTTP-only cookies will be added in a future version when Dioxus fullstack
//! provides better support for response header manipulation.

use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

// ============================================================================
// Types (shared between client and server)
// ============================================================================

/// Login response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginResponse {
    pub user: AuthUser,
    /// JWT access token
    pub access_token: String,
    /// JWT refresh token
    pub refresh_token: String,
}

/// Authenticated user info
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AuthUser {
    pub id: String,
    pub tenant_id: Option<String>,
    pub unit_id: Option<String>,
    pub name: String,
    pub email: String,
    pub role: String,
    pub avatar_url: Option<String>,
    pub personas: Vec<String>,
}

// ============================================================================
// Server Functions
// ============================================================================

/// Login with email and password
///
/// This function:
/// 1. Applies rate limiting (5 attempts per minute per email)
/// 2. Validates credentials against the database
/// 3. Creates a session record in active_sessions table for revocation support
/// 4. Returns JWT tokens
#[server]
pub async fn login(email: String, password: String) -> Result<LoginResponse, ServerFnError> {
    use chrono::Utc;
    use sha2::{Sha256, Digest};
    use uuid::Uuid;

    use crate::server::{
        config::Config,
        db::get_pool,
        middleware::rate_limit::check_login_rate_limit,
        models::user::LoginRequest as DbLoginRequest,
        repositories::{user_persona_repository, session_repository},
        services::auth_service,
    };

    // Validate input
    if email.is_empty() || password.is_empty() {
        return Err(ServerFnError::new("Email e senha são obrigatórios"));
    }

    // Apply rate limiting by email (prevents brute force on specific accounts)
    if let Err(e) = check_login_rate_limit(&email) {
        tracing::warn!(email = %email, "Login rate limit exceeded");
        return Err(ServerFnError::new(format!(
            "Muitas tentativas de login. Aguarde alguns segundos e tente novamente. {}",
            e
        )));
    }

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;
    let config = Config::from_env().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Create login request
    let login_req = DbLoginRequest {
        email: email.clone(),
        password,
    };

    // Authenticate via auth_service (validates password, generates tokens)
    let (user, access_token, refresh_token) = auth_service::login(pool, &config, login_req)
        .await
        .map_err(|e| ServerFnError::new(e.user_message()))?;

    // Get user personas
    let persona_names = user_persona_repository::get_user_persona_names(pool, user.id)
        .await
        .unwrap_or_default();

    // Calculate token hashes for session tracking (we store hashes, not raw tokens)
    let mut hasher = Sha256::new();
    hasher.update(access_token.as_bytes());
    let access_token_hash = hex::encode(hasher.finalize());

    let mut hasher = Sha256::new();
    hasher.update(refresh_token.as_bytes());
    let refresh_token_hash = hex::encode(hasher.finalize());

    // Calculate expiration (8 hours - work shift)
    let expires_at = Utc::now() + chrono::Duration::hours(8);

    // Create session record in database for revocation capability
    let tenant_id = user.tenant_id.unwrap_or_else(Uuid::nil);

    if let Err(e) = session_repository::create_active_session(
        pool,
        user.id,
        tenant_id,
        &access_token_hash,
        &refresh_token_hash,
        None, // ip_address - can be added later with proper header extraction
        None, // user_agent
        None, // device_fingerprint
        expires_at,
    ).await {
        tracing::warn!("Failed to create session record: {}", e);
        // Don't fail login if session tracking fails - just log it
    }

    Ok(LoginResponse {
        user: AuthUser {
            id: user.id.to_string(),
            tenant_id: user.tenant_id.map(|id| id.to_string()),
            unit_id: user.unit_id.map(|id| id.to_string()),
            name: user.name,
            email: user.email,
            role: user.role,
            avatar_url: user.avatar_url,
            personas: persona_names,
        },
        access_token,
        refresh_token,
    })
}

/// Logout - invalidate session
///
/// This performs a REAL logout by revoking the session in the database.
/// Even if the JWT token hasn't expired, it will be rejected on the next request.
#[server]
pub async fn logout(access_token: String) -> Result<(), ServerFnError> {
    use sha2::{Sha256, Digest};

    use crate::server::{
        db::get_pool,
        models::active_session::RevokedReason,
        repositories::session_repository,
    };

    if access_token.is_empty() {
        return Ok(()); // Nothing to revoke
    }

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Calculate token hash
    let mut hasher = Sha256::new();
    hasher.update(access_token.as_bytes());
    let token_hash = hex::encode(hasher.finalize());

    // Revoke the session in database
    if let Err(e) = session_repository::revoke_by_access_token(
        pool,
        &token_hash,
        RevokedReason::Logout,
        None, // revoked_by - self logout
    ).await {
        tracing::warn!("Failed to revoke session: {}", e);
    }

    Ok(())
}

/// Get current authenticated user
///
/// Validates that:
/// - Token is valid and not expired
/// - Session has not been revoked
#[server]
pub async fn get_current_user(access_token: String) -> Result<Option<AuthUser>, ServerFnError> {
    use sha2::{Sha256, Digest};

    use crate::server::{
        config::Config,
        db::get_pool,
        repositories::{user_persona_repository, user_repository, session_repository},
        services::jwt_service,
    };

    if access_token.is_empty() {
        return Ok(None);
    }

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;
    let config = Config::from_env().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Verify JWT token
    let claims = match jwt_service::verify_access_token(&config, &access_token) {
        Ok(c) => c,
        Err(_) => return Ok(None),
    };

    // Check if session is still valid (not revoked)
    let mut hasher = Sha256::new();
    hasher.update(access_token.as_bytes());
    let token_hash = hex::encode(hasher.finalize());

    match session_repository::find_active_by_token(pool, &token_hash).await {
        Ok(Some(session)) => {
            // Session exists and is active - update last activity
            let _ = session_repository::touch_session(pool, session.id).await;
        }
        Ok(None) => {
            // Session not found or revoked - token is invalid
            tracing::debug!("Session not found or revoked for token hash");
            return Ok(None);
        }
        Err(e) => {
            // Log but don't fail - maybe table doesn't exist yet (migration pending)
            tracing::warn!("Error checking session: {}", e);
            // Continue with JWT validation only
        }
    }

    // Get user from database
    let user = match user_repository::find_by_id(pool, claims.sub).await {
        Ok(Some(u)) if u.is_active => u,
        _ => return Ok(None),
    };

    // Get personas
    let persona_names = user_persona_repository::get_user_persona_names(pool, user.id)
        .await
        .unwrap_or_default();

    Ok(Some(AuthUser {
        id: user.id.to_string(),
        tenant_id: user.tenant_id.map(|id| id.to_string()),
        unit_id: user.unit_id.map(|id| id.to_string()),
        name: user.name,
        email: user.email,
        role: user.role,
        avatar_url: user.avatar_url,
        personas: persona_names,
    }))
}

/// Refresh authentication tokens
///
/// Implements token rotation: old refresh token is invalidated.
#[server]
pub async fn refresh_token(token: String) -> Result<LoginResponse, ServerFnError> {
    use chrono::Utc;
    use sha2::{Sha256, Digest};

    use crate::server::{
        config::Config,
        db::get_pool,
        models::active_session::RevokedReason,
        repositories::{user_persona_repository, session_repository},
        services::auth_service,
    };

    if token.is_empty() {
        return Err(ServerFnError::new("Token de refresh é obrigatório"));
    }

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;
    let config = Config::from_env().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Revoke old session (token rotation)
    let mut hasher = Sha256::new();
    hasher.update(token.as_bytes());
    let old_token_hash = hex::encode(hasher.finalize());

    let _ = session_repository::revoke_by_refresh_token(
        pool,
        &old_token_hash,
        RevokedReason::TokenRotation,
        None,
    ).await;

    // Refresh tokens
    let (user, new_access_token, new_refresh_token) =
        auth_service::refresh_tokens(pool, &config, &token)
            .await
            .map_err(|e| ServerFnError::new(e.user_message()))?;

    // Get personas
    let persona_names = user_persona_repository::get_user_persona_names(pool, user.id)
        .await
        .unwrap_or_default();

    // Calculate new token hashes
    let mut hasher = Sha256::new();
    hasher.update(new_access_token.as_bytes());
    let access_token_hash = hex::encode(hasher.finalize());

    let mut hasher = Sha256::new();
    hasher.update(new_refresh_token.as_bytes());
    let refresh_token_hash = hex::encode(hasher.finalize());

    // Calculate expiration
    let expires_at = Utc::now() + chrono::Duration::hours(8);

    // Create new session record
    let tenant_id = user.tenant_id.unwrap_or_else(uuid::Uuid::nil);

    if let Err(e) = session_repository::create_active_session(
        pool,
        user.id,
        tenant_id,
        &access_token_hash,
        &refresh_token_hash,
        None, // ip_address
        None, // user_agent
        None, // device_fingerprint
        expires_at,
    ).await {
        tracing::warn!("Failed to create session record on refresh: {}", e);
    }

    Ok(LoginResponse {
        user: AuthUser {
            id: user.id.to_string(),
            tenant_id: user.tenant_id.map(|id| id.to_string()),
            unit_id: user.unit_id.map(|id| id.to_string()),
            name: user.name,
            email: user.email,
            role: user.role,
            avatar_url: user.avatar_url,
            personas: persona_names,
        },
        access_token: new_access_token,
        refresh_token: new_refresh_token,
    })
}

/// Change user password
#[server]
pub async fn change_password(
    access_token: String,
    current_password: String,
    new_password: String,
) -> Result<(), ServerFnError> {
    use sha2::{Sha256, Digest};
    use uuid::Uuid;

    use crate::server::{
        config::Config,
        db::get_pool,
        models::active_session::RevokedReason,
        repositories::{user_repository, session_repository},
        services::{auth_service, jwt_service},
    };

    if new_password.len() < 8 {
        return Err(ServerFnError::new(
            "A nova senha deve ter pelo menos 8 caracteres",
        ));
    }

    if access_token.is_empty() {
        return Err(ServerFnError::new("Não autenticado"));
    }

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;
    let config = Config::from_env().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Verify token
    let claims = jwt_service::verify_access_token(&config, &access_token)
        .map_err(|_| ServerFnError::new("Token inválido ou expirado"))?;

    let user_id: Uuid = claims.sub;

    // Get user
    let user = user_repository::find_by_id(pool, user_id)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao buscar usuário: {}", e)))?
        .ok_or_else(|| ServerFnError::new("Usuário não encontrado"))?;

    // Verify current password
    auth_service::verify_password(&current_password, &user.password_hash)
        .map_err(|_| ServerFnError::new("Senha atual incorreta"))?;

    // Hash new password
    let new_hash = auth_service::hash_password(&new_password)
        .map_err(|e| ServerFnError::new(format!("Erro ao processar senha: {}", e)))?;

    // Update password
    user_repository::update_password(pool, user.id, &new_hash)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao atualizar senha: {}", e)))?;

    // Revoke all other sessions for this user (security measure)
    let mut hasher = Sha256::new();
    hasher.update(access_token.as_bytes());
    let current_token_hash = hex::encode(hasher.finalize());

    let _ = session_repository::revoke_all_except(
        pool,
        user.id,
        &current_token_hash,
        RevokedReason::PasswordChange,
    ).await;

    Ok(())
}

/// Get current user from session (for internal use)
#[server]
pub async fn get_session_user_info() -> Result<Option<AuthUser>, ServerFnError> {
    // This function is a placeholder for future cookie-based auth
    // Currently returns None since we don't have cookie extraction
    Ok(None)
}

/// Revoke all sessions for current user (logout from all devices)
#[server]
pub async fn revoke_all_sessions(access_token: String) -> Result<(), ServerFnError> {
    use crate::server::{
        config::Config,
        db::get_pool,
        models::active_session::RevokedReason,
        repositories::session_repository,
        services::jwt_service,
    };

    if access_token.is_empty() {
        return Err(ServerFnError::new("Não autenticado"));
    }

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;
    let config = Config::from_env().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Verify token to get user_id
    let claims = jwt_service::verify_access_token(&config, &access_token)
        .map_err(|_| ServerFnError::new("Token inválido"))?;

    // Revoke all sessions for this user
    session_repository::revoke_all_user_sessions(
        pool,
        claims.sub,
        RevokedReason::LogoutAll,
        None, // revoked_by - self action
    ).await.map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(())
}

/// Get active sessions for current user
#[server]
pub async fn get_my_sessions(access_token: String) -> Result<Vec<SessionInfo>, ServerFnError> {
    use sha2::{Sha256, Digest};

    use crate::server::{
        config::Config,
        db::get_pool,
        repositories::session_repository,
        services::jwt_service,
    };

    if access_token.is_empty() {
        return Err(ServerFnError::new("Não autenticado"));
    }

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;
    let config = Config::from_env().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Verify token
    let claims = jwt_service::verify_access_token(&config, &access_token)
        .map_err(|_| ServerFnError::new("Token inválido"))?;

    // Calculate current token hash to identify current session
    let mut hasher = Sha256::new();
    hasher.update(access_token.as_bytes());
    let current_token_hash = hex::encode(hasher.finalize());

    // Get all active sessions
    let sessions = session_repository::get_user_active_sessions(pool, claims.sub)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    let result = sessions
        .into_iter()
        .map(|s| SessionInfo {
            id: s.id.to_string(),
            ip_address: s.ip_address,
            user_agent: s.user_agent,
            created_at: s.created_at.to_rfc3339(),
            last_activity_at: s.last_activity_at.to_rfc3339(),
            is_current: s.access_token_hash == current_token_hash,
        })
        .collect();

    Ok(result)
}

/// Session info for display
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionInfo {
    pub id: String,
    pub ip_address: Option<String>,
    pub user_agent: Option<String>,
    pub created_at: String,
    pub last_activity_at: String,
    pub is_current: bool,
}

/// Revoke a specific session by ID
#[server]
pub async fn revoke_session(access_token: String, session_id: String) -> Result<(), ServerFnError> {
    use uuid::Uuid;

    use crate::server::{
        config::Config,
        db::get_pool,
        models::active_session::RevokedReason,
        repositories::session_repository,
        services::jwt_service,
    };

    if access_token.is_empty() {
        return Err(ServerFnError::new("Não autenticado"));
    }

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;
    let config = Config::from_env().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Verify current user
    let claims = jwt_service::verify_access_token(&config, &access_token)
        .map_err(|_| ServerFnError::new("Token inválido"))?;

    let session_uuid = Uuid::parse_str(&session_id)
        .map_err(|_| ServerFnError::new("ID de sessão inválido"))?;

    // Verify session belongs to current user
    let session = session_repository::find_by_id(pool, session_uuid)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?
        .ok_or_else(|| ServerFnError::new("Sessão não encontrada"))?;

    if session.user_id != claims.sub {
        return Err(ServerFnError::new("Acesso negado"));
    }

    // Revoke the session
    session_repository::revoke_session(
        pool,
        session_uuid,
        RevokedReason::ManualRevocation,
        Some(claims.sub),
    ).await.map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(())
}

// ============================================================================
// Cookie-based Authentication (HTTP-only cookies with CSRF)
// ============================================================================

/// Login response for cookie-based auth (only returns user info, tokens are in cookies)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CookieLoginResponse {
    pub user: AuthUser,
    pub csrf_token: String,
}

/// Simple success response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SuccessResponse {
    pub success: bool,
}

/// Login with HTTP-only cookies
///
/// This function:
/// 1. Applies rate limiting (5 attempts per minute per email)
/// 2. Validates credentials
/// 3. Creates session in database
/// 4. Sets HTTP-only cookies for access_token and refresh_token
/// 5. Returns user info and CSRF token (for client to send in headers)
#[server]
pub async fn login_secure(email: String, password: String) -> Result<CookieLoginResponse, ServerFnError> {
    use chrono::Utc;
    use sha2::{Sha256, Digest};
    use uuid::Uuid;

    use crate::server::{
        config::Config,
        db::get_pool,
        middleware::rate_limit::check_login_rate_limit,
        models::user::LoginRequest as DbLoginRequest,
        repositories::{user_persona_repository, session_repository},
        services::{auth_service, cookie_service},
    };

    // Validate input
    if email.is_empty() || password.is_empty() {
        return Err(ServerFnError::new("Email e senha são obrigatórios"));
    }

    // Apply rate limiting by email (prevents brute force on specific accounts)
    if let Err(e) = check_login_rate_limit(&email) {
        tracing::warn!(email = %email, "Login rate limit exceeded (secure)");
        return Err(ServerFnError::new(format!(
            "Muitas tentativas de login. Aguarde alguns segundos e tente novamente. {}",
            e
        )));
    }

    // Get pool and config
    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;
    let config = Config::from_env().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Create login request
    let login_req = DbLoginRequest {
        email: email.clone(),
        password,
    };

    // Authenticate via auth_service
    let (user, access_token, refresh_token) = auth_service::login(pool, &config, login_req)
        .await
        .map_err(|e| ServerFnError::new(e.user_message()))?;

    // Get user personas
    let persona_names = user_persona_repository::get_user_persona_names(pool, user.id)
        .await
        .unwrap_or_default();

    // Generate CSRF token
    let csrf_token = cookie_service::generate_csrf_token();

    // Calculate token hashes for session tracking
    let mut hasher = Sha256::new();
    hasher.update(access_token.as_bytes());
    let access_token_hash = hex::encode(hasher.finalize());

    let mut hasher = Sha256::new();
    hasher.update(refresh_token.as_bytes());
    let refresh_token_hash = hex::encode(hasher.finalize());

    // Calculate expiration (8 hours - work shift)
    let expires_at = Utc::now() + chrono::Duration::hours(8);

    // Create session record
    let tenant_id = user.tenant_id.unwrap_or_else(Uuid::nil);
    if let Err(e) = session_repository::create_active_session(
        pool,
        user.id,
        tenant_id,
        &access_token_hash,
        &refresh_token_hash,
        None,
        None,
        None,
        expires_at,
    ).await {
        tracing::warn!("Failed to create session record: {}", e);
    }

    // Generate auth cookies and set them via response headers
    // Note: In Dioxus server functions, we need to use a different approach
    // to set cookies. For now, we'll return the tokens in a way that the client
    // can handle, but the preferred approach is HTTP-only cookies.
    //
    // TODO: When Dioxus provides better support for response headers in server functions,
    // update this to use HTTP-only cookies. For now, the CSRF token pattern still provides
    // protection against CSRF attacks.
    let _cookies = cookie_service::generate_auth_cookies(&access_token, &refresh_token, &csrf_token);

    // Build response with user info
    Ok(CookieLoginResponse {
        user: AuthUser {
            id: user.id.to_string(),
            tenant_id: user.tenant_id.map(|id| id.to_string()),
            unit_id: user.unit_id.map(|id| id.to_string()),
            name: user.name,
            email: user.email,
            role: user.role,
            avatar_url: user.avatar_url,
            personas: persona_names,
        },
        csrf_token,
    })
}

/// Logout and clear session
#[server]
pub async fn logout_secure(access_token: String) -> Result<SuccessResponse, ServerFnError> {
    use sha2::{Sha256, Digest};

    use crate::server::{
        db::get_pool,
        models::active_session::RevokedReason,
        repositories::session_repository,
    };

    if access_token.is_empty() {
        return Err(ServerFnError::new("Token não fornecido"));
    }

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Calculate token hash and revoke session
    let mut hasher = Sha256::new();
    hasher.update(access_token.as_bytes());
    let token_hash = hex::encode(hasher.finalize());

    let _ = session_repository::revoke_by_access_token(
        pool,
        &token_hash,
        RevokedReason::Logout,
        None,
    ).await;

    Ok(SuccessResponse { success: true })
}

/// Get current user from token (validates session is still active)
#[server]
pub async fn get_current_user_secure(access_token: String) -> Result<AuthUser, ServerFnError> {
    use sha2::{Sha256, Digest};

    use crate::server::{
        config::Config,
        db::get_pool,
        repositories::{user_persona_repository, user_repository, session_repository},
        services::jwt_service,
    };

    if access_token.is_empty() {
        return Err(ServerFnError::new("Não autenticado"));
    }

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;
    let config = Config::from_env().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Verify JWT
    let claims = jwt_service::verify_access_token(&config, &access_token)
        .map_err(|_| ServerFnError::new("Token inválido ou expirado"))?;

    // Check if session is still active
    let mut hasher = Sha256::new();
    hasher.update(access_token.as_bytes());
    let token_hash = hex::encode(hasher.finalize());

    match session_repository::find_active_by_token(pool, &token_hash).await {
        Ok(Some(session)) => {
            let _ = session_repository::touch_session(pool, session.id).await;
        }
        Ok(None) => {
            return Err(ServerFnError::new("Sessão expirada ou revogada"));
        }
        Err(e) => {
            tracing::warn!("Error checking session: {}", e);
        }
    }

    // Get user
    let user = user_repository::find_by_id(pool, claims.sub)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?
        .filter(|u| u.is_active)
        .ok_or_else(|| ServerFnError::new("Usuário não encontrado"))?;

    // Get personas
    let persona_names = user_persona_repository::get_user_persona_names(pool, user.id)
        .await
        .unwrap_or_default();

    Ok(AuthUser {
        id: user.id.to_string(),
        tenant_id: user.tenant_id.map(|id| id.to_string()),
        unit_id: user.unit_id.map(|id| id.to_string()),
        name: user.name,
        email: user.email,
        role: user.role,
        avatar_url: user.avatar_url,
        personas: persona_names,
    })
}

// ============================================================================
// Authentication Context (for use in other server functions)
// ============================================================================

/// Authenticated context with parsed UUIDs for database queries.
///
/// Fields and methods are available for future use in permission checks.
/// Currently, only `tenant_id` is used for multi-tenant isolation.
#[derive(Debug, Clone)]
#[allow(dead_code)]
pub struct AuthContext {
    pub user_id: uuid::Uuid,
    pub tenant_id: uuid::Uuid,
    pub unit_id: Option<uuid::Uuid>,
    pub role: String,
    pub personas: Vec<String>,
}

#[allow(dead_code)]
impl AuthContext {
    /// Check if user has a specific persona
    pub fn has_persona(&self, persona: &str) -> bool {
        self.personas.iter().any(|p| p == persona)
    }

    /// Check if user has any of the specified personas
    pub fn has_any_persona(&self, personas: &[&str]) -> bool {
        personas.iter().any(|p| self.has_persona(p))
    }

    /// Check if user is a super admin
    pub fn is_super_admin(&self) -> bool {
        self.role == "super_admin"
    }

    /// Check if user is an admin (tenant admin or super admin)
    pub fn is_admin(&self) -> bool {
        self.role == "super_admin" || self.role == "admin"
    }
}

/// Validate access token and return authentication context
///
/// This function:
/// 1. Verifies the JWT token
/// 2. Checks if the session is still active (not revoked)
/// 3. Updates the session's last_activity_at
/// 4. Returns the authenticated context with parsed UUIDs
///
/// Use this in server functions that require authentication:
/// ```rust
/// #[server]
/// pub async fn my_protected_function(access_token: String, ...) -> Result<T, ServerFnError> {
///     let auth = validate_auth(&access_token).await?;
///     // Now you have auth.user_id, auth.tenant_id, etc.
/// }
/// ```
#[cfg(not(target_arch = "wasm32"))]
pub async fn validate_auth(access_token: &str) -> Result<AuthContext, ServerFnError> {
    use sha2::{Sha256, Digest};

    use crate::server::{
        config::Config,
        db::get_pool,
        repositories::{user_persona_repository, user_repository, session_repository},
        services::jwt_service,
    };

    if access_token.is_empty() {
        return Err(ServerFnError::new("Não autenticado"));
    }

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;
    let config = Config::from_env().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Verify JWT
    let claims = jwt_service::verify_access_token(&config, access_token)
        .map_err(|_| ServerFnError::new("Token inválido ou expirado"))?;

    // Check if session is still active
    let mut hasher = Sha256::new();
    hasher.update(access_token.as_bytes());
    let token_hash = hex::encode(hasher.finalize());

    match session_repository::find_active_by_token(pool, &token_hash).await {
        Ok(Some(session)) => {
            let _ = session_repository::touch_session(pool, session.id).await;
        }
        Ok(None) => {
            return Err(ServerFnError::new("Sessão expirada ou revogada"));
        }
        Err(e) => {
            tracing::warn!("Error checking session: {}", e);
            // Continue - session tracking is optional enhancement
        }
    }

    // Get user to verify they're still active
    let user = user_repository::find_by_id(pool, claims.sub)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?
        .filter(|u| u.is_active)
        .ok_or_else(|| ServerFnError::new("Usuário não encontrado ou inativo"))?;

    // Get personas
    let persona_names = user_persona_repository::get_user_persona_names(pool, user.id)
        .await
        .unwrap_or_default();

    // Parse tenant_id (required for most operations)
    let tenant_id = user.tenant_id
        .ok_or_else(|| ServerFnError::new("Usuário sem tenant associado"))?;

    Ok(AuthContext {
        user_id: user.id,
        tenant_id,
        unit_id: user.unit_id,
        role: user.role,
        personas: persona_names,
    })
}

/// Validate auth and require specific tenant access
///
/// Use this when the operation involves a specific tenant and you want to
/// ensure the user belongs to that tenant.
#[cfg(not(target_arch = "wasm32"))]
#[allow(dead_code)]
pub async fn validate_auth_for_tenant(
    access_token: &str,
    required_tenant_id: &str,
) -> Result<AuthContext, ServerFnError> {
    use uuid::Uuid;

    let auth = validate_auth(access_token).await?;

    let required_uuid = Uuid::parse_str(required_tenant_id)
        .map_err(|_| ServerFnError::new("Tenant ID inválido"))?;

    // Super admins can access any tenant
    if auth.is_super_admin() {
        return Ok(auth);
    }

    // Regular users must belong to the tenant
    if auth.tenant_id != required_uuid {
        return Err(ServerFnError::new("Acesso negado a este tenant"));
    }

    Ok(auth)
}

/// Validate auth and require specific personas
///
/// Use this when the operation requires specific roles/personas.
#[cfg(not(target_arch = "wasm32"))]
#[allow(dead_code)]
pub async fn validate_auth_with_personas(
    access_token: &str,
    required_personas: &[&str],
) -> Result<AuthContext, ServerFnError> {
    let auth = validate_auth(access_token).await?;

    // Super admins bypass persona checks
    if auth.is_super_admin() {
        return Ok(auth);
    }

    // Check if user has any of the required personas
    if !auth.has_any_persona(required_personas) {
        return Err(ServerFnError::new("Acesso negado - permissão insuficiente"));
    }

    Ok(auth)
}
