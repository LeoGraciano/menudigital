//! Menu Item Controller
//!
//! HTTP handlers for menu item operations.

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
};
use rust_decimal::Decimal;
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use crate::error::{AppError, AppResult};
use crate::middleware::auth::AuthUser;
use crate::models::menu_item::{CreateMenuItemRequest, MenuItemQuery, UpdateMenuItemRequest};
use crate::routes::AppState;
use crate::services::{menu_item_service, tag_service};

/// Query params for delete
#[derive(Debug, Deserialize)]
pub struct DeleteMenuItemQuery {
    /// Force delete even with orders
    pub force: Option<bool>,
}

/// Request for reordering menu items
#[derive(Debug, Deserialize)]
pub struct ReorderMenuItemsRequest {
    /// List of (item_id, new_order) tuples
    pub orders: Vec<MenuItemOrder>,
}

#[derive(Debug, Deserialize)]
pub struct MenuItemOrder {
    pub id: Uuid,
    pub display_order: i32,
}

/// Request for setting availability
#[derive(Debug, Deserialize)]
pub struct SetAvailabilityRequest {
    pub is_available: bool,
}

/// Request for setting featured status
#[derive(Debug, Deserialize)]
pub struct SetFeaturedRequest {
    pub is_featured: bool,
}

/// Request for setting promotional price
#[derive(Debug, Deserialize)]
pub struct SetPromotionalPriceRequest {
    pub promotional_price: Option<Decimal>,
}

/// POST /api/v1/menu-items
/// Create a new menu item
/// Requires: tenant_admin or manager
pub async fn create_menu_item(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(payload): Json<CreateMenuItemRequest>,
) -> AppResult<impl IntoResponse> {
    // Require manager or admin permission
    auth.require_manager()?;

    let tenant_id = auth
        .tenant_id
        .ok_or_else(|| AppError::Forbidden("Tenant context required".to_string()))?;

    let (item, tags) = menu_item_service::create_menu_item(&state.pool, tenant_id, payload).await?;

    Ok((
        StatusCode::CREATED,
        Json(json!({
            "message": "Menu item created successfully",
            "item": item.to_response("pt"),
            "tags": tags
        })),
    ))
}

/// GET /api/v1/menu-items
/// List all menu items with optional filters
/// Admins veem todos os itens, funcionários veem apenas itens disponíveis
pub async fn list_menu_items(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(query): Query<MenuItemQuery>,
) -> AppResult<impl IntoResponse> {
    let tenant_id = auth
        .tenant_id
        .ok_or_else(|| AppError::Forbidden("Tenant context required".to_string()))?;

    // Funcionários só veem itens disponíveis por padrão
    let mut query = query;
    if !auth.can_see_inactive() && query.is_available.is_none() {
        query.is_available = Some(true);
    }

    let response = menu_item_service::list_menu_items(&state.pool, tenant_id, query).await?;

    Ok(Json(json!({
        "items": response.items,
        "total": response.total,
        "limit": response.limit,
        "offset": response.offset
    })))
}

/// GET /api/v1/menu-items/:id
/// Get a specific menu item with tags
pub async fn get_menu_item(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Query(query): Query<MenuItemQuery>,
) -> AppResult<impl IntoResponse> {
    let tenant_id = auth
        .tenant_id
        .ok_or_else(|| AppError::Forbidden("Tenant context required".to_string()))?;

    let lang = query.lang.as_deref().unwrap_or("pt");
    let item_with_tags =
        menu_item_service::get_menu_item_with_tags(&state.pool, id, tenant_id, lang).await?;

    Ok(Json(json!({
        "item": item_with_tags.item,
        "tags": item_with_tags.tags
    })))
}

/// GET /api/v1/menu-items/featured
/// List featured menu items
/// Funcionários só veem itens disponíveis
pub async fn list_featured_items(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(query): Query<MenuItemQuery>,
) -> AppResult<impl IntoResponse> {
    let tenant_id = auth
        .tenant_id
        .ok_or_else(|| AppError::Forbidden("Tenant context required".to_string()))?;

    let lang = query.lang.as_deref().unwrap_or("pt");
    let available_only = !auth.can_see_inactive();
    let items =
        menu_item_service::list_featured_items_filtered(&state.pool, tenant_id, available_only)
            .await?;

    let response: Vec<_> = items.iter().map(|i| i.to_response(lang)).collect();

    Ok(Json(json!({
        "items": response,
        "count": response.len()
    })))
}

/// GET /api/v1/menu-items/search
/// Search menu items by name
/// Funcionários só veem itens disponíveis
pub async fn search_menu_items(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(query): Query<MenuItemQuery>,
) -> AppResult<impl IntoResponse> {
    let tenant_id = auth
        .tenant_id
        .ok_or_else(|| AppError::Forbidden("Tenant context required".to_string()))?;

    let search_term = query
        .search
        .as_deref()
        .ok_or_else(|| AppError::Validation("Search term is required".to_string()))?;

    let lang = query.lang.as_deref().unwrap_or("pt");
    let limit = query.limit.unwrap_or(20);
    let available_only = !auth.can_see_inactive();
    let items = menu_item_service::search_menu_items_filtered(
        &state.pool,
        tenant_id,
        search_term,
        limit,
        available_only,
    )
    .await?;

    let response: Vec<_> = items.iter().map(|i| i.to_response(lang)).collect();

    Ok(Json(json!({
        "items": response,
        "count": response.len()
    })))
}

/// GET /api/v1/categories/:category_id/items
/// List menu items by category
/// Admins veem todos os itens, funcionários veem apenas itens disponíveis
pub async fn list_items_by_category(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(category_id): Path<Uuid>,
    Query(query): Query<MenuItemQuery>,
) -> AppResult<impl IntoResponse> {
    let tenant_id = auth
        .tenant_id
        .ok_or_else(|| AppError::Forbidden("Tenant context required".to_string()))?;

    let lang = query.lang.as_deref().unwrap_or("pt");

    // Funcionários só veem itens disponíveis por padrão
    let available_only = if auth.can_see_inactive() {
        query.is_available.unwrap_or(false)
    } else {
        true
    };

    let items = menu_item_service::list_menu_items_by_category(
        &state.pool,
        tenant_id,
        category_id,
        available_only,
    )
    .await?;

    let response: Vec<_> = items.iter().map(|i| i.to_response(lang)).collect();

    Ok(Json(json!({
        "items": response,
        "count": response.len()
    })))
}

/// PUT /api/v1/menu-items/:id
/// Update a menu item
/// Requires: tenant_admin or manager
pub async fn update_menu_item(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateMenuItemRequest>,
) -> AppResult<impl IntoResponse> {
    // Require manager or admin permission
    auth.require_manager()?;

    let tenant_id = auth
        .tenant_id
        .ok_or_else(|| AppError::Forbidden("Tenant context required".to_string()))?;

    let (item, tags) =
        menu_item_service::update_menu_item(&state.pool, id, tenant_id, payload).await?;

    Ok(Json(json!({
        "message": "Menu item updated successfully",
        "item": item.to_response("pt"),
        "tags": tags
    })))
}

/// PATCH /api/v1/menu-items/:id/availability
/// Set menu item availability
/// Requires: tenant_admin or manager
pub async fn set_availability(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(payload): Json<SetAvailabilityRequest>,
) -> AppResult<impl IntoResponse> {
    // Require manager or admin permission
    auth.require_manager()?;

    let tenant_id = auth
        .tenant_id
        .ok_or_else(|| AppError::Forbidden("Tenant context required".to_string()))?;

    let item =
        menu_item_service::set_availability(&state.pool, id, tenant_id, payload.is_available)
            .await?;
    let tags = tag_service::get_menu_item_tags(&state.pool, id).await?;
    let tag_responses: Vec<_> = tags.iter().map(|t| t.to_response("pt")).collect();

    Ok(Json(json!({
        "message": if payload.is_available { "Item is now available" } else { "Item is now unavailable" },
        "item": item.to_response("pt"),
        "tags": tag_responses
    })))
}

/// PATCH /api/v1/menu-items/:id/featured
/// Set menu item featured status
/// Requires: tenant_admin or manager
pub async fn set_featured(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(payload): Json<SetFeaturedRequest>,
) -> AppResult<impl IntoResponse> {
    // Require manager or admin permission
    auth.require_manager()?;

    let tenant_id = auth
        .tenant_id
        .ok_or_else(|| AppError::Forbidden("Tenant context required".to_string()))?;

    let item =
        menu_item_service::set_featured(&state.pool, id, tenant_id, payload.is_featured).await?;
    let tags = tag_service::get_menu_item_tags(&state.pool, id).await?;
    let tag_responses: Vec<_> = tags.iter().map(|t| t.to_response("pt")).collect();

    Ok(Json(json!({
        "message": if payload.is_featured { "Item is now featured" } else { "Item is no longer featured" },
        "item": item.to_response("pt"),
        "tags": tag_responses
    })))
}

/// PATCH /api/v1/menu-items/:id/promotional-price
/// Set menu item promotional price
/// Requires: tenant_admin or manager
pub async fn set_promotional_price(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(payload): Json<SetPromotionalPriceRequest>,
) -> AppResult<impl IntoResponse> {
    // Require manager or admin permission
    auth.require_manager()?;

    let tenant_id = auth
        .tenant_id
        .ok_or_else(|| AppError::Forbidden("Tenant context required".to_string()))?;

    let item = menu_item_service::set_promotional_price(
        &state.pool,
        id,
        tenant_id,
        payload.promotional_price,
    )
    .await?;
    let tags = tag_service::get_menu_item_tags(&state.pool, id).await?;
    let tag_responses: Vec<_> = tags.iter().map(|t| t.to_response("pt")).collect();

    let message = if payload.promotional_price.is_some() {
        "Promotional price set"
    } else {
        "Promotional price removed"
    };

    Ok(Json(json!({
        "message": message,
        "item": item.to_response("pt"),
        "tags": tag_responses
    })))
}

/// POST /api/v1/menu-items/reorder
/// Reorder multiple menu items
/// Requires: tenant_admin or manager
pub async fn reorder_menu_items(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(payload): Json<ReorderMenuItemsRequest>,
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

    menu_item_service::reorder_menu_items(&state.pool, tenant_id, orders).await?;

    Ok(Json(json!({
        "message": "Menu items reordered successfully"
    })))
}

/// DELETE /api/v1/menu-items/:id
/// Delete a menu item
/// Requires: tenant_admin only
pub async fn delete_menu_item(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Query(query): Query<DeleteMenuItemQuery>,
) -> AppResult<impl IntoResponse> {
    // Require tenant admin for delete (more restrictive)
    auth.require_tenant_admin()?;

    let tenant_id = auth
        .tenant_id
        .ok_or_else(|| AppError::Forbidden("Tenant context required".to_string()))?;

    let force = query.force.unwrap_or(false);
    menu_item_service::delete_menu_item(&state.pool, id, tenant_id, force).await?;

    Ok(Json(json!({
        "message": "Menu item deleted successfully"
    })))
}

/// GET /api/v1/menu-items/stats
/// Get menu item statistics
pub async fn get_menu_item_stats(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<impl IntoResponse> {
    let tenant_id = auth
        .tenant_id
        .ok_or_else(|| AppError::Forbidden("Tenant context required".to_string()))?;

    let stats = menu_item_service::get_menu_item_stats(&state.pool, tenant_id).await?;

    Ok(Json(json!({
        "stats": stats
    })))
}
