//! Persona Controller
//!
//! HTTP handlers for tenant persona management.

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
use crate::middleware::permissions::Permissions;
use crate::models::tenant_persona::{CreatePersonaRequest, PersonaResponse, UpdatePersonaRequest};
use crate::routes::AppState;
use crate::services::persona_service;

/// GET /api/v1/personas
/// List all personas for the tenant
pub async fn list_personas(
    State(state): State<AppState>,
    auth_user: AuthUser,
) -> AppResult<impl IntoResponse> {
    let tenant_id = auth_user
        .tenant_id
        .ok_or_else(|| AppError::Forbidden("Tenant context required".to_string()))?;

    let personas = persona_service::list_personas(&state.pool, tenant_id).await?;
    let persona_responses: Vec<PersonaResponse> =
        personas.into_iter().map(PersonaResponse::from).collect();

    Ok(Json(json!({
        "personas": persona_responses
    })))
}

/// GET /api/v1/personas/active
/// List active personas for the tenant (for dropdowns)
pub async fn list_active_personas(
    State(state): State<AppState>,
    auth_user: AuthUser,
) -> AppResult<impl IntoResponse> {
    let tenant_id = auth_user
        .tenant_id
        .ok_or_else(|| AppError::Forbidden("Tenant context required".to_string()))?;

    let personas = persona_service::list_active_personas(&state.pool, tenant_id).await?;
    let persona_responses: Vec<PersonaResponse> =
        personas.into_iter().map(PersonaResponse::from).collect();

    Ok(Json(json!({
        "personas": persona_responses
    })))
}

/// GET /api/v1/personas/:id
/// Get a persona by ID
pub async fn get_persona(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    let tenant_id = auth_user
        .tenant_id
        .ok_or_else(|| AppError::Forbidden("Tenant context required".to_string()))?;

    let persona = persona_service::get_persona(&state.pool, tenant_id, id).await?;

    Ok(Json(json!({
        "persona": PersonaResponse::from(persona)
    })))
}

/// POST /api/v1/personas
/// Create a new persona
pub async fn create_persona(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Json(payload): Json<CreatePersonaRequest>,
) -> AppResult<impl IntoResponse> {
    // Only tenant_admin can create personas
    if !Permissions::is_tenant_admin(&auth_user.role) {
        return Err(AppError::Forbidden(
            "Only tenant admins can create personas".to_string(),
        ));
    }

    let tenant_id = auth_user
        .tenant_id
        .ok_or_else(|| AppError::Forbidden("Tenant context required".to_string()))?;

    let persona = persona_service::create_persona(
        &state.pool,
        tenant_id,
        &payload.name,
        &payload.display_name,
        payload.description.as_deref(),
        payload.permissions,
    )
    .await?;

    Ok((
        StatusCode::CREATED,
        Json(json!({
            "message": "Persona created successfully",
            "persona": PersonaResponse::from(persona)
        })),
    ))
}

/// PUT /api/v1/personas/:id
/// Update a persona
pub async fn update_persona(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdatePersonaRequest>,
) -> AppResult<impl IntoResponse> {
    // Only tenant_admin can update personas
    if !Permissions::is_tenant_admin(&auth_user.role) {
        return Err(AppError::Forbidden(
            "Only tenant admins can update personas".to_string(),
        ));
    }

    let tenant_id = auth_user
        .tenant_id
        .ok_or_else(|| AppError::Forbidden("Tenant context required".to_string()))?;

    let persona = persona_service::update_persona(
        &state.pool,
        tenant_id,
        id,
        &payload.display_name,
        payload.description.as_deref(),
        payload.permissions,
        payload.is_active.unwrap_or(true),
    )
    .await?;

    Ok(Json(json!({
        "message": "Persona updated successfully",
        "persona": PersonaResponse::from(persona)
    })))
}

/// DELETE /api/v1/personas/:id
/// Delete a persona
pub async fn delete_persona(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    // Only tenant_admin can delete personas
    if !Permissions::is_tenant_admin(&auth_user.role) {
        return Err(AppError::Forbidden(
            "Only tenant admins can delete personas".to_string(),
        ));
    }

    let tenant_id = auth_user
        .tenant_id
        .ok_or_else(|| AppError::Forbidden("Tenant context required".to_string()))?;

    persona_service::delete_persona(&state.pool, tenant_id, id).await?;

    Ok(Json(json!({
        "message": "Persona deleted successfully"
    })))
}
