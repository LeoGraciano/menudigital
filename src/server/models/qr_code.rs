//! QR Code Model
//!
//! Gerencia identificadores fisicos (pulseiras, cartoes, QR de mesa)
//! que vinculam clientes a comandas.
//!
//! Tipos de QR Code:
//! - `fixed`: Pulseira/cartao reutilizavel (bar/pub)
//! - `session`: QR fixo da mesa (restaurante)
//! - `dynamic`: Gerado dinamicamente
//!
//! Fluxo:
//! 1. Admin cria lote de QR codes (status: inactive)
//! 2. Admin ativa QR codes para uso (status: ready)
//! 3. Recepcao vincula QR a cliente (status: in_use, cria Tab)
//! 4. Caixa fecha Tab e desvincula QR (status: ready)
//!
//! Regras:
//! - Codigo unico por unit
//! - qr_hash unico globalmente
//! - Nao pode vincular QR que nao esta ready
//! - Nao pode desvincular QR com Tab aberta

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;
use validator::Validate;

// ============================================================================
// Enums
// ============================================================================

/// Tipo do QR Code
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QrCodeType {
    /// Pulseira/cartao reutilizavel
    Fixed,
    /// QR fixo da mesa
    Session,
    /// Gerado dinamicamente
    Dynamic,
}

impl QrCodeType {
    pub fn as_str(&self) -> &'static str {
        match self {
            QrCodeType::Fixed => "fixed",
            QrCodeType::Session => "session",
            QrCodeType::Dynamic => "dynamic",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "fixed" => Some(QrCodeType::Fixed),
            "session" => Some(QrCodeType::Session),
            "dynamic" => Some(QrCodeType::Dynamic),
            _ => None,
        }
    }
}

/// Status do QR Code
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QrCodeStatus {
    /// Cadastrado mas nao ativado
    Inactive,
    /// Ativado, pronto para vincular
    Ready,
    /// Vinculado a uma Tab ativa
    InUse,
    /// Perdido/extraviado
    Lost,
    /// Danificado
    Damaged,
    /// Aposentado/descartado
    Retired,
}

impl QrCodeStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            QrCodeStatus::Inactive => "inactive",
            QrCodeStatus::Ready => "ready",
            QrCodeStatus::InUse => "in_use",
            QrCodeStatus::Lost => "lost",
            QrCodeStatus::Damaged => "damaged",
            QrCodeStatus::Retired => "retired",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "inactive" => Some(QrCodeStatus::Inactive),
            "ready" => Some(QrCodeStatus::Ready),
            "in_use" => Some(QrCodeStatus::InUse),
            "lost" => Some(QrCodeStatus::Lost),
            "damaged" => Some(QrCodeStatus::Damaged),
            "retired" => Some(QrCodeStatus::Retired),
            _ => None,
        }
    }

    /// Verifica se o QR code pode ser vinculado a cliente
    pub fn can_bind(&self) -> bool {
        matches!(self, QrCodeStatus::Ready)
    }

    /// Verifica se o QR code pode ser desvinculado
    pub fn can_unbind(&self) -> bool {
        matches!(self, QrCodeStatus::InUse)
    }

    /// Verifica se o QR code pode ser ativado
    pub fn can_activate(&self) -> bool {
        matches!(self, QrCodeStatus::Inactive)
    }

    /// Verifica se o QR code pode ser desativado
    pub fn can_deactivate(&self) -> bool {
        matches!(self, QrCodeStatus::Ready)
    }
}

impl Default for QrCodeStatus {
    fn default() -> Self {
        QrCodeStatus::Inactive
    }
}

/// Acao do log de uso
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QrCodeAction {
    Activated,
    Deactivated,
    Bound,
    Unbound,
    MarkedLost,
    MarkedDamaged,
    Retired,
    Deleted,
}

impl QrCodeAction {
    pub fn as_str(&self) -> &'static str {
        match self {
            QrCodeAction::Activated => "activated",
            QrCodeAction::Deactivated => "deactivated",
            QrCodeAction::Bound => "bound",
            QrCodeAction::Unbound => "unbound",
            QrCodeAction::MarkedLost => "marked_lost",
            QrCodeAction::MarkedDamaged => "marked_damaged",
            QrCodeAction::Retired => "retired",
            QrCodeAction::Deleted => "deleted",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "activated" => Some(QrCodeAction::Activated),
            "deactivated" => Some(QrCodeAction::Deactivated),
            "bound" => Some(QrCodeAction::Bound),
            "unbound" => Some(QrCodeAction::Unbound),
            "marked_lost" => Some(QrCodeAction::MarkedLost),
            "marked_damaged" => Some(QrCodeAction::MarkedDamaged),
            "retired" => Some(QrCodeAction::Retired),
            "deleted" => Some(QrCodeAction::Deleted),
            _ => None,
        }
    }
}

// ============================================================================
// Entities
// ============================================================================

/// QR Code entity
#[derive(Debug, Clone, Serialize, FromRow)]
pub struct QrCode {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub unit_id: Uuid,
    /// Codigo visivel (numero da pulseira)
    pub code: String,
    /// Hash para QR code (unico globalmente)
    pub qr_hash: String,
    /// Tipo: fixed, session, dynamic
    #[sqlx(rename = "type")]
    pub qr_type: String,
    /// Categoria: pulseira, cartao, mesa
    pub category: Option<String>,
    /// Lote de origem
    pub batch: Option<String>,
    /// Status do QR code
    pub status: String,
    /// Tab vinculada atualmente
    pub current_tab_id: Option<Uuid>,
    /// Mesa vinculada (se type=session)
    pub table_id: Option<Uuid>,
    /// Data de ativacao
    pub activated_at: Option<DateTime<Utc>>,
    /// Data de desativacao
    pub deactivated_at: Option<DateTime<Utc>>,
    /// Notas (para marcar como lost/damaged)
    pub notes: Option<String>,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
    /// Soft delete timestamp
    pub deleted_at: Option<DateTime<Utc>>,
}

impl QrCode {
    /// Retorna o tipo como enum
    pub fn get_type(&self) -> Option<QrCodeType> {
        QrCodeType::from_str(&self.qr_type)
    }

    /// Retorna o status como enum
    pub fn get_status(&self) -> Option<QrCodeStatus> {
        QrCodeStatus::from_str(&self.status)
    }

    /// Verifica se pode vincular a cliente
    pub fn can_bind(&self) -> bool {
        self.get_status().map(|s| s.can_bind()).unwrap_or(false)
    }

    /// Verifica se pode desvincular
    pub fn can_unbind(&self) -> bool {
        self.get_status().map(|s| s.can_unbind()).unwrap_or(false)
    }

    /// Verifica se esta em uso
    pub fn is_in_use(&self) -> bool {
        self.status == "in_use"
    }
}

/// Log de uso do QR Code
#[derive(Debug, Clone, Serialize, FromRow)]
pub struct QrCodeUsageLog {
    pub id: Uuid,
    pub qr_code_id: Uuid,
    pub tab_id: Option<Uuid>,
    pub action: String,
    pub performed_by: Uuid,
    pub performed_at: DateTime<Utc>,
    pub customer_document: Option<String>,
    pub notes: Option<String>,
}

// ============================================================================
// Request DTOs
// ============================================================================

/// Request para criar QR Code individual
#[derive(Debug, Deserialize, Validate)]
pub struct CreateQrCodeRequest {
    /// Codigo unico (numero da pulseira)
    #[validate(length(min = 1, max = 50, message = "Code must be 1-50 characters"))]
    pub code: String,
    /// Tipo: fixed, session, dynamic
    #[validate(length(min = 1, message = "Type is required"))]
    #[serde(rename = "type")]
    pub qr_type: String,
    /// Categoria: pulseira, cartao, mesa
    pub category: Option<String>,
    /// Lote de origem
    pub batch: Option<String>,
}

/// Request para criar lote de QR Codes
#[derive(Debug, Deserialize, Validate)]
pub struct CreateQrCodeBatchRequest {
    /// Prefixo para os codigos
    #[serde(default)]
    pub prefix: String,
    /// Numero inicial
    #[validate(range(min = 0, message = "Start number must be >= 0"))]
    pub start_number: i32,
    /// Numero final
    #[validate(range(min = 0, message = "End number must be >= 0"))]
    pub end_number: i32,
    /// Tipo: fixed, session, dynamic
    #[validate(length(min = 1, message = "Type is required"))]
    #[serde(rename = "type")]
    pub qr_type: String,
    /// Categoria: pulseira, cartao, mesa
    pub category: Option<String>,
    /// Lote de origem
    pub batch: Option<String>,
}

impl CreateQrCodeBatchRequest {
    /// Valida que end_number >= start_number
    pub fn validate_range(&self) -> Result<(), String> {
        if self.end_number < self.start_number {
            return Err("end_number must be >= start_number".to_string());
        }
        if self.end_number - self.start_number > 1000 {
            return Err("Batch size cannot exceed 1000".to_string());
        }
        Ok(())
    }
}

/// Request para ativar QR Codes por IDs
#[derive(Debug, Deserialize)]
pub struct ActivateQrCodesByIdsRequest {
    pub qr_code_ids: Vec<Uuid>,
}

/// Request para ativar QR Codes por range
#[derive(Debug, Deserialize)]
pub struct ActivateQrCodesByRangeRequest {
    pub range: QrCodeRange,
}

/// Range de codigos
#[derive(Debug, Deserialize)]
pub struct QrCodeRange {
    pub start: String,
    pub end: String,
}

/// Request para ativar QR Codes (unificado)
#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum ActivateQrCodesRequest {
    ByIds(ActivateQrCodesByIdsRequest),
    ByRange(ActivateQrCodesByRangeRequest),
}

/// Request para desativar QR Codes
#[derive(Debug, Deserialize)]
pub struct DeactivateQrCodesRequest {
    pub qr_code_ids: Option<Vec<Uuid>>,
    #[serde(default)]
    pub all_ready: bool,
}

/// Request para vincular QR Code a cliente
#[derive(Debug, Deserialize, Validate)]
pub struct BindQrCodeRequest {
    #[validate(length(min = 1, max = 255, message = "Customer name is required"))]
    pub customer_name: String,
    pub customer_document: Option<String>,
    pub customer_phone: Option<String>,
    pub minimum_consumption: Option<rust_decimal::Decimal>,
}

/// Request para atualizar status do QR Code
#[derive(Debug, Deserialize)]
pub struct UpdateQrCodeStatusRequest {
    /// Status: lost, damaged, retired
    pub status: String,
    pub notes: Option<String>,
}

// ============================================================================
// Response DTOs
// ============================================================================

/// Response de QR Code
#[derive(Debug, Serialize)]
pub struct QrCodeResponse {
    pub id: Uuid,
    pub code: String,
    pub qr_hash: String,
    #[serde(rename = "type")]
    pub qr_type: String,
    pub category: Option<String>,
    pub batch: Option<String>,
    pub status: String,
    pub current_tab_id: Option<Uuid>,
    pub table_id: Option<Uuid>,
    pub activated_at: Option<DateTime<Utc>>,
    pub created_at: Option<DateTime<Utc>>,
}

impl From<QrCode> for QrCodeResponse {
    fn from(qr: QrCode) -> Self {
        Self {
            id: qr.id,
            code: qr.code,
            qr_hash: qr.qr_hash,
            qr_type: qr.qr_type,
            category: qr.category,
            batch: qr.batch,
            status: qr.status,
            current_tab_id: qr.current_tab_id,
            table_id: qr.table_id,
            activated_at: qr.activated_at,
            created_at: qr.created_at,
        }
    }
}

/// Response de criacao individual
#[derive(Debug, Serialize)]
pub struct CreateQrCodeResponse {
    pub message: String,
    pub qr_code: QrCodeResponse,
}

/// Response de criacao em lote
#[derive(Debug, Serialize)]
pub struct CreateQrCodeBatchResponse {
    pub message: String,
    pub count: usize,
    pub qr_codes: Vec<QrCodeResponse>,
}

/// Response de listagem
#[derive(Debug, Serialize)]
pub struct QrCodesListResponse {
    pub qr_codes: Vec<QrCodeResponse>,
    pub pagination: PaginationInfo,
}

/// Info de paginacao
#[derive(Debug, Serialize)]
pub struct PaginationInfo {
    pub total: i64,
    pub limit: i32,
    pub offset: i32,
}

/// Response de ativacao/desativacao
#[derive(Debug, Serialize)]
pub struct ActivateQrCodesResponse {
    pub message: String,
    pub count: usize,
    pub activated_ids: Vec<Uuid>,
}

#[derive(Debug, Serialize)]
pub struct DeactivateQrCodesResponse {
    pub message: String,
    pub count: usize,
}

/// Response de bind
#[derive(Debug, Serialize)]
pub struct BindQrCodeResponse {
    pub message: String,
    pub qr_code: QrCodeResponse,
    // Nota: Tab é criada automaticamente no bind. Se necessário, adicionar campo tab: TabResponse
}

/// Response de unbind
#[derive(Debug, Serialize)]
pub struct UnbindQrCodeResponse {
    pub message: String,
    pub qr_code: QrCodeResponse,
}

/// Response de lookup (scan)
#[derive(Debug, Serialize)]
pub struct LookupQrCodeResponse {
    pub qr_code: QrCodeResponse,
    pub message: String,
    // Nota: Se necessário, adicionar campo tab: Option<TabResponse> para incluir detalhes da comanda
}

/// Response de update status
#[derive(Debug, Serialize)]
pub struct UpdateQrCodeStatusResponse {
    pub message: String,
    pub qr_code: QrCodeResponse,
}

/// Response de estatisticas
#[derive(Debug, Serialize)]
pub struct QrCodeStatsResponse {
    pub stats: QrCodeStats,
}

#[derive(Debug, Serialize)]
pub struct QrCodeStats {
    pub total: i64,
    pub by_status: QrCodeStatusCount,
    pub by_category: std::collections::HashMap<String, i64>,
}

#[derive(Debug, Serialize)]
pub struct QrCodeStatusCount {
    pub inactive: i64,
    pub ready: i64,
    pub in_use: i64,
    pub lost: i64,
    pub damaged: i64,
    pub retired: i64,
}

/// Response de historico
#[derive(Debug, Serialize)]
pub struct QrCodeHistoryResponse {
    pub qr_code: QrCodeResponse,
    pub history: Vec<QrCodeUsageLogResponse>,
}

#[derive(Debug, Serialize)]
pub struct QrCodeUsageLogResponse {
    pub id: Uuid,
    pub action: String,
    pub tab_id: Option<Uuid>,
    pub customer_document: Option<String>,
    pub performed_by: PerformedByInfo,
    pub performed_at: DateTime<Utc>,
    pub notes: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct PerformedByInfo {
    pub id: Uuid,
    pub name: String,
}

// ============================================================================
// Filters
// ============================================================================

/// Filtros para listagem de QR Codes
#[derive(Debug, Deserialize, Default)]
pub struct QrCodeFilters {
    pub status: Option<String>,
    pub category: Option<String>,
    pub batch: Option<String>,
    #[serde(rename = "type")]
    pub qr_type: Option<String>,
    #[serde(default = "default_limit")]
    pub limit: i32,
    #[serde(default)]
    pub offset: i32,
}

fn default_limit() -> i32 {
    50
}
