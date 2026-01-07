//! Table Types
//!
//! Shared table related types.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use super::tab::TabStatus;

/// Table status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum TableStatus {
    /// Table available for new customers
    #[default]
    Available,
    /// Table occupied (has active session)
    Occupied,
    /// Table reserved
    Reserved,
    /// Table inactive (maintenance, etc)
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

    /// Check if table can accept new customers
    pub fn can_accept_customers(&self) -> bool {
        matches!(self, TableStatus::Available)
    }
}

impl std::fmt::Display for TableStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl std::str::FromStr for TableStatus {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        TableStatus::from_str(s).ok_or_else(|| format!("Invalid table status: {}", s))
    }
}

// ============================================================================
// Response Types (for frontend consumption)
// ============================================================================

/// Table response for frontend
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TableResponse {
    pub id: String,
    pub unit_id: String,
    pub number: i32,
    pub name: Option<String>,
    pub capacity: i32,
    pub status: TableStatus,
    pub position_x: Option<i32>,
    pub position_y: Option<i32>,
    pub active_session: Option<TableSessionSummary>,
}

/// Summary of active session on a table
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TableSessionSummary {
    pub session_id: String,
    pub tab_id: String,
    pub tab_status: TabStatus,
    pub customer_name: Option<String>,
    pub customer_count: i32,
    pub started_at: String,
    pub total_amount: Decimal,
    pub pending_orders: i32,
}

/// Request to create/update table
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateTableRequest {
    pub number: i32,
    pub name: Option<String>,
    pub capacity: i32,
    pub position_x: Option<i32>,
    pub position_y: Option<i32>,
}

/// Request to open a session on a table
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpenSessionRequest {
    pub customer_name: Option<String>,
    pub customer_count: i32,
}
