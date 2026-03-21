//! REST Menu Endpoints — `/api/menu/*`
//!
//! Provides authenticated access to menu data for mobile staff apps.
//! Uses tenant from JWT auth context.

use axum::{
    Json, Router,
    extract::Query,
    http::HeaderMap,
    routing::get,
};
use serde::Deserialize;
use uuid::Uuid;

use crate::{
    db::get_pool,
    middleware::auth::extract_auth_from_bearer,
    models::menu_item::MenuItemQuery,
    repositories::{category_repository, menu_item_repository, tag_repository},
    shared::{CategoryResponse, MenuItemResponse, TagResponse},
};

use super::ApiError;

// ============================================================================
// Query params
// ============================================================================

#[derive(Deserialize, Default)]
pub struct ListItemsParams {
    pub category_id: Option<String>,
    pub available_only: Option<bool>,
    pub featured_only: Option<bool>,
}

// ============================================================================
// Router
// ============================================================================

pub fn router() -> Router {
    Router::new()
        .route("/categories", get(list_categories))
        .route("/items", get(list_items))
}

// ============================================================================
// Handlers
// ============================================================================

async fn list_categories(headers: HeaderMap) -> Result<Json<Vec<CategoryResponse>>, ApiError> {
    let auth = extract_auth_from_bearer(
        headers.get("authorization").and_then(|v| v.to_str().ok()),
    )
    .await
    .map_err(ApiError::from)?;

    let tenant_id = auth.require_tenant().map_err(ApiError::from)?;

    let pool = get_pool().map_err(|e| ApiError::internal(e.to_string()))?;

    let categories = category_repository::find_active_by_tenant(pool, tenant_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    let mut response = Vec::with_capacity(categories.len());

    for c in categories {
        let item_count = menu_item_repository::count_by_category(pool, c.id)
            .await
            .unwrap_or(0) as i32;

        response.push(CategoryResponse {
            id: c.id.to_string(),
            parent_category_id: c.parent_category_id.map(|id| id.to_string()),
            name: c.name_pt.clone(),
            name_pt: c.name_pt,
            name_en: c.name_en,
            description: c.description_pt.clone(),
            description_pt: c.description_pt,
            description_en: c.description_en,
            image_url: c.image_url,
            display_order: c.display_order.unwrap_or(0),
            is_active: c.is_active,
            item_count,
            created_at: c.created_at,
            updated_at: c.updated_at,
        });
    }

    Ok(Json(response))
}

async fn list_items(
    headers: HeaderMap,
    Query(params): Query<ListItemsParams>,
) -> Result<Json<Vec<MenuItemResponse>>, ApiError> {
    let auth = extract_auth_from_bearer(
        headers.get("authorization").and_then(|v| v.to_str().ok()),
    )
    .await
    .map_err(ApiError::from)?;

    let tenant_id = auth.require_tenant().map_err(ApiError::from)?;

    let pool = get_pool().map_err(|e| ApiError::internal(e.to_string()))?;

    let cat_id = params
        .category_id
        .as_deref()
        .and_then(|id| Uuid::parse_str(id).ok());

    let query = MenuItemQuery {
        category_id: cat_id,
        is_available: if params.available_only.unwrap_or(false) {
            Some(true)
        } else {
            None
        },
        is_featured: if params.featured_only.unwrap_or(false) {
            Some(true)
        } else {
            None
        },
        ..Default::default()
    };

    let items = menu_item_repository::find_by_tenant(pool, tenant_id, &query)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    let mut response = Vec::with_capacity(items.len());

    for item in items {
        let allergens: Vec<String> = item
            .allergens
            .as_ref()
            .and_then(|v| serde_json::from_value(v.clone()).ok())
            .unwrap_or_default();

        let tags: Vec<TagResponse> = tag_repository::find_tags_by_menu_item(pool, item.id)
            .await
            .unwrap_or_default()
            .into_iter()
            .map(|t| TagResponse { id: t.id.to_string(), name: t.name, color: t.color })
            .collect();

        response.push(MenuItemResponse {
            id: item.id.to_string(),
            category_id: item.category_id.to_string(),
            internal_code: item.internal_code,
            name: item.name_pt.clone(),
            name_pt: item.name_pt,
            name_en: item.name_en,
            description: item.description_pt.clone(),
            description_pt: item.description_pt,
            description_en: item.description_en,
            short_description: item.short_description_pt.clone(),
            short_description_pt: item.short_description_pt,
            short_description_en: item.short_description_en,
            price: item.price,
            promotional_price: item.promotional_price,
            effective_price: item.promotional_price.unwrap_or(item.price),
            is_on_sale: item.promotional_price.is_some(),
            image_url: item.image_url,
            prep_time_minutes: item.prep_time_minutes,
            calories: item.calories,
            allergens,
            is_featured: item.is_featured,
            is_available: item.is_available,
            display_order: item.display_order.unwrap_or(0),
            destination: item.destination,
            tags,
            created_at: item.created_at,
            updated_at: item.updated_at,
        });
    }

    Ok(Json(response))
}
