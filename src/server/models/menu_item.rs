//! Menu Item Model
//!
//! Representa itens do cardápio digital.
//!
//! Exemplos: "Filé Mignon", "Caipirinha", "Petit Gateau"
//!
//! Características:
//! - Multi-idioma (PT-BR obrigatório, EN opcional)
//! - Pertence a uma categoria
//! - Suporta preço promocional
//! - Destino de preparo (cozinha, bar, ambos)
//! - Tags para busca e indexação
//! - Informações nutricionais e alérgenos

use chrono::{DateTime, Utc};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use crate::server::models::tag::{TagInput, TagResponse};

/// Destino de preparo do item
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ItemDestination {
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

impl Default for ItemDestination {
    fn default() -> Self {
        ItemDestination::Kitchen
    }
}

/// Menu Item entity - representa um item do cardápio
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct MenuItem {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub category_id: Uuid,

    /// Código interno do item (ex: "PRI001", "BEB002")
    pub internal_code: Option<String>,

    /// Nome em português (obrigatório)
    pub name_pt: String,
    /// Nome em inglês (opcional)
    pub name_en: Option<String>,

    /// Descrição completa em português
    pub description_pt: Option<String>,
    /// Descrição completa em inglês
    pub description_en: Option<String>,

    /// Descrição curta em português (max 150 chars)
    pub short_description_pt: Option<String>,
    /// Descrição curta em inglês (max 150 chars)
    pub short_description_en: Option<String>,

    /// Preço normal
    pub price: Decimal,
    /// Preço promocional (se aplicável)
    pub promotional_price: Option<Decimal>,

    /// URL da imagem principal
    pub image_url: Option<String>,
    /// URLs de imagens adicionais (JSON array)
    pub additional_images: Option<serde_json::Value>,

    /// Tempo de preparo em minutos
    pub prep_time_minutes: Option<i32>,
    /// Calorias
    pub calories: Option<i32>,
    /// Informações nutricionais (JSON)
    pub nutritional_info: Option<serde_json::Value>,
    /// Alérgenos (JSON array: ["gluten", "lactose", "nuts"])
    pub allergens: Option<serde_json::Value>,
    /// Tags legadas (JSON array) - preferir usar a tabela menu_item_tags
    pub tags: Option<serde_json::Value>,

    /// Item em destaque
    pub is_featured: bool,
    /// Item disponível para pedidos
    pub is_available: bool,
    /// Ordem de exibição
    pub display_order: Option<i32>,

    /// Destino de preparo: "kitchen", "bar", "both"
    pub destination: String,

    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

/// Request para criar um novo item do cardápio
#[derive(Debug, Deserialize)]
pub struct CreateMenuItemRequest {
    /// ID da categoria (obrigatório)
    pub category_id: Uuid,

    /// Código interno (opcional)
    pub internal_code: Option<String>,

    /// Nome em português (obrigatório)
    pub name_pt: String,
    /// Nome em inglês (opcional)
    pub name_en: Option<String>,

    /// Descrição completa em português
    pub description_pt: Option<String>,
    /// Descrição completa em inglês
    pub description_en: Option<String>,

    /// Descrição curta em português
    pub short_description_pt: Option<String>,
    /// Descrição curta em inglês
    pub short_description_en: Option<String>,

    /// Preço (obrigatório)
    pub price: Decimal,
    /// Preço promocional
    pub promotional_price: Option<Decimal>,

    /// URL da imagem principal
    pub image_url: Option<String>,
    /// URLs de imagens adicionais
    pub additional_images: Option<serde_json::Value>,

    /// Tempo de preparo em minutos
    pub prep_time_minutes: Option<i32>,
    /// Calorias
    pub calories: Option<i32>,
    /// Informações nutricionais
    pub nutritional_info: Option<serde_json::Value>,
    /// Alérgenos
    pub allergens: Option<Vec<String>>,

    /// Item em destaque (default false)
    pub is_featured: Option<bool>,
    /// Item disponível (default true)
    pub is_available: Option<bool>,
    /// Ordem de exibição (default 0)
    pub display_order: Option<i32>,

    /// Destino de preparo (default "kitchen")
    pub destination: Option<String>,

    /// Tags (ID existente ou criar nova inline)
    pub tags: Option<Vec<TagInput>>,
}

/// Request para atualizar um item do cardápio
#[derive(Debug, Deserialize)]
pub struct UpdateMenuItemRequest {
    pub category_id: Option<Uuid>,
    pub internal_code: Option<String>,

    pub name_pt: Option<String>,
    pub name_en: Option<String>,

    pub description_pt: Option<String>,
    pub description_en: Option<String>,

    pub short_description_pt: Option<String>,
    pub short_description_en: Option<String>,

    pub price: Option<Decimal>,
    pub promotional_price: Option<Decimal>,

    pub image_url: Option<String>,
    pub additional_images: Option<serde_json::Value>,

    pub prep_time_minutes: Option<i32>,
    pub calories: Option<i32>,
    pub nutritional_info: Option<serde_json::Value>,
    pub allergens: Option<Vec<String>>,

    pub is_featured: Option<bool>,
    pub display_order: Option<i32>,

    pub destination: Option<String>,

    /// Tags (ID existente ou criar nova inline)
    pub tags: Option<Vec<TagInput>>,
}

/// Query parameters para listagem de itens
#[derive(Debug, Default, Deserialize)]
pub struct MenuItemQuery {
    /// Filtrar por categoria
    pub category_id: Option<Uuid>,
    /// Filtrar por disponibilidade
    pub is_available: Option<bool>,
    /// Filtrar por destaque
    pub is_featured: Option<bool>,
    /// Filtrar por destino (kitchen, bar, both)
    pub destination: Option<String>,
    /// Busca por nome
    pub search: Option<String>,
    /// Filtrar por tag (ID)
    pub tag_id: Option<Uuid>,
    /// Filtrar por tag (nome)
    pub tag_name: Option<String>,
    /// Idioma para response (default "pt")
    pub lang: Option<String>,
    /// Limite de resultados
    pub limit: Option<i64>,
    /// Offset para paginação
    pub offset: Option<i64>,
}

/// Response de item do cardápio
#[derive(Debug, Serialize)]
pub struct MenuItemResponse {
    pub id: Uuid,
    pub category_id: Uuid,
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
    pub additional_images: Option<serde_json::Value>,

    pub prep_time_minutes: Option<i32>,
    pub calories: Option<i32>,
    pub nutritional_info: Option<serde_json::Value>,
    pub allergens: Option<serde_json::Value>,

    pub is_featured: bool,
    pub is_available: bool,
    pub display_order: i32,
    pub destination: String,

    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

/// Response de item com tags
#[derive(Debug, Serialize)]
pub struct MenuItemWithTagsResponse {
    #[serde(flatten)]
    pub item: MenuItemResponse,
    pub tags: Vec<TagResponse>,
}

/// Response paginado de itens
#[derive(Debug, Serialize)]
pub struct MenuItemListResponse {
    pub items: Vec<MenuItemWithTagsResponse>,
    pub total: i64,
    pub limit: i64,
    pub offset: i64,
}

impl MenuItem {
    /// Retorna o nome baseado no idioma
    pub fn get_name(&self, lang: &str) -> &str {
        if lang == "en" {
            self.name_en.as_deref().unwrap_or(&self.name_pt)
        } else {
            &self.name_pt
        }
    }

    /// Retorna a descrição baseada no idioma
    pub fn get_description(&self, lang: &str) -> Option<&str> {
        if lang == "en" {
            self.description_en
                .as_deref()
                .or(self.description_pt.as_deref())
        } else {
            self.description_pt.as_deref()
        }
    }

    /// Retorna a descrição curta baseada no idioma
    pub fn get_short_description(&self, lang: &str) -> Option<&str> {
        if lang == "en" {
            self.short_description_en
                .as_deref()
                .or(self.short_description_pt.as_deref())
        } else {
            self.short_description_pt.as_deref()
        }
    }

    /// Retorna o preço efetivo (promocional se existir)
    pub fn effective_price(&self) -> Decimal {
        self.promotional_price.unwrap_or(self.price)
    }

    /// Verifica se está em promoção
    pub fn is_on_sale(&self) -> bool {
        self.promotional_price
            .map(|promo| promo < self.price)
            .unwrap_or(false)
    }

    /// Converte para response com idioma específico
    pub fn to_response(&self, lang: &str) -> MenuItemResponse {
        MenuItemResponse {
            id: self.id,
            category_id: self.category_id,
            internal_code: self.internal_code.clone(),

            name: self.get_name(lang).to_string(),
            name_pt: self.name_pt.clone(),
            name_en: self.name_en.clone(),

            description: self.get_description(lang).map(String::from),
            description_pt: self.description_pt.clone(),
            description_en: self.description_en.clone(),

            short_description: self.get_short_description(lang).map(String::from),
            short_description_pt: self.short_description_pt.clone(),
            short_description_en: self.short_description_en.clone(),

            price: self.price,
            promotional_price: self.promotional_price,
            effective_price: self.effective_price(),
            is_on_sale: self.is_on_sale(),

            image_url: self.image_url.clone(),
            additional_images: self.additional_images.clone(),

            prep_time_minutes: self.prep_time_minutes,
            calories: self.calories,
            nutritional_info: self.nutritional_info.clone(),
            allergens: self.allergens.clone(),

            is_featured: self.is_featured,
            is_available: self.is_available,
            display_order: self.display_order.unwrap_or(0),
            destination: self.destination.clone(),

            created_at: self.created_at,
            updated_at: self.updated_at,
        }
    }

    /// Converte para response com tags
    pub fn to_response_with_tags(
        &self,
        lang: &str,
        tags: Vec<TagResponse>,
    ) -> MenuItemWithTagsResponse {
        MenuItemWithTagsResponse {
            item: self.to_response(lang),
            tags,
        }
    }
}
