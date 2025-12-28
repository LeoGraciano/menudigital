//! Invite Controller
//!
//! HTTP handlers for user invitations.

use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde_json::json;
use uuid::Uuid;

use crate::error::{AppError, AppResult};
use crate::middleware::auth::AuthUser;
use crate::models::user_invite::{CreateInviteRequest, InviteResponse, InviteWithTokenResponse};
use crate::routes::AppState;
use crate::services::invite_service;

/// POST /api/v1/invites
/// Create a new invite
pub async fn create_invite(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Json(payload): Json<CreateInviteRequest>,
) -> AppResult<impl IntoResponse> {
    // Check permission
    if !auth_user.can_manage_users() {
        return Err(AppError::Forbidden(
            "You don't have permission to invite users".to_string(),
        ));
    }

    // Get inviter user
    let inviter = crate::repositories::user_repository::find_by_id(&state.pool, auth_user.user_id)
        .await?
        .ok_or_else(|| AppError::Internal("Inviter not found".to_string()))?;

    let invite = invite_service::create_invite(&state.pool, &inviter, payload).await?;

    // Build invite URL
    let base_url = std::env::var("APP_URL").unwrap_or_else(|_| "http://localhost:3000".to_string());
    let invite_url = format!("{}/accept-invite?token={}", base_url, invite.token);

    Ok((
        StatusCode::CREATED,
        Json(json!({
            "message": "Invite created successfully",
            "invite": InviteWithTokenResponse {
                id: invite.id,
                email: invite.email.clone(),
                role: invite.role.clone(),
                token: invite.token.clone(),
                invite_url,
                expires_at: invite.expires_at,
            }
        })),
    ))
}

/// GET /api/v1/invites
/// List invites for the tenant
pub async fn list_invites(
    State(state): State<AppState>,
    auth_user: AuthUser,
) -> AppResult<impl IntoResponse> {
    // Check permission
    if !auth_user.can_manage_users() {
        return Err(AppError::Forbidden(
            "You don't have permission to view invites".to_string(),
        ));
    }

    let invites = if auth_user.is_platform_user() {
        // Platform admins see platform invites
        invite_service::list_platform_invites(&state.pool).await?
    } else {
        // Tenant users see tenant invites
        let tenant_id = auth_user
            .tenant_id
            .ok_or_else(|| AppError::Forbidden("Tenant context required".to_string()))?;
        invite_service::list_invites(&state.pool, tenant_id).await?
    };

    let invite_responses: Vec<InviteResponse> =
        invites.into_iter().map(InviteResponse::from).collect();

    Ok(Json(json!({
        "invites": invite_responses
    })))
}

/// GET /api/v1/invites/pending
/// List pending invites for the tenant
pub async fn list_pending_invites(
    State(state): State<AppState>,
    auth_user: AuthUser,
) -> AppResult<impl IntoResponse> {
    // Check permission
    if !auth_user.can_manage_users() {
        return Err(AppError::Forbidden(
            "You don't have permission to view invites".to_string(),
        ));
    }

    let tenant_id = auth_user
        .tenant_id
        .ok_or_else(|| AppError::Forbidden("Tenant context required".to_string()))?;

    let invites = invite_service::list_pending_invites(&state.pool, tenant_id).await?;
    let invite_responses: Vec<InviteResponse> =
        invites.into_iter().map(InviteResponse::from).collect();

    Ok(Json(json!({
        "invites": invite_responses
    })))
}

/// GET /api/v1/invites/:id
/// Get an invite by ID
pub async fn get_invite(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    // Check permission
    if !auth_user.can_manage_users() {
        return Err(AppError::Forbidden(
            "You don't have permission to view invites".to_string(),
        ));
    }

    let invite = invite_service::get_invite(&state.pool, id, auth_user.tenant_id).await?;

    Ok(Json(json!({
        "invite": InviteResponse::from(invite)
    })))
}

/// GET /api/v1/invites/by-token/:token (public)
/// Get invite info by token for accept form
pub async fn get_invite_by_token(
    State(state): State<AppState>,
    Path(token): Path<String>,
) -> AppResult<impl IntoResponse> {
    let invite = invite_service::get_invite_by_token(&state.pool, &token).await?;

    Ok(Json(json!({
        "invite": {
            "id": invite.id,
            "email": invite.email,
            "role": invite.role,
            "expires_at": invite.expires_at
        }
    })))
}

/// DELETE /api/v1/invites/:id
/// Cancel an invite
pub async fn cancel_invite(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    // Check permission
    if !auth_user.can_manage_users() {
        return Err(AppError::Forbidden(
            "You don't have permission to cancel invites".to_string(),
        ));
    }

    invite_service::cancel_invite(&state.pool, id, auth_user.tenant_id).await?;

    Ok(Json(json!({
        "message": "Invite cancelled successfully"
    })))
}

/// POST /api/v1/invites/:id/resend
/// Resend an invite (creates new token)
pub async fn resend_invite(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    // Check permission
    if !auth_user.can_manage_users() {
        return Err(AppError::Forbidden(
            "You don't have permission to resend invites".to_string(),
        ));
    }

    let invite = invite_service::resend_invite(&state.pool, id, auth_user.tenant_id).await?;

    // Build invite URL
    let base_url = std::env::var("APP_URL").unwrap_or_else(|_| "http://localhost:3000".to_string());
    let invite_url = format!("{}/accept-invite?token={}", base_url, invite.token);

    Ok(Json(json!({
        "message": "Invite resent successfully",
        "invite": InviteWithTokenResponse {
            id: invite.id,
            email: invite.email.clone(),
            role: invite.role.clone(),
            token: invite.token.clone(),
            invite_url,
            expires_at: invite.expires_at,
        }
    })))
}
