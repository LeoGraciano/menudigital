//! Tag Service
//!
//! Business logic for tags.

use sqlx::PgPool;
use uuid::Uuid;

use crate::server::error::{AppError, AppResult};
use crate::server::models::tag::{
    CreateTagRequest, Tag, TagInput, UpdateTagRequest, normalize_tag_name,
};
use crate::server::repositories::tag_repository;

/// Create a new tag
pub async fn create_tag(
    pool: &PgPool,
    tenant_id: Uuid,
    payload: CreateTagRequest,
) -> AppResult<Tag> {
    // Normalize tag name
    let name = normalize_tag_name(&payload.name);

    if name.is_empty() {
        return Err(AppError::Validation("Tag name is required".to_string()));
    }

    if payload.display_name_pt.trim().is_empty() {
        return Err(AppError::Validation(
            "Tag display name (Portuguese) is required".to_string(),
        ));
    }

    // Check if tag already exists
    if tag_repository::find_by_name_and_tenant(pool, &name, tenant_id)
        .await?
        .is_some()
    {
        return Err(AppError::Conflict(format!("Tag '{}' already exists", name)));
    }

    let normalized_payload = CreateTagRequest {
        name,
        display_name_pt: payload.display_name_pt,
        display_name_en: payload.display_name_en,
        color: payload.color,
        icon: payload.icon,
    };

    tag_repository::create(pool, tenant_id, &normalized_payload).await
}

/// Get tag by ID
pub async fn get_tag(pool: &PgPool, id: Uuid, tenant_id: Uuid) -> AppResult<Tag> {
    tag_repository::find_by_id_and_tenant(pool, id, tenant_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Tag not found".to_string()))
}

/// Get tag by name
pub async fn get_tag_by_name(pool: &PgPool, name: &str, tenant_id: Uuid) -> AppResult<Tag> {
    let normalized = normalize_tag_name(name);
    tag_repository::find_by_name_and_tenant(pool, &normalized, tenant_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Tag not found".to_string()))
}

/// List all tags for a tenant
pub async fn list_tags(pool: &PgPool, tenant_id: Uuid, active_only: bool) -> AppResult<Vec<Tag>> {
    if active_only {
        tag_repository::find_active_by_tenant(pool, tenant_id).await
    } else {
        tag_repository::find_by_tenant(pool, tenant_id).await
    }
}

/// Update a tag
pub async fn update_tag(
    pool: &PgPool,
    id: Uuid,
    tenant_id: Uuid,
    payload: UpdateTagRequest,
) -> AppResult<Tag> {
    // Verify tag exists
    let _existing = get_tag(pool, id, tenant_id).await?;

    // Validate display name if being updated
    if let Some(ref name) = payload.display_name_pt {
        if name.trim().is_empty() {
            return Err(AppError::Validation(
                "Tag display name (Portuguese) cannot be empty".to_string(),
            ));
        }
    }

    tag_repository::update(
        pool,
        id,
        tenant_id,
        payload.display_name_pt.as_deref(),
        payload.display_name_en.as_deref(),
        payload.color.as_deref(),
        payload.icon.as_deref(),
    )
    .await
}

/// Activate a tag
pub async fn activate_tag(pool: &PgPool, id: Uuid, tenant_id: Uuid) -> AppResult<Tag> {
    let _existing = get_tag(pool, id, tenant_id).await?;
    tag_repository::update_status(pool, id, tenant_id, true).await
}

/// Deactivate a tag
pub async fn deactivate_tag(pool: &PgPool, id: Uuid, tenant_id: Uuid) -> AppResult<Tag> {
    let _existing = get_tag(pool, id, tenant_id).await?;
    tag_repository::update_status(pool, id, tenant_id, false).await
}

/// Delete a tag
pub async fn delete_tag(pool: &PgPool, id: Uuid, tenant_id: Uuid, force: bool) -> AppResult<()> {
    let _existing = get_tag(pool, id, tenant_id).await?;

    // Check usage
    let (cat_count, item_count) = tag_repository::count_tag_usage(pool, id).await?;
    if (cat_count > 0 || item_count > 0) && !force {
        return Err(AppError::Conflict(format!(
            "Tag is used by {} categories and {} items. Use force=true to delete anyway.",
            cat_count, item_count
        )));
    }

    tag_repository::delete(pool, id, tenant_id).await
}

/// Process tag inputs (existing IDs or new tags) and return list of tag IDs
/// Creates new tags as needed
pub async fn process_tag_inputs(
    pool: &PgPool,
    tenant_id: Uuid,
    inputs: Vec<TagInput>,
) -> AppResult<Vec<Uuid>> {
    let mut tag_ids = Vec::new();

    for input in inputs {
        let tag_id = match input {
            TagInput::Existing(id) => {
                // Verify tag exists and belongs to tenant
                let _tag = get_tag(pool, id, tenant_id).await?;
                id
            }
            TagInput::New(create_req) => {
                // Try to find existing tag with same name
                let name = normalize_tag_name(&create_req.name);
                match tag_repository::find_by_name_and_tenant(pool, &name, tenant_id).await? {
                    Some(existing) => existing.id,
                    None => {
                        // Create new tag
                        let tag = create_tag(pool, tenant_id, create_req).await?;
                        tag.id
                    }
                }
            }
        };

        if !tag_ids.contains(&tag_id) {
            tag_ids.push(tag_id);
        }
    }

    Ok(tag_ids)
}

/// Get tags for a category
pub async fn get_category_tags(pool: &PgPool, category_id: Uuid) -> AppResult<Vec<Tag>> {
    tag_repository::find_tags_by_category(pool, category_id).await
}

/// Set tags for a category
pub async fn set_category_tags(
    pool: &PgPool,
    tenant_id: Uuid,
    category_id: Uuid,
    tag_inputs: Vec<TagInput>,
) -> AppResult<Vec<Tag>> {
    let tag_ids = process_tag_inputs(pool, tenant_id, tag_inputs).await?;
    tag_repository::set_category_tags(pool, category_id, &tag_ids).await?;
    tag_repository::find_tags_by_category(pool, category_id).await
}

/// Get tags for a menu item
pub async fn get_menu_item_tags(pool: &PgPool, menu_item_id: Uuid) -> AppResult<Vec<Tag>> {
    tag_repository::find_tags_by_menu_item(pool, menu_item_id).await
}

/// Set tags for a menu item
pub async fn set_menu_item_tags(
    pool: &PgPool,
    tenant_id: Uuid,
    menu_item_id: Uuid,
    tag_inputs: Vec<TagInput>,
) -> AppResult<Vec<Tag>> {
    let tag_ids = process_tag_inputs(pool, tenant_id, tag_inputs).await?;
    tag_repository::set_menu_item_tags(pool, menu_item_id, &tag_ids).await?;
    tag_repository::find_tags_by_menu_item(pool, menu_item_id).await
}

/// Remove all tags from a menu item
pub async fn remove_all_menu_item_tags(pool: &PgPool, menu_item_id: Uuid) -> AppResult<()> {
    tag_repository::remove_all_tags_from_menu_item(pool, menu_item_id).await
}
