//! Tab Types
//!
//! Shared tab (comanda) related types.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use super::order::OrderResponse;

/// Tab type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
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

impl TabType {
    pub fn as_str(&self) -> &'static str {
        match self {
            TabType::Session => "session",
            TabType::Standalone => "standalone",
        }
    }
}

/// Tab status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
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

impl TabStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            TabStatus::Open => "open",
            TabStatus::AwaitingPayment => "awaiting_payment",
            TabStatus::Paid => "paid",
            TabStatus::Cancelled => "cancelled",
            TabStatus::Merged => "merged",
            TabStatus::ClosedUnpaid => "closed_unpaid",
        }
    }

    /// Check if tab is in a terminal state
    pub fn is_terminal(&self) -> bool {
        matches!(
            self,
            TabStatus::Paid | TabStatus::Cancelled | TabStatus::Merged | TabStatus::ClosedUnpaid
        )
    }

    /// Check if tab can accept new orders
    pub fn can_accept_orders(&self) -> bool {
        matches!(self, TabStatus::Open)
    }
}

// ============================================================================
// Response Types (for frontend consumption)
// ============================================================================

/// Tab response for frontend
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TabResponse {
    pub id: String,
    pub unit_id: String,
    pub tab_type: TabType,
    pub status: TabStatus,
    pub customer_name: Option<String>,
    pub customer_count: i32,
    pub subtotal: Decimal,
    pub discount_amount: Decimal,
    pub service_charge: Decimal,
    pub total: Decimal,
    pub created_at: String,
    pub updated_at: String,
    /// Table info (if session tab)
    pub table_id: Option<String>,
    pub table_number: Option<i32>,
    pub table_name: Option<String>,
    /// Orders summary
    pub orders_count: i32,
    pub pending_orders: i32,
}

/// Tab with full orders list
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TabWithOrdersResponse {
    #[serde(flatten)]
    pub tab: TabResponse,
    pub orders: Vec<OrderResponse>,
}

/// Request to create standalone tab
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateStandaloneTabRequest {
    pub customer_name: Option<String>,
}
