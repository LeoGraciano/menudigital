//! Category Service
//!
//! Business logic for categories.

use sqlx::PgPool;
use uuid::Uuid;

use crate::server::error::{AppError, AppResult};
use crate::server::models::category::{
    Category, CategoryWithTagsResponse, CreateCategoryRequest, UpdateCategoryRequest,
};
use crate::server::models::tag::TagResponse;
use crate::server::repositories::category_repository;
use crate::server::services::{tag_service, validate_unit_belongs_to_tenant};

/// Create a new category (returns category with tags)
pub async fn create_category(
    pool: &PgPool,
    tenant_id: Uuid,
    payload: CreateCategoryRequest,
) -> AppResult<(Category, Vec<TagResponse>)> {
    // Validate unit belongs to tenant if unit_id is provided
    if let Some(unit_id) = payload.unit_id {
        validate_unit_belongs_to_tenant(pool, unit_id, tenant_id).await?;
    }

    // Validate parent category if provided
    if let Some(parent_id) = payload.parent_category_id {
        let parent = category_repository::find_by_id_and_tenant(pool, parent_id, tenant_id)
            .await?
            .ok_or_else(|| AppError::NotFound("Parent category not found".to_string()))?;

        // Parent must belong to same tenant
        if parent.tenant_id != tenant_id {
            return Err(AppError::Forbidden(
                "Parent category does not belong to your tenant".to_string(),
            ));
        }
    }

    // Validate name is not empty
    if payload.name_pt.trim().is_empty() {
        return Err(AppError::Validation(
            "Category name (Portuguese) is required".to_string(),
        ));
    }

    // Extract tags before creating category
    let tag_inputs = payload.tags.clone();

    // Create category
    let category = category_repository::create(pool, tenant_id, &payload).await?;

    // Process and set tags if provided
    let tags = if let Some(inputs) = tag_inputs {
        if !inputs.is_empty() {
            let tags = tag_service::set_category_tags(pool, tenant_id, category.id, inputs).await?;
            tags.iter().map(|t| t.to_response("pt")).collect()
        } else {
            Vec::new()
        }
    } else {
        Vec::new()
    };

    Ok((category, tags))
}

/// Get category by ID
pub async fn get_category(pool: &PgPool, id: Uuid, tenant_id: Uuid) -> AppResult<Category> {
    category_repository::find_by_id_and_tenant(pool, id, tenant_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Category not found".to_string()))
}

/// Get category by ID with tags
pub async fn get_category_with_tags(
    pool: &PgPool,
    id: Uuid,
    tenant_id: Uuid,
    lang: &str,
) -> AppResult<CategoryWithTagsResponse> {
    let category = get_category(pool, id, tenant_id).await?;
    let tags = tag_service::get_category_tags(pool, id).await?;
    let tag_responses: Vec<TagResponse> = tags.iter().map(|t| t.to_response(lang)).collect();

    Ok(category.to_response_with_tags(lang, tag_responses))
}

/// List all categories for a tenant
pub async fn list_categories(
    pool: &PgPool,
    tenant_id: Uuid,
    active_only: bool,
) -> AppResult<Vec<Category>> {
    if active_only {
        category_repository::find_active_by_tenant(pool, tenant_id).await
    } else {
        category_repository::find_by_tenant(pool, tenant_id).await
    }
}

/// List categories by tag ID
pub async fn list_categories_by_tag(
    pool: &PgPool,
    tenant_id: Uuid,
    tag_id: Uuid,
) -> AppResult<Vec<Category>> {
    category_repository::find_by_tag(pool, tenant_id, tag_id).await
}

/// List categories by tag name
pub async fn list_categories_by_tag_name(
    pool: &PgPool,
    tenant_id: Uuid,
    tag_name: &str,
) -> AppResult<Vec<Category>> {
    category_repository::find_by_tag_name(pool, tenant_id, tag_name).await
}

/// List categories for a specific unit
pub async fn list_categories_by_unit(
    pool: &PgPool,
    tenant_id: Uuid,
    unit_id: Uuid,
    active_only: bool,
) -> AppResult<Vec<Category>> {
    // Validate unit belongs to tenant
    validate_unit_belongs_to_tenant(pool, unit_id, tenant_id).await?;

    if active_only {
        category_repository::find_active_by_unit(pool, tenant_id, unit_id).await
    } else {
        category_repository::find_by_unit(pool, tenant_id, unit_id).await
    }
}

/// List root categories (without parent)
pub async fn list_root_categories(pool: &PgPool, tenant_id: Uuid) -> AppResult<Vec<Category>> {
    category_repository::find_root_categories(pool, tenant_id).await
}

/// List subcategories of a parent
pub async fn list_subcategories(
    pool: &PgPool,
    parent_id: Uuid,
    tenant_id: Uuid,
    active_only: bool,
) -> AppResult<Vec<Category>> {
    // Validate parent exists and belongs to tenant
    let _parent = get_category(pool, parent_id, tenant_id).await?;

    if active_only {
        category_repository::find_active_by_parent(pool, parent_id).await
    } else {
        category_repository::find_by_parent(pool, parent_id).await
    }
}

/// Update a category (returns category with tags)
pub async fn update_category(
    pool: &PgPool,
    id: Uuid,
    tenant_id: Uuid,
    payload: UpdateCategoryRequest,
) -> AppResult<(Category, Vec<TagResponse>)> {
    // Verify category exists and belongs to tenant
    let _existing = get_category(pool, id, tenant_id).await?;

    // Validate parent category if being changed
    if let Some(parent_id) = payload.parent_category_id {
        // Cannot set self as parent
        if parent_id == id {
            return Err(AppError::Validation(
                "Category cannot be its own parent".to_string(),
            ));
        }

        // Parent must exist and belong to tenant
        let _parent = get_category(pool, parent_id, tenant_id).await?;
    }

    // Validate name is not empty if being updated
    if let Some(ref name) = payload.name_pt {
        if name.trim().is_empty() {
            return Err(AppError::Validation(
                "Category name (Portuguese) cannot be empty".to_string(),
            ));
        }
    }

    // Extract tags before updating
    let tag_inputs = payload.tags.clone();

    // Update category
    let category = category_repository::update(pool, id, tenant_id, &payload).await?;

    // Update tags if provided
    let tags = if let Some(inputs) = tag_inputs {
        let tags = tag_service::set_category_tags(pool, tenant_id, id, inputs).await?;
        tags.iter().map(|t| t.to_response("pt")).collect()
    } else {
        // Return existing tags
        let tags = tag_service::get_category_tags(pool, id).await?;
        tags.iter().map(|t| t.to_response("pt")).collect()
    };

    Ok((category, tags))
}

/// Activate a category
pub async fn activate_category(pool: &PgPool, id: Uuid, tenant_id: Uuid) -> AppResult<Category> {
    // Verify category exists
    let _existing = get_category(pool, id, tenant_id).await?;
    category_repository::update_status(pool, id, tenant_id, true).await
}

/// Deactivate a category
pub async fn deactivate_category(pool: &PgPool, id: Uuid, tenant_id: Uuid) -> AppResult<Category> {
    // Verify category exists
    let _existing = get_category(pool, id, tenant_id).await?;
    category_repository::update_status(pool, id, tenant_id, false).await
}

/// Reorder categories
pub async fn reorder_categories(
    pool: &PgPool,
    tenant_id: Uuid,
    orders: Vec<(Uuid, i32)>,
) -> AppResult<()> {
    // Validate all categories belong to tenant
    for (id, _) in &orders {
        let _category = get_category(pool, *id, tenant_id).await?;
    }

    category_repository::update_display_orders(pool, tenant_id, &orders).await
}

/// Delete a category
pub async fn delete_category(
    pool: &PgPool,
    id: Uuid,
    tenant_id: Uuid,
    force: bool,
) -> AppResult<()> {
    // Verify category exists
    let _existing = get_category(pool, id, tenant_id).await?;

    // Check if has menu items
    if category_repository::has_menu_items(pool, id).await? {
        if !force {
            return Err(AppError::Conflict(
                "Category has menu items. Use force=true to delete anyway.".to_string(),
            ));
        }
    }

    // Check if has subcategories
    if category_repository::has_subcategories(pool, id).await? {
        if !force {
            return Err(AppError::Conflict(
                "Category has subcategories. Use force=true to delete anyway.".to_string(),
            ));
        }
    }

    category_repository::delete(pool, id, tenant_id).await
}

/// Get category statistics
pub async fn get_category_stats(pool: &PgPool, tenant_id: Uuid) -> AppResult<CategoryStats> {
    let total = category_repository::count_by_tenant(pool, tenant_id).await?;
    let active = category_repository::count_active_by_tenant(pool, tenant_id).await?;

    Ok(CategoryStats {
        total,
        active,
        inactive: total - active,
    })
}

/// Category statistics
#[derive(Debug, serde::Serialize)]
pub struct CategoryStats {
    pub total: i64,
    pub active: i64,
    pub inactive: i64,
}
