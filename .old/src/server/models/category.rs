//! Category Model
//!
//! Representa categorias do cardápio digital.
//! Categorias podem ser hierárquicas (subcategorias).
//!
//! Exemplos: "Entradas", "Pratos Principais", "Bebidas", "Sobremesas"
//!
//! Características:
//! - Multi-idioma (PT-BR obrigatório, EN opcional)
//! - Pode ter subcategorias (parent_category_id)
//! - Pode ser específica de uma unit ou compartilhada no tenant
//! - Suporta agendamento de disponibilidade
//! - Tags para busca e indexação (entidades separadas por tenant)

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

use crate::server::models::tag::{TagInput, TagResponse};

/// Category entity - representa uma categoria do cardápio
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Category {
    pub id: Uuid,
    pub tenant_id: Uuid,
    /// Se NULL, a categoria é compartilhada entre todas as units do tenant
    pub unit_id: Option<Uuid>,
    /// Categoria pai para subcategorias
    pub parent_category_id: Option<Uuid>,

    /// Nome em português (obrigatório)
    pub name_pt: String,
    /// Nome em inglês (opcional)
    pub name_en: Option<String>,

    /// Descrição em português
    pub description_pt: Option<String>,
    /// Descrição em inglês
    pub description_en: Option<String>,

    /// URL da imagem da categoria
    pub image_url: Option<String>,
    /// Ordem de exibição
    pub display_order: Option<i32>,

    /// Agendamento de disponibilidade (horários, dias da semana)
    /// Formato: { "days": ["mon", "tue"], "start": "11:00", "end": "15:00" }
    pub availability_schedule: Option<serde_json::Value>,

    pub is_active: bool,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

/// Request para criar uma nova categoria
#[derive(Debug, Deserialize)]
pub struct CreateCategoryRequest {
    /// ID da unit (opcional - se NULL, compartilhada no tenant)
    pub unit_id: Option<Uuid>,
    /// ID da categoria pai para subcategorias
    pub parent_category_id: Option<Uuid>,

    /// Nome em português (obrigatório)
    pub name_pt: String,
    /// Nome em inglês (opcional)
    pub name_en: Option<String>,
    /// Descrição em português
    pub description_pt: Option<String>,
    /// Descrição em inglês
    pub description_en: Option<String>,
    /// URL da imagem
    pub image_url: Option<String>,
    /// Ordem de exibição (default 0)
    pub display_order: Option<i32>,
    /// Agendamento de disponibilidade
    pub availability_schedule: Option<serde_json::Value>,
    /// Tags (ID existente ou criar nova inline)
    pub tags: Option<Vec<TagInput>>,
}

/// Request para atualizar uma categoria
#[derive(Debug, Deserialize)]
pub struct UpdateCategoryRequest {
    pub name_pt: Option<String>,
    pub name_en: Option<String>,
    pub description_pt: Option<String>,
    pub description_en: Option<String>,
    pub image_url: Option<String>,
    pub display_order: Option<i32>,
    pub availability_schedule: Option<serde_json::Value>,
    pub parent_category_id: Option<Uuid>,
    /// Tags (ID existente ou criar nova inline)
    pub tags: Option<Vec<TagInput>>,
}

/// Filtros para listagem de categorias
#[derive(Debug, Default, Deserialize)]
pub struct CategoryFilters {
    pub is_active: Option<bool>,
    pub unit_id: Option<Uuid>,
    pub parent_category_id: Option<Uuid>,
    /// Se true, retorna apenas categorias raiz (sem parent)
    pub root_only: Option<bool>,
    /// Filtrar por tag (ID ou nome)
    pub tag_id: Option<Uuid>,
    pub tag_name: Option<String>,
}

/// Response de categoria (com nome baseado no idioma)
#[derive(Debug, Serialize)]
pub struct CategoryResponse {
    pub id: Uuid,
    pub unit_id: Option<Uuid>,
    pub parent_category_id: Option<Uuid>,
    pub name: String,
    pub name_pt: String,
    pub name_en: Option<String>,
    pub description: Option<String>,
    pub description_pt: Option<String>,
    pub description_en: Option<String>,
    pub image_url: Option<String>,
    pub display_order: i32,
    pub availability_schedule: Option<serde_json::Value>,
    pub is_active: bool,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

/// Response de categoria com tags
#[derive(Debug, Serialize)]
pub struct CategoryWithTagsResponse {
    #[serde(flatten)]
    pub category: CategoryResponse,
    pub tags: Vec<TagResponse>,
}

/// Response de categoria com subcategorias
#[derive(Debug, Serialize)]
pub struct CategoryWithChildren {
    #[serde(flatten)]
    pub category: CategoryResponse,
    pub children: Vec<CategoryResponse>,
}

impl Category {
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

    /// Converte para response com idioma específico
    pub fn to_response(&self, lang: &str) -> CategoryResponse {
        CategoryResponse {
            id: self.id,
            unit_id: self.unit_id,
            parent_category_id: self.parent_category_id,
            name: self.get_name(lang).to_string(),
            name_pt: self.name_pt.clone(),
            name_en: self.name_en.clone(),
            description: self.get_description(lang).map(String::from),
            description_pt: self.description_pt.clone(),
            description_en: self.description_en.clone(),
            image_url: self.image_url.clone(),
            display_order: self.display_order.unwrap_or(0),
            availability_schedule: self.availability_schedule.clone(),
            is_active: self.is_active,
            created_at: self.created_at,
            updated_at: self.updated_at,
        }
    }

    /// Converte para response com tags
    pub fn to_response_with_tags(
        &self,
        lang: &str,
        tags: Vec<TagResponse>,
    ) -> CategoryWithTagsResponse {
        CategoryWithTagsResponse {
            category: self.to_response(lang),
            tags,
        }
    }
}
