//! Public Routes
//!
//! Routes that don't require authentication - for public menu access.

use axum::{
    extract::{Path, Query, State},
    routing::get,
    Json, Router,
};
use serde::Deserialize;
use uuid::Uuid;

use crate::error::AppError;
use crate::models::menu_item::MenuItemQuery;
use crate::repositories::{category_repository, menu_item_repository, tenant_repository};
use crate::routes::AppState;
use menudigital_shared::{CategoryResponse, MenuItemResponse, TenantPublicResponse, TenantTheme};

#[derive(Debug, Deserialize)]
pub struct PublicMenuQuery {
    pub category_id: Option<Uuid>,
    pub featured_only: Option<bool>,
}

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/tenants/{slug}", get(get_tenant_by_slug))
        .route("/tenants/{slug}/categories", get(get_categories))
        .route("/tenants/{slug}/menu-items", get(get_menu_items))
        .route("/tenants/{slug}/menu-items/{item_id}", get(get_menu_item))
}

/// Get tenant by slug (public)
async fn get_tenant_by_slug(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> Result<Json<TenantPublicResponse>, AppError> {
    let tenant = tenant_repository::find_by_slug(&state.pool, &slug)
        .await?
        .ok_or_else(|| AppError::NotFound("Restaurante não encontrado".to_string()))?;

    // Check if tenant is active
    if tenant.status != "active" && tenant.status != "trial" {
        return Err(AppError::NotFound(
            "Restaurante não disponível".to_string(),
        ));
    }

    // Extract theme from settings if available
    let theme: Option<TenantTheme> = tenant
        .settings
        .as_ref()
        .and_then(|s| s.get("theme"))
        .and_then(|t| serde_json::from_value(t.clone()).ok());

    Ok(Json(TenantPublicResponse {
        id: tenant.id.to_string(),
        slug: tenant.slug,
        name: tenant.name,
        business_type: tenant.business_type,
        logo_url: tenant.logo_url,
        default_language: tenant.default_language,
        theme,
    }))
}

/// Get categories for a tenant (public)
async fn get_categories(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> Result<Json<Vec<CategoryResponse>>, AppError> {
    // Get tenant by slug
    let tenant = tenant_repository::find_by_slug(&state.pool, &slug)
        .await?
        .ok_or_else(|| AppError::NotFound("Restaurante não encontrado".to_string()))?;

    if tenant.status != "active" && tenant.status != "trial" {
        return Err(AppError::NotFound(
            "Restaurante não disponível".to_string(),
        ));
    }

    // Get active categories for tenant
    let categories = category_repository::find_active_by_tenant(&state.pool, tenant.id).await?;

    let response: Vec<CategoryResponse> = categories
        .into_iter()
        .map(|c| CategoryResponse {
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
            item_count: 0, // TODO: count items
            created_at: c.created_at,
            updated_at: c.updated_at,
        })
        .collect();

    Ok(Json(response))
}

/// Get menu items for a tenant (public)
async fn get_menu_items(
    State(state): State<AppState>,
    Path(slug): Path<String>,
    Query(query): Query<PublicMenuQuery>,
) -> Result<Json<Vec<MenuItemResponse>>, AppError> {
    // Get tenant by slug
    let tenant = tenant_repository::find_by_slug(&state.pool, &slug)
        .await?
        .ok_or_else(|| AppError::NotFound("Restaurante não encontrado".to_string()))?;

    if tenant.status != "active" && tenant.status != "trial" {
        return Err(AppError::NotFound(
            "Restaurante não disponível".to_string(),
        ));
    }

    // Build query
    let menu_query = MenuItemQuery {
        category_id: query.category_id,
        is_available: Some(true),
        is_featured: if query.featured_only.unwrap_or(false) {
            Some(true)
        } else {
            None
        },
        ..Default::default()
    };

    // Get menu items
    let items = menu_item_repository::find_by_tenant(&state.pool, tenant.id, &menu_query).await?;

    let response: Vec<MenuItemResponse> = items
        .into_iter()
        .map(|item| {
            let allergens: Vec<String> = item
                .allergens
                .as_ref()
                .and_then(|v| serde_json::from_value(v.clone()).ok())
                .unwrap_or_default();

            MenuItemResponse {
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
                tags: vec![], // TODO: load tags
                created_at: item.created_at,
                updated_at: item.updated_at,
            }
        })
        .collect();

    Ok(Json(response))
}

/// Get single menu item (public)
async fn get_menu_item(
    State(state): State<AppState>,
    Path((slug, item_id)): Path<(String, Uuid)>,
) -> Result<Json<MenuItemResponse>, AppError> {
    // Verify tenant exists and is active
    let tenant = tenant_repository::find_by_slug(&state.pool, &slug)
        .await?
        .ok_or_else(|| AppError::NotFound("Restaurante não encontrado".to_string()))?;

    if tenant.status != "active" && tenant.status != "trial" {
        return Err(AppError::NotFound(
            "Restaurante não disponível".to_string(),
        ));
    }

    // Get menu item
    let item = menu_item_repository::find_by_id_and_tenant(&state.pool, item_id, tenant.id)
        .await?
        .ok_or_else(|| AppError::NotFound("Item não encontrado".to_string()))?;

    let allergens: Vec<String> = item
        .allergens
        .as_ref()
        .and_then(|v| serde_json::from_value(v.clone()).ok())
        .unwrap_or_default();

    Ok(Json(MenuItemResponse {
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
        tags: vec![],
        created_at: item.created_at,
        updated_at: item.updated_at,
    }))
}
