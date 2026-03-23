//! REST API Client for Mobile
//!
//! Thin async client over the REST API exposed by `packages/api/src/rest/`.
//! Reads the server base URL from the `API_BASE_URL` environment variable
//! (default: `http://localhost:8080`).
// Public API surface — functions not yet wired into screens are intentional.
#![allow(dead_code)]

use std::time::Duration;

use serde::Serialize;

use ::api::functions::auth::{AuthUser, MobileAuthResponse, MobileRefreshResponse};
use ::api::functions::dashboard::DashboardStats;
use ::api::functions::kds::KdsOrderEvent;
use ::api::shared::{CategoryResponse, MenuItemResponse};
use ::api::shared::models::{
    order::{OrderResponse, UpdateOrderStatusRequest},
    qr_code::QrLookupResponse,
    table::TableResponse,
};

/// Default HTTP timeout for API requests (10 seconds)
const DEFAULT_TIMEOUT_SECS: u64 = 10;

/// Base URL for the REST API (defaults to localhost for development)
pub fn api_base() -> String {
    std::env::var("API_BASE_URL").unwrap_or_else(|_| "http://localhost:8080".to_string())
}

/// Create HTTP client with timeout configured
fn http_client() -> reqwest::Client {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(DEFAULT_TIMEOUT_SECS))
        .build()
        .expect("Failed to create HTTP client")
}

// ============================================================================
// Request/response types not covered by shared models
// ============================================================================

#[derive(Serialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct RefreshRequest {
    pub refresh_token: String,
}

// ============================================================================
// Error type
// ============================================================================

#[derive(Debug, Clone)]
pub struct ApiClientError(pub String);

impl std::fmt::Display for ApiClientError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<reqwest::Error> for ApiClientError {
    fn from(e: reqwest::Error) -> Self {
        Self(e.to_string())
    }
}

impl From<serde_json::Error> for ApiClientError {
    fn from(e: serde_json::Error) -> Self {
        Self(e.to_string())
    }
}

type Result<T> = std::result::Result<T, ApiClientError>;

// ============================================================================
// Auth endpoints
// ============================================================================

pub async fn login(email: String, password: String) -> Result<MobileAuthResponse> {
    let res = http_client()
        .post(format!("{}/api/auth/login", api_base()))
        .json(&LoginRequest { email, password })
        .send()
        .await?;

    if !res.status().is_success() {
        let msg = res.text().await.unwrap_or_else(|_| "Login failed".to_string());
        return Err(ApiClientError(msg));
    }

    Ok(res.json::<MobileAuthResponse>().await?)
}

pub async fn refresh(token: String) -> Result<MobileRefreshResponse> {
    let res = http_client()
        .post(format!("{}/api/auth/refresh", api_base()))
        .json(&RefreshRequest { refresh_token: token })
        .send()
        .await?;

    if !res.status().is_success() {
        return Err(ApiClientError("Refresh failed".to_string()));
    }

    Ok(res.json::<MobileRefreshResponse>().await?)
}

pub async fn logout(access_token: &str) -> Result<()> {
    http_client()
        .post(format!("{}/api/auth/logout", api_base()))
        .bearer_auth(access_token)
        .send()
        .await?;
    Ok(())
}

pub async fn get_me(access_token: &str) -> Result<AuthUser> {
    let res = http_client()
        .get(format!("{}/api/auth/me", api_base()))
        .bearer_auth(access_token)
        .send()
        .await?;

    if !res.status().is_success() {
        return Err(ApiClientError("Unauthorized".to_string()));
    }

    Ok(res.json::<AuthUser>().await?)
}

// ============================================================================
// Tables
// ============================================================================

pub async fn get_tables(access_token: &str, unit_id: &str) -> Result<Vec<TableResponse>> {
    let res = http_client()
        .get(format!("{}/api/tables", api_base()))
        .bearer_auth(access_token)
        .query(&[("unit_id", unit_id)])
        .send()
        .await?;

    if !res.status().is_success() {
        return Err(ApiClientError("Failed to fetch tables".to_string()));
    }

    Ok(res.json::<Vec<TableResponse>>().await?)
}

// ============================================================================
// Orders
// ============================================================================

pub async fn get_orders(access_token: &str, unit_id: &str) -> Result<Vec<OrderResponse>> {
    let res = http_client()
        .get(format!("{}/api/orders", api_base()))
        .bearer_auth(access_token)
        .query(&[("unit_id", unit_id)])
        .send()
        .await?;

    if !res.status().is_success() {
        return Err(ApiClientError("Failed to fetch orders".to_string()));
    }

    Ok(res.json::<Vec<OrderResponse>>().await?)
}

pub async fn update_order_status(
    access_token: &str,
    order_id: &str,
    status: ::api::shared::models::order::OrderStatus,
) -> Result<OrderResponse> {
    let res = http_client()
        .patch(format!("{}/api/orders/{}/status", api_base(), order_id))
        .bearer_auth(access_token)
        .json(&UpdateOrderStatusRequest { status })
        .send()
        .await?;

    if !res.status().is_success() {
        let msg = res.text().await.unwrap_or_else(|_| "Update failed".to_string());
        return Err(ApiClientError(msg));
    }

    Ok(res.json::<OrderResponse>().await?)
}

// ============================================================================
// Menu
// ============================================================================

pub async fn get_categories(access_token: &str) -> Result<Vec<CategoryResponse>> {
    let res = http_client()
        .get(format!("{}/api/menu/categories", api_base()))
        .bearer_auth(access_token)
        .send()
        .await?;

    if !res.status().is_success() {
        return Err(ApiClientError("Failed to fetch categories".to_string()));
    }

    Ok(res.json::<Vec<CategoryResponse>>().await?)
}

pub async fn get_menu_items(
    access_token: &str,
    category_id: Option<&str>,
) -> Result<Vec<MenuItemResponse>> {
    let mut req = http_client()
        .get(format!("{}/api/menu/items", api_base()))
        .bearer_auth(access_token);

    if let Some(cat) = category_id {
        req = req.query(&[("category_id", cat)]);
    }

    let res = req.send().await?;

    if !res.status().is_success() {
        return Err(ApiClientError("Failed to fetch menu items".to_string()));
    }

    Ok(res.json::<Vec<MenuItemResponse>>().await?)
}

// ============================================================================
// KDS
// ============================================================================

pub async fn get_kds_orders(access_token: &str, unit_id: &str) -> Result<Vec<KdsOrderEvent>> {
    let res = http_client()
        .get(format!("{}/api/kds/orders", api_base()))
        .bearer_auth(access_token)
        .query(&[("unit_id", unit_id)])
        .send()
        .await?;

    if !res.status().is_success() {
        return Err(ApiClientError("Failed to fetch KDS orders".to_string()));
    }

    Ok(res.json::<Vec<KdsOrderEvent>>().await?)
}

// ============================================================================
// Dashboard
// ============================================================================

pub async fn get_dashboard_stats(access_token: &str) -> Result<DashboardStats> {
    let res = http_client()
        .get(format!("{}/api/dashboard/stats", api_base()))
        .bearer_auth(access_token)
        .send()
        .await?;

    if !res.status().is_success() {
        return Err(ApiClientError("Failed to fetch stats".to_string()));
    }

    Ok(res.json::<DashboardStats>().await?)
}

// ============================================================================
// QR Code lookup (T5.3)
// ============================================================================

/// Looks up a QR code by its hash obtained from the camera scanner.
pub async fn lookup_qr(access_token: &str, hash: &str) -> Result<QrLookupResponse> {
    let res = http_client()
        .get(format!("{}/api/qr/{}", api_base(), hash))
        .bearer_auth(access_token)
        .send()
        .await?;

    if res.status().as_u16() == 404 {
        return Err(ApiClientError("QR Code não encontrado".to_string()));
    }

    if !res.status().is_success() {
        let msg = res.text().await.unwrap_or_else(|_| "Lookup failed".to_string());
        return Err(ApiClientError(msg));
    }

    Ok(res.json::<QrLookupResponse>().await?)
}

// ============================================================================
// Device token registration (T5.1)
// ============================================================================

#[derive(serde::Serialize)]
struct RegisterTokenBody {
    token: String,
    platform: String,
}

#[derive(serde::Serialize)]
struct UnregisterTokenBody {
    token: String,
}

/// Registers a push notification device token with the server.
pub async fn register_device_token(
    access_token: &str,
    token: &str,
    platform: &str,
) -> Result<()> {
    let res = http_client()
        .post(format!("{}/api/notifications/register", api_base()))
        .bearer_auth(access_token)
        .json(&RegisterTokenBody { token: token.to_string(), platform: platform.to_string() })
        .send()
        .await?;

    if !res.status().is_success() {
        return Err(ApiClientError("Token registration failed".to_string()));
    }

    Ok(())
}

/// Unregisters a push notification device token.
pub async fn unregister_device_token(access_token: &str, token: &str) -> Result<()> {
    let res = http_client()
        .post(format!("{}/api/notifications/unregister", api_base()))
        .bearer_auth(access_token)
        .json(&UnregisterTokenBody { token: token.to_string() })
        .send()
        .await?;

    if !res.status().is_success() {
        return Err(ApiClientError("Token unregistration failed".to_string()));
    }

    Ok(())
}
