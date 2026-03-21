//! REST Auth Endpoints — `/api/auth/*`
//!
//! Mobile-friendly auth flow using `Authorization: Bearer <token>` headers
//! instead of cookies.

use axum::{Json, Router, http::HeaderMap, routing::get, routing::post};
use chrono::Utc;
use serde::Deserialize;

use crate::{
    config::Config,
    db::get_pool,
    functions::auth::{AuthUser, MobileAuthResponse, MobileRefreshResponse},
    middleware::auth::{extract_auth_from_bearer, extract_bearer_token},
    models::{user::LoginRequest, active_session::RevokedReason},
    repositories::{session_repository, user_persona_repository, user_repository},
    services::auth_service,
};

use super::ApiError;

// ============================================================================
// Request DTOs
// ============================================================================

#[derive(Deserialize)]
pub struct LoginBody {
    pub email: String,
    pub password: String,
}

#[derive(Deserialize)]
pub struct RefreshBody {
    pub refresh_token: String,
}

// ============================================================================
// Router
// ============================================================================

pub fn router() -> Router {
    Router::new()
        .route("/login", post(login))
        .route("/refresh", post(refresh))
        .route("/logout", post(logout))
        .route("/me", get(me))
}

// ============================================================================
// Handlers
// ============================================================================

async fn login(Json(body): Json<LoginBody>) -> Result<Json<MobileAuthResponse>, ApiError> {
    if body.email.is_empty() || body.password.is_empty() {
        return Err(ApiError::bad_request("Email e senha são obrigatórios"));
    }

    let pool = get_pool().map_err(|e| ApiError::internal(e.to_string()))?;
    let config = Config::from_env().map_err(|e| ApiError::internal(e.to_string()))?;

    let (user, access_token, refresh_token) = auth_service::login(
        pool,
        &config,
        LoginRequest { email: body.email, password: body.password },
    )
    .await
    .map_err(ApiError::from)?;

    let personas = user_persona_repository::get_user_persona_names(pool, user.id)
        .await
        .unwrap_or_default();

    let exp_config = config.get_jwt_expiration_for_role(&user.role, &personas);

    // Hash tokens for session storage
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(access_token.as_bytes());
    let access_hash = hex::encode(hasher.finalize());

    let mut hasher = Sha256::new();
    hasher.update(refresh_token.as_bytes());
    let refresh_hash = hex::encode(hasher.finalize());

    let expires_at = Utc::now() + chrono::Duration::seconds(exp_config.access_expires_in);
    let tenant_id = user.tenant_id.unwrap_or_else(uuid::Uuid::nil);

    let _ = session_repository::create_active_session(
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
    .await;

    Ok(Json(MobileAuthResponse {
        user: AuthUser {
            id: user.id.to_string(),
            tenant_id: user.tenant_id.map(|id| id.to_string()),
            unit_id: user.unit_id.map(|id| id.to_string()),
            name: user.name,
            email: user.email,
            role: user.role,
            avatar_url: user.avatar_url,
            personas,
        },
        access_token,
        refresh_token,
        expires_in: exp_config.access_expires_in,
    }))
}

async fn refresh(Json(body): Json<RefreshBody>) -> Result<Json<MobileRefreshResponse>, ApiError> {
    if body.refresh_token.is_empty() {
        return Err(ApiError::bad_request("refresh_token é obrigatório"));
    }

    let pool = get_pool().map_err(|e| ApiError::internal(e.to_string()))?;
    let config = Config::from_env().map_err(|e| ApiError::internal(e.to_string()))?;

    let (user, new_access_token, new_refresh_token) =
        auth_service::refresh_tokens(pool, &config, &body.refresh_token)
            .await
            .map_err(ApiError::from)?;

    let personas = user_persona_repository::get_user_persona_names(pool, user.id)
        .await
        .unwrap_or_default();

    let exp_config = config.get_jwt_expiration_for_role(&user.role, &personas);

    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    hasher.update(new_access_token.as_bytes());
    let access_hash = hex::encode(hasher.finalize());

    let mut hasher = Sha256::new();
    hasher.update(new_refresh_token.as_bytes());
    let refresh_hash = hex::encode(hasher.finalize());

    let expires_at = Utc::now() + chrono::Duration::seconds(exp_config.access_expires_in);
    let tenant_id = user.tenant_id.unwrap_or_else(uuid::Uuid::nil);

    let _ = session_repository::create_active_session(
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
    .await;

    Ok(Json(MobileRefreshResponse {
        access_token: new_access_token,
        expires_in: exp_config.access_expires_in,
    }))
}

async fn logout(headers: HeaderMap) -> Result<Json<serde_json::Value>, ApiError> {
    let auth = extract_auth_from_bearer(
        headers.get("authorization").and_then(|v| v.to_str().ok()),
    )
    .await
    .map_err(ApiError::from)?;

    if let Some(raw_token) = extract_bearer_token(
        headers.get("authorization").and_then(|v| v.to_str().ok()),
    ) {
        if let Ok(pool) = get_pool() {
            use sha2::{Digest, Sha256};
            let mut hasher = Sha256::new();
            hasher.update(raw_token.as_bytes());
            let token_hash = hex::encode(hasher.finalize());

            if let Ok(Some(session)) =
                session_repository::find_active_by_token(pool, &token_hash).await
            {
                let _ = session_repository::revoke_session(
                    pool,
                    session.id,
                    RevokedReason::Logout,
                    Some(auth.user_id),
                )
                .await;
            }
        }
    }

    Ok(Json(serde_json::json!({ "message": "Sessão encerrada com sucesso" })))
}

async fn me(headers: HeaderMap) -> Result<Json<AuthUser>, ApiError> {
    let auth = extract_auth_from_bearer(
        headers.get("authorization").and_then(|v| v.to_str().ok()),
    )
    .await
    .map_err(ApiError::from)?;

    let pool = get_pool().map_err(|e| ApiError::internal(e.to_string()))?;

    let user = user_repository::find_by_id(pool, auth.user_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .ok_or_else(|| ApiError::not_found("Usuário não encontrado"))?;

    let personas = user_persona_repository::get_user_persona_names(pool, user.id)
        .await
        .unwrap_or_default();

    Ok(Json(AuthUser {
        id: user.id.to_string(),
        tenant_id: user.tenant_id.map(|id| id.to_string()),
        unit_id: user.unit_id.map(|id| id.to_string()),
        name: user.name,
        email: user.email,
        role: user.role,
        avatar_url: user.avatar_url,
        personas,
    }))
}
