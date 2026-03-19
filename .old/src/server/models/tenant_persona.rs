//! Tenant Persona Model
//!
//! Represents personas that can be assigned to employees within a tenant.
//! Personas define what an employee can do (waiter, kitchen, bar, cashier, etc.)
//! Each tenant can customize their personas and permissions.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Default persona names
pub const PERSONA_WAITER: &str = "waiter";
pub const PERSONA_KITCHEN: &str = "kitchen";
pub const PERSONA_BAR: &str = "bar";
pub const PERSONA_CASHIER: &str = "cashier";
pub const PERSONA_RECEPTION: &str = "reception";
pub const PERSONA_EXPEDITOR: &str = "expeditor";

/// Tenant Persona entity
#[derive(Debug, Clone, Serialize, FromRow)]
pub struct TenantPersona {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub name: String,
    pub display_name: String,
    pub description: Option<String>,
    pub permissions: Option<serde_json::Value>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Request to create a persona
#[derive(Debug, Deserialize)]
pub struct CreatePersonaRequest {
    pub name: String,
    pub display_name: String,
    pub description: Option<String>,
    pub permissions: Option<Vec<String>>,
}

/// Request to update a persona
#[derive(Debug, Deserialize)]
pub struct UpdatePersonaRequest {
    pub display_name: String,
    pub description: Option<String>,
    pub permissions: Option<Vec<String>>,
    pub is_active: Option<bool>,
}

/// Response for persona
#[derive(Debug, Serialize)]
pub struct PersonaResponse {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub name: String,
    pub display_name: String,
    pub description: Option<String>,
    pub permissions: Vec<String>,
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<TenantPersona> for PersonaResponse {
    fn from(persona: TenantPersona) -> Self {
        let permissions = persona
            .permissions
            .and_then(|v| serde_json::from_value::<Vec<String>>(v).ok())
            .unwrap_or_default();

        Self {
            id: persona.id,
            tenant_id: persona.tenant_id,
            name: persona.name,
            display_name: persona.display_name,
            description: persona.description,
            permissions,
            is_active: persona.is_active,
            created_at: persona.created_at,
            updated_at: persona.updated_at,
        }
    }
}

/// Default personas to be created for new tenants
pub fn get_default_personas() -> Vec<(String, String, String, Vec<String>)> {
    vec![
        (
            PERSONA_WAITER.to_string(),
            "Garcom".to_string(),
            "Atendente de mesas".to_string(),
            vec![
                "orders:create".to_string(),
                "orders:view".to_string(),
                "tables:view".to_string(),
            ],
        ),
        (
            PERSONA_KITCHEN.to_string(),
            "Cozinha".to_string(),
            "Preparacao de alimentos".to_string(),
            vec![
                "orders:view".to_string(),
                "orders:update_status".to_string(),
                "kds:view".to_string(),
            ],
        ),
        (
            PERSONA_BAR.to_string(),
            "Bar".to_string(),
            "Preparacao de bebidas".to_string(),
            vec![
                "orders:view".to_string(),
                "orders:update_status".to_string(),
                "kds:view".to_string(),
            ],
        ),
        (
            PERSONA_CASHIER.to_string(),
            "Caixa".to_string(),
            "Operador de caixa".to_string(),
            vec![
                "orders:view".to_string(),
                "payments:create".to_string(),
                "payments:view".to_string(),
                "tabs:close".to_string(),
            ],
        ),
        (
            PERSONA_RECEPTION.to_string(),
            "Recepcao".to_string(),
            "Recepcao de clientes".to_string(),
            vec![
                "tabs:create".to_string(),
                "tabs:view".to_string(),
                "tables:view".to_string(),
                "tables:update_status".to_string(),
            ],
        ),
        (
            PERSONA_EXPEDITOR.to_string(),
            "Expedidor".to_string(),
            "Controle de saida de pedidos".to_string(),
            vec![
                "orders:view".to_string(),
                "orders:update_status".to_string(),
                "kds:view".to_string(),
            ],
        ),
    ]
}
