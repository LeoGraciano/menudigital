//! Authentication Server Functions
//!
//! Server-side authentication logic using real database.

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
    pub access_token: String,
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
#[server(Login)]
pub async fn login(email: String, password: String) -> Result<LoginResponse, ServerFnError> {
    use crate::server::{
        config::Config,
        db::get_pool,
        models::user::LoginRequest as DbLoginRequest,
        repositories::user_persona_repository,
        services::auth_service,
    };

    // Validate input
    if email.is_empty() || password.is_empty() {
        return Err(ServerFnError::new("Email e senha são obrigatórios"));
    }

    let pool = get_pool();
    let config = Config::from_env();

    // Create login request
    let login_req = DbLoginRequest {
        email: email.clone(),
        password,
    };

    // Authenticate
    let (user, access_token, refresh_token) = auth_service::login(pool, &config, login_req)
        .await
        .map_err(|e| ServerFnError::new(e.user_message()))?;

    // Get user personas
    let persona_names = user_persona_repository::get_user_persona_names(pool, user.id)
        .await
        .unwrap_or_default();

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
#[server(Logout)]
pub async fn logout() -> Result<(), ServerFnError> {
    // JWT tokens are stateless, so logout is handled client-side
    // by clearing the stored tokens. Server-side logout would require
    // a token blacklist which adds complexity.
    // For now, just return success.
    Ok(())
}

/// Get current authenticated user from token
#[server(GetCurrentUser)]
pub async fn get_current_user(access_token: String) -> Result<Option<AuthUser>, ServerFnError> {
    use crate::server::{
        config::Config,
        db::get_pool,
        repositories::{user_persona_repository, user_repository},
        services::jwt_service,
    };

    if access_token.is_empty() {
        return Ok(None);
    }

    let pool = get_pool();
    let config = Config::from_env();

    // Verify token
    let claims = match jwt_service::verify_access_token(&config, &access_token) {
        Ok(c) => c,
        Err(_) => return Ok(None),
    };

    // Get user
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
#[server(RefreshToken)]
pub async fn refresh_token(token: String) -> Result<LoginResponse, ServerFnError> {
    use crate::server::{
        config::Config,
        db::get_pool,
        repositories::user_persona_repository,
        services::auth_service,
    };

    if token.is_empty() {
        return Err(ServerFnError::new("Token de refresh é obrigatório"));
    }

    let pool = get_pool();
    let config = Config::from_env();

    // Refresh tokens
    let (user, new_access_token, new_refresh_token) =
        auth_service::refresh_tokens(pool, &config, &token)
            .await
            .map_err(|e| ServerFnError::new(e.user_message()))?;

    // Get personas
    let persona_names = user_persona_repository::get_user_persona_names(pool, user.id)
        .await
        .unwrap_or_default();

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
#[server(ChangePassword)]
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
    };

    if new_password.len() < 8 {
        return Err(ServerFnError::new("A nova senha deve ter pelo menos 8 caracteres"));
    }

    let pool = get_pool();
    let config = Config::from_env();

    // Verify token
    let claims = jwt_service::verify_access_token(&config, &access_token)
        .map_err(|_| ServerFnError::new("Token inválido ou expirado"))?;

    // Get user
    let user = user_repository::find_by_id(pool, claims.sub)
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
