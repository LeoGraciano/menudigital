//! Tag Model
//!
//! Tags são entidades por tenant para categorizar e facilitar busca
//! de categorias e itens do cardápio.
//!
//! Exemplos: "vegano", "sem-gluten", "picante", "promocao", "novidade"
//!
//! Características:
//! - Gerenciadas por tenant
//! - Podem ser vinculadas a categorias e menu_items
//! - Suportam cor e ícone para exibição
//! - Podem ser criadas junto com categoria/item ou separadamente

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Tag entity
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct Tag {
    pub id: Uuid,
    pub tenant_id: Uuid,

    /// Nome slug (lowercase, sem espaços). Ex: "vegano", "sem-gluten"
    pub name: String,
    /// Nome de exibição em português
    pub display_name_pt: String,
    /// Nome de exibição em inglês
    pub display_name_en: Option<String>,

    /// Cor hex para exibição (ex: "#22C55E")
    pub color: Option<String>,
    /// Nome do ícone (opcional)
    pub icon: Option<String>,

    pub is_active: bool,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

/// Request para criar uma tag
#[derive(Debug, Clone, Deserialize)]
pub struct CreateTagRequest {
    /// Nome slug (será normalizado: lowercase, espaços viram hífens)
    pub name: String,
    /// Nome de exibição em português (obrigatório)
    pub display_name_pt: String,
    /// Nome de exibição em inglês
    pub display_name_en: Option<String>,
    /// Cor hex
    pub color: Option<String>,
    /// Nome do ícone
    pub icon: Option<String>,
}

/// Request para atualizar uma tag
#[derive(Debug, Deserialize)]
pub struct UpdateTagRequest {
    pub display_name_pt: Option<String>,
    pub display_name_en: Option<String>,
    pub color: Option<String>,
    pub icon: Option<String>,
}

/// Tag simplificada para inclusão em requests de categoria/item
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum TagInput {
    /// ID de tag existente
    Existing(Uuid),
    /// Criar nova tag inline
    New(CreateTagRequest),
}

/// Response de tag (com nome baseado no idioma)
#[derive(Debug, Serialize, Clone)]
pub struct TagResponse {
    pub id: Uuid,
    pub name: String,
    pub display_name: String,
    pub display_name_pt: String,
    pub display_name_en: Option<String>,
    pub color: Option<String>,
    pub icon: Option<String>,
    pub is_active: bool,
}

impl Tag {
    /// Retorna o nome de exibição baseado no idioma
    pub fn get_display_name(&self, lang: &str) -> &str {
        if lang == "en" {
            self.display_name_en
                .as_deref()
                .unwrap_or(&self.display_name_pt)
        } else {
            &self.display_name_pt
        }
    }

    /// Converte para response
    pub fn to_response(&self, lang: &str) -> TagResponse {
        TagResponse {
            id: self.id,
            name: self.name.clone(),
            display_name: self.get_display_name(lang).to_string(),
            display_name_pt: self.display_name_pt.clone(),
            display_name_en: self.display_name_en.clone(),
            color: self.color.clone(),
            icon: self.icon.clone(),
            is_active: self.is_active,
        }
    }
}

/// Normaliza nome de tag para slug
pub fn normalize_tag_name(name: &str) -> String {
    name.trim()
        .to_lowercase()
        .replace(' ', "-")
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == '-')
        .collect()
}

/// Relacionamento categoria <-> tag
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct CategoryTag {
    pub id: Uuid,
    pub category_id: Uuid,
    pub tag_id: Uuid,
    pub created_at: Option<DateTime<Utc>>,
}

/// Relacionamento menu_item <-> tag
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
pub struct MenuItemTag {
    pub id: Uuid,
    pub menu_item_id: Uuid,
    pub tag_id: Uuid,
    pub created_at: Option<DateTime<Utc>>,
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    mod normalize_tag_name {
        use super::*;

        #[test]
        fn test_normalize_lowercase() {
            let result = normalize_tag_name("VEGANO");
            assert_eq!(result, "vegano");
        }

        #[test]
        fn test_normalize_spaces_to_hyphens() {
            let result = normalize_tag_name("sem gluten");
            assert_eq!(result, "sem-gluten");
        }

        #[test]
        fn test_normalize_multiple_spaces() {
            // Multiple spaces become multiple hyphens (current behavior)
            let result = normalize_tag_name("sem  gluten  especial");
            assert_eq!(result, "sem--gluten--especial");
        }

        #[test]
        fn test_normalize_removes_special_chars() {
            let result = normalize_tag_name("tag@#$%special!");
            assert_eq!(result, "tagspecial");
        }

        #[test]
        fn test_normalize_keeps_hyphens() {
            let result = normalize_tag_name("sem-gluten");
            assert_eq!(result, "sem-gluten");
        }

        #[test]
        fn test_normalize_keeps_numbers() {
            let result = normalize_tag_name("tag123");
            assert_eq!(result, "tag123");
        }

        #[test]
        fn test_normalize_trims_whitespace() {
            let result = normalize_tag_name("  tag  ");
            assert_eq!(result, "tag");
        }

        #[test]
        fn test_normalize_empty_string() {
            let result = normalize_tag_name("");
            assert_eq!(result, "");
        }

        #[test]
        fn test_normalize_only_special_chars() {
            let result = normalize_tag_name("@#$%");
            assert_eq!(result, "");
        }

        #[test]
        fn test_normalize_mixed_case_and_spaces() {
            let result = normalize_tag_name("Sem Gluten Especial");
            assert_eq!(result, "sem-gluten-especial");
        }
    }
}
