//! Tag Controller
//!
//! HTTP handlers for tag operations.

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use serde::Deserialize;
use uuid::Uuid;

use crate::error::AppResult;
use crate::middleware::auth::AuthUser;
use crate::models::tag::{CreateTagRequest, TagResponse, UpdateTagRequest};
use crate::routes::AppState;
use crate::services::tag_service;

/// Query params for listing tags
#[derive(Debug, Deserialize)]
pub struct ListTagsQuery {
    /// Only active tags
    pub active_only: Option<bool>,
    /// Language for response (pt, en)
    pub lang: Option<String>,
}

/// Query params for delete
#[derive(Debug, Deserialize)]
pub struct DeleteTagQuery {
    /// Force delete even if tag is in use
    pub force: Option<bool>,
}

/// POST /api/v1/tags
/// Create a new tag (requires manager+ role)
pub async fn create_tag(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(payload): Json<CreateTagRequest>,
) -> AppResult<(StatusCode, Json<TagResponse>)> {
    // Require manager or higher role
    auth.require_manager()?;
    let tenant_id = auth.require_tenant_id()?;

    let tag = tag_service::create_tag(&state.pool, tenant_id, payload).await?;

    Ok((StatusCode::CREATED, Json(tag.to_response("pt"))))
}

/// GET /api/v1/tags
/// List all tags (any authenticated user)
pub async fn list_tags(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(query): Query<ListTagsQuery>,
) -> AppResult<Json<Vec<TagResponse>>> {
    let tenant_id = auth.require_tenant_id()?;

    let lang = query.lang.as_deref().unwrap_or("pt");
    let active_only = query.active_only.unwrap_or(false);

    let tags = tag_service::list_tags(&state.pool, tenant_id, active_only).await?;
    let response: Vec<_> = tags.iter().map(|t| t.to_response(lang)).collect();

    Ok(Json(response))
}

/// GET /api/v1/tags/:id
/// Get a specific tag (any authenticated user)
pub async fn get_tag(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Query(query): Query<ListTagsQuery>,
) -> AppResult<Json<TagResponse>> {
    let tenant_id = auth.require_tenant_id()?;

    let lang = query.lang.as_deref().unwrap_or("pt");
    let tag = tag_service::get_tag(&state.pool, id, tenant_id).await?;

    Ok(Json(tag.to_response(lang)))
}

/// PUT /api/v1/tags/:id
/// Update a tag (requires manager+ role)
pub async fn update_tag(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateTagRequest>,
) -> AppResult<Json<TagResponse>> {
    // Require manager or higher role
    auth.require_manager()?;
    let tenant_id = auth.require_tenant_id()?;

    let tag = tag_service::update_tag(&state.pool, id, tenant_id, payload).await?;

    Ok(Json(tag.to_response("pt")))
}

/// PATCH /api/v1/tags/:id/activate
/// Activate a tag (requires manager+ role)
pub async fn activate_tag(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<TagResponse>> {
    // Require manager or higher role
    auth.require_manager()?;
    let tenant_id = auth.require_tenant_id()?;

    let tag = tag_service::activate_tag(&state.pool, id, tenant_id).await?;

    Ok(Json(tag.to_response("pt")))
}

/// PATCH /api/v1/tags/:id/deactivate
/// Deactivate a tag (requires manager+ role)
pub async fn deactivate_tag(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<Json<TagResponse>> {
    // Require manager or higher role
    auth.require_manager()?;
    let tenant_id = auth.require_tenant_id()?;

    let tag = tag_service::deactivate_tag(&state.pool, id, tenant_id).await?;

    Ok(Json(tag.to_response("pt")))
}

/// DELETE /api/v1/tags/:id
/// Delete a tag (requires manager+ role)
pub async fn delete_tag(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Query(query): Query<DeleteTagQuery>,
) -> AppResult<StatusCode> {
    // Require manager or higher role
    auth.require_manager()?;
    let tenant_id = auth.require_tenant_id()?;

    let force = query.force.unwrap_or(false);
    tag_service::delete_tag(&state.pool, id, tenant_id, force).await?;

    Ok(StatusCode::NO_CONTENT)
}
