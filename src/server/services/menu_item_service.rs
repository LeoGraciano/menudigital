//! Menu Item Service
//!
//! Business logic for menu items.

use rust_decimal::Decimal;
use sqlx::PgPool;
use uuid::Uuid;

use crate::server::error::{AppError, AppResult};
use crate::server::models::menu_item::{
    CreateMenuItemRequest, MenuItem, MenuItemListResponse, MenuItemQuery, MenuItemWithTagsResponse,
    UpdateMenuItemRequest,
};
use crate::server::models::tag::TagResponse;
use crate::server::repositories::{category_repository, menu_item_repository};
use crate::server::services::tag_service;

/// Create a new menu item (returns item with tags)
pub async fn create_menu_item(
    pool: &PgPool,
    tenant_id: Uuid,
    payload: CreateMenuItemRequest,
) -> AppResult<(MenuItem, Vec<TagResponse>)> {
    // Validate category exists and belongs to tenant
    let category = category_repository::find_by_id_and_tenant(pool, payload.category_id, tenant_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Category not found".to_string()))?;

    if category.tenant_id != tenant_id {
        return Err(AppError::Forbidden(
            "Category does not belong to your tenant".to_string(),
        ));
    }

    // Validate name is not empty
    if payload.name_pt.trim().is_empty() {
        return Err(AppError::Validation(
            "Menu item name (Portuguese) is required".to_string(),
        ));
    }

    // Validate price is positive
    if payload.price <= Decimal::ZERO {
        return Err(AppError::Validation(
            "Price must be greater than zero".to_string(),
        ));
    }

    // Validate promotional price if provided
    if let Some(promo_price) = payload.promotional_price {
        if promo_price <= Decimal::ZERO {
            return Err(AppError::Validation(
                "Promotional price must be greater than zero".to_string(),
            ));
        }
        if promo_price >= payload.price {
            return Err(AppError::Validation(
                "Promotional price must be less than regular price".to_string(),
            ));
        }
    }

    // Validate destination
    if let Some(ref dest) = payload.destination {
        if !["kitchen", "bar", "both"].contains(&dest.as_str()) {
            return Err(AppError::Validation(
                "Destination must be 'kitchen', 'bar', or 'both'".to_string(),
            ));
        }
    }

    // Validate internal code is unique if provided
    if let Some(ref code) = payload.internal_code {
        if !code.trim().is_empty() {
            if let Some(_existing) =
                menu_item_repository::find_by_internal_code(pool, tenant_id, code).await?
            {
                return Err(AppError::Conflict(format!(
                    "Internal code '{}' already exists",
                    code
                )));
            }
        }
    }

    // Extract tags before creating item
    let tag_inputs = payload.tags.clone();

    // Create menu item
    let item = menu_item_repository::create(pool, tenant_id, &payload).await?;

    // Process and set tags if provided
    let tags = if let Some(inputs) = tag_inputs {
        if !inputs.is_empty() {
            let tags = tag_service::set_menu_item_tags(pool, tenant_id, item.id, inputs).await?;
            tags.iter().map(|t| t.to_response("pt")).collect()
        } else {
            Vec::new()
        }
    } else {
        Vec::new()
    };

    Ok((item, tags))
}

/// Get menu item by ID
pub async fn get_menu_item(pool: &PgPool, id: Uuid, tenant_id: Uuid) -> AppResult<MenuItem> {
    menu_item_repository::find_by_id_and_tenant(pool, id, tenant_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Menu item not found".to_string()))
}

/// Get menu item by ID with tags
pub async fn get_menu_item_with_tags(
    pool: &PgPool,
    id: Uuid,
    tenant_id: Uuid,
    lang: &str,
) -> AppResult<MenuItemWithTagsResponse> {
    let item = get_menu_item(pool, id, tenant_id).await?;
    let tags = tag_service::get_menu_item_tags(pool, id).await?;
    let tag_responses: Vec<TagResponse> = tags.iter().map(|t| t.to_response(lang)).collect();

    Ok(item.to_response_with_tags(lang, tag_responses))
}

/// List menu items for a tenant with pagination
pub async fn list_menu_items(
    pool: &PgPool,
    tenant_id: Uuid,
    query: MenuItemQuery,
) -> AppResult<MenuItemListResponse> {
    let lang = query.lang.clone().unwrap_or_else(|| "pt".to_string());
    let limit = query.limit.unwrap_or(50).min(100);
    let offset = query.offset.unwrap_or(0);

    // Get total count
    let total = menu_item_repository::count_by_tenant(pool, tenant_id, &query).await?;

    // Get items with pagination
    let paginated_query = MenuItemQuery {
        limit: Some(limit),
        offset: Some(offset),
        ..query
    };

    let items = menu_item_repository::find_by_tenant(pool, tenant_id, &paginated_query).await?;

    // Get tags for each item
    let mut items_with_tags = Vec::with_capacity(items.len());
    for item in items {
        let tags = tag_service::get_menu_item_tags(pool, item.id).await?;
        let tag_responses: Vec<TagResponse> = tags.iter().map(|t| t.to_response(&lang)).collect();
        items_with_tags.push(item.to_response_with_tags(&lang, tag_responses));
    }

    Ok(MenuItemListResponse {
        items: items_with_tags,
        total,
        limit,
        offset,
    })
}

/// List menu items by category
pub async fn list_menu_items_by_category(
    pool: &PgPool,
    tenant_id: Uuid,
    category_id: Uuid,
    available_only: bool,
) -> AppResult<Vec<MenuItem>> {
    // Validate category exists and belongs to tenant
    category_repository::find_by_id_and_tenant(pool, category_id, tenant_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Category not found".to_string()))?;

    if available_only {
        menu_item_repository::find_available_by_category(pool, tenant_id, category_id).await
    } else {
        menu_item_repository::find_by_category(pool, tenant_id, category_id).await
    }
}

/// List featured menu items
pub async fn list_featured_items(pool: &PgPool, tenant_id: Uuid) -> AppResult<Vec<MenuItem>> {
    menu_item_repository::find_featured(pool, tenant_id).await
}

/// List featured menu items with availability filter
pub async fn list_featured_items_filtered(
    pool: &PgPool,
    tenant_id: Uuid,
    available_only: bool,
) -> AppResult<Vec<MenuItem>> {
    menu_item_repository::find_featured_filtered(pool, tenant_id, available_only).await
}

/// Search menu items
pub async fn search_menu_items(
    pool: &PgPool,
    tenant_id: Uuid,
    search_term: &str,
    limit: i64,
) -> AppResult<Vec<MenuItem>> {
    if search_term.trim().is_empty() {
        return Err(AppError::Validation(
            "Search term cannot be empty".to_string(),
        ));
    }

    menu_item_repository::search(pool, tenant_id, search_term, limit.min(50)).await
}

/// Search menu items with availability filter
pub async fn search_menu_items_filtered(
    pool: &PgPool,
    tenant_id: Uuid,
    search_term: &str,
    limit: i64,
    available_only: bool,
) -> AppResult<Vec<MenuItem>> {
    if search_term.trim().is_empty() {
        return Err(AppError::Validation(
            "Search term cannot be empty".to_string(),
        ));
    }

    menu_item_repository::search_filtered(
        pool,
        tenant_id,
        search_term,
        limit.min(50),
        available_only,
    )
    .await
}

/// Update a menu item (returns item with tags)
pub async fn update_menu_item(
    pool: &PgPool,
    id: Uuid,
    tenant_id: Uuid,
    payload: UpdateMenuItemRequest,
) -> AppResult<(MenuItem, Vec<TagResponse>)> {
    // Verify item exists and belongs to tenant
    let _existing = get_menu_item(pool, id, tenant_id).await?;

    // Validate category if being changed
    if let Some(category_id) = payload.category_id {
        let category = category_repository::find_by_id_and_tenant(pool, category_id, tenant_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Category not found".to_string()))?;

        if category.tenant_id != tenant_id {
            return Err(AppError::Forbidden(
                "Category does not belong to your tenant".to_string(),
            ));
        }
    }

    // Validate name is not empty if being updated
    if let Some(ref name) = payload.name_pt {
        if name.trim().is_empty() {
            return Err(AppError::Validation(
                "Menu item name (Portuguese) cannot be empty".to_string(),
            ));
        }
    }

    // Validate price if being updated
    if let Some(price) = payload.price {
        if price <= Decimal::ZERO {
            return Err(AppError::Validation(
                "Price must be greater than zero".to_string(),
            ));
        }
    }

    // Validate promotional price if being updated
    if let Some(promo_price) = payload.promotional_price {
        if promo_price <= Decimal::ZERO {
            return Err(AppError::Validation(
                "Promotional price must be greater than zero".to_string(),
            ));
        }
    }

    // Validate destination if being updated
    if let Some(ref dest) = payload.destination {
        if !["kitchen", "bar", "both"].contains(&dest.as_str()) {
            return Err(AppError::Validation(
                "Destination must be 'kitchen', 'bar', or 'both'".to_string(),
            ));
        }
    }

    // Validate internal code uniqueness if being updated
    if let Some(ref code) = payload.internal_code {
        if !code.trim().is_empty() {
            if let Some(existing) =
                menu_item_repository::find_by_internal_code(pool, tenant_id, code).await?
            {
                if existing.id != id {
                    return Err(AppError::Conflict(format!(
                        "Internal code '{}' already exists",
                        code
                    )));
                }
            }
        }
    }

    // Extract tags before updating
    let tag_inputs = payload.tags.clone();

    // Update menu item
    let item = menu_item_repository::update(pool, id, tenant_id, &payload).await?;

    // Update tags if provided
    let tags = if let Some(inputs) = tag_inputs {
        let tags = tag_service::set_menu_item_tags(pool, tenant_id, id, inputs).await?;
        tags.iter().map(|t| t.to_response("pt")).collect()
    } else {
        // Return existing tags
        let tags = tag_service::get_menu_item_tags(pool, id).await?;
        tags.iter().map(|t| t.to_response("pt")).collect()
    };

    Ok((item, tags))
}

/// Set menu item availability
pub async fn set_availability(
    pool: &PgPool,
    id: Uuid,
    tenant_id: Uuid,
    is_available: bool,
) -> AppResult<MenuItem> {
    // Verify item exists
    let _existing = get_menu_item(pool, id, tenant_id).await?;
    menu_item_repository::update_availability(pool, id, tenant_id, is_available).await
}

/// Set menu item as featured
pub async fn set_featured(
    pool: &PgPool,
    id: Uuid,
    tenant_id: Uuid,
    is_featured: bool,
) -> AppResult<MenuItem> {
    // Verify item exists
    let _existing = get_menu_item(pool, id, tenant_id).await?;
    menu_item_repository::update_featured(pool, id, tenant_id, is_featured).await
}

/// Set promotional price
pub async fn set_promotional_price(
    pool: &PgPool,
    id: Uuid,
    tenant_id: Uuid,
    promotional_price: Option<Decimal>,
) -> AppResult<MenuItem> {
    // Verify item exists
    let existing = get_menu_item(pool, id, tenant_id).await?;

    // Validate promotional price
    if let Some(promo_price) = promotional_price {
        if promo_price <= Decimal::ZERO {
            return Err(AppError::Validation(
                "Promotional price must be greater than zero".to_string(),
            ));
        }
        if promo_price >= existing.price {
            return Err(AppError::Validation(
                "Promotional price must be less than regular price".to_string(),
            ));
        }
    }

    menu_item_repository::update_promotional_price(pool, id, tenant_id, promotional_price).await
}

/// Reorder menu items
pub async fn reorder_menu_items(
    pool: &PgPool,
    tenant_id: Uuid,
    orders: Vec<(Uuid, i32)>,
) -> AppResult<()> {
    // Validate all items belong to tenant
    for (id, _) in &orders {
        let _item = get_menu_item(pool, *id, tenant_id).await?;
    }

    menu_item_repository::update_display_orders(pool, tenant_id, &orders).await
}

/// Delete a menu item
pub async fn delete_menu_item(
    pool: &PgPool,
    id: Uuid,
    tenant_id: Uuid,
    force: bool,
) -> AppResult<()> {
    // Verify item exists
    let _existing = get_menu_item(pool, id, tenant_id).await?;

    // Check if has orders
    if menu_item_repository::has_orders(pool, id).await? {
        if !force {
            return Err(AppError::Conflict(
                "Menu item has orders. Use force=true to delete anyway.".to_string(),
            ));
        }
    }

    // Remove tags first
    tag_service::remove_all_menu_item_tags(pool, id).await?;

    menu_item_repository::delete(pool, id, tenant_id).await
}

/// Get menu item statistics
pub async fn get_menu_item_stats(pool: &PgPool, tenant_id: Uuid) -> AppResult<MenuItemStats> {
    let total_query = MenuItemQuery::default();
    let total = menu_item_repository::count_by_tenant(pool, tenant_id, &total_query).await?;

    let available_query = MenuItemQuery {
        is_available: Some(true),
        ..Default::default()
    };
    let available =
        menu_item_repository::count_by_tenant(pool, tenant_id, &available_query).await?;

    let featured_query = MenuItemQuery {
        is_featured: Some(true),
        ..Default::default()
    };
    let featured = menu_item_repository::count_by_tenant(pool, tenant_id, &featured_query).await?;

    Ok(MenuItemStats {
        total,
        available,
        unavailable: total - available,
        featured,
    })
}

/// Menu item statistics
#[derive(Debug, serde::Serialize)]
pub struct MenuItemStats {
    pub total: i64,
    pub available: i64,
    pub unavailable: i64,
    pub featured: i64,
}
