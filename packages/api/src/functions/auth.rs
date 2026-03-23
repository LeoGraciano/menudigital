//! Authentication Server Functions
//!
//! Cookie-based authentication. After login, the session token is stored
//! in a browser cookie (not localStorage). Server functions extract auth
//! via `extract_auth()` which reads from the cookie automatically.
//!
//! Flow:
//! 1. Client calls login(email, password)
//! 2. Server validates credentials and sets a session cookie
//! 3. Browser automatically sends cookie with subsequent requests
//! 4. Server functions call extract_auth() to get auth context

use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

// ============================================================================
// Types (shared between client and server)
// ============================================================================

/// Login response - user info only (no tokens, they're in cookies)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginResponse {
    pub user: AuthUser,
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

/// Mobile authentication response — tokens returned explicitly (no cookies)
///
/// Used by mobile clients that cannot use HttpOnly cookies. The client stores
/// tokens securely (e.g., in encrypted device storage) and sends the
/// `access_token` in the `Authorization: Bearer <token>` header.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MobileAuthResponse {
    pub user: AuthUser,
    /// Short-lived JWT for API calls
    pub access_token: String,
    /// Long-lived JWT for renewing the access token
    pub refresh_token: String,
    /// Seconds until the access token expires
    pub expires_in: i64,
}

/// Mobile token refresh response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MobileRefreshResponse {
    pub access_token: String,
    pub expires_in: i64,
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

// ============================================================================
// Server Functions
// ============================================================================

/// Login with email and password.
///
/// On success, sets a `session` cookie containing the JWT.
/// Returns user info for the client to display.
#[server]
pub async fn login(email: String, password: String) -> Result<LoginResponse, ServerFnError> {
    use chrono::Utc;
    use sha2::{Digest, Sha256};
    use uuid::Uuid;

    use crate::{
        config::Config,
        db::get_pool,
        middleware::{
            auth::set_session_cookie,
            rate_limit::check_login_rate_limit,
        },
        models::user::LoginRequest as DbLoginRequest,
        repositories::{session_repository, user_persona_repository},
        services::auth_service,
    };

    if email.is_empty() || password.is_empty() {
        return Err(ServerFnError::new("Email e senha são obrigatórios"));
    }

    // Rate limiting
    if let Err(e) = check_login_rate_limit(&email) {
        tracing::warn!(email = %email, "Login rate limit exceeded");
        return Err(ServerFnError::new(format!(
            "Muitas tentativas de login. Aguarde alguns segundos e tente novamente. {}",
            e
        )));
    }

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;
    let config = Config::from_env().map_err(|e| ServerFnError::new(e.to_string()))?;

    let login_req = DbLoginRequest {
        email: email.clone(),
        password,
    };

    let (user, access_token, refresh_token) = auth_service::login(pool, &config, login_req)
        .await
        .map_err(|e| ServerFnError::new(e.user_message()))?;

    let persona_names = user_persona_repository::get_user_persona_names(pool, user.id)
        .await
        .unwrap_or_default();

    // Calculate token hashes for session tracking
    let mut hasher = Sha256::new();
    hasher.update(access_token.as_bytes());
    let access_token_hash = hex::encode(hasher.finalize());

    let mut hasher = Sha256::new();
    hasher.update(refresh_token.as_bytes());
    let refresh_token_hash = hex::encode(hasher.finalize());

    // Determine cookie max-age based on role/personas
    let jwt_exp_config = config.get_jwt_expiration_for_role(&user.role, &persona_names);
    let max_age = jwt_exp_config.access_expires_in;

    let expires_at = Utc::now() + chrono::Duration::seconds(max_age);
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
    )
    .await
    {
        tracing::warn!("Failed to create session record: {}", e);
    }

    // Set session cookie (synchronous — writes to response context)
    set_session_cookie(&access_token, max_age)?;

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
    })
}

/// Logout - revoke session and clear cookie
#[server]
pub async fn logout() -> Result<(), ServerFnError> {
    use sha2::{Digest, Sha256};

    use crate::{
        db::get_pool,
        middleware::auth::{clear_session_cookie, read_session_token},
        models::active_session::RevokedReason,
        repositories::session_repository,
    };

    // Try to revoke the session in the database
    if let Some(token) = read_session_token() {
        if let Ok(pool) = get_pool() {
            let mut hasher = Sha256::new();
            hasher.update(token.as_bytes());
            let token_hash = hex::encode(hasher.finalize());

            let _ = session_repository::revoke_by_access_token(
                pool,
                &token_hash,
                RevokedReason::Logout,
                None,
            )
            .await;
        }
    }

    // Clear the session cookie
    clear_session_cookie()?;

    Ok(())
}

/// Get current authenticated user from session cookie
#[server]
pub async fn get_current_user() -> Result<Option<AuthUser>, ServerFnError> {
    use sha2::{Digest, Sha256};

    use crate::{
        config::Config,
        db::get_pool,
        middleware::auth::read_session_token,
        repositories::{session_repository, user_persona_repository, user_repository},
        services::jwt_service,
    };

    let token = match read_session_token() {
        Some(t) => t,
        None => return Ok(None),
    };

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;
    let config = Config::from_env().map_err(|e| ServerFnError::new(e.to_string()))?;

    let claims = match jwt_service::verify_access_token(&config, &token) {
        Ok(c) => c,
        Err(_) => return Ok(None),
    };

    let mut hasher = Sha256::new();
    hasher.update(token.as_bytes());
    let token_hash = hex::encode(hasher.finalize());

    match session_repository::find_active_by_token(pool, &token_hash).await {
        Ok(Some(session)) => {
            let _ = session_repository::touch_session(pool, session.id).await;
        }
        Ok(None) => return Ok(None),
        Err(e) => {
            tracing::warn!("Error checking session: {}", e);
        }
    }

    let user = match user_repository::find_by_id(pool, claims.sub).await {
        Ok(Some(u)) if u.is_active => u,
        _ => return Ok(None),
    };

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

/// Change user password
#[server]
pub async fn change_password(
    current_password: String,
    new_password: String,
) -> Result<(), ServerFnError> {
    use crate::{
        db::get_pool,
        middleware::auth::extract_auth,
        repositories::user_repository,
        services::auth_service,
    };

    // Validate password strength
    if let Err(e) = auth_service::validate_password_strength(&new_password) {
        return Err(ServerFnError::new(e.message));
    }

    let auth = extract_auth().await?;
    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    let user = user_repository::find_by_id(pool, auth.user_id)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao buscar usuário: {}", e)))?
        .ok_or_else(|| ServerFnError::new("Usuário não encontrado"))?;

    auth_service::verify_password(&current_password, &user.password_hash)
        .map_err(|_| ServerFnError::new("Senha atual incorreta"))?;

    let new_hash = auth_service::hash_password(&new_password)
        .map_err(|e| ServerFnError::new(format!("Erro ao processar senha: {}", e)))?;

    user_repository::update_password(pool, user.id, &new_hash)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao atualizar senha: {}", e)))?;

    Ok(())
}

/// Revoke all sessions for current user
#[server]
pub async fn revoke_all_sessions() -> Result<(), ServerFnError> {
    use crate::{
        db::get_pool,
        middleware::auth::extract_auth,
        models::active_session::RevokedReason,
        repositories::session_repository,
    };

    let auth = extract_auth().await?;
    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    session_repository::revoke_all_user_sessions(
        pool,
        auth.user_id,
        RevokedReason::LogoutAll,
        None,
    )
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(())
}

/// Get active sessions for current user
#[server]
pub async fn get_my_sessions() -> Result<Vec<SessionInfo>, ServerFnError> {
    use sha2::{Digest, Sha256};

    use crate::{
        db::get_pool,
        middleware::auth::{extract_auth, read_session_token},
        repositories::session_repository,
    };

    let auth = extract_auth().await?;
    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Get current token hash to identify current session
    let current_token_hash = read_session_token()
        .map(|t| {
            let mut hasher = Sha256::new();
            hasher.update(t.as_bytes());
            hex::encode(hasher.finalize())
        })
        .unwrap_or_default();

    let sessions = session_repository::get_user_active_sessions(pool, auth.user_id)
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

/// Revoke a specific session
#[server]
pub async fn revoke_session(session_id: String) -> Result<(), ServerFnError> {
    use uuid::Uuid;

    use crate::{
        db::get_pool,
        middleware::auth::extract_auth,
        models::active_session::RevokedReason,
        repositories::session_repository,
    };

    let auth = extract_auth().await?;
    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    let session_uuid = Uuid::parse_str(&session_id)
        .map_err(|_| ServerFnError::new("ID de sessão inválido"))?;

    let session = session_repository::find_by_id(pool, session_uuid)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?
        .ok_or_else(|| ServerFnError::new("Sessão não encontrada"))?;

    if session.user_id != auth.user_id {
        return Err(ServerFnError::new("Acesso negado"));
    }

    session_repository::revoke_session(
        pool,
        session_uuid,
        RevokedReason::ManualRevocation,
        Some(auth.user_id),
    )
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(())
}

// ============================================================================
// Authentication Context
// ============================================================================

/// Authenticated context with parsed UUIDs for database queries.
#[derive(Debug, Clone)]
pub struct AuthContext {
    pub user_id: uuid::Uuid,
    pub tenant_id: Option<uuid::Uuid>,
    pub unit_id: Option<uuid::Uuid>,
    pub role: String,
    pub personas: Vec<String>,
}

impl AuthContext {
    pub fn has_persona(&self, persona: &str) -> bool {
        self.personas.iter().any(|p| p == persona)
    }

    pub fn has_any_persona(&self, personas: &[&str]) -> bool {
        personas.iter().any(|p| self.has_persona(p))
    }

    pub fn is_admin(&self) -> bool {
        matches!(self.role.as_str(), "platform_admin" | "tenant_admin")
    }

    pub fn is_platform_admin(&self) -> bool {
        self.role == "platform_admin"
    }

    pub fn require_tenant(&self) -> Result<uuid::Uuid, ServerFnError> {
        self.tenant_id
            .ok_or_else(|| ServerFnError::new("Operação requer contexto de tenant"))
    }
}

/// Validate access token and return authentication context.
///
/// Used by `extract_auth()` and `get_current_user()`.
#[cfg(feature = "server")]
pub async fn validate_auth(access_token: &str) -> Result<AuthContext, ServerFnError> {
    use sha2::{Digest, Sha256};

    use crate::{
        config::Config,
        db::get_pool,
        repositories::{session_repository, user_persona_repository, user_repository},
        services::jwt_service,
    };

    if access_token.is_empty() {
        return Err(ServerFnError::new("Não autenticado"));
    }

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;
    let config = Config::from_env().map_err(|e| ServerFnError::new(e.to_string()))?;

    let claims = jwt_service::verify_access_token(&config, access_token)
        .map_err(|_| ServerFnError::new("Token inválido ou expirado"))?;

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
            tracing::error!("Falha ao verificar sessão ativa: {}", e);
            return Err(ServerFnError::new("Serviço de autenticação indisponível"));
        }
    }

    let user = user_repository::find_by_id(pool, claims.sub)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?
        .filter(|u| u.is_active)
        .ok_or_else(|| ServerFnError::new("Usuário não encontrado ou inativo"))?;

    let persona_names = user_persona_repository::get_user_persona_names(pool, user.id)
        .await
        .unwrap_or_default();

    Ok(AuthContext {
        user_id: user.id,
        tenant_id: user.tenant_id,
        unit_id: user.unit_id,
        role: user.role,
        personas: persona_names,
    })
}

// ============================================================================
// Mobile Auth (T2.1-T2.2) — JWT via response body, not cookies
// ============================================================================

/// Login for mobile clients — returns access and refresh tokens explicitly.
///
/// Mobile apps cannot use HttpOnly cookies. This endpoint returns tokens in
/// the response body. The client must store them securely and include the
/// access token as `Authorization: Bearer <token>` on subsequent requests.
#[server]
pub async fn mobile_login(
    email: String,
    password: String,
) -> Result<MobileAuthResponse, ServerFnError> {
    use chrono::Utc;
    use sha2::{Digest, Sha256};
    use uuid::Uuid;

    use crate::{
        config::Config,
        db::get_pool,
        middleware::rate_limit::check_login_rate_limit,
        models::user::LoginRequest as DbLoginRequest,
        repositories::{session_repository, user_persona_repository},
        services::auth_service,
    };

    if email.is_empty() || password.is_empty() {
        return Err(ServerFnError::new("Email e senha são obrigatórios"));
    }

    if let Err(e) = check_login_rate_limit(&email) {
        return Err(ServerFnError::new(format!(
            "Muitas tentativas de login. Aguarde alguns segundos. {}",
            e
        )));
    }

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;
    let config = Config::from_env().map_err(|e| ServerFnError::new(e.to_string()))?;

    let login_req = DbLoginRequest { email, password };

    let (user, access_token, refresh_token) = auth_service::login(pool, &config, login_req)
        .await
        .map_err(|e| ServerFnError::new(e.user_message()))?;

    let persona_names = user_persona_repository::get_user_persona_names(pool, user.id)
        .await
        .unwrap_or_default();

    let jwt_exp = config.get_jwt_expiration_for_role(&user.role, &persona_names);
    let expires_in = jwt_exp.access_expires_in;

    // Record session in DB (same as web login)
    let mut hasher = Sha256::new();
    hasher.update(access_token.as_bytes());
    let access_token_hash = hex::encode(hasher.finalize());

    let mut hasher = Sha256::new();
    hasher.update(refresh_token.as_bytes());
    let refresh_token_hash = hex::encode(hasher.finalize());

    let expires_at = Utc::now() + chrono::Duration::seconds(expires_in);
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
    )
    .await
    {
        tracing::warn!("Failed to create mobile session record: {}", e);
    }

    Ok(MobileAuthResponse {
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
        expires_in,
    })
}

/// Refresh access token for mobile clients.
///
/// Validates the refresh token and issues a new access and refresh token pair.
/// The new session is recorded in the database.
#[server]
pub async fn mobile_refresh(
    refresh_token: String,
) -> Result<MobileRefreshResponse, ServerFnError> {
    use chrono::Utc;
    use sha2::{Digest, Sha256};
    use uuid::Uuid;

    use crate::{
        config::Config,
        db::get_pool,
        repositories::{session_repository, user_persona_repository},
        services::auth_service,
    };

    if refresh_token.is_empty() {
        return Err(ServerFnError::new("Refresh token é obrigatório"));
    }

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;
    let config = Config::from_env().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Verify refresh token and generate new tokens via auth service
    let (user, new_access_token, new_refresh_token) =
        auth_service::refresh_tokens(pool, &config, &refresh_token)
            .await
            .map_err(|e| ServerFnError::new(e.user_message()))?;

    let persona_names = user_persona_repository::get_user_persona_names(pool, user.id)
        .await
        .unwrap_or_default();

    let jwt_exp = config.get_jwt_expiration_for_role(&user.role, &persona_names);
    let expires_in = jwt_exp.access_expires_in;

    // Record new session
    let mut hasher = Sha256::new();
    hasher.update(new_access_token.as_bytes());
    let access_hash = hex::encode(hasher.finalize());

    let mut hasher = Sha256::new();
    hasher.update(new_refresh_token.as_bytes());
    let refresh_hash = hex::encode(hasher.finalize());

    let expires_at = Utc::now() + chrono::Duration::seconds(expires_in);
    let tenant_id = user.tenant_id.unwrap_or_else(Uuid::nil);

    if let Err(e) = session_repository::create_active_session(
        pool,
        user.id,
        tenant_id,
        &access_hash,
        &refresh_hash,
        None,
        None,
        None,
        expires_at,
    )
    .await
    {
        tracing::warn!("Failed to record refreshed mobile session: {}", e);
    }

    Ok(MobileRefreshResponse {
        access_token: new_access_token,
        expires_in,
    })
}
