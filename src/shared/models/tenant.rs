//! Tenant Models
//!
//! Types for tenant (restaurant) shared between backend and frontend.

use serde::{Deserialize, Serialize};

/// Response de tenant público (para cardápio)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TenantPublicResponse {
    pub id: String,
    pub slug: String,
    pub name: String,
    pub business_type: String,
    pub logo_url: Option<String>,
    pub default_language: String,
    pub theme: Option<TenantTheme>,
}

/// Tema personalizado do tenant
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct TenantTheme {
    pub primary_color: Option<String>,
    pub secondary_color: Option<String>,
    pub accent_color: Option<String>,
    pub font_family: Option<String>,
}
