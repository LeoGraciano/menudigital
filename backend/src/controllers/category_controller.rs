//! Category Controller
//!
//! HTTP handlers for category operations.

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
};
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use crate::error::{AppError, AppResult};
use crate::middleware::auth::AuthUser;
use crate::models::category::{CreateCategoryRequest, UpdateCategoryRequest};
use crate::routes::AppState;
use crate::services::{category_service, tag_service};

/// Query params for listing categories
#[derive(Debug, Deserialize)]
pub struct ListCategoriesQuery {
    /// Filter by unit_id
    pub unit_id: Option<Uuid>,
    /// Only active categories
    pub active_only: Option<bool>,
    /// Only root categories (no parent)
    pub root_only: Option<bool>,
    /// Filter by tag ID
    pub tag_id: Option<Uuid>,
    /// Filter by tag name
    pub tag_name: Option<String>,
    /// Language for response (pt, en)
    pub lang: Option<String>,
}

/// Query params for delete
#[derive(Debug, Deserialize)]
pub struct DeleteCategoryQuery {
    /// Force delete even with menu items or subcategories
    pub force: Option<bool>,
}

/// Request for reordering categories
#[derive(Debug, Deserialize)]
pub struct ReorderCategoriesRequest {
    /// List of (category_id, new_order) tuples
    pub orders: Vec<CategoryOrder>,
}

#[derive(Debug, Deserialize)]
pub struct CategoryOrder {
    pub id: Uuid,
    pub display_order: i32,
}

/// POST /api/v1/categories
/// Create a new category
/// Requires: tenant_admin or manager
pub async fn create_category(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(payload): Json<CreateCategoryRequest>,
) -> AppResult<impl IntoResponse> {
    // Require manager or admin permission
    auth.require_manager()?;

    let tenant_id = auth
        .tenant_id
        .ok_or_else(|| AppError::Forbidden("Tenant context required".to_string()))?;

    let (category, tags) =
        category_service::create_category(&state.pool, tenant_id, payload).await?;

    Ok((
        StatusCode::CREATED,
        Json(json!({
            "message": "Category created successfully",
            "category": category.to_response("pt"),
            "tags": tags
        })),
    ))
}

/// GET /api/v1/categories
/// List all categories
/// Admins veem todas as categorias, funcionários veem apenas categorias ativas
pub async fn list_categories(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(query): Query<ListCategoriesQuery>,
) -> AppResult<impl IntoResponse> {
    let tenant_id = auth
        .tenant_id
        .ok_or_else(|| AppError::Forbidden("Tenant context required".to_string()))?;

    let lang = query.lang.as_deref().unwrap_or("pt");

    // Funcionários só veem categorias ativas
    let active_only = if auth.can_see_inactive() {
        query.active_only.unwrap_or(false)
    } else {
        true
    };

    // Filter by tag if provided
    let categories = if let Some(tag_id) = query.tag_id {
        category_service::list_categories_by_tag(&state.pool, tenant_id, tag_id).await?
    } else if let Some(ref tag_name) = query.tag_name {
        category_service::list_categories_by_tag_name(&state.pool, tenant_id, tag_name).await?
    } else if let Some(unit_id) = query.unit_id {
        category_service::list_categories_by_unit(&state.pool, tenant_id, unit_id, active_only)
            .await?
    } else if query.root_only.unwrap_or(false) {
        category_service::list_root_categories(&state.pool, tenant_id).await?
    } else {
        category_service::list_categories(&state.pool, tenant_id, active_only).await?
    };

    let response: Vec<_> = categories.iter().map(|c| c.to_response(lang)).collect();

    Ok(Json(json!({
        "categories": response,
        "count": response.len()
    })))
}

/// GET /api/v1/categories/:id
/// Get a specific category with tags
pub async fn get_category(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Query(query): Query<ListCategoriesQuery>,
) -> AppResult<impl IntoResponse> {
    let tenant_id = auth
        .tenant_id
        .ok_or_else(|| AppError::Forbidden("Tenant context required".to_string()))?;

    let lang = query.lang.as_deref().unwrap_or("pt");
    let category_with_tags =
        category_service::get_category_with_tags(&state.pool, id, tenant_id, lang).await?;

    Ok(Json(json!({
        "category": category_with_tags.category,
        "tags": category_with_tags.tags
    })))
}

/// GET /api/v1/categories/:id/subcategories
/// Get subcategories of a category
/// Admins veem todas, funcionários veem apenas ativas
pub async fn get_subcategories(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Query(query): Query<ListCategoriesQuery>,
) -> AppResult<impl IntoResponse> {
    let tenant_id = auth
        .tenant_id
        .ok_or_else(|| AppError::Forbidden("Tenant context required".to_string()))?;

    let lang = query.lang.as_deref().unwrap_or("pt");

    // Funcionários só veem subcategorias ativas
    let active_only = if auth.can_see_inactive() {
        query.active_only.unwrap_or(false)
    } else {
        true
    };

    let subcategories =
        category_service::list_subcategories(&state.pool, id, tenant_id, active_only).await?;

    let response: Vec<_> = subcategories.iter().map(|c| c.to_response(lang)).collect();

    Ok(Json(json!({
        "subcategories": response,
        "count": response.len()
    })))
}

/// PUT /api/v1/categories/:id
/// Update a category
/// Requires: tenant_admin or manager
pub async fn update_category(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateCategoryRequest>,
) -> AppResult<impl IntoResponse> {
    // Require manager or admin permission
    auth.require_manager()?;

    let tenant_id = auth
        .tenant_id
        .ok_or_else(|| AppError::Forbidden("Tenant context required".to_string()))?;

    let (category, tags) =
        category_service::update_category(&state.pool, id, tenant_id, payload).await?;

    Ok(Json(json!({
        "message": "Category updated successfully",
        "category": category.to_response("pt"),
        "tags": tags
    })))
}

/// PATCH /api/v1/categories/:id/activate
/// Activate a category
/// Requires: tenant_admin or manager
pub async fn activate_category(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    // Require manager or admin permission
    auth.require_manager()?;

    let tenant_id = auth
        .tenant_id
        .ok_or_else(|| AppError::Forbidden("Tenant context required".to_string()))?;

    let category = category_service::activate_category(&state.pool, id, tenant_id).await?;
    let tags = tag_service::get_category_tags(&state.pool, id).await?;
    let tag_responses: Vec<_> = tags.iter().map(|t| t.to_response("pt")).collect();

    Ok(Json(json!({
        "message": "Category activated successfully",
        "category": category.to_response("pt"),
        "tags": tag_responses
    })))
}

/// PATCH /api/v1/categories/:id/deactivate
/// Deactivate a category
/// Requires: tenant_admin or manager
pub async fn deactivate_category(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    // Require manager or admin permission
    auth.require_manager()?;

    let tenant_id = auth
        .tenant_id
        .ok_or_else(|| AppError::Forbidden("Tenant context required".to_string()))?;

    let category = category_service::deactivate_category(&state.pool, id, tenant_id).await?;
    let tags = tag_service::get_category_tags(&state.pool, id).await?;
    let tag_responses: Vec<_> = tags.iter().map(|t| t.to_response("pt")).collect();

    Ok(Json(json!({
        "message": "Category deactivated successfully",
        "category": category.to_response("pt"),
        "tags": tag_responses
    })))
}

/// POST /api/v1/categories/reorder
/// Reorder multiple categories
/// Requires: tenant_admin or manager
pub async fn reorder_categories(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(payload): Json<ReorderCategoriesRequest>,
) -> AppResult<impl IntoResponse> {
    // Require manager or admin permission
    auth.require_manager()?;

    let tenant_id = auth
        .tenant_id
        .ok_or_else(|| AppError::Forbidden("Tenant context required".to_string()))?;

    let orders: Vec<(Uuid, i32)> = payload
        .orders
        .into_iter()
        .map(|o| (o.id, o.display_order))
        .collect();

    category_service::reorder_categories(&state.pool, tenant_id, orders).await?;

    Ok(Json(json!({
        "message": "Categories reordered successfully"
    })))
}

/// DELETE /api/v1/categories/:id
/// Delete a category
/// Requires: tenant_admin only
pub async fn delete_category(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Query(query): Query<DeleteCategoryQuery>,
) -> AppResult<impl IntoResponse> {
    // Require tenant admin for delete (more restrictive)
    auth.require_tenant_admin()?;

    let tenant_id = auth
        .tenant_id
        .ok_or_else(|| AppError::Forbidden("Tenant context required".to_string()))?;

    let force = query.force.unwrap_or(false);
    category_service::delete_category(&state.pool, id, tenant_id, force).await?;

    Ok(Json(json!({
        "message": "Category deleted successfully"
    })))
}

/// GET /api/v1/categories/stats
/// Get category statistics
pub async fn get_category_stats(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<impl IntoResponse> {
    let tenant_id = auth
        .tenant_id
        .ok_or_else(|| AppError::Forbidden("Tenant context required".to_string()))?;

    let stats = category_service::get_category_stats(&state.pool, tenant_id).await?;

    Ok(Json(json!({
        "stats": stats
    })))
}
