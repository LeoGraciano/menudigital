//! Menu Server Functions
//!
//! Server functions for fetching menu data (public cardápio).
//! These access the database directly via repositories.

use crate::shared::{CategoryResponse, MenuItemResponse, TenantPublicResponse};
#[cfg(feature = "server")]
use crate::shared::TenantTheme;
use dioxus::prelude::*;

/// Get tenant by slug (public)
#[server]
pub async fn get_tenant_by_slug(slug: String) -> Result<TenantPublicResponse, ServerFnError> {
    use crate::{get_pool, repositories::tenant_repository};

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    let tenant = tenant_repository::find_by_slug(pool, &slug)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro no banco: {}", e)))?
        .ok_or_else(|| ServerFnError::new("Restaurante não encontrado"))?;

    // Check if tenant is active
    if tenant.status != "active" && tenant.status != "trial" {
        return Err(ServerFnError::new("Restaurante não disponível"));
    }

    // Extract theme from settings if available
    let theme: Option<TenantTheme> = tenant
        .settings
        .as_ref()
        .and_then(|s| s.get("theme"))
        .and_then(|t| serde_json::from_value(t.clone()).ok());

    Ok(TenantPublicResponse {
        id: tenant.id.to_string(),
        slug: tenant.slug,
        name: tenant.name,
        business_type: tenant.business_type,
        logo_url: tenant.logo_url,
        default_language: tenant.default_language,
        theme,
    })
}

/// Get all categories for a tenant (public)
#[server]
pub async fn get_public_categories(
    tenant_slug: String,
    _lang: Option<String>,
) -> Result<Vec<CategoryResponse>, ServerFnError> {
    use crate::{
        get_pool,
        repositories::{category_repository, menu_item_repository, tenant_repository},
    };

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Get tenant by slug
    let tenant = tenant_repository::find_by_slug(pool, &tenant_slug)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro no banco: {}", e)))?
        .ok_or_else(|| ServerFnError::new("Restaurante não encontrado"))?;

    if tenant.status != "active" && tenant.status != "trial" {
        return Err(ServerFnError::new("Restaurante não disponível"));
    }

    // Get active categories for tenant
    let categories = category_repository::find_active_by_tenant(pool, tenant.id)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao buscar categorias: {}", e)))?;

    let mut response: Vec<CategoryResponse> = Vec::with_capacity(categories.len());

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

    Ok(response)
}

/// Get menu items for a tenant (public)
#[server]
pub async fn get_public_menu_items(
    tenant_slug: String,
    category_id: Option<String>,
    _lang: Option<String>,
    featured_only: Option<bool>,
) -> Result<Vec<MenuItemResponse>, ServerFnError> {
    use crate::{
        get_pool,
        models::menu_item::MenuItemQuery,
        repositories::{menu_item_repository, tag_repository, tenant_repository},
    };
    use uuid::Uuid;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Get tenant by slug
    let tenant = tenant_repository::find_by_slug(pool, &tenant_slug)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro no banco: {}", e)))?
        .ok_or_else(|| ServerFnError::new("Restaurante não encontrado"))?;

    if tenant.status != "active" && tenant.status != "trial" {
        return Err(ServerFnError::new("Restaurante não disponível"));
    }

    // Parse category_id if provided
    let cat_id = category_id.as_ref().and_then(|id| Uuid::parse_str(id).ok());

    // Build query
    let menu_query = MenuItemQuery {
        category_id: cat_id,
        is_available: Some(true),
        is_featured: if featured_only.unwrap_or(false) {
            Some(true)
        } else {
            None
        },
        ..Default::default()
    };

    // Get menu items
    let items = menu_item_repository::find_by_tenant(pool, tenant.id, &menu_query)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao buscar itens: {}", e)))?;

    let mut response: Vec<MenuItemResponse> = Vec::with_capacity(items.len());

    for item in items {
        let allergens: Vec<String> = item
            .allergens
            .as_ref()
            .and_then(|v| serde_json::from_value(v.clone()).ok())
            .unwrap_or_default();

        // Load tags for this item
        let tags: Vec<crate::shared::TagResponse> =
            tag_repository::find_tags_by_menu_item(pool, item.id)
                .await
                .unwrap_or_default()
                .into_iter()
                .map(|t| crate::shared::TagResponse {
                    id: t.id.to_string(),
                    name: t.name,
                    color: t.color,
                })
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

    Ok(response)
}

/// Get a single menu item by ID (public)
#[server]
pub async fn get_public_menu_item(
    tenant_slug: String,
    item_id: String,
    _lang: Option<String>,
) -> Result<MenuItemResponse, ServerFnError> {
    use crate::{
        get_pool,
        repositories::{menu_item_repository, tenant_repository},
    };
    use uuid::Uuid;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Verify tenant exists and is active
    let tenant = tenant_repository::find_by_slug(pool, &tenant_slug)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro no banco: {}", e)))?
        .ok_or_else(|| ServerFnError::new("Restaurante não encontrado"))?;

    if tenant.status != "active" && tenant.status != "trial" {
        return Err(ServerFnError::new("Restaurante não disponível"));
    }

    // Parse item_id
    let item_uuid =
        Uuid::parse_str(&item_id).map_err(|_| ServerFnError::new("ID do item inválido"))?;

    // Get menu item
    let item = menu_item_repository::find_by_id_and_tenant(pool, item_uuid, tenant.id)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao buscar item: {}", e)))?
        .ok_or_else(|| ServerFnError::new("Item não encontrado"))?;

    let allergens: Vec<String> = item
        .allergens
        .as_ref()
        .and_then(|v| serde_json::from_value(v.clone()).ok())
        .unwrap_or_default();

    Ok(MenuItemResponse {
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
    })
}

/// Search menu items (public)
#[server]
pub async fn search_public_menu_items(
    tenant_slug: String,
    query: String,
    _lang: Option<String>,
) -> Result<Vec<MenuItemResponse>, ServerFnError> {
    // Get all items and filter
    let items = get_public_menu_items(tenant_slug, None, _lang, None).await?;
    let query_lower = query.to_lowercase();

    let results: Vec<MenuItemResponse> = items
        .into_iter()
        .filter(|item| {
            item.name.to_lowercase().contains(&query_lower)
                || item
                    .description
                    .as_ref()
                    .map(|d| d.to_lowercase().contains(&query_lower))
                    .unwrap_or(false)
                || item
                    .tags
                    .iter()
                    .any(|t| t.name.to_lowercase().contains(&query_lower))
        })
        .collect();

    Ok(results)
}


/// Public tenant info for the restaurant catalog on the landing page
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct PublicTenantInfo {
    pub slug: String,
    pub name: String,
    pub business_type: String,
}

/// Get active tenants for the public restaurant catalog
#[server]
pub async fn get_public_tenants() -> Result<Vec<PublicTenantInfo>, ServerFnError> {
    use crate::db::get_pool;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    let tenants: Vec<(String, String, String)> = sqlx::query_as(
        r#"
        SELECT slug, name, business_type
        FROM tenants
        WHERE status = 'active'
        ORDER BY name ASC
        LIMIT 20
        "#,
    )
    .fetch_all(pool)
    .await
    .map_err(|e| ServerFnError::new(format!("Erro ao buscar restaurantes: {}", e)))?;

    Ok(tenants
        .into_iter()
        .map(|(slug, name, business_type)| PublicTenantInfo {
            slug,
            name,
            business_type,
        })
        .collect())
}
