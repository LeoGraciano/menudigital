//! Menu Item Repository
//!
//! Database operations for menu items.

use rust_decimal::Decimal;
use sqlx::PgPool;
use uuid::Uuid;

use crate::server::error::AppResult;
use crate::server::models::menu_item::{
    CreateMenuItemRequest, MenuItem, MenuItemQuery, UpdateMenuItemRequest,
};

/// Create a new menu item
pub async fn create(
    pool: &PgPool,
    tenant_id: Uuid,
    payload: &CreateMenuItemRequest,
) -> AppResult<MenuItem> {
    let allergens_json = payload
        .allergens
        .as_ref()
        .map(|a| serde_json::to_value(a).unwrap_or_default());

    let item = sqlx::query_as::<_, MenuItem>(
        r#"
        INSERT INTO menu_items (
            tenant_id, category_id, internal_code,
            name_pt, name_en, description_pt, description_en,
            short_description_pt, short_description_en,
            price, promotional_price,
            image_url, additional_images,
            prep_time_minutes, calories, nutritional_info, allergens,
            is_featured, is_available, display_order, destination
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18, $19, $20, $21)
        RETURNING *
        "#,
    )
    .bind(tenant_id)
    .bind(payload.category_id)
    .bind(&payload.internal_code)
    .bind(&payload.name_pt)
    .bind(&payload.name_en)
    .bind(&payload.description_pt)
    .bind(&payload.description_en)
    .bind(&payload.short_description_pt)
    .bind(&payload.short_description_en)
    .bind(payload.price)
    .bind(payload.promotional_price)
    .bind(&payload.image_url)
    .bind(&payload.additional_images)
    .bind(payload.prep_time_minutes)
    .bind(payload.calories)
    .bind(&payload.nutritional_info)
    .bind(&allergens_json)
    .bind(payload.is_featured.unwrap_or(false))
    .bind(payload.is_available.unwrap_or(true))
    .bind(payload.display_order.unwrap_or(0))
    .bind(payload.destination.as_deref().unwrap_or("kitchen"))
    .fetch_one(pool)
    .await?;

    Ok(item)
}

/// Find menu item by ID
pub async fn find_by_id(pool: &PgPool, id: Uuid) -> AppResult<Option<MenuItem>> {
    let item = sqlx::query_as::<_, MenuItem>(
        r#"
        SELECT * FROM menu_items WHERE id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;

    Ok(item)
}

/// Find menu item by ID scoped to tenant
pub async fn find_by_id_and_tenant(
    pool: &PgPool,
    id: Uuid,
    tenant_id: Uuid,
) -> AppResult<Option<MenuItem>> {
    let item = sqlx::query_as::<_, MenuItem>(
        r#"
        SELECT * FROM menu_items WHERE id = $1 AND tenant_id = $2
        "#,
    )
    .bind(id)
    .bind(tenant_id)
    .fetch_optional(pool)
    .await?;

    Ok(item)
}

/// Find menu item by internal code and tenant
pub async fn find_by_internal_code(
    pool: &PgPool,
    tenant_id: Uuid,
    internal_code: &str,
) -> AppResult<Option<MenuItem>> {
    let item = sqlx::query_as::<_, MenuItem>(
        r#"
        SELECT * FROM menu_items WHERE tenant_id = $1 AND internal_code = $2
        "#,
    )
    .bind(tenant_id)
    .bind(internal_code)
    .fetch_optional(pool)
    .await?;

    Ok(item)
}

/// List all menu items for a tenant with optional filters
pub async fn find_by_tenant(
    pool: &PgPool,
    tenant_id: Uuid,
    query: &MenuItemQuery,
) -> AppResult<Vec<MenuItem>> {
    let mut sql = String::from(
        r#"
        SELECT mi.* FROM menu_items mi
        WHERE mi.tenant_id = $1
        "#,
    );

    let mut param_count = 1;

    if query.category_id.is_some() {
        param_count += 1;
        sql.push_str(&format!(" AND mi.category_id = ${}", param_count));
    }

    if query.is_available.is_some() {
        param_count += 1;
        sql.push_str(&format!(" AND mi.is_available = ${}", param_count));
    }

    if query.is_featured.is_some() {
        param_count += 1;
        sql.push_str(&format!(" AND mi.is_featured = ${}", param_count));
    }

    if query.destination.is_some() {
        param_count += 1;
        sql.push_str(&format!(" AND mi.destination = ${}", param_count));
    }

    if query.search.is_some() {
        param_count += 1;
        sql.push_str(&format!(
            " AND (mi.name_pt ILIKE ${0} OR mi.name_en ILIKE ${0} OR mi.internal_code ILIKE ${0})",
            param_count
        ));
    }

    if query.tag_id.is_some() {
        param_count += 1;
        sql.push_str(&format!(
            " AND EXISTS (SELECT 1 FROM menu_item_tags mit WHERE mit.menu_item_id = mi.id AND mit.tag_id = ${})",
            param_count
        ));
    }

    if query.tag_name.is_some() {
        param_count += 1;
        sql.push_str(&format!(
            " AND EXISTS (SELECT 1 FROM menu_item_tags mit INNER JOIN tags t ON t.id = mit.tag_id WHERE mit.menu_item_id = mi.id AND t.name = ${} AND t.tenant_id = mi.tenant_id)",
            param_count
        ));
    }

    sql.push_str(" ORDER BY mi.display_order ASC, mi.name_pt ASC");

    if let Some(_limit) = query.limit {
        param_count += 1;
        sql.push_str(&format!(" LIMIT ${}", param_count));
    }

    if let Some(_offset) = query.offset {
        param_count += 1;
        sql.push_str(&format!(" OFFSET ${}", param_count));
    }

    // Build query dynamically
    let mut db_query = sqlx::query_as::<_, MenuItem>(&sql).bind(tenant_id);

    if let Some(category_id) = query.category_id {
        db_query = db_query.bind(category_id);
    }

    if let Some(is_available) = query.is_available {
        db_query = db_query.bind(is_available);
    }

    if let Some(is_featured) = query.is_featured {
        db_query = db_query.bind(is_featured);
    }

    if let Some(ref destination) = query.destination {
        db_query = db_query.bind(destination);
    }

    if let Some(ref search) = query.search {
        db_query = db_query.bind(format!("%{}%", search));
    }

    if let Some(tag_id) = query.tag_id {
        db_query = db_query.bind(tag_id);
    }

    if let Some(ref tag_name) = query.tag_name {
        db_query = db_query.bind(tag_name);
    }

    if let Some(limit) = query.limit {
        db_query = db_query.bind(limit);
    }

    if let Some(offset) = query.offset {
        db_query = db_query.bind(offset);
    }

    let items = db_query.fetch_all(pool).await?;

    Ok(items)
}

/// Count menu items for a tenant with optional filters
pub async fn count_by_tenant(
    pool: &PgPool,
    tenant_id: Uuid,
    query: &MenuItemQuery,
) -> AppResult<i64> {
    let mut sql = String::from(
        r#"
        SELECT COUNT(*) FROM menu_items mi
        WHERE mi.tenant_id = $1
        "#,
    );

    let mut param_count = 1;

    if query.category_id.is_some() {
        param_count += 1;
        sql.push_str(&format!(" AND mi.category_id = ${}", param_count));
    }

    if query.is_available.is_some() {
        param_count += 1;
        sql.push_str(&format!(" AND mi.is_available = ${}", param_count));
    }

    if query.is_featured.is_some() {
        param_count += 1;
        sql.push_str(&format!(" AND mi.is_featured = ${}", param_count));
    }

    if query.destination.is_some() {
        param_count += 1;
        sql.push_str(&format!(" AND mi.destination = ${}", param_count));
    }

    if query.search.is_some() {
        param_count += 1;
        sql.push_str(&format!(
            " AND (mi.name_pt ILIKE ${0} OR mi.name_en ILIKE ${0} OR mi.internal_code ILIKE ${0})",
            param_count
        ));
    }

    if query.tag_id.is_some() {
        param_count += 1;
        sql.push_str(&format!(
            " AND EXISTS (SELECT 1 FROM menu_item_tags mit WHERE mit.menu_item_id = mi.id AND mit.tag_id = ${})",
            param_count
        ));
    }

    if query.tag_name.is_some() {
        param_count += 1;
        sql.push_str(&format!(
            " AND EXISTS (SELECT 1 FROM menu_item_tags mit INNER JOIN tags t ON t.id = mit.tag_id WHERE mit.menu_item_id = mi.id AND t.name = ${} AND t.tenant_id = mi.tenant_id)",
            param_count
        ));
    }

    // Build query dynamically
    let mut db_query = sqlx::query_as::<_, (i64,)>(&sql).bind(tenant_id);

    if let Some(category_id) = query.category_id {
        db_query = db_query.bind(category_id);
    }

    if let Some(is_available) = query.is_available {
        db_query = db_query.bind(is_available);
    }

    if let Some(is_featured) = query.is_featured {
        db_query = db_query.bind(is_featured);
    }

    if let Some(ref destination) = query.destination {
        db_query = db_query.bind(destination);
    }

    if let Some(ref search) = query.search {
        db_query = db_query.bind(format!("%{}%", search));
    }

    if let Some(tag_id) = query.tag_id {
        db_query = db_query.bind(tag_id);
    }

    if let Some(ref tag_name) = query.tag_name {
        db_query = db_query.bind(tag_name);
    }

    let (count,) = db_query.fetch_one(pool).await?;

    Ok(count)
}

/// List menu items by category
pub async fn find_by_category(
    pool: &PgPool,
    tenant_id: Uuid,
    category_id: Uuid,
) -> AppResult<Vec<MenuItem>> {
    let items = sqlx::query_as::<_, MenuItem>(
        r#"
        SELECT * FROM menu_items
        WHERE tenant_id = $1 AND category_id = $2
        ORDER BY display_order ASC, name_pt ASC
        "#,
    )
    .bind(tenant_id)
    .bind(category_id)
    .fetch_all(pool)
    .await?;

    Ok(items)
}

/// List available menu items by category
pub async fn find_available_by_category(
    pool: &PgPool,
    tenant_id: Uuid,
    category_id: Uuid,
) -> AppResult<Vec<MenuItem>> {
    let items = sqlx::query_as::<_, MenuItem>(
        r#"
        SELECT * FROM menu_items
        WHERE tenant_id = $1 AND category_id = $2 AND is_available = true
        ORDER BY display_order ASC, name_pt ASC
        "#,
    )
    .bind(tenant_id)
    .bind(category_id)
    .fetch_all(pool)
    .await?;

    Ok(items)
}

/// List featured menu items for a tenant
pub async fn find_featured(pool: &PgPool, tenant_id: Uuid) -> AppResult<Vec<MenuItem>> {
    let items = sqlx::query_as::<_, MenuItem>(
        r#"
        SELECT * FROM menu_items
        WHERE tenant_id = $1 AND is_featured = true AND is_available = true
        ORDER BY display_order ASC, name_pt ASC
        "#,
    )
    .bind(tenant_id)
    .fetch_all(pool)
    .await?;

    Ok(items)
}

/// List featured menu items with availability filter
/// available_only=true: only available items, available_only=false: all featured items
pub async fn find_featured_filtered(
    pool: &PgPool,
    tenant_id: Uuid,
    available_only: bool,
) -> AppResult<Vec<MenuItem>> {
    let items = if available_only {
        sqlx::query_as::<_, MenuItem>(
            r#"
            SELECT * FROM menu_items
            WHERE tenant_id = $1 AND is_featured = true AND is_available = true
            ORDER BY display_order ASC, name_pt ASC
            "#,
        )
        .bind(tenant_id)
        .fetch_all(pool)
        .await?
    } else {
        sqlx::query_as::<_, MenuItem>(
            r#"
            SELECT * FROM menu_items
            WHERE tenant_id = $1 AND is_featured = true
            ORDER BY display_order ASC, name_pt ASC
            "#,
        )
        .bind(tenant_id)
        .fetch_all(pool)
        .await?
    };

    Ok(items)
}

/// List menu items by destination (kitchen, bar, both)
pub async fn find_by_destination(
    pool: &PgPool,
    tenant_id: Uuid,
    destination: &str,
) -> AppResult<Vec<MenuItem>> {
    let items = sqlx::query_as::<_, MenuItem>(
        r#"
        SELECT * FROM menu_items
        WHERE tenant_id = $1 AND (destination = $2 OR destination = 'both')
        ORDER BY display_order ASC, name_pt ASC
        "#,
    )
    .bind(tenant_id)
    .bind(destination)
    .fetch_all(pool)
    .await?;

    Ok(items)
}

/// Update a menu item
pub async fn update(
    pool: &PgPool,
    id: Uuid,
    tenant_id: Uuid,
    payload: &UpdateMenuItemRequest,
) -> AppResult<MenuItem> {
    let allergens_json = payload
        .allergens
        .as_ref()
        .map(|a| serde_json::to_value(a).unwrap_or_default());

    let item = sqlx::query_as::<_, MenuItem>(
        r#"
        UPDATE menu_items SET
            category_id = COALESCE($3, category_id),
            internal_code = COALESCE($4, internal_code),
            name_pt = COALESCE($5, name_pt),
            name_en = COALESCE($6, name_en),
            description_pt = COALESCE($7, description_pt),
            description_en = COALESCE($8, description_en),
            short_description_pt = COALESCE($9, short_description_pt),
            short_description_en = COALESCE($10, short_description_en),
            price = COALESCE($11, price),
            promotional_price = COALESCE($12, promotional_price),
            image_url = COALESCE($13, image_url),
            additional_images = COALESCE($14, additional_images),
            prep_time_minutes = COALESCE($15, prep_time_minutes),
            calories = COALESCE($16, calories),
            nutritional_info = COALESCE($17, nutritional_info),
            allergens = COALESCE($18, allergens),
            is_featured = COALESCE($19, is_featured),
            display_order = COALESCE($20, display_order),
            destination = COALESCE($21, destination),
            updated_at = NOW()
        WHERE id = $1 AND tenant_id = $2
        RETURNING *
        "#,
    )
    .bind(id)
    .bind(tenant_id)
    .bind(payload.category_id)
    .bind(&payload.internal_code)
    .bind(&payload.name_pt)
    .bind(&payload.name_en)
    .bind(&payload.description_pt)
    .bind(&payload.description_en)
    .bind(&payload.short_description_pt)
    .bind(&payload.short_description_en)
    .bind(payload.price)
    .bind(payload.promotional_price)
    .bind(&payload.image_url)
    .bind(&payload.additional_images)
    .bind(payload.prep_time_minutes)
    .bind(payload.calories)
    .bind(&payload.nutritional_info)
    .bind(&allergens_json)
    .bind(payload.is_featured)
    .bind(payload.display_order)
    .bind(&payload.destination)
    .fetch_one(pool)
    .await?;

    Ok(item)
}

/// Update menu item availability
pub async fn update_availability(
    pool: &PgPool,
    id: Uuid,
    tenant_id: Uuid,
    is_available: bool,
) -> AppResult<MenuItem> {
    let item = sqlx::query_as::<_, MenuItem>(
        r#"
        UPDATE menu_items SET
            is_available = $3,
            updated_at = NOW()
        WHERE id = $1 AND tenant_id = $2
        RETURNING *
        "#,
    )
    .bind(id)
    .bind(tenant_id)
    .bind(is_available)
    .fetch_one(pool)
    .await?;

    Ok(item)
}

/// Update menu item featured status
pub async fn update_featured(
    pool: &PgPool,
    id: Uuid,
    tenant_id: Uuid,
    is_featured: bool,
) -> AppResult<MenuItem> {
    let item = sqlx::query_as::<_, MenuItem>(
        r#"
        UPDATE menu_items SET
            is_featured = $3,
            updated_at = NOW()
        WHERE id = $1 AND tenant_id = $2
        RETURNING *
        "#,
    )
    .bind(id)
    .bind(tenant_id)
    .bind(is_featured)
    .fetch_one(pool)
    .await?;

    Ok(item)
}

/// Update promotional price
pub async fn update_promotional_price(
    pool: &PgPool,
    id: Uuid,
    tenant_id: Uuid,
    promotional_price: Option<Decimal>,
) -> AppResult<MenuItem> {
    let item = sqlx::query_as::<_, MenuItem>(
        r#"
        UPDATE menu_items SET
            promotional_price = $3,
            updated_at = NOW()
        WHERE id = $1 AND tenant_id = $2
        RETURNING *
        "#,
    )
    .bind(id)
    .bind(tenant_id)
    .bind(promotional_price)
    .fetch_one(pool)
    .await?;

    Ok(item)
}

/// Update display order for multiple menu items
pub async fn update_display_orders(
    pool: &PgPool,
    tenant_id: Uuid,
    orders: &[(Uuid, i32)],
) -> AppResult<()> {
    for (id, order) in orders {
        sqlx::query(
            r#"
            UPDATE menu_items SET
                display_order = $3,
                updated_at = NOW()
            WHERE id = $1 AND tenant_id = $2
            "#,
        )
        .bind(id)
        .bind(tenant_id)
        .bind(order)
        .execute(pool)
        .await?;
    }

    Ok(())
}

/// Delete a menu item
pub async fn delete(pool: &PgPool, id: Uuid, tenant_id: Uuid) -> AppResult<()> {
    sqlx::query(
        r#"
        DELETE FROM menu_items WHERE id = $1 AND tenant_id = $2
        "#,
    )
    .bind(id)
    .bind(tenant_id)
    .execute(pool)
    .await?;

    Ok(())
}

/// Count menu items by category
pub async fn count_by_category(pool: &PgPool, category_id: Uuid) -> AppResult<i64> {
    let count: (i64,) = sqlx::query_as(
        r#"
        SELECT COUNT(*) FROM menu_items WHERE category_id = $1
        "#,
    )
    .bind(category_id)
    .fetch_one(pool)
    .await?;

    Ok(count.0)
}

/// Check if menu item has orders (for safe deletion check)
pub async fn has_orders(pool: &PgPool, id: Uuid) -> AppResult<bool> {
    let count: (i64,) = sqlx::query_as(
        r#"
        SELECT COUNT(*) FROM order_items WHERE menu_item_id = $1
        "#,
    )
    .bind(id)
    .fetch_one(pool)
    .await?;

    Ok(count.0 > 0)
}

/// Search menu items by name
pub async fn search(
    pool: &PgPool,
    tenant_id: Uuid,
    search_term: &str,
    limit: i64,
) -> AppResult<Vec<MenuItem>> {
    let items = sqlx::query_as::<_, MenuItem>(
        r#"
        SELECT * FROM menu_items
        WHERE tenant_id = $1
        AND (name_pt ILIKE $2 OR name_en ILIKE $2 OR internal_code ILIKE $2)
        AND is_available = true
        ORDER BY display_order ASC, name_pt ASC
        LIMIT $3
        "#,
    )
    .bind(tenant_id)
    .bind(format!("%{}%", search_term))
    .bind(limit)
    .fetch_all(pool)
    .await?;

    Ok(items)
}

/// Search menu items by name with availability filter
pub async fn search_filtered(
    pool: &PgPool,
    tenant_id: Uuid,
    search_term: &str,
    limit: i64,
    available_only: bool,
) -> AppResult<Vec<MenuItem>> {
    let items = if available_only {
        sqlx::query_as::<_, MenuItem>(
            r#"
            SELECT * FROM menu_items
            WHERE tenant_id = $1
            AND (name_pt ILIKE $2 OR name_en ILIKE $2 OR internal_code ILIKE $2)
            AND is_available = true
            ORDER BY display_order ASC, name_pt ASC
            LIMIT $3
            "#,
        )
        .bind(tenant_id)
        .bind(format!("%{}%", search_term))
        .bind(limit)
        .fetch_all(pool)
        .await?
    } else {
        sqlx::query_as::<_, MenuItem>(
            r#"
            SELECT * FROM menu_items
            WHERE tenant_id = $1
            AND (name_pt ILIKE $2 OR name_en ILIKE $2 OR internal_code ILIKE $2)
            ORDER BY display_order ASC, name_pt ASC
            LIMIT $3
            "#,
        )
        .bind(tenant_id)
        .bind(format!("%{}%", search_term))
        .bind(limit)
        .fetch_all(pool)
        .await?
    };

    Ok(items)
}
