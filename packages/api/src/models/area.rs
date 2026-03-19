//! Area Model
//!
//! Representa áreas de um bar/pub onde clientes podem estar localizados.
//! Usado para:
//! - Identificar onde o cliente está quando faz um pedido via comanda
//! - Garçom localiza cliente pela área selecionada + foto
//!
//! Exemplos: "Bar", "Salão Principal", "Pista de Dança", "VIP", "Terraço"

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Area entity - representa uma área do estabelecimento
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Area {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub unit_id: Uuid,

    /// Nome em português (obrigatório)
    pub name_pt: String,
    /// Nome em inglês (opcional)
    pub name_en: Option<String>,

    /// Descrição em português
    pub description_pt: Option<String>,
    /// Descrição em inglês
    pub description_en: Option<String>,

    /// Capacidade máxima da área
    pub max_capacity: Option<i32>,
    /// URL da imagem da área
    pub image_url: Option<String>,
    /// Ordem de exibição
    pub display_order: Option<i32>,

    pub is_active: bool,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

/// Request para criar uma nova área
#[derive(Debug, Deserialize)]
pub struct CreateAreaRequest {
    /// Nome em português (obrigatório)
    pub name_pt: String,
    /// Nome em inglês (opcional)
    pub name_en: Option<String>,
    /// Descrição em português
    pub description_pt: Option<String>,
    /// Descrição em inglês
    pub description_en: Option<String>,
    /// Capacidade máxima da área
    pub max_capacity: Option<i32>,
    /// URL da imagem
    pub image_url: Option<String>,
    /// Ordem de exibição (default 0)
    pub display_order: Option<i32>,
}

/// Request para atualizar uma área
#[derive(Debug, Deserialize)]
pub struct UpdateAreaRequest {
    pub name_pt: Option<String>,
    pub name_en: Option<String>,
    pub description_pt: Option<String>,
    pub description_en: Option<String>,
    pub max_capacity: Option<i32>,
    pub image_url: Option<String>,
    pub display_order: Option<i32>,
}

/// Filtros para listagem de áreas
#[derive(Debug, Default, Deserialize)]
pub struct AreaFilters {
    pub is_active: Option<bool>,
}

/// Response de área (com nome baseado no idioma)
#[derive(Debug, Serialize)]
pub struct AreaResponse {
    pub id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub max_capacity: Option<i32>,
    pub image_url: Option<String>,
    pub display_order: i32,
    pub is_active: bool,
}

impl Area {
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
    pub fn to_response(&self, lang: &str) -> AreaResponse {
        AreaResponse {
            id: self.id,
            name: self.get_name(lang).to_string(),
            description: self.get_description(lang).map(String::from),
            max_capacity: self.max_capacity,
            image_url: self.image_url.clone(),
            display_order: self.display_order.unwrap_or(0),
            is_active: self.is_active,
        }
    }
}
