//! User Controller
//!
//! HTTP handlers for user management.
//! Note: User creation is done via invites (see invite_controller).

use axum::{
    extract::{Path, Query, State},
    response::IntoResponse,
    Json,
};
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use crate::error::{AppError, AppResult};
use crate::middleware::auth::AuthUser;
use crate::middleware::permissions::Permissions;
use crate::models::user::{
    ChangePasswordRequest, ResetPasswordRequest, UpdateUserRequest, UpdateUserRoleRequest,
    UpdateUserStatusRequest,
};
use crate::models::user_persona::AssignPersonasRequest;
use crate::repositories::user_persona_repository;
use crate::routes::AppState;
use crate::services::user_service;

#[derive(Debug, Deserialize)]
pub struct ListUsersQuery {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
    pub role: Option<String>,
    pub unit_id: Option<Uuid>,
}

/// GET /api/v1/users
/// List users for the tenant
pub async fn list_users(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Query(query): Query<ListUsersQuery>,
) -> AppResult<impl IntoResponse> {
    // Check permission
    if !Permissions::can_manage_users(&auth_user.role) {
        return Err(AppError::Forbidden(
            "You don't have permission to list users".to_string(),
        ));
    }

    let tenant_id = auth_user.tenant_id.ok_or_else(|| {
        AppError::Forbidden("Platform admin must use tenant-specific endpoint".to_string())
    })?;

    // Filter by unit if requested
    if let Some(unit_id) = query.unit_id {
        let users = user_service::list_users_by_unit(&state.pool, unit_id).await?;
        let mut user_responses = Vec::new();
        for user in users {
            let personas =
                user_persona_repository::find_persona_info_by_user(&state.pool, user.id).await?;
            user_responses.push(user.to_response(personas));
        }

        return Ok(Json(json!({
            "users": user_responses,
            "total": user_responses.len()
        })));
    }

    // Filter by role if requested
    if let Some(role) = &query.role {
        let users = user_service::list_users_by_role(&state.pool, tenant_id, role).await?;
        let mut user_responses = Vec::new();
        for user in users {
            let personas =
                user_persona_repository::find_persona_info_by_user(&state.pool, user.id).await?;
            user_responses.push(user.to_response(personas));
        }

        return Ok(Json(json!({
            "users": user_responses,
            "total": user_responses.len()
        })));
    }

    // Default: paginated list
    let limit = query.limit.unwrap_or(20).min(100);
    let offset = query.offset.unwrap_or(0);

    let (users, total) = user_service::list_users(&state.pool, tenant_id, limit, offset).await?;
    let mut user_responses = Vec::new();
    for user in users {
        let personas =
            user_persona_repository::find_persona_info_by_user(&state.pool, user.id).await?;
        user_responses.push(user.to_response(personas));
    }

    Ok(Json(json!({
        "users": user_responses,
        "pagination": {
            "total": total,
            "limit": limit,
            "offset": offset
        }
    })))
}

/// GET /api/v1/users/:id
/// Get a user by ID
pub async fn get_user(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    let tenant_id = auth_user.tenant_id.ok_or_else(|| {
        AppError::Forbidden("Platform admin must use tenant-specific endpoint".to_string())
    })?;

    // Users can view their own profile, admins/managers can view all
    if id != auth_user.user_id && !Permissions::can_manage_users(&auth_user.role) {
        return Err(AppError::Forbidden(
            "You don't have permission to view this user".to_string(),
        ));
    }

    let (user, personas) = user_service::get_user_with_personas(&state.pool, tenant_id, id).await?;

    // Return detailed response for admins
    if Permissions::can_manage_users(&auth_user.role) {
        Ok(Json(json!({
            "user": user.to_detail_response(personas)
        })))
    } else {
        Ok(Json(json!({
            "user": user.to_response(personas)
        })))
    }
}

/// GET /api/v1/users/me
/// Get current user's profile
pub async fn get_me(
    State(state): State<AppState>,
    auth_user: AuthUser,
) -> AppResult<impl IntoResponse> {
    let user = user_service::get_user_by_id_any_tenant(&state.pool, auth_user.user_id).await?;
    let personas = user_persona_repository::find_persona_info_by_user(&state.pool, user.id).await?;

    Ok(Json(json!({
        "user": user.to_detail_response(personas)
    })))
}

/// PUT /api/v1/users/:id
/// Update a user
pub async fn update_user(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateUserRequest>,
) -> AppResult<impl IntoResponse> {
    let tenant_id = auth_user.tenant_id.ok_or_else(|| {
        AppError::Forbidden("Platform admin must use tenant-specific endpoint".to_string())
    })?;

    // Users can update their own profile (limited), admins can update all
    if id != auth_user.user_id && !Permissions::can_manage_users(&auth_user.role) {
        return Err(AppError::Forbidden(
            "You don't have permission to update this user".to_string(),
        ));
    }

    // Regular users cannot change their own unit
    let unit_id = if id == auth_user.user_id && !Permissions::can_manage_users(&auth_user.role) {
        None
    } else {
        payload.unit_id
    };

    let user = user_service::update_user(
        &state.pool,
        tenant_id,
        id,
        &payload.name,
        payload.phone.as_deref(),
        payload.avatar_url.as_deref(),
        unit_id,
    )
    .await?;

    let personas = user_persona_repository::find_persona_info_by_user(&state.pool, user.id).await?;

    Ok(Json(json!({
        "message": "User updated successfully",
        "user": user.to_detail_response(personas)
    })))
}

/// PUT /api/v1/users/:id/role
/// Update user role
pub async fn update_user_role(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateUserRoleRequest>,
) -> AppResult<impl IntoResponse> {
    // Only tenant_admin can change roles
    if !Permissions::is_tenant_admin(&auth_user.role) {
        return Err(AppError::Forbidden(
            "Only tenant admins can change user roles".to_string(),
        ));
    }

    let tenant_id = auth_user.tenant_id.ok_or_else(|| {
        AppError::Forbidden("Platform admin must use tenant-specific endpoint".to_string())
    })?;

    // Cannot change own role
    if id == auth_user.user_id {
        return Err(AppError::Forbidden(
            "You cannot change your own role".to_string(),
        ));
    }

    let user = user_service::update_user_role(
        &state.pool,
        tenant_id,
        id,
        &payload.role,
        payload.unit_id,
        payload.persona_ids.clone(),
    )
    .await?;

    let personas = user_persona_repository::find_persona_info_by_user(&state.pool, user.id).await?;

    Ok(Json(json!({
        "message": "User role updated successfully",
        "user": user.to_response(personas)
    })))
}

/// PUT /api/v1/users/:id/personas
/// Update user personas (for employees)
pub async fn update_user_personas(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Path(id): Path<Uuid>,
    Json(payload): Json<AssignPersonasRequest>,
) -> AppResult<impl IntoResponse> {
    // Check permission
    if !Permissions::can_manage_users(&auth_user.role) {
        return Err(AppError::Forbidden(
            "You don't have permission to update user personas".to_string(),
        ));
    }

    let tenant_id = auth_user.tenant_id.ok_or_else(|| {
        AppError::Forbidden("Platform admin must use tenant-specific endpoint".to_string())
    })?;

    let personas =
        user_service::update_user_personas(&state.pool, tenant_id, id, payload.persona_ids).await?;

    Ok(Json(json!({
        "message": "User personas updated successfully",
        "personas": personas
    })))
}

/// PUT /api/v1/users/:id/status
/// Update user status (activate/deactivate)
pub async fn update_user_status(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateUserStatusRequest>,
) -> AppResult<impl IntoResponse> {
    // Check permission
    if !Permissions::can_manage_users(&auth_user.role) {
        return Err(AppError::Forbidden(
            "You don't have permission to change user status".to_string(),
        ));
    }

    let tenant_id = auth_user.tenant_id.ok_or_else(|| {
        AppError::Forbidden("Platform admin must use tenant-specific endpoint".to_string())
    })?;

    // Cannot deactivate yourself
    if id == auth_user.user_id && !payload.is_active {
        return Err(AppError::Forbidden(
            "You cannot deactivate your own account".to_string(),
        ));
    }

    let user =
        user_service::update_user_status(&state.pool, tenant_id, id, payload.is_active).await?;

    let personas = user_persona_repository::find_persona_info_by_user(&state.pool, user.id).await?;

    let status_msg = if payload.is_active {
        "User activated successfully"
    } else {
        "User deactivated successfully"
    };

    Ok(Json(json!({
        "message": status_msg,
        "user": user.to_response(personas)
    })))
}

/// PUT /api/v1/users/me/password
/// Change own password
pub async fn change_password(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Json(payload): Json<ChangePasswordRequest>,
) -> AppResult<impl IntoResponse> {
    user_service::change_password(
        &state.pool,
        auth_user.user_id,
        &payload.current_password,
        &payload.new_password,
    )
    .await?;

    Ok(Json(json!({
        "message": "Password changed successfully"
    })))
}

/// PUT /api/v1/users/:id/password
/// Reset user password (admin action)
pub async fn reset_user_password(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Path(id): Path<Uuid>,
    Json(payload): Json<ResetPasswordRequest>,
) -> AppResult<impl IntoResponse> {
    // Only tenant_admin can reset passwords
    if !Permissions::is_tenant_admin(&auth_user.role) {
        return Err(AppError::Forbidden(
            "Only tenant admins can reset user passwords".to_string(),
        ));
    }

    let tenant_id = auth_user.tenant_id.ok_or_else(|| {
        AppError::Forbidden("Platform admin must use tenant-specific endpoint".to_string())
    })?;

    user_service::reset_password(&state.pool, tenant_id, id, &payload.new_password).await?;

    Ok(Json(json!({
        "message": "Password reset successfully"
    })))
}

/// GET /api/v1/users/stats/active-count
/// Get active user count
pub async fn get_active_user_count(
    State(state): State<AppState>,
    auth_user: AuthUser,
) -> AppResult<impl IntoResponse> {
    // Check permission
    if !Permissions::is_tenant_admin(&auth_user.role) {
        return Err(AppError::Forbidden(
            "You don't have permission to view user statistics".to_string(),
        ));
    }

    let tenant_id = auth_user.tenant_id.ok_or_else(|| {
        AppError::Forbidden("Platform admin must use tenant-specific endpoint".to_string())
    })?;

    let count = user_service::get_active_user_count(&state.pool, tenant_id).await?;

    Ok(Json(json!({
        "active_users": count
    })))
}
