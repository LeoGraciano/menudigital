//! REST Notification Endpoints — `/api/notifications/*` (T5.1)
//!
//! Allows mobile clients to register and unregister FCM/APNs device tokens.

use axum::{Json, Router, http::HeaderMap, routing::post};
use serde::Deserialize;

use crate::{
    db::get_pool,
    middleware::auth::extract_auth_from_bearer,
    repositories::device_token_repository,
};

use super::ApiError;

// ============================================================================
// Request types
// ============================================================================

#[derive(Deserialize)]
struct RegisterTokenRequest {
    token: String,
    /// One of: "android", "ios", "web"  (default: "android")
    platform: Option<String>,
}

#[derive(Deserialize)]
struct UnregisterTokenRequest {
    token: String,
}

// ============================================================================
// Router
// ============================================================================

pub fn router() -> Router {
    Router::new()
        .route("/register", post(register_token))
        .route("/unregister", post(unregister_token))
}

// ============================================================================
// Handlers
// ============================================================================

async fn register_token(
    headers: HeaderMap,
    Json(body): Json<RegisterTokenRequest>,
) -> Result<axum::http::StatusCode, ApiError> {
    let auth = extract_auth_from_bearer(
        headers.get("authorization").and_then(|v| v.to_str().ok()),
    )
    .await
    .map_err(ApiError::from)?;

    let platform = body.platform.as_deref().unwrap_or("android");
    if !["android", "ios", "web"].contains(&platform) {
        return Err(ApiError::bad_request("Platform must be android, ios, or web"));
    }

    let pool = get_pool().map_err(|e| ApiError::internal(e.to_string()))?;

    device_token_repository::register(pool, auth.user_id, auth.tenant_id, &body.token, platform)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    Ok(axum::http::StatusCode::NO_CONTENT)
}

async fn unregister_token(
    headers: HeaderMap,
    Json(body): Json<UnregisterTokenRequest>,
) -> Result<axum::http::StatusCode, ApiError> {
    let auth = extract_auth_from_bearer(
        headers.get("authorization").and_then(|v| v.to_str().ok()),
    )
    .await
    .map_err(ApiError::from)?;

    let pool = get_pool().map_err(|e| ApiError::internal(e.to_string()))?;

    device_token_repository::unregister(pool, auth.user_id, &body.token)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    Ok(axum::http::StatusCode::NO_CONTENT)
}
