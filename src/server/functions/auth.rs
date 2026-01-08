//! Authentication Server Functions
//!
//! Server-side authentication logic using sessions + JWT fallback.
//! Sessions are used for web (Server Functions), JWT for mobile/external APIs.

use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

// ============================================================================
// Types (shared between client and server)
// ============================================================================

/// Login request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

/// Login response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginResponse {
    pub user: AuthUser,
    /// JWT access token (for mobile/external APIs)
    pub access_token: String,
    /// JWT refresh token (for mobile/external APIs)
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
/// 1. Validates credentials against the database
/// 2. Creates a server-side session (for web)
/// 3. Returns JWT tokens (for mobile/API compatibility)
#[server]
pub async fn login(email: String, password: String) -> Result<LoginResponse, ServerFnError> {
    use crate::server::{
        config::Config,
        db::get_pool,
        models::user::LoginRequest as DbLoginRequest,
        repositories::user_persona_repository,
        services::auth_service,
        session::{SessionUser, save_user_to_session},
    };

    // Validate input
    if email.is_empty() || password.is_empty() {
        return Err(ServerFnError::new("Email e senha são obrigatórios"));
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

    // Save to server-side session for web clients
    let session_user = SessionUser {
        id: user.id,
        tenant_id: user.tenant_id,
        unit_id: user.unit_id,
        name: user.name.clone(),
        email: user.email.clone(),
        role: user.role.clone(),
        personas: persona_names.clone(),
    };

    // Try to save session (don't fail login if session fails)
    if let Err(e) = save_user_to_session(&session_user).await {
        tracing::warn!("Failed to save session: {}", e);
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
/// This performs a REAL logout by deleting the server-side session.
/// For JWT tokens, they remain valid until expiration (stateless).
#[server]
pub async fn logout() -> Result<(), ServerFnError> {
    use crate::server::session::clear_session;

    // Clear the server-side session - instant revocation!
    if let Err(e) = clear_session().await {
        tracing::warn!("Failed to clear session: {}", e);
    }

    Ok(())
}

/// Get current authenticated user
///
/// Priority:
/// 1. Check server-side session (for web)
/// 2. Fallback to JWT token validation (for mobile/API)
#[server]
pub async fn get_current_user(access_token: String) -> Result<Option<AuthUser>, ServerFnError> {
    use crate::server::{
        config::Config,
        db::get_pool,
        repositories::{user_persona_repository, user_repository},
        services::jwt_service,
        session::get_session_user,
    };

    // First, try to get user from session (web clients)
    if let Ok(Some(session_user)) = get_session_user().await {
        return Ok(Some(AuthUser {
            id: session_user.id.to_string(),
            tenant_id: session_user.tenant_id.map(|id| id.to_string()),
            unit_id: session_user.unit_id.map(|id| id.to_string()),
            name: session_user.name,
            email: session_user.email,
            role: session_user.role,
            avatar_url: None, // Session doesn't store avatar
            personas: session_user.personas,
        }));
    }

    // Fallback to JWT token (mobile/API clients)
    if access_token.is_empty() {
        return Ok(None);
    }

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;
    let config = Config::from_env().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Verify token
    let claims = match jwt_service::verify_access_token(&config, &access_token) {
        Ok(c) => c,
        Err(_) => return Ok(None),
    };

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

/// Refresh authentication tokens (for mobile/API clients)
///
/// Note: Web clients using sessions don't need this - session is refreshed automatically.
#[server]
pub async fn refresh_token(token: String) -> Result<LoginResponse, ServerFnError> {
    use crate::server::{
        config::Config,
        db::get_pool,
        repositories::user_persona_repository,
        services::auth_service,
        session::{SessionUser, save_user_to_session},
    };

    if token.is_empty() {
        return Err(ServerFnError::new("Token de refresh é obrigatório"));
    }

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;
    let config = Config::from_env().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Refresh tokens
    let (user, new_access_token, new_refresh_token) =
        auth_service::refresh_tokens(pool, &config, &token)
            .await
            .map_err(|e| ServerFnError::new(e.user_message()))?;

    // Get personas
    let persona_names = user_persona_repository::get_user_persona_names(pool, user.id)
        .await
        .unwrap_or_default();

    // Also refresh the session if it exists
    let session_user = SessionUser {
        id: user.id,
        tenant_id: user.tenant_id,
        unit_id: user.unit_id,
        name: user.name.clone(),
        email: user.email.clone(),
        role: user.role.clone(),
        personas: persona_names.clone(),
    };

    if let Err(e) = save_user_to_session(&session_user).await {
        tracing::warn!("Failed to refresh session: {}", e);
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
///
/// Uses session for authentication (web) or JWT token (mobile/API).
#[server]
pub async fn change_password(
    access_token: String,
    current_password: String,
    new_password: String,
) -> Result<(), ServerFnError> {
    use crate::server::{
        config::Config,
        db::get_pool,
        repositories::user_repository,
        services::{auth_service, jwt_service},
        session::get_session_user,
    };
    use uuid::Uuid;

    if new_password.len() < 8 {
        return Err(ServerFnError::new(
            "A nova senha deve ter pelo menos 8 caracteres",
        ));
    }

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Get user ID from session first, then fallback to JWT
    let user_id: Uuid = if let Ok(Some(session_user)) = get_session_user().await {
        session_user.id
    } else if !access_token.is_empty() {
        let config = Config::from_env().map_err(|e| ServerFnError::new(e.to_string()))?;
        let claims = jwt_service::verify_access_token(&config, &access_token)
            .map_err(|_| ServerFnError::new("Token inválido ou expirado"))?;
        claims.sub
    } else {
        return Err(ServerFnError::new("Não autenticado"));
    };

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

    Ok(())
}

/// Get current user from session only (no JWT fallback)
///
/// Use this for Server Functions that should only work with web sessions.
#[server]
pub async fn get_session_user_info() -> Result<Option<AuthUser>, ServerFnError> {
    use crate::server::session::get_session_user;

    match get_session_user().await {
        Ok(Some(session_user)) => Ok(Some(AuthUser {
            id: session_user.id.to_string(),
            tenant_id: session_user.tenant_id.map(|id| id.to_string()),
            unit_id: session_user.unit_id.map(|id| id.to_string()),
            name: session_user.name,
            email: session_user.email,
            role: session_user.role,
            avatar_url: None,
            personas: session_user.personas,
        })),
        Ok(None) => Ok(None),
        Err(e) => {
            tracing::warn!("Session error: {}", e);
            Ok(None)
        }
    }
}
