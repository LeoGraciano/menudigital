//! Tag Repository
//!
//! Database operations for tags and tag relationships.

use sqlx::PgPool;
use uuid::Uuid;

use crate::server::error::AppResult;
use crate::server::models::tag::{CategoryTag, CreateTagRequest, MenuItemTag, Tag};

// ============================================================================
// Tag CRUD
// ============================================================================

/// Create a new tag
pub async fn create(pool: &PgPool, tenant_id: Uuid, payload: &CreateTagRequest) -> AppResult<Tag> {
    let tag = sqlx::query_as::<_, Tag>(
        r#"
        INSERT INTO tags (tenant_id, name, display_name_pt, display_name_en, color, icon, is_active)
        VALUES ($1, $2, $3, $4, $5, $6, true)
        RETURNING *
        "#,
    )
    .bind(tenant_id)
    .bind(&payload.name)
    .bind(&payload.display_name_pt)
    .bind(&payload.display_name_en)
    .bind(&payload.color)
    .bind(&payload.icon)
    .fetch_one(pool)
    .await?;

    Ok(tag)
}

/// Find tag by ID
pub async fn find_by_id(pool: &PgPool, id: Uuid) -> AppResult<Option<Tag>> {
    let tag = sqlx::query_as::<_, Tag>(r#"SELECT * FROM tags WHERE id = $1"#)
        .bind(id)
        .fetch_optional(pool)
        .await?;

    Ok(tag)
}

/// Find tag by ID scoped to tenant
pub async fn find_by_id_and_tenant(
    pool: &PgPool,
    id: Uuid,
    tenant_id: Uuid,
) -> AppResult<Option<Tag>> {
    let tag = sqlx::query_as::<_, Tag>(r#"SELECT * FROM tags WHERE id = $1 AND tenant_id = $2"#)
        .bind(id)
        .bind(tenant_id)
        .fetch_optional(pool)
        .await?;

    Ok(tag)
}

/// Find tag by name scoped to tenant
pub async fn find_by_name_and_tenant(
    pool: &PgPool,
    name: &str,
    tenant_id: Uuid,
) -> AppResult<Option<Tag>> {
    let tag = sqlx::query_as::<_, Tag>(r#"SELECT * FROM tags WHERE name = $1 AND tenant_id = $2"#)
        .bind(name)
        .bind(tenant_id)
        .fetch_optional(pool)
        .await?;

    Ok(tag)
}

/// List all tags for a tenant
pub async fn find_by_tenant(pool: &PgPool, tenant_id: Uuid) -> AppResult<Vec<Tag>> {
    let tags = sqlx::query_as::<_, Tag>(
        r#"
        SELECT * FROM tags
        WHERE tenant_id = $1
        ORDER BY display_name_pt ASC
        "#,
    )
    .bind(tenant_id)
    .fetch_all(pool)
    .await?;

    Ok(tags)
}

/// List active tags for a tenant
pub async fn find_active_by_tenant(pool: &PgPool, tenant_id: Uuid) -> AppResult<Vec<Tag>> {
    let tags = sqlx::query_as::<_, Tag>(
        r#"
        SELECT * FROM tags
        WHERE tenant_id = $1 AND is_active = true
        ORDER BY display_name_pt ASC
        "#,
    )
    .bind(tenant_id)
    .fetch_all(pool)
    .await?;

    Ok(tags)
}

/// Update a tag
pub async fn update(
    pool: &PgPool,
    id: Uuid,
    tenant_id: Uuid,
    display_name_pt: Option<&str>,
    display_name_en: Option<&str>,
    color: Option<&str>,
    icon: Option<&str>,
) -> AppResult<Tag> {
    let tag = sqlx::query_as::<_, Tag>(
        r#"
        UPDATE tags SET
            display_name_pt = COALESCE($3, display_name_pt),
            display_name_en = COALESCE($4, display_name_en),
            color = COALESCE($5, color),
            icon = COALESCE($6, icon),
            updated_at = NOW()
        WHERE id = $1 AND tenant_id = $2
        RETURNING *
        "#,
    )
    .bind(id)
    .bind(tenant_id)
    .bind(display_name_pt)
    .bind(display_name_en)
    .bind(color)
    .bind(icon)
    .fetch_one(pool)
    .await?;

    Ok(tag)
}

/// Update tag status
pub async fn update_status(
    pool: &PgPool,
    id: Uuid,
    tenant_id: Uuid,
    is_active: bool,
) -> AppResult<Tag> {
    let tag = sqlx::query_as::<_, Tag>(
        r#"
        UPDATE tags SET is_active = $3, updated_at = NOW()
        WHERE id = $1 AND tenant_id = $2
        RETURNING *
        "#,
    )
    .bind(id)
    .bind(tenant_id)
    .bind(is_active)
    .fetch_one(pool)
    .await?;

    Ok(tag)
}

/// Delete a tag
pub async fn delete(pool: &PgPool, id: Uuid, tenant_id: Uuid) -> AppResult<()> {
    sqlx::query(r#"DELETE FROM tags WHERE id = $1 AND tenant_id = $2"#)
        .bind(id)
        .bind(tenant_id)
        .execute(pool)
        .await?;

    Ok(())
}

// ============================================================================
// Category Tags
// ============================================================================

/// Add tag to category
pub async fn add_tag_to_category(
    pool: &PgPool,
    category_id: Uuid,
    tag_id: Uuid,
) -> AppResult<CategoryTag> {
    let ct = sqlx::query_as::<_, CategoryTag>(
        r#"
        INSERT INTO category_tags (category_id, tag_id)
        VALUES ($1, $2)
        ON CONFLICT (category_id, tag_id) DO NOTHING
        RETURNING *
        "#,
    )
    .bind(category_id)
    .bind(tag_id)
    .fetch_one(pool)
    .await?;

    Ok(ct)
}

/// Remove tag from category
pub async fn remove_tag_from_category(
    pool: &PgPool,
    category_id: Uuid,
    tag_id: Uuid,
) -> AppResult<()> {
    sqlx::query(r#"DELETE FROM category_tags WHERE category_id = $1 AND tag_id = $2"#)
        .bind(category_id)
        .bind(tag_id)
        .execute(pool)
        .await?;

    Ok(())
}

/// Remove all tags from category
pub async fn remove_all_tags_from_category(pool: &PgPool, category_id: Uuid) -> AppResult<()> {
    sqlx::query(r#"DELETE FROM category_tags WHERE category_id = $1"#)
        .bind(category_id)
        .execute(pool)
        .await?;

    Ok(())
}

/// Get tags for a category
pub async fn find_tags_by_category(pool: &PgPool, category_id: Uuid) -> AppResult<Vec<Tag>> {
    let tags = sqlx::query_as::<_, Tag>(
        r#"
        SELECT t.* FROM tags t
        INNER JOIN category_tags ct ON ct.tag_id = t.id
        WHERE ct.category_id = $1 AND t.is_active = true
        ORDER BY t.display_name_pt ASC
        "#,
    )
    .bind(category_id)
    .fetch_all(pool)
    .await?;

    Ok(tags)
}

/// Get categories by tag
pub async fn find_categories_by_tag(pool: &PgPool, tag_id: Uuid) -> AppResult<Vec<Uuid>> {
    let ids: Vec<(Uuid,)> =
        sqlx::query_as(r#"SELECT category_id FROM category_tags WHERE tag_id = $1"#)
            .bind(tag_id)
            .fetch_all(pool)
            .await?;

    Ok(ids.into_iter().map(|(id,)| id).collect())
}

// ============================================================================
// Menu Item Tags
// ============================================================================

/// Add tag to menu item
pub async fn add_tag_to_menu_item(
    pool: &PgPool,
    menu_item_id: Uuid,
    tag_id: Uuid,
) -> AppResult<MenuItemTag> {
    let mit = sqlx::query_as::<_, MenuItemTag>(
        r#"
        INSERT INTO menu_item_tags (menu_item_id, tag_id)
        VALUES ($1, $2)
        ON CONFLICT (menu_item_id, tag_id) DO NOTHING
        RETURNING *
        "#,
    )
    .bind(menu_item_id)
    .bind(tag_id)
    .fetch_one(pool)
    .await?;

    Ok(mit)
}

/// Remove tag from menu item
pub async fn remove_tag_from_menu_item(
    pool: &PgPool,
    menu_item_id: Uuid,
    tag_id: Uuid,
) -> AppResult<()> {
    sqlx::query(r#"DELETE FROM menu_item_tags WHERE menu_item_id = $1 AND tag_id = $2"#)
        .bind(menu_item_id)
        .bind(tag_id)
        .execute(pool)
        .await?;

    Ok(())
}

/// Remove all tags from menu item
pub async fn remove_all_tags_from_menu_item(pool: &PgPool, menu_item_id: Uuid) -> AppResult<()> {
    sqlx::query(r#"DELETE FROM menu_item_tags WHERE menu_item_id = $1"#)
        .bind(menu_item_id)
        .execute(pool)
        .await?;

    Ok(())
}

/// Get tags for a menu item
pub async fn find_tags_by_menu_item(pool: &PgPool, menu_item_id: Uuid) -> AppResult<Vec<Tag>> {
    let tags = sqlx::query_as::<_, Tag>(
        r#"
        SELECT t.* FROM tags t
        INNER JOIN menu_item_tags mit ON mit.tag_id = t.id
        WHERE mit.menu_item_id = $1 AND t.is_active = true
        ORDER BY t.display_name_pt ASC
        "#,
    )
    .bind(menu_item_id)
    .fetch_all(pool)
    .await?;

    Ok(tags)
}

/// Get menu items by tag
pub async fn find_menu_items_by_tag(pool: &PgPool, tag_id: Uuid) -> AppResult<Vec<Uuid>> {
    let ids: Vec<(Uuid,)> =
        sqlx::query_as(r#"SELECT menu_item_id FROM menu_item_tags WHERE tag_id = $1"#)
            .bind(tag_id)
            .fetch_all(pool)
            .await?;

    Ok(ids.into_iter().map(|(id,)| id).collect())
}

// ============================================================================
// Bulk Operations
// ============================================================================

/// Set tags for a category (replaces existing)
pub async fn set_category_tags(
    pool: &PgPool,
    category_id: Uuid,
    tag_ids: &[Uuid],
) -> AppResult<()> {
    // Remove existing
    remove_all_tags_from_category(pool, category_id).await?;

    // Add new
    for tag_id in tag_ids {
        // Using query instead of query_as to handle ON CONFLICT DO NOTHING case
        sqlx::query(
            r#"
            INSERT INTO category_tags (category_id, tag_id)
            VALUES ($1, $2)
            ON CONFLICT (category_id, tag_id) DO NOTHING
            "#,
        )
        .bind(category_id)
        .bind(tag_id)
        .execute(pool)
        .await?;
    }

    Ok(())
}

/// Set tags for a menu item (replaces existing)
pub async fn set_menu_item_tags(
    pool: &PgPool,
    menu_item_id: Uuid,
    tag_ids: &[Uuid],
) -> AppResult<()> {
    // Remove existing
    remove_all_tags_from_menu_item(pool, menu_item_id).await?;

    // Add new
    for tag_id in tag_ids {
        sqlx::query(
            r#"
            INSERT INTO menu_item_tags (menu_item_id, tag_id)
            VALUES ($1, $2)
            ON CONFLICT (menu_item_id, tag_id) DO NOTHING
            "#,
        )
        .bind(menu_item_id)
        .bind(tag_id)
        .execute(pool)
        .await?;
    }

    Ok(())
}

/// Count usage of a tag
pub async fn count_tag_usage(pool: &PgPool, tag_id: Uuid) -> AppResult<(i64, i64)> {
    let category_count: (i64,) =
        sqlx::query_as(r#"SELECT COUNT(*) FROM category_tags WHERE tag_id = $1"#)
            .bind(tag_id)
            .fetch_one(pool)
            .await?;

    let menu_item_count: (i64,) =
        sqlx::query_as(r#"SELECT COUNT(*) FROM menu_item_tags WHERE tag_id = $1"#)
            .bind(tag_id)
            .fetch_one(pool)
            .await?;

    Ok((category_count.0, menu_item_count.0))
}
