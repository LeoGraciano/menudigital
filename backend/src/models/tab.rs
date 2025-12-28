//! Tab (Comanda) Model
//!
//! Tabs represent customer consumption tracking.
//! Types:
//! - `session`: Linked to a TableSession (restaurant)
//! - `standalone`: Independent, linked to customer CPF (bar/pub)

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

// ============================================================================
// Enums
// ============================================================================

/// Tab type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "varchar", rename_all = "lowercase")]
#[serde(rename_all = "lowercase")]
pub enum TabType {
    Session,
    Standalone,
}

impl std::fmt::Display for TabType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TabType::Session => write!(f, "session"),
            TabType::Standalone => write!(f, "standalone"),
        }
    }
}

impl std::str::FromStr for TabType {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "session" => Ok(TabType::Session),
            "standalone" => Ok(TabType::Standalone),
            _ => Err(format!("Invalid tab type: {}", s)),
        }
    }
}

/// Tab status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, sqlx::Type)]
#[sqlx(type_name = "varchar", rename_all = "snake_case")]
#[serde(rename_all = "snake_case")]
pub enum TabStatus {
    Open,
    AwaitingPayment,
    Paid,
    Cancelled,
    Merged,
    ClosedUnpaid,
}

impl std::fmt::Display for TabStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TabStatus::Open => write!(f, "open"),
            TabStatus::AwaitingPayment => write!(f, "awaiting_payment"),
            TabStatus::Paid => write!(f, "paid"),
            TabStatus::Cancelled => write!(f, "cancelled"),
            TabStatus::Merged => write!(f, "merged"),
            TabStatus::ClosedUnpaid => write!(f, "closed_unpaid"),
        }
    }
}

impl std::str::FromStr for TabStatus {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "open" => Ok(TabStatus::Open),
            "awaiting_payment" => Ok(TabStatus::AwaitingPayment),
            "paid" => Ok(TabStatus::Paid),
            "cancelled" => Ok(TabStatus::Cancelled),
            "merged" => Ok(TabStatus::Merged),
            "closed_unpaid" => Ok(TabStatus::ClosedUnpaid),
            _ => Err(format!("Invalid tab status: {}", s)),
        }
    }
}

// ============================================================================
// Entities
// ============================================================================

/// Tab entity from database
#[derive(Debug, Clone, FromRow, Serialize)]
pub struct Tab {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub unit_id: Uuid,
    pub session_id: Option<Uuid>,
    pub current_table_id: Option<Uuid>,
    pub current_area_id: Option<Uuid>,
    pub tab_number: String,
    pub qr_code_hash: Option<String>,
    #[sqlx(rename = "type")]
    #[serde(rename = "type")]
    pub tab_type: String,
    pub customer_name: Option<String>,
    pub customer_phone: Option<String>,
    pub customer_document: Option<String>,
    pub customer_photo_url: Option<String>,
    pub status: String,
    pub merged_into_tab_id: Option<Uuid>,
    pub closed_unpaid_by: Option<Uuid>,
    pub closed_unpaid_reason: Option<String>,
    pub minimum_consumption: rust_decimal::Decimal,
    pub credit_limit: Option<rust_decimal::Decimal>,
    pub subtotal: rust_decimal::Decimal,
    pub discount: rust_decimal::Decimal,
    pub service_fee: rust_decimal::Decimal,
    pub service_fee_pct: rust_decimal::Decimal,
    pub reservation_fee: rust_decimal::Decimal,
    pub include_service_fee: bool,
    pub include_reservation_fee: bool,
    pub total: rust_decimal::Decimal,
    pub opened_at: DateTime<Utc>,
    pub closed_at: Option<DateTime<Utc>>,
    pub notes: Option<String>,
    pub created_at: Option<DateTime<Utc>>,
    pub updated_at: Option<DateTime<Utc>>,
}

/// Tab Location History entity
#[derive(Debug, Clone, FromRow, Serialize)]
pub struct TabLocationHistory {
    pub id: Uuid,
    pub tab_id: Uuid,
    pub table_id: Option<Uuid>,
    pub area_id: Option<Uuid>,
    pub moved_at: DateTime<Utc>,
    pub moved_by: Uuid,
    pub created_at: Option<DateTime<Utc>>,
}

/// Tab Merge History entity
#[derive(Debug, Clone, FromRow, Serialize)]
pub struct TabMergeHistory {
    pub id: Uuid,
    pub source_tab_id: Uuid,
    pub target_tab_id: Uuid,
    pub merged_at: DateTime<Utc>,
    pub merged_by: Uuid,
    pub reason: Option<String>,
    pub created_at: Option<DateTime<Utc>>,
}

/// Tab Item Transfer entity
#[derive(Debug, Clone, FromRow, Serialize)]
pub struct TabItemTransfer {
    pub id: Uuid,
    pub order_item_id: Uuid,
    pub from_tab_id: Uuid,
    pub to_tab_id: Uuid,
    pub quantity: i32,
    pub transferred_at: DateTime<Utc>,
    pub transferred_by: Uuid,
    pub reason: Option<String>,
    pub created_at: Option<DateTime<Utc>>,
}

// ============================================================================
// Request DTOs
// ============================================================================

/// Create tab in session (restaurant)
#[derive(Debug, Deserialize)]
pub struct CreateSessionTabRequest {
    pub customer_name: String,
    #[serde(default)]
    pub customer_phone: Option<String>,
    #[serde(default)]
    pub customer_document: Option<String>,
}

/// Create standalone tab (bar/pub)
#[derive(Debug, Deserialize)]
pub struct CreateStandaloneTabRequest {
    pub customer_name: String,
    #[serde(default)]
    pub customer_document: Option<String>,
    #[serde(default)]
    pub customer_phone: Option<String>,
    #[serde(default)]
    pub current_table_id: Option<Uuid>,
    #[serde(default)]
    pub current_area_id: Option<Uuid>,
    #[serde(default)]
    pub minimum_consumption: Option<rust_decimal::Decimal>,
}

/// Update tab status
#[derive(Debug, Deserialize)]
pub struct UpdateTabStatusRequest {
    pub status: String,
}

/// Update tab location
#[derive(Debug, Deserialize)]
pub struct UpdateTabLocationRequest {
    #[serde(default)]
    pub table_id: Option<Uuid>,
    #[serde(default)]
    pub area_id: Option<Uuid>,
}

/// Close tab (paid)
#[derive(Debug, Deserialize)]
pub struct CloseTabRequest {
    #[serde(default)]
    pub payment_method: Option<String>,
}

/// Close tab without payment (manager only)
#[derive(Debug, Deserialize)]
pub struct CloseTabUnpaidRequest {
    pub reason: String,
    pub manager_password: String,
}

/// Update tab fees
#[derive(Debug, Deserialize)]
pub struct UpdateTabFeesRequest {
    #[serde(default)]
    pub include_service_fee: Option<bool>,
    #[serde(default)]
    pub service_fee_pct: Option<rust_decimal::Decimal>,
    #[serde(default)]
    pub include_reservation_fee: Option<bool>,
    #[serde(default)]
    pub reservation_fee: Option<rust_decimal::Decimal>,
    #[serde(default)]
    pub discount: Option<rust_decimal::Decimal>,
}

/// Split tab (create new in same session)
#[derive(Debug, Deserialize)]
pub struct SplitTabRequest {
    pub customer_name: String,
    #[serde(default)]
    pub customer_document: Option<String>,
}

/// Merge tabs
#[derive(Debug, Deserialize)]
pub struct MergeTabsRequest {
    pub source_tab_ids: Vec<Uuid>,
    #[serde(default)]
    pub reason: Option<String>,
}

/// Transfer items between tabs
#[derive(Debug, Deserialize)]
pub struct TransferItemsRequest {
    pub target_tab_id: Uuid,
    pub items: Vec<TransferItemEntry>,
    #[serde(default)]
    pub reason: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct TransferItemEntry {
    pub order_item_id: Uuid,
    pub quantity: i32,
}

/// Split item between tabs
#[derive(Debug, Deserialize)]
pub struct SplitItemRequest {
    pub order_item_id: Uuid,
    pub splits: Vec<SplitItemEntry>,
}

#[derive(Debug, Deserialize)]
pub struct SplitItemEntry {
    pub tab_id: Uuid,
    pub quantity: i32,
}

// ============================================================================
// Response DTOs
// ============================================================================

/// Tab response with computed fields
#[derive(Debug, Serialize)]
pub struct TabResponse {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub unit_id: Uuid,
    pub session_id: Option<Uuid>,
    pub current_table_id: Option<Uuid>,
    pub current_area_id: Option<Uuid>,
    pub tab_number: String,
    #[serde(rename = "type")]
    pub tab_type: String,
    pub customer_name: Option<String>,
    pub customer_phone: Option<String>,
    pub customer_document: Option<String>,
    pub status: String,
    pub minimum_consumption: rust_decimal::Decimal,
    pub subtotal: rust_decimal::Decimal,
    pub discount: rust_decimal::Decimal,
    pub service_fee: rust_decimal::Decimal,
    pub service_fee_pct: rust_decimal::Decimal,
    pub reservation_fee: rust_decimal::Decimal,
    pub include_service_fee: bool,
    pub include_reservation_fee: bool,
    pub total: rust_decimal::Decimal,
    pub opened_at: DateTime<Utc>,
    pub closed_at: Option<DateTime<Utc>>,
}

impl From<Tab> for TabResponse {
    fn from(tab: Tab) -> Self {
        TabResponse {
            id: tab.id,
            tenant_id: tab.tenant_id,
            unit_id: tab.unit_id,
            session_id: tab.session_id,
            current_table_id: tab.current_table_id,
            current_area_id: tab.current_area_id,
            tab_number: tab.tab_number,
            tab_type: tab.tab_type,
            customer_name: tab.customer_name,
            customer_phone: tab.customer_phone,
            customer_document: tab.customer_document,
            status: tab.status,
            minimum_consumption: tab.minimum_consumption,
            subtotal: tab.subtotal,
            discount: tab.discount,
            service_fee: tab.service_fee,
            service_fee_pct: tab.service_fee_pct,
            reservation_fee: tab.reservation_fee,
            include_service_fee: tab.include_service_fee,
            include_reservation_fee: tab.include_reservation_fee,
            total: tab.total,
            opened_at: tab.opened_at,
            closed_at: tab.closed_at,
        }
    }
}

/// Tab list item (summary)
#[derive(Debug, Serialize)]
pub struct TabListItem {
    pub id: Uuid,
    pub tab_number: String,
    #[serde(rename = "type")]
    pub tab_type: String,
    pub customer_name: Option<String>,
    pub status: String,
    pub total: rust_decimal::Decimal,
    pub opened_at: DateTime<Utc>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub table: Option<TabTableInfo>,
}

#[derive(Debug, Serialize)]
pub struct TabTableInfo {
    pub id: Uuid,
    pub number: String,
}

/// Tab detail with orders and session info
#[derive(Debug, Serialize)]
pub struct TabDetailResponse {
    pub tab: TabResponse,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub orders: Option<Vec<TabOrderSummary>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session: Option<TabSessionInfo>,
}

#[derive(Debug, Serialize)]
pub struct TabOrderSummary {
    pub id: Uuid,
    pub order_number: i32,
    pub status: String,
    pub items_count: i32,
    pub total: rust_decimal::Decimal,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Serialize)]
pub struct TabSessionInfo {
    pub id: Uuid,
    pub table: TabTableInfo,
}

/// Location history response
#[derive(Debug, Serialize)]
pub struct LocationHistoryResponse {
    pub id: Uuid,
    pub table_id: Option<Uuid>,
    pub area_id: Option<Uuid>,
    pub moved_at: DateTime<Utc>,
}

impl From<TabLocationHistory> for LocationHistoryResponse {
    fn from(h: TabLocationHistory) -> Self {
        LocationHistoryResponse {
            id: h.id,
            table_id: h.table_id,
            area_id: h.area_id,
            moved_at: h.moved_at,
        }
    }
}

/// Merge history response
#[derive(Debug, Serialize)]
pub struct MergeHistoryResponse {
    pub source_tab_id: Uuid,
    pub merged_at: DateTime<Utc>,
}

impl From<TabMergeHistory> for MergeHistoryResponse {
    fn from(h: TabMergeHistory) -> Self {
        MergeHistoryResponse {
            source_tab_id: h.source_tab_id,
            merged_at: h.merged_at,
        }
    }
}

/// Transfer record response
#[derive(Debug, Serialize)]
pub struct TransferRecordResponse {
    pub id: Uuid,
    pub order_item_id: Uuid,
    pub quantity: i32,
    pub transferred_at: DateTime<Utc>,
}

impl From<TabItemTransfer> for TransferRecordResponse {
    fn from(t: TabItemTransfer) -> Self {
        TransferRecordResponse {
            id: t.id,
            order_item_id: t.order_item_id,
            quantity: t.quantity,
            transferred_at: t.transferred_at,
        }
    }
}

// ============================================================================
// Query Filters
// ============================================================================

/// Filter for listing tabs
#[derive(Debug, Default, Clone, Deserialize)]
pub struct TabFilter {
    #[serde(rename = "type")]
    pub tab_type: Option<String>,
    pub status: Option<String>,
    pub table_id: Option<Uuid>,
    pub session_id: Option<Uuid>,
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}
