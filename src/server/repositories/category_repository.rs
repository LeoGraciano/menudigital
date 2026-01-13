//! Category Repository
//!
//! Database operations for categories.

use sqlx::PgPool;
use uuid::Uuid;

use crate::server::error::AppResult;
use crate::server::models::category::{Category, CreateCategoryRequest, UpdateCategoryRequest};

/// Create a new category
pub async fn create(
    pool: &PgPool,
    tenant_id: Uuid,
    payload: &CreateCategoryRequest,
) -> AppResult<Category> {
    let category = sqlx::query_as::<_, Category>(
        r#"
        INSERT INTO categories (
            tenant_id, unit_id, parent_category_id,
            name_pt, name_en, description_pt, description_en,
            image_url, display_order, availability_schedule, is_active
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, true)
        RETURNING *
        "#,
    )
    .bind(tenant_id)
    .bind(payload.unit_id)
    .bind(payload.parent_category_id)
    .bind(&payload.name_pt)
    .bind(&payload.name_en)
    .bind(&payload.description_pt)
    .bind(&payload.description_en)
    .bind(&payload.image_url)
    .bind(payload.display_order.unwrap_or(0))
    .bind(&payload.availability_schedule)
    .fetch_one(pool)
    .await?;

    Ok(category)
}

/// Find categories by tag ID
pub async fn find_by_tag(pool: &PgPool, tenant_id: Uuid, tag_id: Uuid) -> AppResult<Vec<Category>> {
    let categories = sqlx::query_as::<_, Category>(
        r#"
        SELECT c.* FROM categories c
        INNER JOIN category_tags ct ON ct.category_id = c.id
        WHERE c.tenant_id = $1 AND ct.tag_id = $2
        ORDER BY c.display_order ASC, c.name_pt ASC
        "#,
    )
    .bind(tenant_id)
    .bind(tag_id)
    .fetch_all(pool)
    .await?;

    Ok(categories)
}

/// Find categories by tag name
pub async fn find_by_tag_name(
    pool: &PgPool,
    tenant_id: Uuid,
    tag_name: &str,
) -> AppResult<Vec<Category>> {
    let categories = sqlx::query_as::<_, Category>(
        r#"
        SELECT c.* FROM categories c
        INNER JOIN category_tags ct ON ct.category_id = c.id
        INNER JOIN tags t ON t.id = ct.tag_id
        WHERE c.tenant_id = $1 AND t.name = $2 AND t.tenant_id = $1
        ORDER BY c.display_order ASC, c.name_pt ASC
        "#,
    )
    .bind(tenant_id)
    .bind(tag_name)
    .fetch_all(pool)
    .await?;

    Ok(categories)
}

/// Find category by ID
pub async fn find_by_id(pool: &PgPool, id: Uuid) -> AppResult<Option<Category>> {
    let category = sqlx::query_as::<_, Category>(
        r#"
        SELECT * FROM categories WHERE id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;

    Ok(category)
}

/// Find category by ID scoped to tenant
pub async fn find_by_id_and_tenant(
    pool: &PgPool,
    id: Uuid,
    tenant_id: Uuid,
) -> AppResult<Option<Category>> {
    let category = sqlx::query_as::<_, Category>(
        r#"
        SELECT * FROM categories WHERE id = $1 AND tenant_id = $2
        "#,
    )
    .bind(id)
    .bind(tenant_id)
    .fetch_optional(pool)
    .await?;

    Ok(category)
}

/// List all categories for a tenant
pub async fn find_by_tenant(pool: &PgPool, tenant_id: Uuid) -> AppResult<Vec<Category>> {
    let categories = sqlx::query_as::<_, Category>(
        r#"
        SELECT * FROM categories
        WHERE tenant_id = $1
        ORDER BY display_order ASC, name_pt ASC
        "#,
    )
    .bind(tenant_id)
    .fetch_all(pool)
    .await?;

    Ok(categories)
}

/// List active categories for a tenant
pub async fn find_active_by_tenant(pool: &PgPool, tenant_id: Uuid) -> AppResult<Vec<Category>> {
    let categories = sqlx::query_as::<_, Category>(
        r#"
        SELECT * FROM categories
        WHERE tenant_id = $1 AND is_active = true
        ORDER BY display_order ASC, name_pt ASC
        "#,
    )
    .bind(tenant_id)
    .fetch_all(pool)
    .await?;

    Ok(categories)
}

/// List categories for a specific unit (includes tenant-wide categories)
pub async fn find_by_unit(
    pool: &PgPool,
    tenant_id: Uuid,
    unit_id: Uuid,
) -> AppResult<Vec<Category>> {
    let categories = sqlx::query_as::<_, Category>(
        r#"
        SELECT * FROM categories
        WHERE tenant_id = $1 AND (unit_id = $2 OR unit_id IS NULL)
        ORDER BY display_order ASC, name_pt ASC
        "#,
    )
    .bind(tenant_id)
    .bind(unit_id)
    .fetch_all(pool)
    .await?;

    Ok(categories)
}

/// List active categories for a specific unit (includes tenant-wide categories)
pub async fn find_active_by_unit(
    pool: &PgPool,
    tenant_id: Uuid,
    unit_id: Uuid,
) -> AppResult<Vec<Category>> {
    let categories = sqlx::query_as::<_, Category>(
        r#"
        SELECT * FROM categories
        WHERE tenant_id = $1 AND (unit_id = $2 OR unit_id IS NULL) AND is_active = true
        ORDER BY display_order ASC, name_pt ASC
        "#,
    )
    .bind(tenant_id)
    .bind(unit_id)
    .fetch_all(pool)
    .await?;

    Ok(categories)
}

/// List root categories (without parent) for a tenant
pub async fn find_root_categories(pool: &PgPool, tenant_id: Uuid) -> AppResult<Vec<Category>> {
    let categories = sqlx::query_as::<_, Category>(
        r#"
        SELECT * FROM categories
        WHERE tenant_id = $1 AND parent_category_id IS NULL
        ORDER BY display_order ASC, name_pt ASC
        "#,
    )
    .bind(tenant_id)
    .fetch_all(pool)
    .await?;

    Ok(categories)
}

/// List subcategories of a parent category
pub async fn find_by_parent(pool: &PgPool, parent_id: Uuid) -> AppResult<Vec<Category>> {
    let categories = sqlx::query_as::<_, Category>(
        r#"
        SELECT * FROM categories
        WHERE parent_category_id = $1
        ORDER BY display_order ASC, name_pt ASC
        "#,
    )
    .bind(parent_id)
    .fetch_all(pool)
    .await?;

    Ok(categories)
}

/// List active subcategories of a parent category
pub async fn find_active_by_parent(pool: &PgPool, parent_id: Uuid) -> AppResult<Vec<Category>> {
    let categories = sqlx::query_as::<_, Category>(
        r#"
        SELECT * FROM categories
        WHERE parent_category_id = $1 AND is_active = true
        ORDER BY display_order ASC, name_pt ASC
        "#,
    )
    .bind(parent_id)
    .fetch_all(pool)
    .await?;

    Ok(categories)
}

/// Update a category
pub async fn update(
    pool: &PgPool,
    id: Uuid,
    tenant_id: Uuid,
    payload: &UpdateCategoryRequest,
) -> AppResult<Category> {
    let category = sqlx::query_as::<_, Category>(
        r#"
        UPDATE categories SET
            name_pt = COALESCE($3, name_pt),
            name_en = COALESCE($4, name_en),
            description_pt = COALESCE($5, description_pt),
            description_en = COALESCE($6, description_en),
            image_url = COALESCE($7, image_url),
            display_order = COALESCE($8, display_order),
            availability_schedule = COALESCE($9, availability_schedule),
            parent_category_id = COALESCE($10, parent_category_id),
            updated_at = NOW()
        WHERE id = $1 AND tenant_id = $2
        RETURNING *
        "#,
    )
    .bind(id)
    .bind(tenant_id)
    .bind(&payload.name_pt)
    .bind(&payload.name_en)
    .bind(&payload.description_pt)
    .bind(&payload.description_en)
    .bind(&payload.image_url)
    .bind(payload.display_order)
    .bind(&payload.availability_schedule)
    .bind(payload.parent_category_id)
    .fetch_one(pool)
    .await?;

    Ok(category)
}

/// Update category status (active/inactive)
pub async fn update_status(
    pool: &PgPool,
    id: Uuid,
    tenant_id: Uuid,
    is_active: bool,
) -> AppResult<Category> {
    let category = sqlx::query_as::<_, Category>(
        r#"
        UPDATE categories SET
            is_active = $3,
            updated_at = NOW()
        WHERE id = $1 AND tenant_id = $2
        RETURNING *
        "#,
    )
    .bind(id)
    .bind(tenant_id)
    .bind(is_active)
    .fetch_one(pool)
    .await?;

    Ok(category)
}

/// Update display order for multiple categories
pub async fn update_display_orders(
    pool: &PgPool,
    tenant_id: Uuid,
    orders: &[(Uuid, i32)],
) -> AppResult<()> {
    for (id, order) in orders {
        sqlx::query(
            r#"
            UPDATE categories SET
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

/// Delete a category (soft delete via is_active, or hard delete)
pub async fn delete(pool: &PgPool, id: Uuid, tenant_id: Uuid) -> AppResult<()> {
    sqlx::query(
        r#"
        DELETE FROM categories WHERE id = $1 AND tenant_id = $2
        "#,
    )
    .bind(id)
    .bind(tenant_id)
    .execute(pool)
    .await?;

    Ok(())
}

/// Count categories by tenant
pub async fn count_by_tenant(pool: &PgPool, tenant_id: Uuid) -> AppResult<i64> {
    let count: (i64,) = sqlx::query_as(
        r#"
        SELECT COUNT(*) FROM categories WHERE tenant_id = $1
        "#,
    )
    .bind(tenant_id)
    .fetch_one(pool)
    .await?;

    Ok(count.0)
}

/// Count active categories by tenant
pub async fn count_active_by_tenant(pool: &PgPool, tenant_id: Uuid) -> AppResult<i64> {
    let count: (i64,) = sqlx::query_as(
        r#"
        SELECT COUNT(*) FROM categories WHERE tenant_id = $1 AND is_active = true
        "#,
    )
    .bind(tenant_id)
    .fetch_one(pool)
    .await?;

    Ok(count.0)
}

/// Check if category has menu items
pub async fn has_menu_items(pool: &PgPool, id: Uuid) -> AppResult<bool> {
    let count: (i64,) = sqlx::query_as(
        r#"
        SELECT COUNT(*) FROM menu_items WHERE category_id = $1
        "#,
    )
    .bind(id)
    .fetch_one(pool)
    .await?;

    Ok(count.0 > 0)
}

/// Check if category has subcategories
pub async fn has_subcategories(pool: &PgPool, id: Uuid) -> AppResult<bool> {
    let count: (i64,) = sqlx::query_as(
        r#"
        SELECT COUNT(*) FROM categories WHERE parent_category_id = $1
        "#,
    )
    .bind(id)
    .fetch_one(pool)
    .await?;

    Ok(count.0 > 0)
}
