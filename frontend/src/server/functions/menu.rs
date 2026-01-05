//! Menu Server Functions
//!
//! Server functions for fetching menu data (public cardápio).
//! These call the backend API to get real data from the database.

use dioxus::prelude::*;
use menudigital_shared::{CategoryResponse, MenuItemResponse, TenantPublicResponse};

/// Backend API base URL (configured via environment variable)
#[cfg(not(target_arch = "wasm32"))]
fn get_backend_url() -> String {
    std::env::var("API_URL").unwrap_or_else(|_| "http://backend:3001".to_string())
}

/// Get tenant by slug (public)
#[server(GetTenantBySlug)]
pub async fn get_tenant_by_slug(slug: String) -> Result<TenantPublicResponse, ServerFnError> {
    let backend_url = get_backend_url();
    let url = format!("{}/api/v1/public/tenants/{}", backend_url, slug);

    let client = reqwest::Client::new();
    let response = client.get(&url).send().await.map_err(|e| {
        ServerFnError::new(format!("Erro de conexão: {}", e))
    })?;

    if response.status().is_success() {
        let tenant: TenantPublicResponse = response.json().await.map_err(|e| {
            ServerFnError::new(format!("Erro ao processar resposta: {}", e))
        })?;
        Ok(tenant)
    } else if response.status().as_u16() == 404 {
        Err(ServerFnError::new("Restaurante não encontrado"))
    } else {
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        Err(ServerFnError::new(format!(
            "Erro do servidor: {} - {}",
            status, body
        )))
    }
}

/// Get all categories for a tenant (public)
#[server(GetPublicCategories)]
pub async fn get_public_categories(
    tenant_slug: String,
    _lang: Option<String>,
) -> Result<Vec<CategoryResponse>, ServerFnError> {
    let backend_url = get_backend_url();
    let url = format!(
        "{}/api/v1/public/tenants/{}/categories",
        backend_url, tenant_slug
    );

    let client = reqwest::Client::new();
    let response = client.get(&url).send().await.map_err(|e| {
        ServerFnError::new(format!("Erro de conexão: {}", e))
    })?;

    if response.status().is_success() {
        let categories: Vec<CategoryResponse> = response.json().await.map_err(|e| {
            ServerFnError::new(format!("Erro ao processar resposta: {}", e))
        })?;
        Ok(categories)
    } else if response.status().as_u16() == 404 {
        Err(ServerFnError::new("Restaurante não encontrado"))
    } else {
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        Err(ServerFnError::new(format!(
            "Erro do servidor: {} - {}",
            status, body
        )))
    }
}

/// Get menu items for a tenant (public)
#[server(GetPublicMenuItems)]
pub async fn get_public_menu_items(
    tenant_slug: String,
    category_id: Option<String>,
    _lang: Option<String>,
    featured_only: Option<bool>,
) -> Result<Vec<MenuItemResponse>, ServerFnError> {
    let backend_url = get_backend_url();
    let mut url = format!(
        "{}/api/v1/public/tenants/{}/menu-items",
        backend_url, tenant_slug
    );

    // Add query parameters
    let mut params = vec![];
    if let Some(cat_id) = category_id {
        params.push(format!("category_id={}", cat_id));
    }
    if let Some(true) = featured_only {
        params.push("featured_only=true".to_string());
    }
    if !params.is_empty() {
        url.push('?');
        url.push_str(&params.join("&"));
    }

    let client = reqwest::Client::new();
    let response = client.get(&url).send().await.map_err(|e| {
        ServerFnError::new(format!("Erro de conexão: {}", e))
    })?;

    if response.status().is_success() {
        let items: Vec<MenuItemResponse> = response.json().await.map_err(|e| {
            ServerFnError::new(format!("Erro ao processar resposta: {}", e))
        })?;
        Ok(items)
    } else if response.status().as_u16() == 404 {
        Err(ServerFnError::new("Restaurante não encontrado"))
    } else {
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        Err(ServerFnError::new(format!(
            "Erro do servidor: {} - {}",
            status, body
        )))
    }
}

/// Get a single menu item by ID (public)
#[server(GetPublicMenuItem)]
pub async fn get_public_menu_item(
    tenant_slug: String,
    item_id: String,
    _lang: Option<String>,
) -> Result<MenuItemResponse, ServerFnError> {
    let backend_url = get_backend_url();
    let url = format!(
        "{}/api/v1/public/tenants/{}/menu-items/{}",
        backend_url, tenant_slug, item_id
    );

    let client = reqwest::Client::new();
    let response = client.get(&url).send().await.map_err(|e| {
        ServerFnError::new(format!("Erro de conexão: {}", e))
    })?;

    if response.status().is_success() {
        let item: MenuItemResponse = response.json().await.map_err(|e| {
            ServerFnError::new(format!("Erro ao processar resposta: {}", e))
        })?;
        Ok(item)
    } else if response.status().as_u16() == 404 {
        Err(ServerFnError::new("Item não encontrado"))
    } else {
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        Err(ServerFnError::new(format!(
            "Erro do servidor: {} - {}",
            status, body
        )))
    }
}

/// Search menu items (public)
#[server(SearchPublicMenuItems)]
pub async fn search_public_menu_items(
    tenant_slug: String,
    query: String,
    _lang: Option<String>,
) -> Result<Vec<MenuItemResponse>, ServerFnError> {
    // Get all items and filter client-side for now
    // TODO: Add search endpoint to backend API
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
