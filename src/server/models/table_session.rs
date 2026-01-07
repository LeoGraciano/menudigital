//! Table Session Model
//!
//! Controla sessões de ocupação de mesas em restaurantes.
//! Uma sessão representa o período em que uma mesa está ocupada por clientes.
//!
//! Conceitos:
//! - Table Session: Sessão de ocupação da mesa (1 por mesa ativa)
//! - Tab: Comanda individual (N por sessão)
//!
//! Fluxo:
//! 1. Cliente escaneia QR -> cria sessão ou retorna ativa
//! 2. Pedidos vinculados a session_id
//! 3. Funcionário fecha conta -> status = awaiting_payment
//! 4. Após pagamento -> status = closed, mesa liberada
//!
//! Segurança:
//! - Apenas sessão 'active' aceita novos pedidos
//! - session_token muda a cada nova sessão
//! - Cliente antigo com token antigo não consegue pedir

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

// ============================================================================
// Enums
// ============================================================================

/// Status da sessão
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionStatus {
    /// Sessão ativa, aceitando pedidos
    Active,
    /// Aguardando pagamento de todas as Tabs
    AwaitingPayment,
    /// Sessão encerrada, mesa liberada
    Closed,
}

impl SessionStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            SessionStatus::Active => "active",
            SessionStatus::AwaitingPayment => "awaiting_payment",
            SessionStatus::Closed => "closed",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "active" => Some(SessionStatus::Active),
            "awaiting_payment" => Some(SessionStatus::AwaitingPayment),
            "closed" => Some(SessionStatus::Closed),
            _ => None,
        }
    }

    /// Verifica se pode aceitar novos pedidos
    pub fn can_accept_orders(&self) -> bool {
        matches!(self, SessionStatus::Active)
    }

    /// Verifica se pode transicionar para outro status
    pub fn can_transition_to(&self, target: &SessionStatus) -> bool {
        match (self, target) {
            // active -> awaiting_payment (cliente pediu a conta)
            (SessionStatus::Active, SessionStatus::AwaitingPayment) => true,
            // awaiting_payment -> active (voltou a pedir)
            (SessionStatus::AwaitingPayment, SessionStatus::Active) => true,
            // awaiting_payment -> closed (todas tabs pagas)
            (SessionStatus::AwaitingPayment, SessionStatus::Closed) => true,
            // Outras transições não são permitidas
            _ => false,
        }
    }
}

impl Default for SessionStatus {
    fn default() -> Self {
        SessionStatus::Active
    }
}

// ============================================================================
// Entities
// ============================================================================

/// Sessão de mesa
#[derive(Debug, Clone, Serialize, FromRow)]
pub struct TableSession {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub unit_id: Uuid,
    /// Mesa atual (pode mudar se transferir)
    pub table_id: Uuid,
    /// Mesa original (quando a sessão começou)
    pub original_table_id: Uuid,
    /// Token único da sessão (cliente envia em cada pedido)
    pub session_token: String,
    /// Status: active, awaiting_payment, closed
    pub status: String,
    /// Número de convidados
    pub guests_count: Option<i32>,
    /// Nome do cliente (opcional)
    pub customer_name: Option<String>,
    /// Telefone do cliente (opcional)
    pub customer_phone: Option<String>,
    /// Notas/observações
    pub notes: Option<String>,
    /// Quando a sessão começou
    pub started_at: DateTime<Utc>,
    /// Quando a sessão terminou
    pub ended_at: Option<DateTime<Utc>>,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

impl TableSession {
    /// Retorna o status como enum
    pub fn get_status(&self) -> Option<SessionStatus> {
        SessionStatus::from_str(&self.status)
    }

    /// Verifica se a sessão está ativa
    pub fn is_active(&self) -> bool {
        self.status == "active"
    }

    /// Verifica se pode aceitar novos pedidos
    pub fn can_accept_orders(&self) -> bool {
        self.get_status()
            .map(|s| s.can_accept_orders())
            .unwrap_or(false)
    }

    /// Verifica se a sessão foi transferida de mesa
    pub fn was_transferred(&self) -> bool {
        self.table_id != self.original_table_id
    }
}

/// Registro de transferência de mesa
#[derive(Debug, Clone, Serialize, FromRow)]
pub struct SessionTableTransfer {
    pub id: Uuid,
    pub session_id: Uuid,
    pub from_table_id: Uuid,
    pub to_table_id: Uuid,
    pub transferred_at: DateTime<Utc>,
    pub transferred_by: Uuid,
    pub reason: Option<String>,
    pub created_at: Option<DateTime<Utc>>,
}

// ============================================================================
// Request DTOs
// ============================================================================

/// Request para abrir uma sessão na mesa
#[derive(Debug, Deserialize)]
pub struct CreateSessionRequest {
    /// Número de convidados
    pub guests_count: Option<i32>,
    /// Notas/observações (ex: "Aniversário")
    pub notes: Option<String>,
}

/// Request para atualizar status da sessão
#[derive(Debug, Deserialize)]
pub struct UpdateSessionStatusRequest {
    /// Novo status: awaiting_payment, active, closed
    pub status: String,
}

/// Request para transferir sessão para outra mesa
#[derive(Debug, Deserialize)]
pub struct TransferSessionRequest {
    /// ID da nova mesa
    pub new_table_id: Uuid,
    /// Motivo da transferência
    pub reason: Option<String>,
}

/// Filtros para listagem de sessões
#[derive(Debug, Deserialize, Default)]
pub struct SessionFilters {
    /// Filtrar por status
    pub status: Option<String>,
    /// Filtrar por data (YYYY-MM-DD)
    pub date: Option<String>,
    #[serde(default = "default_limit")]
    pub limit: i32,
    #[serde(default)]
    pub offset: i32,
}

fn default_limit() -> i32 {
    50
}

// ============================================================================
// Response DTOs
// ============================================================================

/// Info básica de mesa para responses
#[derive(Debug, Serialize)]
pub struct TableInfo {
    pub id: Uuid,
    pub number: String,
    pub status: String,
}

/// Info de mesa com área
#[derive(Debug, Serialize)]
pub struct TableInfoWithArea {
    pub id: Uuid,
    pub number: String,
    pub area: Option<String>,
}

/// Info básica de Tab para responses
#[derive(Debug, Serialize)]
pub struct TabInfo {
    pub id: Uuid,
    pub customer_name: Option<String>,
    pub total: rust_decimal::Decimal,
    pub status: String,
}

/// Info detalhada de Tab para responses
#[derive(Debug, Serialize)]
pub struct TabDetailInfo {
    pub id: Uuid,
    pub tab_number: String,
    pub customer_name: Option<String>,
    pub subtotal: rust_decimal::Decimal,
    pub service_fee: rust_decimal::Decimal,
    pub total: rust_decimal::Decimal,
    pub status: String,
    pub orders_count: i32,
}

/// Resumo de valores da sessão
#[derive(Debug, Serialize)]
pub struct SessionSummary {
    pub total_tabs: i32,
    pub open_tabs: i32,
    pub paid_tabs: i32,
    pub subtotal: rust_decimal::Decimal,
    pub total_with_fees: rust_decimal::Decimal,
}

/// Response de sessão criada
#[derive(Debug, Serialize)]
pub struct CreateSessionResponse {
    pub message: String,
    pub session: SessionResponse,
    pub table: TableInfo,
}

/// Response de sessão básica
#[derive(Debug, Serialize)]
pub struct SessionResponse {
    pub id: Uuid,
    pub table_id: Uuid,
    pub original_table_id: Uuid,
    pub session_token: String,
    pub status: String,
    pub guests_count: Option<i32>,
    pub notes: Option<String>,
    pub started_at: DateTime<Utc>,
    pub ended_at: Option<DateTime<Utc>>,
    pub tabs: Vec<TabInfo>,
}

impl SessionResponse {
    pub fn from_session(session: TableSession, tabs: Vec<TabInfo>) -> Self {
        Self {
            id: session.id,
            table_id: session.table_id,
            original_table_id: session.original_table_id,
            session_token: session.session_token,
            status: session.status,
            guests_count: session.guests_count,
            notes: session.notes,
            started_at: session.started_at,
            ended_at: session.ended_at,
            tabs,
        }
    }
}

/// Response de sessão ativa
#[derive(Debug, Serialize)]
pub struct ActiveSessionResponse {
    pub session: SessionResponse,
}

/// Response de sessão detalhada (por ID)
#[derive(Debug, Serialize)]
pub struct SessionDetailResponse {
    pub session: SessionDetailInfo,
    pub table: TableInfoWithArea,
    pub tabs: Vec<TabDetailInfo>,
    pub summary: SessionSummary,
}

/// Info detalhada da sessão
#[derive(Debug, Serialize)]
pub struct SessionDetailInfo {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub unit_id: Uuid,
    pub table_id: Uuid,
    pub original_table_id: Uuid,
    pub session_token: String,
    pub status: String,
    pub guests_count: Option<i32>,
    pub notes: Option<String>,
    pub started_at: DateTime<Utc>,
    pub ended_at: Option<DateTime<Utc>>,
}

impl From<TableSession> for SessionDetailInfo {
    fn from(session: TableSession) -> Self {
        Self {
            id: session.id,
            tenant_id: session.tenant_id,
            unit_id: session.unit_id,
            table_id: session.table_id,
            original_table_id: session.original_table_id,
            session_token: session.session_token,
            status: session.status,
            guests_count: session.guests_count,
            notes: session.notes,
            started_at: session.started_at,
            ended_at: session.ended_at,
        }
    }
}

/// Response de atualização de status
#[derive(Debug, Serialize)]
pub struct UpdateSessionStatusResponse {
    pub message: String,
    pub session: SessionStatusInfo,
}

#[derive(Debug, Serialize)]
pub struct SessionStatusInfo {
    pub id: Uuid,
    pub status: String,
}

/// Response de transferência de mesa
#[derive(Debug, Serialize)]
pub struct TransferSessionResponse {
    pub message: String,
    pub session: TransferredSessionInfo,
    pub old_table: TableInfo,
    pub new_table: TableInfo,
    pub transfer_record: TransferRecordInfo,
}

#[derive(Debug, Serialize)]
pub struct TransferredSessionInfo {
    pub id: Uuid,
    pub table_id: Uuid,
    pub original_table_id: Uuid,
}

#[derive(Debug, Serialize)]
pub struct TransferRecordInfo {
    pub id: Uuid,
    pub from_table_id: Uuid,
    pub to_table_id: Uuid,
    pub transferred_at: DateTime<Utc>,
    pub transferred_by: Uuid,
    pub reason: Option<String>,
}

/// Response de listagem de sessões
#[derive(Debug, Serialize)]
pub struct SessionsListResponse {
    pub sessions: Vec<SessionListItem>,
    pub pagination: PaginationInfo,
}

#[derive(Debug, Serialize)]
pub struct SessionListItem {
    pub id: Uuid,
    pub table: TableInfo,
    pub status: String,
    pub guests_count: Option<i32>,
    pub started_at: DateTime<Utc>,
    pub tabs_count: i32,
    pub total: rust_decimal::Decimal,
}

#[derive(Debug, Serialize)]
pub struct PaginationInfo {
    pub total: i64,
    pub limit: i32,
    pub offset: i32,
}

/// Response de histórico de transferências
#[derive(Debug, Serialize)]
pub struct TransferHistoryResponse {
    pub session_id: Uuid,
    pub transfers: Vec<TransferHistoryItem>,
}

#[derive(Debug, Serialize)]
pub struct TransferHistoryItem {
    pub id: Uuid,
    pub from_table: TableInfo,
    pub to_table: TableInfo,
    pub transferred_at: DateTime<Utc>,
    pub transferred_by: UserInfo,
    pub reason: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct UserInfo {
    pub id: Uuid,
    pub name: String,
}
