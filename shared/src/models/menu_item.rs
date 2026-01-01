//! Menu Item Models
//!
//! Types for menu items shared between backend and frontend.

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

/// Destino de preparo do item
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum ItemDestination {
    #[default]
    Kitchen,
    Bar,
    Both,
}

impl ItemDestination {
    pub fn as_str(&self) -> &'static str {
        match self {
            ItemDestination::Kitchen => "kitchen",
            ItemDestination::Bar => "bar",
            ItemDestination::Both => "both",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s.to_lowercase().as_str() {
            "kitchen" => Some(ItemDestination::Kitchen),
            "bar" => Some(ItemDestination::Bar),
            "both" => Some(ItemDestination::Both),
            _ => None,
        }
    }
}

/// Response de item do cardápio (para frontend)
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MenuItemResponse {
    pub id: String,
    pub category_id: String,
    pub internal_code: Option<String>,

    /// Nome no idioma solicitado
    pub name: String,
    pub name_pt: String,
    pub name_en: Option<String>,

    /// Descrição no idioma solicitado
    pub description: Option<String>,
    pub description_pt: Option<String>,
    pub description_en: Option<String>,

    /// Descrição curta no idioma solicitado
    pub short_description: Option<String>,
    pub short_description_pt: Option<String>,
    pub short_description_en: Option<String>,

    pub price: Decimal,
    pub promotional_price: Option<Decimal>,
    /// Preço efetivo (promocional se existir, senão normal)
    pub effective_price: Decimal,
    /// Se está em promoção
    pub is_on_sale: bool,

    pub image_url: Option<String>,

    pub prep_time_minutes: Option<i32>,
    pub calories: Option<i32>,
    pub allergens: Vec<String>,

    pub is_featured: bool,
    pub is_available: bool,
    pub display_order: i32,
    pub destination: String,

    pub tags: Vec<TagResponse>,

    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

/// Tag response simplificada
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TagResponse {
    pub id: String,
    pub name: String,
    pub color: Option<String>,
}
