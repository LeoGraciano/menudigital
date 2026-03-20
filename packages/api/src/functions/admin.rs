//! Admin Server Functions
//!
//! Server functions for administrative operations:
//! - Category management (CRUD)
//! - Menu item management (CRUD)

use dioxus::prelude::*;

#[cfg(feature = "server")]
use crate::middleware::auth::extract_auth;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

// ============================================================================
// Category Types
// ============================================================================

/// Category data for admin listing
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AdminCategory {
    pub id: String,
    pub name_pt: String,
    pub name_en: Option<String>,
    pub description_pt: Option<String>,
    pub description_en: Option<String>,
    pub image_url: Option<String>,
    pub display_order: i32,
    pub is_active: bool,
    pub parent_category_id: Option<String>,
    pub parent_category_name: Option<String>,
    pub items_count: i32,
    pub created_at: String,
}

/// Request to create a category
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateCategoryInput {
    pub name_pt: String,
    pub name_en: Option<String>,
    pub description_pt: Option<String>,
    pub description_en: Option<String>,
    pub image_url: Option<String>,
    pub display_order: Option<i32>,
    pub parent_category_id: Option<String>,
}

/// Request to update a category
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateCategoryInput {
    pub id: String,
    pub name_pt: Option<String>,
    pub name_en: Option<String>,
    pub description_pt: Option<String>,
    pub description_en: Option<String>,
    pub image_url: Option<String>,
    pub display_order: Option<i32>,
    pub parent_category_id: Option<String>,
    pub is_active: Option<bool>,
}

// ============================================================================
// Menu Item Types
// ============================================================================

/// Menu item data for admin listing
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AdminMenuItem {
    pub id: String,
    pub name_pt: String,
    pub name_en: Option<String>,
    pub description_pt: Option<String>,
    pub description_en: Option<String>,
    pub short_description_pt: Option<String>,
    pub short_description_en: Option<String>,
    pub price: Decimal,
    pub promotional_price: Option<Decimal>,
    pub image_url: Option<String>,
    pub category_id: String,
    pub category_name: Option<String>,
    pub display_order: i32,
    pub is_available: bool,
    pub is_featured: bool,
    pub prep_time_minutes: Option<i32>,
    pub calories: Option<i32>,
    pub destination: String,
    pub created_at: String,
}

/// Request to create a menu item
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateMenuItemInput {
    pub name_pt: String,
    pub name_en: Option<String>,
    pub description_pt: Option<String>,
    pub description_en: Option<String>,
    pub short_description_pt: Option<String>,
    pub short_description_en: Option<String>,
    pub price: Decimal,
    pub promotional_price: Option<Decimal>,
    pub image_url: Option<String>,
    pub category_id: String,
    pub display_order: Option<i32>,
    pub prep_time_minutes: Option<i32>,
    pub calories: Option<i32>,
    pub destination: Option<String>,
}

/// Request to update a menu item
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateMenuItemInput {
    pub id: String,
    pub name_pt: Option<String>,
    pub name_en: Option<String>,
    pub description_pt: Option<String>,
    pub description_en: Option<String>,
    pub short_description_pt: Option<String>,
    pub short_description_en: Option<String>,
    pub price: Option<Decimal>,
    pub promotional_price: Option<Decimal>,
    pub image_url: Option<String>,
    pub category_id: Option<String>,
    pub display_order: Option<i32>,
    pub prep_time_minutes: Option<i32>,
    pub calories: Option<i32>,
    pub is_available: Option<bool>,
    pub is_featured: Option<bool>,
    pub destination: Option<String>,
}

// ============================================================================
// Category Server Functions
// ============================================================================

/// List all categories for admin
#[server]
pub async fn get_admin_categories(
    unit_id: String,
) -> Result<Vec<AdminCategory>, ServerFnError> {
    use uuid::Uuid;

    use crate::db::get_pool;
    use crate::models::category::Category;
    use crate::repositories::unit_repository;

    // Validate authentication
    let auth = extract_auth().await?;

    // Require admin role
    if !auth.is_admin() {
        return Err(ServerFnError::new("Permissão insuficiente"));
    }

    let unit_uuid =
        Uuid::parse_str(&unit_id).map_err(|_| ServerFnError::new("ID de unidade inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Get unit with tenant validation
    let unit = unit_repository::find_by_id(pool, unit_uuid, auth.require_tenant()?)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao buscar unidade: {}", e)))?
        .ok_or_else(|| ServerFnError::new("Unidade não encontrada"))?;

    // Get all categories for tenant (including inactive)
    let categories = sqlx::query_as::<_, Category>(
        r#"
        SELECT * FROM categories
        WHERE tenant_id = $1
        ORDER BY display_order ASC NULLS LAST, name_pt ASC
        "#,
    )
    .bind(unit.tenant_id)
    .fetch_all(pool)
    .await
    .map_err(|e| ServerFnError::new(format!("Erro ao buscar categorias: {}", e)))?;

    let mut result = Vec::new();

    for cat in categories {
        // Get parent category name if exists
        let parent_name = if let Some(parent_id) = cat.parent_category_id {
            sqlx::query_scalar::<_, String>("SELECT name_pt FROM categories WHERE id = $1")
                .bind(parent_id)
                .fetch_optional(pool)
                .await
                .ok()
                .flatten()
        } else {
            None
        };

        // Count menu items in this category
        let items_count =
            sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM menu_items WHERE category_id = $1")
                .bind(cat.id)
                .fetch_one(pool)
                .await
                .unwrap_or(0) as i32;

        result.push(AdminCategory {
            id: cat.id.to_string(),
            name_pt: cat.name_pt,
            name_en: cat.name_en,
            description_pt: cat.description_pt,
            description_en: cat.description_en,
            image_url: cat.image_url,
            display_order: cat.display_order.unwrap_or(0),
            is_active: cat.is_active,
            parent_category_id: cat.parent_category_id.map(|id| id.to_string()),
            parent_category_name: parent_name,
            items_count,
            created_at: cat.created_at.map(|d| d.to_rfc3339()).unwrap_or_default(),
        });
    }

    Ok(result)
}

/// Create a new category
#[server]
pub async fn create_category(
    unit_id: String,
    input: CreateCategoryInput,
) -> Result<AdminCategory, ServerFnError> {
    use uuid::Uuid;

    use crate::db::get_pool;
    use crate::repositories::unit_repository;

    // Validate authentication
    let auth = extract_auth().await?;

    // Require admin role
    if !auth.is_admin() {
        return Err(ServerFnError::new("Permissão insuficiente"));
    }

    let unit_uuid =
        Uuid::parse_str(&unit_id).map_err(|_| ServerFnError::new("ID de unidade inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Get unit with tenant validation
    let unit = unit_repository::find_by_id(pool, unit_uuid, auth.require_tenant()?)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao buscar unidade: {}", e)))?
        .ok_or_else(|| ServerFnError::new("Unidade não encontrada"))?;

    let parent_id = input
        .parent_category_id
        .as_ref()
        .and_then(|id| Uuid::parse_str(id).ok());

    // Create category
    let category = sqlx::query_as::<_, (Uuid, chrono::DateTime<chrono::Utc>)>(
        r#"
        INSERT INTO categories (
            tenant_id, unit_id, name_pt, name_en,
            description_pt, description_en, image_url,
            display_order, parent_category_id, is_active
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, true)
        RETURNING id, created_at
        "#,
    )
    .bind(unit.tenant_id)
    .bind(unit_uuid)
    .bind(&input.name_pt)
    .bind(&input.name_en)
    .bind(&input.description_pt)
    .bind(&input.description_en)
    .bind(&input.image_url)
    .bind(input.display_order.unwrap_or(0))
    .bind(parent_id)
    .fetch_one(pool)
    .await
    .map_err(|e| ServerFnError::new(format!("Erro ao criar categoria: {}", e)))?;

    // Get parent name if exists
    let parent_name = if let Some(pid) = parent_id {
        sqlx::query_scalar::<_, String>("SELECT name_pt FROM categories WHERE id = $1")
            .bind(pid)
            .fetch_optional(pool)
            .await
            .ok()
            .flatten()
    } else {
        None
    };

    Ok(AdminCategory {
        id: category.0.to_string(),
        name_pt: input.name_pt,
        name_en: input.name_en,
        description_pt: input.description_pt,
        description_en: input.description_en,
        image_url: input.image_url,
        display_order: input.display_order.unwrap_or(0),
        is_active: true,
        parent_category_id: input.parent_category_id,
        parent_category_name: parent_name,
        items_count: 0,
        created_at: category.1.to_rfc3339(),
    })
}

/// Update an existing category
#[server]
pub async fn update_category(
    input: UpdateCategoryInput,
) -> Result<AdminCategory, ServerFnError> {
    use uuid::Uuid;

    use crate::db::get_pool;
    use crate::models::category::Category;

    // Validate authentication
    let auth = extract_auth().await?;

    // Require admin role
    if !auth.is_admin() {
        return Err(ServerFnError::new("Permissão insuficiente"));
    }

    let category_uuid =
        Uuid::parse_str(&input.id).map_err(|_| ServerFnError::new("ID de categoria inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Get current category with tenant validation
    let current =
        sqlx::query_as::<_, Category>("SELECT * FROM categories WHERE id = $1 AND tenant_id = $2")
            .bind(category_uuid)
            .bind(auth.require_tenant()?)
            .fetch_optional(pool)
            .await
            .map_err(|e| ServerFnError::new(format!("Erro ao buscar categoria: {}", e)))?
            .ok_or_else(|| ServerFnError::new("Categoria não encontrada"))?;

    let parent_id = input
        .parent_category_id
        .as_ref()
        .and_then(|id| Uuid::parse_str(id).ok())
        .or(current.parent_category_id);

    // Update category
    sqlx::query(
        r#"
        UPDATE categories SET
            name_pt = COALESCE($2, name_pt),
            name_en = COALESCE($3, name_en),
            description_pt = COALESCE($4, description_pt),
            description_en = COALESCE($5, description_en),
            image_url = COALESCE($6, image_url),
            display_order = COALESCE($7, display_order),
            parent_category_id = $8,
            is_active = COALESCE($9, is_active),
            updated_at = NOW()
        WHERE id = $1
        "#,
    )
    .bind(category_uuid)
    .bind(&input.name_pt)
    .bind(&input.name_en)
    .bind(&input.description_pt)
    .bind(&input.description_en)
    .bind(&input.image_url)
    .bind(input.display_order)
    .bind(parent_id)
    .bind(input.is_active)
    .execute(pool)
    .await
    .map_err(|e| ServerFnError::new(format!("Erro ao atualizar categoria: {}", e)))?;

    // Get parent name if exists
    let parent_name = if let Some(pid) = parent_id {
        sqlx::query_scalar::<_, String>("SELECT name_pt FROM categories WHERE id = $1")
            .bind(pid)
            .fetch_optional(pool)
            .await
            .ok()
            .flatten()
    } else {
        None
    };

    // Count items
    let items_count =
        sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM menu_items WHERE category_id = $1")
            .bind(category_uuid)
            .fetch_one(pool)
            .await
            .unwrap_or(0) as i32;

    Ok(AdminCategory {
        id: input.id,
        name_pt: input.name_pt.unwrap_or(current.name_pt),
        name_en: input.name_en.or(current.name_en),
        description_pt: input.description_pt.or(current.description_pt),
        description_en: input.description_en.or(current.description_en),
        image_url: input.image_url.or(current.image_url),
        display_order: input
            .display_order
            .unwrap_or(current.display_order.unwrap_or(0)),
        is_active: input.is_active.unwrap_or(current.is_active),
        parent_category_id: parent_id.map(|id| id.to_string()),
        parent_category_name: parent_name,
        items_count,
        created_at: current
            .created_at
            .map(|d| d.to_rfc3339())
            .unwrap_or_default(),
    })
}

/// Delete a category
#[server]
pub async fn delete_category(
    category_id: String,
) -> Result<(), ServerFnError> {
    use uuid::Uuid;

    use crate::db::get_pool;

    // Validate authentication
    let auth = extract_auth().await?;

    // Require admin role
    if !auth.is_admin() {
        return Err(ServerFnError::new("Permissão insuficiente"));
    }

    let category_uuid = Uuid::parse_str(&category_id)
        .map_err(|_| ServerFnError::new("ID de categoria inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Verify category belongs to tenant
    let category_exists = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM categories WHERE id = $1 AND tenant_id = $2)",
    )
    .bind(category_uuid)
    .bind(auth.require_tenant()?)
    .fetch_one(pool)
    .await
    .unwrap_or(false);

    if !category_exists {
        return Err(ServerFnError::new("Categoria não encontrada"));
    }

    // Check if category has menu items
    let has_items =
        sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM menu_items WHERE category_id = $1")
            .bind(category_uuid)
            .fetch_one(pool)
            .await
            .unwrap_or(0)
            > 0;

    if has_items {
        return Err(ServerFnError::new(
            "Não é possível excluir categoria com itens. Remova os itens primeiro.",
        ));
    }

    // Check if category has subcategories
    let has_children = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM categories WHERE parent_category_id = $1",
    )
    .bind(category_uuid)
    .fetch_one(pool)
    .await
    .unwrap_or(0)
        > 0;

    if has_children {
        return Err(ServerFnError::new(
            "Não é possível excluir categoria com subcategorias.",
        ));
    }

    // Delete category
    sqlx::query("DELETE FROM categories WHERE id = $1")
        .bind(category_uuid)
        .execute(pool)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao excluir categoria: {}", e)))?;

    Ok(())
}

/// Toggle category active status
#[server]
pub async fn toggle_category_status(
    category_id: String,
) -> Result<bool, ServerFnError> {
    use uuid::Uuid;

    use crate::db::get_pool;

    // Validate authentication
    let auth = extract_auth().await?;

    // Require admin role
    if !auth.is_admin() {
        return Err(ServerFnError::new("Permissão insuficiente"));
    }

    let category_uuid = Uuid::parse_str(&category_id)
        .map_err(|_| ServerFnError::new("ID de categoria inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Toggle and return new status (with tenant validation)
    let new_status = sqlx::query_scalar::<_, bool>(
        r#"
        UPDATE categories
        SET is_active = NOT is_active, updated_at = NOW()
        WHERE id = $1 AND tenant_id = $2
        RETURNING is_active
        "#,
    )
    .bind(category_uuid)
    .bind(auth.require_tenant()?)
    .fetch_one(pool)
    .await
    .map_err(|e| ServerFnError::new(format!("Erro ao alterar status: {}", e)))?;

    Ok(new_status)
}

// ============================================================================
// Menu Item Server Functions
// ============================================================================

/// List all menu items for admin
#[server]
pub async fn get_admin_menu_items(
    unit_id: String,
    category_id: Option<String>,
) -> Result<Vec<AdminMenuItem>, ServerFnError> {
    use uuid::Uuid;

    use crate::db::get_pool;
    use crate::models::menu_item::MenuItem;
    use crate::repositories::unit_repository;

    // Validate authentication
    let auth = extract_auth().await?;

    // Require admin role
    if !auth.is_admin() {
        return Err(ServerFnError::new("Permissão insuficiente"));
    }

    let unit_uuid =
        Uuid::parse_str(&unit_id).map_err(|_| ServerFnError::new("ID de unidade inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Get unit with tenant validation
    let unit = unit_repository::find_by_id(pool, unit_uuid, auth.require_tenant()?)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao buscar unidade: {}", e)))?
        .ok_or_else(|| ServerFnError::new("Unidade não encontrada"))?;

    let category_uuid = category_id.as_ref().and_then(|id| Uuid::parse_str(id).ok());

    // Get items using existing model
    let items = if let Some(cat_id) = category_uuid {
        sqlx::query_as::<_, MenuItem>(
            r#"
            SELECT * FROM menu_items
            WHERE tenant_id = $1 AND category_id = $2
            ORDER BY display_order ASC NULLS LAST, name_pt ASC
            "#,
        )
        .bind(unit.tenant_id)
        .bind(cat_id)
        .fetch_all(pool)
        .await
    } else {
        sqlx::query_as::<_, MenuItem>(
            r#"
            SELECT * FROM menu_items
            WHERE tenant_id = $1
            ORDER BY display_order ASC NULLS LAST, name_pt ASC
            "#,
        )
        .bind(unit.tenant_id)
        .fetch_all(pool)
        .await
    }
    .map_err(|e| ServerFnError::new(format!("Erro ao buscar itens: {}", e)))?;

    let mut result = Vec::new();

    for item in items {
        // Get category name
        let category_name =
            sqlx::query_scalar::<_, String>("SELECT name_pt FROM categories WHERE id = $1")
                .bind(item.category_id)
                .fetch_optional(pool)
                .await
                .ok()
                .flatten();

        result.push(AdminMenuItem {
            id: item.id.to_string(),
            name_pt: item.name_pt,
            name_en: item.name_en,
            description_pt: item.description_pt,
            description_en: item.description_en,
            short_description_pt: item.short_description_pt,
            short_description_en: item.short_description_en,
            price: item.price,
            promotional_price: item.promotional_price,
            image_url: item.image_url,
            category_id: item.category_id.to_string(),
            category_name,
            display_order: item.display_order.unwrap_or(0),
            is_available: item.is_available,
            is_featured: item.is_featured,
            prep_time_minutes: item.prep_time_minutes,
            calories: item.calories,
            destination: item.destination,
            created_at: item.created_at.map(|d| d.to_rfc3339()).unwrap_or_default(),
        });
    }

    Ok(result)
}

/// Create a new menu item
#[server]
pub async fn create_menu_item(
    unit_id: String,
    input: CreateMenuItemInput,
) -> Result<AdminMenuItem, ServerFnError> {
    use uuid::Uuid;

    use crate::db::get_pool;
    use crate::repositories::unit_repository;

    // Validate authentication
    let auth = extract_auth().await?;

    // Require admin role
    if !auth.is_admin() {
        return Err(ServerFnError::new("Permissão insuficiente"));
    }

    let unit_uuid =
        Uuid::parse_str(&unit_id).map_err(|_| ServerFnError::new("ID de unidade inválido"))?;

    let category_uuid = Uuid::parse_str(&input.category_id)
        .map_err(|_| ServerFnError::new("ID de categoria inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Get unit with tenant validation
    let unit = unit_repository::find_by_id(pool, unit_uuid, auth.require_tenant()?)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao buscar unidade: {}", e)))?
        .ok_or_else(|| ServerFnError::new("Unidade não encontrada"))?;

    let destination = input.destination.as_deref().unwrap_or("kitchen");

    // Create menu item
    let item = sqlx::query_as::<_, (Uuid, chrono::DateTime<chrono::Utc>)>(
        r#"
        INSERT INTO menu_items (
            tenant_id, category_id,
            name_pt, name_en, description_pt, description_en,
            short_description_pt, short_description_en,
            price, promotional_price, image_url, display_order,
            prep_time_minutes, calories, destination,
            is_available, is_featured
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, true, false)
        RETURNING id, created_at
        "#,
    )
    .bind(unit.tenant_id)
    .bind(category_uuid)
    .bind(&input.name_pt)
    .bind(&input.name_en)
    .bind(&input.description_pt)
    .bind(&input.description_en)
    .bind(&input.short_description_pt)
    .bind(&input.short_description_en)
    .bind(input.price)
    .bind(input.promotional_price)
    .bind(&input.image_url)
    .bind(input.display_order.unwrap_or(0))
    .bind(input.prep_time_minutes)
    .bind(input.calories)
    .bind(destination)
    .fetch_one(pool)
    .await
    .map_err(|e| ServerFnError::new(format!("Erro ao criar item: {}", e)))?;

    // Get category name
    let category_name =
        sqlx::query_scalar::<_, String>("SELECT name_pt FROM categories WHERE id = $1")
            .bind(category_uuid)
            .fetch_optional(pool)
            .await
            .ok()
            .flatten();

    Ok(AdminMenuItem {
        id: item.0.to_string(),
        name_pt: input.name_pt,
        name_en: input.name_en,
        description_pt: input.description_pt,
        description_en: input.description_en,
        short_description_pt: input.short_description_pt,
        short_description_en: input.short_description_en,
        price: input.price,
        promotional_price: input.promotional_price,
        image_url: input.image_url,
        category_id: input.category_id,
        category_name,
        display_order: input.display_order.unwrap_or(0),
        is_available: true,
        is_featured: false,
        prep_time_minutes: input.prep_time_minutes,
        calories: input.calories,
        destination: destination.to_string(),
        created_at: item.1.to_rfc3339(),
    })
}

/// Update an existing menu item
#[server]
pub async fn update_menu_item(
    input: UpdateMenuItemInput,
) -> Result<AdminMenuItem, ServerFnError> {
    use uuid::Uuid;

    use crate::db::get_pool;
    use crate::models::menu_item::MenuItem;

    // Validate authentication
    let auth = extract_auth().await?;

    // Require admin role
    if !auth.is_admin() {
        return Err(ServerFnError::new("Permissão insuficiente"));
    }

    let item_uuid =
        Uuid::parse_str(&input.id).map_err(|_| ServerFnError::new("ID de item inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Get current item with tenant validation
    let current =
        sqlx::query_as::<_, MenuItem>("SELECT * FROM menu_items WHERE id = $1 AND tenant_id = $2")
            .bind(item_uuid)
            .bind(auth.require_tenant()?)
            .fetch_optional(pool)
            .await
            .map_err(|e| ServerFnError::new(format!("Erro ao buscar item: {}", e)))?
            .ok_or_else(|| ServerFnError::new("Item não encontrado"))?;

    let category_uuid = input
        .category_id
        .as_ref()
        .and_then(|id| Uuid::parse_str(id).ok())
        .unwrap_or(current.category_id);

    // Update item
    sqlx::query(
        r#"
        UPDATE menu_items SET
            name_pt = COALESCE($2, name_pt),
            name_en = COALESCE($3, name_en),
            description_pt = COALESCE($4, description_pt),
            description_en = COALESCE($5, description_en),
            short_description_pt = COALESCE($6, short_description_pt),
            short_description_en = COALESCE($7, short_description_en),
            price = COALESCE($8, price),
            promotional_price = COALESCE($9, promotional_price),
            image_url = COALESCE($10, image_url),
            category_id = $11,
            display_order = COALESCE($12, display_order),
            prep_time_minutes = COALESCE($13, prep_time_minutes),
            calories = COALESCE($14, calories),
            is_available = COALESCE($15, is_available),
            is_featured = COALESCE($16, is_featured),
            destination = COALESCE($17, destination),
            updated_at = NOW()
        WHERE id = $1
        "#,
    )
    .bind(item_uuid)
    .bind(&input.name_pt)
    .bind(&input.name_en)
    .bind(&input.description_pt)
    .bind(&input.description_en)
    .bind(&input.short_description_pt)
    .bind(&input.short_description_en)
    .bind(input.price)
    .bind(input.promotional_price)
    .bind(&input.image_url)
    .bind(category_uuid)
    .bind(input.display_order)
    .bind(input.prep_time_minutes)
    .bind(input.calories)
    .bind(input.is_available)
    .bind(input.is_featured)
    .bind(&input.destination)
    .execute(pool)
    .await
    .map_err(|e| ServerFnError::new(format!("Erro ao atualizar item: {}", e)))?;

    // Get category name
    let category_name =
        sqlx::query_scalar::<_, String>("SELECT name_pt FROM categories WHERE id = $1")
            .bind(category_uuid)
            .fetch_optional(pool)
            .await
            .ok()
            .flatten();

    Ok(AdminMenuItem {
        id: input.id,
        name_pt: input.name_pt.unwrap_or(current.name_pt),
        name_en: input.name_en.or(current.name_en),
        description_pt: input.description_pt.or(current.description_pt),
        description_en: input.description_en.or(current.description_en),
        short_description_pt: input.short_description_pt.or(current.short_description_pt),
        short_description_en: input.short_description_en.or(current.short_description_en),
        price: input.price.unwrap_or(current.price),
        promotional_price: input.promotional_price.or(current.promotional_price),
        image_url: input.image_url.or(current.image_url),
        category_id: category_uuid.to_string(),
        category_name,
        display_order: input
            .display_order
            .unwrap_or(current.display_order.unwrap_or(0)),
        is_available: input.is_available.unwrap_or(current.is_available),
        is_featured: input.is_featured.unwrap_or(current.is_featured),
        prep_time_minutes: input.prep_time_minutes.or(current.prep_time_minutes),
        calories: input.calories.or(current.calories),
        destination: input.destination.unwrap_or(current.destination),
        created_at: current
            .created_at
            .map(|d| d.to_rfc3339())
            .unwrap_or_default(),
    })
}

/// Delete a menu item
#[server]
pub async fn delete_menu_item(item_id: String) -> Result<(), ServerFnError> {
    use uuid::Uuid;

    use crate::db::get_pool;

    // Validate authentication
    let auth = extract_auth().await?;

    // Require admin role
    if !auth.is_admin() {
        return Err(ServerFnError::new("Permissão insuficiente"));
    }

    let item_uuid =
        Uuid::parse_str(&item_id).map_err(|_| ServerFnError::new("ID de item inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Verify item belongs to tenant
    let item_exists = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM menu_items WHERE id = $1 AND tenant_id = $2)",
    )
    .bind(item_uuid)
    .bind(auth.require_tenant()?)
    .fetch_one(pool)
    .await
    .unwrap_or(false);

    if !item_exists {
        return Err(ServerFnError::new("Item não encontrado"));
    }

    // Check if item has been used in orders
    let in_orders =
        sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM order_items WHERE menu_item_id = $1")
            .bind(item_uuid)
            .fetch_one(pool)
            .await
            .unwrap_or(0)
            > 0;

    if in_orders {
        // Soft delete - just mark as unavailable
        sqlx::query(
            "UPDATE menu_items SET is_available = false, updated_at = NOW() WHERE id = $1 AND tenant_id = $2",
        )
        .bind(item_uuid)
        .bind(auth.require_tenant()?)
        .execute(pool)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao desativar item: {}", e)))?;
    } else {
        // Hard delete
        sqlx::query("DELETE FROM menu_items WHERE id = $1 AND tenant_id = $2")
            .bind(item_uuid)
            .bind(auth.require_tenant()?)
            .execute(pool)
            .await
            .map_err(|e| ServerFnError::new(format!("Erro ao excluir item: {}", e)))?;
    }

    Ok(())
}

/// Toggle menu item availability
#[server]
pub async fn toggle_menu_item_availability(
    item_id: String,
) -> Result<bool, ServerFnError> {
    use uuid::Uuid;

    use crate::db::get_pool;

    // Validate authentication
    let auth = extract_auth().await?;

    // Require admin role
    if !auth.is_admin() {
        return Err(ServerFnError::new("Permissão insuficiente"));
    }

    let item_uuid =
        Uuid::parse_str(&item_id).map_err(|_| ServerFnError::new("ID de item inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    let new_status = sqlx::query_scalar::<_, bool>(
        r#"
        UPDATE menu_items
        SET is_available = NOT is_available, updated_at = NOW()
        WHERE id = $1 AND tenant_id = $2
        RETURNING is_available
        "#,
    )
    .bind(item_uuid)
    .bind(auth.require_tenant()?)
    .fetch_one(pool)
    .await
    .map_err(|e| ServerFnError::new(format!("Erro ao alterar disponibilidade: {}", e)))?;

    Ok(new_status)
}

/// Toggle menu item featured status
#[server]
pub async fn toggle_menu_item_featured(
    item_id: String,
) -> Result<bool, ServerFnError> {
    use uuid::Uuid;

    use crate::db::get_pool;

    // Validate authentication
    let auth = extract_auth().await?;

    // Require admin role
    if !auth.is_admin() {
        return Err(ServerFnError::new("Permissão insuficiente"));
    }

    let item_uuid =
        Uuid::parse_str(&item_id).map_err(|_| ServerFnError::new("ID de item inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    let new_status = sqlx::query_scalar::<_, bool>(
        r#"
        UPDATE menu_items
        SET is_featured = NOT is_featured, updated_at = NOW()
        WHERE id = $1 AND tenant_id = $2
        RETURNING is_featured
        "#,
    )
    .bind(item_uuid)
    .bind(auth.require_tenant()?)
    .fetch_one(pool)
    .await
    .map_err(|e| ServerFnError::new(format!("Erro ao alterar destaque: {}", e)))?;

    Ok(new_status)
}

// ============================================================================
// User Types
// ============================================================================

/// User data for admin listing
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AdminUser {
    pub id: String,
    pub name: String,
    pub email: String,
    pub phone: Option<String>,
    pub role: String,
    pub role_display: String,
    pub avatar_url: Option<String>,
    pub is_active: bool,
    pub personas: Vec<AdminPersona>,
    pub last_access_at: Option<String>,
    pub created_at: String,
}

/// Persona info for admin
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AdminPersona {
    pub id: String,
    pub name: String,
    pub display_name: String,
}

/// Request to create a user
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateUserInput {
    pub name: String,
    pub email: String,
    pub password: String,
    pub phone: Option<String>,
    pub role: String,
    pub persona_ids: Vec<String>,
}

/// Request to update a user
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateUserInput {
    pub id: String,
    pub name: Option<String>,
    pub phone: Option<String>,
    pub role: Option<String>,
    pub persona_ids: Option<Vec<String>>,
}

// ============================================================================
// User Server Functions
// ============================================================================

#[allow(dead_code)]
fn role_display_name(role: &str) -> &'static str {
    match role {
        "platform_admin" => "Admin Plataforma",
        "tenant_admin" => "Administrador",
        "tenant_staff" => "Staff",
        "manager" => "Gerente",
        "employee" => "Funcionário",
        _ => "Desconhecido",
    }
}

/// List all users for admin (tenant-scoped)
#[server]
pub async fn get_admin_users(
    unit_id: String,
) -> Result<Vec<AdminUser>, ServerFnError> {
    use uuid::Uuid;

    use crate::db::get_pool;
    use crate::models::user::User;
    use crate::repositories::unit_repository;

    // Validate authentication
    let auth = extract_auth().await?;

    // Require admin role
    if !auth.is_admin() {
        return Err(ServerFnError::new("Permissão insuficiente"));
    }

    let unit_uuid =
        Uuid::parse_str(&unit_id).map_err(|_| ServerFnError::new("ID de unidade inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Get unit with tenant validation
    let unit = unit_repository::find_by_id(pool, unit_uuid, auth.require_tenant()?)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao buscar unidade: {}", e)))?
        .ok_or_else(|| ServerFnError::new("Unidade não encontrada"))?;

    // Get all users for the tenant
    let users = sqlx::query_as::<_, User>(
        r#"
        SELECT * FROM users
        WHERE tenant_id = $1
        ORDER BY name ASC
        "#,
    )
    .bind(unit.tenant_id)
    .fetch_all(pool)
    .await
    .map_err(|e| ServerFnError::new(format!("Erro ao buscar usuários: {}", e)))?;

    let mut result = Vec::new();

    for user in users {
        // Get personas for this user
        let personas =
            crate::repositories::user_persona_repository::find_persona_info_by_user(
                pool, user.id,
            )
            .await
            .unwrap_or_default();

        let admin_personas: Vec<AdminPersona> = personas
            .into_iter()
            .map(|p| AdminPersona {
                id: p.id.to_string(),
                name: p.name,
                display_name: p.display_name,
            })
            .collect();

        result.push(AdminUser {
            id: user.id.to_string(),
            name: user.name,
            email: user.email,
            phone: user.phone,
            role: user.role.clone(),
            role_display: role_display_name(&user.role).to_string(),
            avatar_url: user.avatar_url,
            is_active: user.is_active,
            personas: admin_personas,
            last_access_at: user.last_access_at.map(|d| d.to_rfc3339()),
            created_at: user.created_at.to_rfc3339(),
        });
    }

    Ok(result)
}

/// Get available personas for the tenant
#[server]
pub async fn get_admin_personas(
    unit_id: String,
) -> Result<Vec<AdminPersona>, ServerFnError> {
    use uuid::Uuid;

    use crate::db::get_pool;
    use crate::repositories::unit_repository;

    // Validate authentication
    let auth = extract_auth().await?;

    // Require admin role
    if !auth.is_admin() {
        return Err(ServerFnError::new("Permissão insuficiente"));
    }

    let unit_uuid =
        Uuid::parse_str(&unit_id).map_err(|_| ServerFnError::new("ID de unidade inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Get unit with tenant validation
    let unit = unit_repository::find_by_id(pool, unit_uuid, auth.require_tenant()?)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao buscar unidade: {}", e)))?
        .ok_or_else(|| ServerFnError::new("Unidade não encontrada"))?;

    // Get active personas for the tenant
    let personas = crate::repositories::tenant_persona_repository::find_active_by_tenant(
        pool,
        unit.tenant_id,
    )
    .await
    .map_err(|e| ServerFnError::new(format!("Erro ao buscar personas: {}", e)))?;

    let result: Vec<AdminPersona> = personas
        .into_iter()
        .map(|p| AdminPersona {
            id: p.id.to_string(),
            name: p.name,
            display_name: p.display_name,
        })
        .collect();

    Ok(result)
}

/// Create a new user
#[server]
pub async fn create_user(
    unit_id: String,
    input: CreateUserInput,
) -> Result<AdminUser, ServerFnError> {
    use uuid::Uuid;

    use crate::db::get_pool;
    use crate::repositories::unit_repository;
    use crate::services::auth_service;

    // Validate authentication
    let auth = extract_auth().await?;

    // Require admin role
    if !auth.is_admin() {
        return Err(ServerFnError::new("Permissão insuficiente"));
    }

    let unit_uuid =
        Uuid::parse_str(&unit_id).map_err(|_| ServerFnError::new("ID de unidade inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Get unit with tenant validation
    let unit = unit_repository::find_by_id(pool, unit_uuid, auth.require_tenant()?)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao buscar unidade: {}", e)))?
        .ok_or_else(|| ServerFnError::new("Unidade não encontrada"))?;

    // Check if email already exists
    let email_exists = crate::repositories::user_repository::email_exists_in_tenant(
        pool,
        &input.email,
        unit.tenant_id,
        None,
    )
    .await
    .map_err(|e| ServerFnError::new(format!("Erro ao verificar email: {}", e)))?;

    if email_exists {
        return Err(ServerFnError::new("Email já cadastrado"));
    }

    // Hash password
    let password_hash = auth_service::hash_password(&input.password)
        .map_err(|e| ServerFnError::new(format!("Erro ao processar senha: {}", e)))?;

    // Validate role
    let valid_roles = ["tenant_admin", "tenant_staff", "manager", "employee"];
    if !valid_roles.contains(&input.role.as_str()) {
        return Err(ServerFnError::new("Cargo inválido"));
    }

    // Create user
    let user_id = Uuid::new_v4();
    let now = chrono::Utc::now();

    sqlx::query(
        r#"
        INSERT INTO users (id, tenant_id, unit_id, name, email, password_hash, phone, role, is_active, created_at, updated_at)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, true, $9, $9)
        "#,
    )
    .bind(user_id)
    .bind(unit.tenant_id)
    .bind(unit_uuid)
    .bind(&input.name)
    .bind(&input.email)
    .bind(&password_hash)
    .bind(&input.phone)
    .bind(&input.role)
    .bind(now)
    .execute(pool)
    .await
    .map_err(|e| ServerFnError::new(format!("Erro ao criar usuário: {}", e)))?;

    // Assign personas
    let persona_uuids: Vec<Uuid> = input
        .persona_ids
        .iter()
        .filter_map(|id| Uuid::parse_str(id).ok())
        .collect();

    if !persona_uuids.is_empty() {
        crate::repositories::user_persona_repository::assign_many(
            pool,
            user_id,
            &persona_uuids,
        )
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao atribuir personas: {}", e)))?;
    }

    // Get personas for response
    let personas = crate::repositories::user_persona_repository::find_persona_info_by_user(
        pool, user_id,
    )
    .await
    .unwrap_or_default();

    let admin_personas: Vec<AdminPersona> = personas
        .into_iter()
        .map(|p| AdminPersona {
            id: p.id.to_string(),
            name: p.name,
            display_name: p.display_name,
        })
        .collect();

    Ok(AdminUser {
        id: user_id.to_string(),
        name: input.name,
        email: input.email,
        phone: input.phone,
        role: input.role.clone(),
        role_display: role_display_name(&input.role).to_string(),
        avatar_url: None,
        is_active: true,
        personas: admin_personas,
        last_access_at: None,
        created_at: now.to_rfc3339(),
    })
}

/// Update an existing user
#[server]
pub async fn update_user(
    input: UpdateUserInput,
) -> Result<AdminUser, ServerFnError> {
    use uuid::Uuid;

    use crate::db::get_pool;
    use crate::models::user::User;

    // Validate authentication
    let auth = extract_auth().await?;

    // Require admin role
    if !auth.is_admin() {
        return Err(ServerFnError::new("Permissão insuficiente"));
    }

    let user_uuid =
        Uuid::parse_str(&input.id).map_err(|_| ServerFnError::new("ID de usuário inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Get current user with tenant validation
    let current = sqlx::query_as::<_, User>("SELECT * FROM users WHERE id = $1 AND tenant_id = $2")
        .bind(user_uuid)
        .bind(auth.require_tenant()?)
        .fetch_optional(pool)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao buscar usuário: {}", e)))?
        .ok_or_else(|| ServerFnError::new("Usuário não encontrado"))?;

    // Validate role if provided
    if let Some(ref role) = input.role {
        let valid_roles = ["tenant_admin", "tenant_staff", "manager", "employee"];
        if !valid_roles.contains(&role.as_str()) {
            return Err(ServerFnError::new("Cargo inválido"));
        }
    }

    // Update user
    sqlx::query(
        r#"
        UPDATE users SET
            name = COALESCE($2, name),
            phone = COALESCE($3, phone),
            role = COALESCE($4, role),
            updated_at = NOW()
        WHERE id = $1
        "#,
    )
    .bind(user_uuid)
    .bind(&input.name)
    .bind(&input.phone)
    .bind(&input.role)
    .execute(pool)
    .await
    .map_err(|e| ServerFnError::new(format!("Erro ao atualizar usuário: {}", e)))?;

    // Update personas if provided
    if let Some(ref persona_ids) = input.persona_ids {
        let persona_uuids: Vec<Uuid> = persona_ids
            .iter()
            .filter_map(|id| Uuid::parse_str(id).ok())
            .collect();

        crate::repositories::user_persona_repository::assign_many(
            pool,
            user_uuid,
            &persona_uuids,
        )
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao atualizar personas: {}", e)))?;
    }

    // Get updated personas
    let personas = crate::repositories::user_persona_repository::find_persona_info_by_user(
        pool, user_uuid,
    )
    .await
    .unwrap_or_default();

    let admin_personas: Vec<AdminPersona> = personas
        .into_iter()
        .map(|p| AdminPersona {
            id: p.id.to_string(),
            name: p.name,
            display_name: p.display_name,
        })
        .collect();

    let final_role = input.role.unwrap_or(current.role.clone());

    Ok(AdminUser {
        id: input.id,
        name: input.name.unwrap_or(current.name),
        email: current.email,
        phone: input.phone.or(current.phone),
        role: final_role.clone(),
        role_display: role_display_name(&final_role).to_string(),
        avatar_url: current.avatar_url,
        is_active: current.is_active,
        personas: admin_personas,
        last_access_at: current.last_access_at.map(|d| d.to_rfc3339()),
        created_at: current.created_at.to_rfc3339(),
    })
}

/// Toggle user active status
#[server]
pub async fn toggle_user_status(
    user_id: String,
) -> Result<bool, ServerFnError> {
    use uuid::Uuid;

    use crate::db::get_pool;

    // Validate authentication
    let auth = extract_auth().await?;

    // Require admin role
    if !auth.is_admin() {
        return Err(ServerFnError::new("Permissão insuficiente"));
    }

    let user_uuid =
        Uuid::parse_str(&user_id).map_err(|_| ServerFnError::new("ID de usuário inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    let new_status = sqlx::query_scalar::<_, bool>(
        r#"
        UPDATE users
        SET is_active = NOT is_active, updated_at = NOW()
        WHERE id = $1 AND tenant_id = $2
        RETURNING is_active
        "#,
    )
    .bind(user_uuid)
    .bind(auth.require_tenant()?)
    .fetch_one(pool)
    .await
    .map_err(|e| ServerFnError::new(format!("Erro ao alterar status: {}", e)))?;

    Ok(new_status)
}

/// Reset user password (admin action)
#[server]
pub async fn reset_user_password(
    user_id: String,
    new_password: String,
) -> Result<(), ServerFnError> {
    use uuid::Uuid;

    use crate::db::get_pool;
    use crate::services::auth_service;

    // Validate authentication
    let auth = extract_auth().await?;

    // Require admin role
    if !auth.is_admin() {
        return Err(ServerFnError::new("Permissão insuficiente"));
    }

    let user_uuid =
        Uuid::parse_str(&user_id).map_err(|_| ServerFnError::new("ID de usuário inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Verify user belongs to tenant
    let user_exists = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM users WHERE id = $1 AND tenant_id = $2)",
    )
    .bind(user_uuid)
    .bind(auth.require_tenant()?)
    .fetch_one(pool)
    .await
    .unwrap_or(false);

    if !user_exists {
        return Err(ServerFnError::new("Usuário não encontrado"));
    }

    // Validate password
    if new_password.len() < 6 {
        return Err(ServerFnError::new("Senha deve ter pelo menos 6 caracteres"));
    }

    // Hash password
    let password_hash = auth_service::hash_password(&new_password)
        .map_err(|e| ServerFnError::new(format!("Erro ao processar senha: {}", e)))?;

    // Update password
    crate::repositories::user_repository::update_password(pool, user_uuid, &password_hash)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao atualizar senha: {}", e)))?;

    Ok(())
}

/// Delete a user (deactivates instead of hard delete if has activity)
#[server]
pub async fn delete_user(user_id: String) -> Result<(), ServerFnError> {
    use uuid::Uuid;

    use crate::db::get_pool;

    // Validate authentication
    let auth = extract_auth().await?;

    // Require admin role
    if !auth.is_admin() {
        return Err(ServerFnError::new("Permissão insuficiente"));
    }

    let user_uuid =
        Uuid::parse_str(&user_id).map_err(|_| ServerFnError::new("ID de usuário inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Verify user belongs to tenant
    let user_exists = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM users WHERE id = $1 AND tenant_id = $2)",
    )
    .bind(user_uuid)
    .bind(auth.require_tenant()?)
    .fetch_one(pool)
    .await
    .unwrap_or(false);

    if !user_exists {
        return Err(ServerFnError::new("Usuário não encontrado"));
    }

    // Check if user has created any orders or has activity
    let has_activity =
        sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM orders WHERE created_by = $1")
            .bind(user_uuid)
            .fetch_one(pool)
            .await
            .unwrap_or(0)
            > 0;

    if has_activity {
        // Soft delete - deactivate instead
        sqlx::query("UPDATE users SET is_active = false, updated_at = NOW() WHERE id = $1")
            .bind(user_uuid)
            .execute(pool)
            .await
            .map_err(|e| ServerFnError::new(format!("Erro ao desativar usuário: {}", e)))?;
    } else {
        // Remove personas first
        crate::repositories::user_persona_repository::remove_all(pool, user_uuid)
            .await
            .map_err(|e| ServerFnError::new(format!("Erro ao remover personas: {}", e)))?;

        // Hard delete
        sqlx::query("DELETE FROM users WHERE id = $1")
            .bind(user_uuid)
            .execute(pool)
            .await
            .map_err(|e| ServerFnError::new(format!("Erro ao excluir usuário: {}", e)))?;
    }

    Ok(())
}

// ============================================================================
// Settings Types
// ============================================================================

/// Unit settings for admin configuration
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UnitSettings {
    pub id: String,
    pub name: String,
    pub full_address: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub zip_code: Option<String>,
    pub phone: Option<String>,
    pub cashier_mode: String,
    pub default_service_fee_pct: Decimal,
    pub operating_hours: Option<OperatingHoursConfig>,
    pub is_active: bool,
}

/// Operating hours configuration
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OperatingHoursConfig {
    pub monday: Option<DayHoursConfig>,
    pub tuesday: Option<DayHoursConfig>,
    pub wednesday: Option<DayHoursConfig>,
    pub thursday: Option<DayHoursConfig>,
    pub friday: Option<DayHoursConfig>,
    pub saturday: Option<DayHoursConfig>,
    pub sunday: Option<DayHoursConfig>,
}

/// Hours for a specific day
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DayHoursConfig {
    pub open: String,  // HH:MM format
    pub close: String, // HH:MM format
    pub is_closed: bool,
}

/// Request to update unit settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateUnitSettingsInput {
    pub unit_id: String,
    pub name: Option<String>,
    pub full_address: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub zip_code: Option<String>,
    pub phone: Option<String>,
    pub cashier_mode: Option<String>,
    pub default_service_fee_pct: Option<Decimal>,
    pub operating_hours: Option<OperatingHoursConfig>,
}

// ============================================================================
// Settings Server Functions
// ============================================================================

/// Get unit settings for admin
#[server]
pub async fn get_unit_settings(
    unit_id: String,
) -> Result<UnitSettings, ServerFnError> {
    use uuid::Uuid;

    use crate::db::get_pool;
    use crate::repositories::unit_repository;

    // Validate authentication
    let auth = extract_auth().await?;

    // Require admin role
    if !auth.is_admin() {
        return Err(ServerFnError::new("Permissão insuficiente"));
    }

    let unit_uuid =
        Uuid::parse_str(&unit_id).map_err(|_| ServerFnError::new("ID de unidade inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Verify unit belongs to tenant
    let _unit = unit_repository::find_by_id(pool, unit_uuid, auth.require_tenant()?)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao buscar unidade: {}", e)))?
        .ok_or_else(|| ServerFnError::new("Unidade não encontrada"))?;

    // Get unit with all fields
    let row = sqlx::query_as::<
        _,
        (
            Uuid,
            String,
            Option<String>,
            Option<String>,
            Option<String>,
            Option<String>,
            Option<String>,
            Option<String>,
            Option<serde_json::Value>,
            Option<serde_json::Value>,
            bool,
        ),
    >(
        r#"
        SELECT
            id, name, full_address, city, state, zip_code, phone,
            COALESCE(cashier_mode, 'confirmation') as cashier_mode,
            operating_hours, settings, is_active
        FROM units
        WHERE id = $1
        "#,
    )
    .bind(unit_uuid)
    .fetch_optional(pool)
    .await
    .map_err(|e| ServerFnError::new(format!("Erro ao buscar unidade: {}", e)))?
    .ok_or_else(|| ServerFnError::new("Unidade não encontrada"))?;

    // Parse operating hours from JSON
    let operating_hours: Option<OperatingHoursConfig> =
        row.8.and_then(|json| serde_json::from_value(json).ok());

    // Parse settings to get default_service_fee_pct
    let default_service_fee_pct = row
        .9
        .and_then(|settings| {
            settings
                .get("default_service_fee_pct")
                .and_then(|v| v.as_str())
                .and_then(|s| s.parse::<Decimal>().ok())
                .or_else(|| {
                    settings
                        .get("default_service_fee_pct")
                        .and_then(|v| v.as_f64())
                        .map(|f| Decimal::from_f64_retain(f).unwrap_or(Decimal::ZERO))
                })
        })
        .unwrap_or_else(|| Decimal::new(10, 0)); // Default 10%

    Ok(UnitSettings {
        id: row.0.to_string(),
        name: row.1,
        full_address: row.2,
        city: row.3,
        state: row.4,
        zip_code: row.5,
        phone: row.6,
        cashier_mode: row.7.unwrap_or_else(|| "confirmation".to_string()),
        default_service_fee_pct,
        operating_hours,
        is_active: row.10,
    })
}

/// Update unit settings
#[server]
pub async fn update_unit_settings(
    input: UpdateUnitSettingsInput,
) -> Result<UnitSettings, ServerFnError> {
    use uuid::Uuid;

    use crate::db::get_pool;
    use crate::repositories::unit_repository;

    // Validate authentication
    let auth = extract_auth().await?;

    // Require admin role
    if !auth.is_admin() {
        return Err(ServerFnError::new("Permissão insuficiente"));
    }

    let unit_uuid = Uuid::parse_str(&input.unit_id)
        .map_err(|_| ServerFnError::new("ID de unidade inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Verify unit belongs to tenant
    let _unit = unit_repository::find_by_id(pool, unit_uuid, auth.require_tenant()?)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao buscar unidade: {}", e)))?
        .ok_or_else(|| ServerFnError::new("Unidade não encontrada"))?;

    // Validate cashier_mode if provided
    if let Some(ref mode) = input.cashier_mode
        && mode != "full"
        && mode != "confirmation"
    {
        return Err(ServerFnError::new(
            "Modo de caixa inválido. Use 'full' ou 'confirmation'",
        ));
    }

    // Validate service fee percentage
    if let Some(pct) = input.default_service_fee_pct
        && (pct < Decimal::ZERO || pct > Decimal::new(100, 0))
    {
        return Err(ServerFnError::new(
            "Taxa de serviço deve estar entre 0% e 100%",
        ));
    }

    // Get current settings
    let current_settings: Option<serde_json::Value> =
        sqlx::query_scalar("SELECT settings FROM units WHERE id = $1")
            .bind(unit_uuid)
            .fetch_optional(pool)
            .await
            .map_err(|e| ServerFnError::new(format!("Erro ao buscar configurações: {}", e)))?
            .flatten();

    // Build new settings JSON
    let mut settings = current_settings.unwrap_or_else(|| serde_json::json!({}));
    if let Some(pct) = input.default_service_fee_pct {
        settings["default_service_fee_pct"] = serde_json::json!(pct.to_string());
    }

    // Convert operating hours to JSON
    let operating_hours_json = input
        .operating_hours
        .as_ref()
        .and_then(|hours| serde_json::to_value(hours).ok());

    // Update unit
    sqlx::query(
        r#"
        UPDATE units SET
            name = COALESCE($2, name),
            full_address = COALESCE($3, full_address),
            city = COALESCE($4, city),
            state = COALESCE($5, state),
            zip_code = COALESCE($6, zip_code),
            phone = COALESCE($7, phone),
            cashier_mode = COALESCE($8, cashier_mode),
            operating_hours = COALESCE($9, operating_hours),
            settings = $10,
            updated_at = NOW()
        WHERE id = $1
        "#,
    )
    .bind(unit_uuid)
    .bind(&input.name)
    .bind(&input.full_address)
    .bind(&input.city)
    .bind(&input.state)
    .bind(&input.zip_code)
    .bind(&input.phone)
    .bind(&input.cashier_mode)
    .bind(operating_hours_json)
    .bind(&settings)
    .execute(pool)
    .await
    .map_err(|e| ServerFnError::new(format!("Erro ao atualizar configurações: {}", e)))?;

    // Return updated settings
    get_unit_settings(input.unit_id).await
}

// ============================================================================
// Area Types
// ============================================================================

/// Area data for admin listing
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AdminArea {
    pub id: String,
    pub name_pt: String,
    pub name_en: Option<String>,
    pub description_pt: Option<String>,
    pub max_capacity: Option<i32>,
    pub display_order: i32,
    pub is_active: bool,
    pub created_at: String,
}

/// Request to create an area
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateAreaInput {
    pub unit_id: String,
    pub name_pt: String,
    pub name_en: Option<String>,
    pub description_pt: Option<String>,
    pub max_capacity: Option<i32>,
    pub display_order: Option<i32>,
}

/// Request to update an area
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateAreaInput {
    pub id: String,
    pub name_pt: Option<String>,
    pub name_en: Option<String>,
    pub description_pt: Option<String>,
    pub max_capacity: Option<i32>,
    pub display_order: Option<i32>,
}

// ============================================================================
// Area Server Functions
// ============================================================================

/// List areas for a unit
#[server]
pub async fn get_admin_areas(unit_id: String) -> Result<Vec<AdminArea>, ServerFnError> {
    use uuid::Uuid;

    use crate::db::get_pool;
    use crate::models::area::AreaFilters;
    use crate::repositories::{area_repository, unit_repository};

    let auth = extract_auth().await?;
    let tenant_id = auth.require_tenant()?;
    let unit_uuid =
        Uuid::parse_str(&unit_id).map_err(|_| ServerFnError::new("ID de unidade inválido"))?;
    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    unit_repository::find_by_id(pool, unit_uuid, tenant_id)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao buscar unidade: {}", e)))?
        .ok_or_else(|| ServerFnError::new("Unidade não encontrada"))?;

    let areas =
        area_repository::find_by_unit(pool, tenant_id, unit_uuid, &AreaFilters::default())
            .await
            .map_err(|e| ServerFnError::new(format!("Erro ao buscar áreas: {}", e)))?;

    Ok(areas
        .into_iter()
        .map(|a| AdminArea {
            id: a.id.to_string(),
            name_pt: a.name_pt,
            name_en: a.name_en,
            description_pt: a.description_pt,
            max_capacity: a.max_capacity,
            display_order: a.display_order.unwrap_or(0),
            is_active: a.is_active,
            created_at: a.created_at.map(|d| d.to_rfc3339()).unwrap_or_default(),
        })
        .collect())
}

/// Create a new area
#[server]
pub async fn create_area(input: CreateAreaInput) -> Result<AdminArea, ServerFnError> {
    use uuid::Uuid;

    use crate::db::get_pool;
    use crate::repositories::{area_repository, unit_repository};

    let auth = extract_auth().await?;
    if !auth.is_admin() {
        return Err(ServerFnError::new("Permissão insuficiente"));
    }
    let tenant_id = auth.require_tenant()?;
    let unit_uuid = Uuid::parse_str(&input.unit_id)
        .map_err(|_| ServerFnError::new("ID de unidade inválido"))?;
    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    unit_repository::find_by_id(pool, unit_uuid, tenant_id)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao buscar unidade: {}", e)))?
        .ok_or_else(|| ServerFnError::new("Unidade não encontrada"))?;

    if input.name_pt.trim().is_empty() {
        return Err(ServerFnError::new("Nome é obrigatório"));
    }

    let area = area_repository::create(
        pool,
        tenant_id,
        unit_uuid,
        input.name_pt.trim(),
        input.name_en.as_deref(),
        input.description_pt.as_deref(),
        None,
        input.max_capacity,
        None,
        input.display_order,
    )
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(AdminArea {
        id: area.id.to_string(),
        name_pt: area.name_pt,
        name_en: area.name_en,
        description_pt: area.description_pt,
        max_capacity: area.max_capacity,
        display_order: area.display_order.unwrap_or(0),
        is_active: area.is_active,
        created_at: area.created_at.map(|d| d.to_rfc3339()).unwrap_or_default(),
    })
}

/// Update an area
#[server]
pub async fn update_area(input: UpdateAreaInput) -> Result<AdminArea, ServerFnError> {
    use uuid::Uuid;

    use crate::db::get_pool;
    use crate::repositories::{area_repository, unit_repository};

    let auth = extract_auth().await?;
    if !auth.is_admin() {
        return Err(ServerFnError::new("Permissão insuficiente"));
    }
    let tenant_id = auth.require_tenant()?;
    let area_uuid =
        Uuid::parse_str(&input.id).map_err(|_| ServerFnError::new("ID de área inválido"))?;
    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Validate area belongs to tenant
    area_repository::find_by_id_and_tenant(pool, area_uuid, tenant_id)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao buscar área: {}", e)))?
        .ok_or_else(|| ServerFnError::new("Área não encontrada"))?;

    let area = area_repository::update(
        pool,
        area_uuid,
        tenant_id,
        input.name_pt.as_deref(),
        input.name_en.as_deref(),
        input.description_pt.as_deref(),
        None,
        input.max_capacity,
        None,
        input.display_order,
    )
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(AdminArea {
        id: area.id.to_string(),
        name_pt: area.name_pt,
        name_en: area.name_en,
        description_pt: area.description_pt,
        max_capacity: area.max_capacity,
        display_order: area.display_order.unwrap_or(0),
        is_active: area.is_active,
        created_at: area.created_at.map(|d| d.to_rfc3339()).unwrap_or_default(),
    })
}

/// Toggle area active status
#[server]
pub async fn toggle_area_status(area_id: String, active: bool) -> Result<AdminArea, ServerFnError> {
    use uuid::Uuid;

    use crate::db::get_pool;
    use crate::repositories::area_repository;

    let auth = extract_auth().await?;
    if !auth.is_admin() {
        return Err(ServerFnError::new("Permissão insuficiente"));
    }
    let tenant_id = auth.require_tenant()?;
    let area_uuid =
        Uuid::parse_str(&area_id).map_err(|_| ServerFnError::new("ID de área inválido"))?;
    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    let area = area_repository::set_active(pool, area_uuid, tenant_id, active)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(AdminArea {
        id: area.id.to_string(),
        name_pt: area.name_pt,
        name_en: area.name_en,
        description_pt: area.description_pt,
        max_capacity: area.max_capacity,
        display_order: area.display_order.unwrap_or(0),
        is_active: area.is_active,
        created_at: area.created_at.map(|d| d.to_rfc3339()).unwrap_or_default(),
    })
}

/// Delete an area
#[server]
pub async fn delete_area(area_id: String) -> Result<(), ServerFnError> {
    use uuid::Uuid;

    use crate::db::get_pool;
    use crate::repositories::area_repository;

    let auth = extract_auth().await?;
    if !auth.is_admin() {
        return Err(ServerFnError::new("Permissão insuficiente"));
    }
    let tenant_id = auth.require_tenant()?;
    let area_uuid =
        Uuid::parse_str(&area_id).map_err(|_| ServerFnError::new("ID de área inválido"))?;
    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    area_repository::delete(pool, area_uuid, tenant_id)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))
}

// ============================================================================
// Table (Admin) Types
// ============================================================================

/// Table data for admin listing
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AdminTable {
    pub id: String,
    pub number: String,
    pub display_name: Option<String>,
    pub capacity: Option<i32>,
    pub location: Option<String>,
    pub qr_code_hash: String,
    pub status: String,
    pub is_active: bool,
    pub created_at: String,
}

/// Request to create a table
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateTableInput {
    pub unit_id: String,
    pub number: String,
    pub display_name: Option<String>,
    pub capacity: Option<i32>,
    pub location: Option<String>,
}

/// Request to update a table
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateTableInput {
    pub id: String,
    pub display_name: Option<String>,
    pub capacity: Option<i32>,
    pub location: Option<String>,
}

// ============================================================================
// Table Admin Server Functions
// ============================================================================

#[cfg(feature = "server")]
fn generate_table_qr_hash(unit_id: uuid::Uuid, number: &str) -> String {
    use sha2::{Digest, Sha256};
    let unique_id = uuid::Uuid::new_v4().to_string();
    let timestamp = chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0);
    let input = format!("table:{}:{}:{}:{}", unit_id, number, unique_id, timestamp);
    let mut hasher = Sha256::new();
    hasher.update(input.as_bytes());
    hex::encode(&hasher.finalize()[..16])
}

/// List tables for admin
#[server]
pub async fn get_admin_tables(unit_id: String) -> Result<Vec<AdminTable>, ServerFnError> {
    use uuid::Uuid;

    use crate::db::get_pool;
    use crate::models::table::TableFilters;
    use crate::repositories::{table_repository, unit_repository};

    let auth = extract_auth().await?;
    let tenant_id = auth.require_tenant()?;
    let unit_uuid =
        Uuid::parse_str(&unit_id).map_err(|_| ServerFnError::new("ID de unidade inválido"))?;
    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    unit_repository::find_by_id(pool, unit_uuid, tenant_id)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao buscar unidade: {}", e)))?
        .ok_or_else(|| ServerFnError::new("Unidade não encontrada"))?;

    let tables =
        table_repository::find_by_unit(pool, tenant_id, unit_uuid, &TableFilters::default())
            .await
            .map_err(|e| ServerFnError::new(format!("Erro ao buscar mesas: {}", e)))?;

    Ok(tables
        .into_iter()
        .map(|t| AdminTable {
            id: t.id.to_string(),
            number: t.number,
            display_name: t.display_name,
            capacity: t.capacity,
            location: t.location,
            qr_code_hash: t.qr_code_hash,
            status: t.status,
            is_active: t.is_active,
            created_at: t.created_at.to_rfc3339(),
        })
        .collect())
}

/// Create a table (auto-generates QR hash)
#[server]
pub async fn create_table(input: CreateTableInput) -> Result<AdminTable, ServerFnError> {
    use uuid::Uuid;

    use crate::db::get_pool;
    use crate::repositories::{table_repository, unit_repository};

    let auth = extract_auth().await?;
    if !auth.is_admin() {
        return Err(ServerFnError::new("Permissão insuficiente"));
    }
    let tenant_id = auth.require_tenant()?;
    let unit_uuid = Uuid::parse_str(&input.unit_id)
        .map_err(|_| ServerFnError::new("ID de unidade inválido"))?;
    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    unit_repository::find_by_id(pool, unit_uuid, tenant_id)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao buscar unidade: {}", e)))?
        .ok_or_else(|| ServerFnError::new("Unidade não encontrada"))?;

    if input.number.trim().is_empty() {
        return Err(ServerFnError::new("Número da mesa é obrigatório"));
    }

    let qr_hash = generate_table_qr_hash(unit_uuid, input.number.trim());

    let table = table_repository::create(
        pool,
        tenant_id,
        unit_uuid,
        input.number.trim(),
        input.display_name.as_deref(),
        input.capacity,
        input.location.as_deref(),
        &qr_hash,
    )
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(AdminTable {
        id: table.id.to_string(),
        number: table.number,
        display_name: table.display_name,
        capacity: table.capacity,
        location: table.location,
        qr_code_hash: table.qr_code_hash,
        status: table.status,
        is_active: table.is_active,
        created_at: table.created_at.to_rfc3339(),
    })
}

/// Update a table
#[server]
pub async fn update_table(input: UpdateTableInput) -> Result<AdminTable, ServerFnError> {
    use uuid::Uuid;

    use crate::db::get_pool;
    use crate::repositories::{table_repository, unit_repository};

    let auth = extract_auth().await?;
    if !auth.is_admin() {
        return Err(ServerFnError::new("Permissão insuficiente"));
    }
    let tenant_id = auth.require_tenant()?;
    let table_uuid =
        Uuid::parse_str(&input.id).map_err(|_| ServerFnError::new("ID de mesa inválido"))?;
    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    table_repository::find_by_id_and_tenant(pool, table_uuid, tenant_id)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao buscar mesa: {}", e)))?
        .ok_or_else(|| ServerFnError::new("Mesa não encontrada"))?;

    let table = table_repository::update(
        pool,
        table_uuid,
        tenant_id,
        None, // number not editable after creation
        input.display_name.as_deref(),
        input.capacity,
        input.location.as_deref(),
    )
    .await
    .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(AdminTable {
        id: table.id.to_string(),
        number: table.number,
        display_name: table.display_name,
        capacity: table.capacity,
        location: table.location,
        qr_code_hash: table.qr_code_hash,
        status: table.status,
        is_active: table.is_active,
        created_at: table.created_at.to_rfc3339(),
    })
}

/// Toggle table active status
#[server]
pub async fn toggle_table_status(
    table_id: String,
    active: bool,
) -> Result<AdminTable, ServerFnError> {
    use uuid::Uuid;

    use crate::db::get_pool;
    use crate::repositories::table_repository;

    let auth = extract_auth().await?;
    if !auth.is_admin() {
        return Err(ServerFnError::new("Permissão insuficiente"));
    }
    let tenant_id = auth.require_tenant()?;
    let table_uuid =
        Uuid::parse_str(&table_id).map_err(|_| ServerFnError::new("ID de mesa inválido"))?;
    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    let table = table_repository::set_active(pool, table_uuid, tenant_id, active)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(AdminTable {
        id: table.id.to_string(),
        number: table.number,
        display_name: table.display_name,
        capacity: table.capacity,
        location: table.location,
        qr_code_hash: table.qr_code_hash,
        status: table.status,
        is_active: table.is_active,
        created_at: table.created_at.to_rfc3339(),
    })
}

/// Delete a table (only if no session history)
#[server]
pub async fn delete_table(table_id: String) -> Result<(), ServerFnError> {
    use uuid::Uuid;

    use crate::db::get_pool;
    use crate::repositories::table_repository;

    let auth = extract_auth().await?;
    if !auth.is_admin() {
        return Err(ServerFnError::new("Permissão insuficiente"));
    }
    let tenant_id = auth.require_tenant()?;
    let table_uuid =
        Uuid::parse_str(&table_id).map_err(|_| ServerFnError::new("ID de mesa inválido"))?;
    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    table_repository::delete(pool, table_uuid, tenant_id)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))
}


// ============================================================================
// Tag Types
// ============================================================================

/// Tag data for admin listing
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AdminTag {
    pub id: String,
    pub name: String,
    pub display_name_pt: String,
    pub display_name_en: Option<String>,
    pub color: Option<String>,
    pub icon: Option<String>,
    pub is_active: bool,
}

/// Input to create a tag
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateTagInput {
    pub name: String,
    pub display_name_pt: String,
    pub display_name_en: Option<String>,
    pub color: Option<String>,
    pub icon: Option<String>,
}

/// Input to update a tag
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateTagInput {
    pub id: String,
    pub display_name_pt: Option<String>,
    pub display_name_en: Option<String>,
    pub color: Option<String>,
    pub icon: Option<String>,
}

// ============================================================================
// Tag Server Functions
// ============================================================================

/// List all tags for the tenant
#[server]
pub async fn get_admin_tags() -> Result<Vec<AdminTag>, ServerFnError> {
    #[cfg(feature = "server")]
    use crate::{
        db::get_pool,
        services::tag_service,
    };

    let auth = extract_auth().await?;
    let tenant_id = auth.require_tenant()?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    let tags = tag_service::list_tags(pool, tenant_id, false)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    let result = tags
        .into_iter()
        .map(|t| AdminTag {
            id: t.id.to_string(),
            name: t.name,
            display_name_pt: t.display_name_pt,
            display_name_en: t.display_name_en,
            color: t.color,
            icon: t.icon,
            is_active: t.is_active,
        })
        .collect();

    Ok(result)
}

/// Create a new tag
#[server]
pub async fn create_tag(input: CreateTagInput) -> Result<AdminTag, ServerFnError> {
    #[cfg(feature = "server")]
    use crate::{
        db::get_pool,
        models::tag::CreateTagRequest,
        services::tag_service,
    };

    let auth = extract_auth().await?;
    let tenant_id = auth.require_tenant()?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    let req = CreateTagRequest {
        name: input.name,
        display_name_pt: input.display_name_pt,
        display_name_en: input.display_name_en,
        color: input.color,
        icon: input.icon,
    };

    let tag = tag_service::create_tag(pool, tenant_id, req)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(AdminTag {
        id: tag.id.to_string(),
        name: tag.name,
        display_name_pt: tag.display_name_pt,
        display_name_en: tag.display_name_en,
        color: tag.color,
        icon: tag.icon,
        is_active: tag.is_active,
    })
}

/// Update a tag
#[server]
pub async fn update_tag(input: UpdateTagInput) -> Result<AdminTag, ServerFnError> {
    #[cfg(feature = "server")]
    use uuid::Uuid;
    #[cfg(feature = "server")]
    use crate::{
        db::get_pool,
        models::tag::UpdateTagRequest,
        services::tag_service,
    };

    let auth = extract_auth().await?;
    let tenant_id = auth.require_tenant()?;

    let tag_uuid = Uuid::parse_str(&input.id)
        .map_err(|_| ServerFnError::new("Invalid tag ID"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    let req = UpdateTagRequest {
        display_name_pt: input.display_name_pt,
        display_name_en: input.display_name_en,
        color: input.color,
        icon: input.icon,
    };

    let tag = tag_service::update_tag(pool, tag_uuid, tenant_id, req)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    Ok(AdminTag {
        id: tag.id.to_string(),
        name: tag.name,
        display_name_pt: tag.display_name_pt,
        display_name_en: tag.display_name_en,
        color: tag.color,
        icon: tag.icon,
        is_active: tag.is_active,
    })
}

/// Toggle tag active/inactive
#[server]
pub async fn toggle_tag_status(tag_id: String, active: bool) -> Result<AdminTag, ServerFnError> {
    #[cfg(feature = "server")]
    use uuid::Uuid;
    #[cfg(feature = "server")]
    use crate::{
        db::get_pool,
        services::tag_service,
    };

    let auth = extract_auth().await?;
    let tenant_id = auth.require_tenant()?;

    let tag_uuid = Uuid::parse_str(&tag_id)
        .map_err(|_| ServerFnError::new("Invalid tag ID"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    let tag = if active {
        tag_service::activate_tag(pool, tag_uuid, tenant_id)
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?
    } else {
        tag_service::deactivate_tag(pool, tag_uuid, tenant_id)
            .await
            .map_err(|e| ServerFnError::new(e.to_string()))?
    };

    Ok(AdminTag {
        id: tag.id.to_string(),
        name: tag.name,
        display_name_pt: tag.display_name_pt,
        display_name_en: tag.display_name_en,
        color: tag.color,
        icon: tag.icon,
        is_active: tag.is_active,
    })
}

/// Delete a tag
#[server]
pub async fn delete_tag(tag_id: String) -> Result<(), ServerFnError> {
    use uuid::Uuid;
    #[cfg(feature = "server")]
    use crate::{
        db::get_pool,
        services::tag_service,
    };

    let auth = extract_auth().await?;
    let tenant_id = auth.require_tenant()?;

    let tag_uuid = Uuid::parse_str(&tag_id)
        .map_err(|_| ServerFnError::new("Invalid tag ID"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    tag_service::delete_tag(pool, tag_uuid, tenant_id, false)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))
}

// ============================================================================
// Invite Types
// ============================================================================

/// Pending invite data for admin listing
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AdminInvite {
    pub id: String,
    pub email: String,
    pub role: String,
    pub expires_at: String,
    pub accepted: bool,
    pub expired: bool,
}

/// Input to create an invite
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateInviteInput {
    pub email: String,
    pub role: String,
    pub unit_id: Option<String>,
}

// ============================================================================
// Invite Server Functions
// ============================================================================

/// List pending invites for the tenant
#[server]
pub async fn get_admin_invites() -> Result<Vec<AdminInvite>, ServerFnError> {
    #[cfg(feature = "server")]
    use crate::{
        db::get_pool,
        services::invite_service,
    };

    let auth = extract_auth().await?;
    let tenant_id = auth.require_tenant()?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    let invites = invite_service::list_invites(pool, tenant_id)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    let result = invites
        .into_iter()
        .map(|inv| {
            let accepted = inv.accepted_at.is_some();
            let expired = inv.is_expired();
            AdminInvite {
                id: inv.id.to_string(),
                email: inv.email,
                role: inv.role,
                expires_at: inv.expires_at.to_rfc3339(),
                accepted,
                expired,
            }
        })
        .collect();

    Ok(result)
}

/// Create and send an invite
#[server]
pub async fn send_invite(input: CreateInviteInput) -> Result<AdminInvite, ServerFnError> {
    use uuid::Uuid;
    #[cfg(feature = "server")]
    use crate::{
        db::get_pool,
        models::user_invite::CreateInviteRequest,
        repositories::user_repository,
        services::invite_service,
    };

    let auth = extract_auth().await?;
    let tenant_id = auth.require_tenant()?;
    let user_id = auth.user_id;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Get inviter user from DB (service requires User struct)
    let inviter = user_repository::find_by_id(pool, user_id)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?
        .ok_or_else(|| ServerFnError::new("Inviter user not found"))?;

    let unit_id = input
        .unit_id
        .as_deref()
        .map(|s| Uuid::parse_str(s).map_err(|_| ServerFnError::new("Invalid unit ID")))
        .transpose()?;

    let req = CreateInviteRequest {
        email: input.email,
        role: input.role,
        unit_id,
        persona_ids: None,
    };

    let invite = invite_service::create_invite(pool, &inviter, req)
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))?;

    let accepted = invite.accepted_at.is_some();
    let expired = invite.is_expired();
    Ok(AdminInvite {
        id: invite.id.to_string(),
        email: invite.email,
        role: invite.role,
        expires_at: invite.expires_at.to_rfc3339(),
        accepted,
        expired,
    })
}

/// Cancel a pending invite
#[server]
pub async fn cancel_invite(invite_id: String) -> Result<(), ServerFnError> {
    use uuid::Uuid;
    #[cfg(feature = "server")]
    use crate::{
        db::get_pool,
        services::invite_service,
    };

    let auth = extract_auth().await?;
    let tenant_id = auth.require_tenant()?;

    let invite_uuid = Uuid::parse_str(&invite_id)
        .map_err(|_| ServerFnError::new("Invalid invite ID"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    invite_service::cancel_invite(pool, invite_uuid, Some(tenant_id))
        .await
        .map_err(|e| ServerFnError::new(e.to_string()))
}
