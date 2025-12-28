//! Authentication Controller
//!
//! Handles login, token refresh, logout, and invite acceptance.
//!
//! JWT expiration varies by role/persona:
//! - Admin/Manager: 15min access (security)
//! - Waiter/Reception/Cashier: 8h access (shift worker)
//! - Kitchen/Bar/Expeditor (KDS): 24h access (fixed display panel)

use axum::{Json, extract::State, http::StatusCode, response::IntoResponse};
use axum_extra::extract::CookieJar;
use axum_extra::extract::cookie::{Cookie, SameSite};
use serde_json::json;

use crate::error::{AppError, AppResult};
use crate::models::user::LoginRequest;
use crate::models::user_invite::AcceptInviteRequest;
use crate::repositories::user_persona_repository;
use crate::routes::AppState;
use crate::services::{auth_service, invite_service, jwt_service};

/// POST /api/v1/auth/login
pub async fn login(
    State(state): State<AppState>,
    jar: CookieJar,
    Json(payload): Json<LoginRequest>,
) -> AppResult<impl IntoResponse> {
    let (user, access_token, refresh_token) =
        auth_service::login(&state.pool, &state.config, payload).await?;

    // Get user personas for response and cookie expiration
    let personas = user_persona_repository::find_persona_info_by_user(&state.pool, user.id).await?;
    let persona_names: Vec<String> = personas.iter().map(|p| p.name.clone()).collect();

    // Get role-based expiration for cookies
    let exp_config = state
        .config
        .get_jwt_expiration_for_role(&user.role, &persona_names);

    let access_cookie = Cookie::build(("access_token", access_token))
        .path("/")
        .http_only(true)
        .secure(false) // Set to true in production
        .same_site(SameSite::Strict)
        .max_age(time::Duration::seconds(exp_config.access_expires_in))
        .build();

    let refresh_cookie = Cookie::build(("refresh_token", refresh_token))
        .path("/api/v1/auth/refresh")
        .http_only(true)
        .secure(false) // Set to true in production
        .same_site(SameSite::Strict)
        .max_age(time::Duration::seconds(exp_config.refresh_expires_in))
        .build();

    let jar = jar.add(access_cookie).add(refresh_cookie);

    Ok((
        jar,
        Json(json!({
            "message": "Login successful",
            "user": user.to_response(personas)
        })),
    ))
}

/// POST /api/v1/auth/refresh
pub async fn refresh_token(
    State(state): State<AppState>,
    jar: CookieJar,
) -> AppResult<impl IntoResponse> {
    let refresh_token = jar
        .get("refresh_token")
        .map(|c| c.value().to_string())
        .ok_or_else(|| AppError::Unauthorized("Refresh token not found".to_string()))?;

    let (user, new_access_token, new_refresh_token) =
        auth_service::refresh_tokens(&state.pool, &state.config, &refresh_token).await?;

    // Get user personas for response and cookie expiration
    let personas = user_persona_repository::find_persona_info_by_user(&state.pool, user.id).await?;
    let persona_names: Vec<String> = personas.iter().map(|p| p.name.clone()).collect();

    // Get role-based expiration for cookies
    let exp_config = state
        .config
        .get_jwt_expiration_for_role(&user.role, &persona_names);

    let access_cookie = Cookie::build(("access_token", new_access_token))
        .path("/")
        .http_only(true)
        .secure(false)
        .same_site(SameSite::Strict)
        .max_age(time::Duration::seconds(exp_config.access_expires_in))
        .build();

    let refresh_cookie = Cookie::build(("refresh_token", new_refresh_token))
        .path("/api/v1/auth/refresh")
        .http_only(true)
        .secure(false)
        .same_site(SameSite::Strict)
        .max_age(time::Duration::seconds(exp_config.refresh_expires_in))
        .build();

    let jar = jar.add(access_cookie).add(refresh_cookie);

    Ok((
        jar,
        Json(json!({
            "message": "Tokens refreshed successfully",
            "user": user.to_response(personas)
        })),
    ))
}

/// POST /api/v1/auth/logout
pub async fn logout(jar: CookieJar) -> impl IntoResponse {
    let jar = jar
        .remove(Cookie::from("access_token"))
        .remove(Cookie::from("refresh_token"));

    (
        jar,
        Json(json!({
            "message": "Logged out successfully"
        })),
    )
}

/// POST /api/v1/auth/accept-invite
/// Accept an invite and create a user account
pub async fn accept_invite(
    State(state): State<AppState>,
    jar: CookieJar,
    Json(payload): Json<AcceptInviteRequest>,
) -> AppResult<impl IntoResponse> {
    let user = invite_service::accept_invite(&state.pool, payload).await?;

    // Get user personas for response and JWT expiration
    let personas = user_persona_repository::find_persona_info_by_user(&state.pool, user.id).await?;
    let persona_names: Vec<String> = personas.iter().map(|p| p.name.clone()).collect();

    // Get role-based expiration
    let exp_config = state
        .config
        .get_jwt_expiration_for_role(&user.role, &persona_names);

    // Generate tokens for immediate login with role-based expiration
    let access_token = jwt_service::generate_access_token_with_expiration(
        &state.config,
        user.id,
        user.tenant_id,
        user.unit_id,
        &user.role,
        &exp_config,
    )?;
    let refresh_token = jwt_service::generate_refresh_token_with_expiration(
        &state.config,
        user.id,
        user.tenant_id,
        &user.role,
        &exp_config,
    )?;

    let access_cookie = Cookie::build(("access_token", access_token))
        .path("/")
        .http_only(true)
        .secure(false)
        .same_site(SameSite::Strict)
        .max_age(time::Duration::seconds(exp_config.access_expires_in))
        .build();

    let refresh_cookie = Cookie::build(("refresh_token", refresh_token))
        .path("/api/v1/auth/refresh")
        .http_only(true)
        .secure(false)
        .same_site(SameSite::Strict)
        .max_age(time::Duration::seconds(exp_config.refresh_expires_in))
        .build();

    let jar = jar.add(access_cookie).add(refresh_cookie);

    Ok((
        StatusCode::CREATED,
        jar,
        Json(json!({
            "message": "Account created successfully",
            "user": user.to_response(personas)
        })),
    ))
}
