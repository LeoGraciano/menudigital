//! Table Model
//!
//! Representa mesas de restaurante.
//!
//! Campos de identificação:
//! - `number`: Código interno único por unit (ex: "01", "02", "V1")
//! - `display_name`: Nome personalizado pelo tenant para identificar a mesa
//!   Exemplos: "Mesa 1 Bar Molhado", "Mesa no Mangalo", "Varanda 02"
//! - `location`: Área/setor onde a mesa está (ex: "Área Externa", "Salão VIP")
//!
//! Fluxo:
//! 1. Admin cria mesa com número único por unit
//! 2. Sistema gera QR code hash único (fixo, impresso uma vez)
//! 3. Cliente escaneia QR -> acessa cardápio e faz pedidos
//! 4. Status muda conforme ocupação: available -> occupied -> available
//!
//! Regras:
//! - Número da mesa é único por unit
//! - QR code hash é único globalmente (segurança)
//! - Mesa não pode ser deletada se tiver sessões ativas
//! - is_active=false desativa mesa sem deletar histórico

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// Status da mesa
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TableStatus {
    /// Mesa disponível para novos clientes
    Available,
    /// Mesa ocupada (tem sessão ativa)
    Occupied,
    /// Mesa reservada
    Reserved,
    /// Mesa inativa (manutenção, etc)
    Inactive,
}

impl TableStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            TableStatus::Available => "available",
            TableStatus::Occupied => "occupied",
            TableStatus::Reserved => "reserved",
            TableStatus::Inactive => "inactive",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "available" => Some(TableStatus::Available),
            "occupied" => Some(TableStatus::Occupied),
            "reserved" => Some(TableStatus::Reserved),
            "inactive" => Some(TableStatus::Inactive),
            _ => None,
        }
    }
}

impl Default for TableStatus {
    fn default() -> Self {
        TableStatus::Available
    }
}

/// Mesa do restaurante
#[derive(Debug, Clone, Serialize, FromRow)]
pub struct Table {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub unit_id: Uuid,
    /// Número/código da mesa (único por unit)
    pub number: String,
    /// Nome de exibição (ex: "Mesa 01", "Varanda 02")
    pub display_name: Option<String>,
    /// Capacidade de pessoas
    pub capacity: Option<i32>,
    /// Hash único do QR code (fixo, impresso)
    pub qr_code_hash: String,
    /// URL do QR code gerado (opcional)
    pub qr_code_url: Option<String>,
    /// Localização (ex: "Área interna", "Terraço")
    pub location: Option<String>,
    /// Status: available, occupied, reserved, inactive
    pub status: String,
    /// Se a mesa está ativa
    pub is_active: bool,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl Table {
    /// Retorna o nome de exibição ou gera um padrão
    pub fn get_display_name(&self) -> String {
        self.display_name
            .clone()
            .unwrap_or_else(|| format!("Mesa {}", self.number))
    }

    /// Verifica se a mesa pode receber novos clientes
    pub fn can_accept_customers(&self) -> bool {
        self.is_active && self.status == "available"
    }

    /// Verifica se a mesa está ocupada
    pub fn is_occupied(&self) -> bool {
        self.status == "occupied"
    }
}

/// Request para criar mesa
#[derive(Debug, Deserialize)]
pub struct CreateTableRequest {
    /// Código interno da mesa (obrigatório, único por unit)
    /// Exemplos: "01", "02", "V1", "BAR01"
    pub number: String,
    /// Nome de exibição personalizado pelo tenant
    /// Exemplos: "Mesa 1 Bar Molhado", "Mesa no Mangalo", "Varanda 02"
    /// Se não informado, usa "Mesa {number}"
    pub display_name: Option<String>,
    /// Capacidade de pessoas (opcional)
    pub capacity: Option<i32>,
    /// Área/setor onde a mesa está (opcional)
    /// Exemplos: "Área Externa", "Salão VIP", "Terraço"
    pub location: Option<String>,
}

/// Request para atualizar mesa
#[derive(Debug, Deserialize)]
pub struct UpdateTableRequest {
    /// Número/código da mesa
    pub number: Option<String>,
    /// Nome de exibição
    pub display_name: Option<String>,
    /// Capacidade de pessoas
    pub capacity: Option<i32>,
    /// Localização
    pub location: Option<String>,
}

/// Request para atualizar status da mesa
#[derive(Debug, Deserialize)]
pub struct UpdateTableStatusRequest {
    pub status: String,
}

/// Response com informações da mesa
#[derive(Debug, Serialize)]
pub struct TableResponse {
    pub id: Uuid,
    pub unit_id: Uuid,
    pub number: String,
    pub display_name: String,
    pub capacity: Option<i32>,
    pub location: Option<String>,
    pub status: String,
    pub is_active: bool,
    pub qr_code_hash: String,
    pub qr_code_url: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<Table> for TableResponse {
    fn from(table: Table) -> Self {
        let display_name = table.get_display_name();
        Self {
            id: table.id,
            unit_id: table.unit_id,
            number: table.number,
            display_name,
            capacity: table.capacity,
            location: table.location,
            status: table.status,
            is_active: table.is_active,
            qr_code_hash: table.qr_code_hash,
            qr_code_url: table.qr_code_url,
            created_at: table.created_at,
            updated_at: table.updated_at,
        }
    }
}

/// Response com lista de mesas
#[derive(Debug, Serialize)]
pub struct TablesListResponse {
    pub tables: Vec<TableResponse>,
    pub total: i64,
}

/// Filtros para listagem de mesas
#[derive(Debug, Deserialize, Default)]
pub struct TableFilters {
    pub status: Option<String>,
    pub is_active: Option<bool>,
    pub location: Option<String>,
}
