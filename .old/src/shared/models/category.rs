//! Category Models
//!
//! Types for menu categories shared between backend and frontend.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Response de categoria (para frontend)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CategoryResponse {
    pub id: String,
    pub parent_category_id: Option<String>,
    pub name: String,
    pub name_pt: String,
    pub name_en: Option<String>,
    pub description: Option<String>,
    pub description_pt: Option<String>,
    pub description_en: Option<String>,
    pub image_url: Option<String>,
    pub display_order: i32,
    pub is_active: bool,
    pub item_count: i32,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

/// Categoria com subcategorias aninhadas
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CategoryWithChildren {
    #[serde(flatten)]
    pub category: CategoryResponse,
    pub children: Vec<CategoryResponse>,
}
