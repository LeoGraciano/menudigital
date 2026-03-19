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

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    mod table_status {
        use super::*;

        #[test]
        fn test_display() {
            assert_eq!(TableStatus::Available.to_string(), "available");
            assert_eq!(TableStatus::Occupied.to_string(), "occupied");
            assert_eq!(TableStatus::Reserved.to_string(), "reserved");
            assert_eq!(TableStatus::Inactive.to_string(), "inactive");
        }

        #[test]
        fn test_from_str_invalid() {
            assert_eq!(TableStatus::from_str("invalid"), None);
            assert_eq!(TableStatus::from_str(""), None);
        }

        #[test]
        fn test_as_str() {
            assert_eq!(TableStatus::Available.as_str(), "available");
            assert_eq!(TableStatus::Occupied.as_str(), "occupied");
            assert_eq!(TableStatus::Reserved.as_str(), "reserved");
            assert_eq!(TableStatus::Inactive.as_str(), "inactive");
        }

        #[test]
        fn test_default() {
            assert_eq!(TableStatus::default(), TableStatus::Available);
        }

        #[test]
        fn test_can_accept_customers() {
            // Only available tables can accept customers
            assert!(TableStatus::Available.can_accept_customers());

            // All other states cannot
            assert!(!TableStatus::Occupied.can_accept_customers());
            assert!(!TableStatus::Reserved.can_accept_customers());
            assert!(!TableStatus::Inactive.can_accept_customers());
        }

        #[test]
        fn test_from_str_static() {
            assert_eq!(
                TableStatus::from_str("available"),
                Some(TableStatus::Available)
            );
            assert_eq!(
                TableStatus::from_str("occupied"),
                Some(TableStatus::Occupied)
            );
            assert_eq!(
                TableStatus::from_str("reserved"),
                Some(TableStatus::Reserved)
            );
            assert_eq!(
                TableStatus::from_str("inactive"),
                Some(TableStatus::Inactive)
            );
        }

        #[test]
        fn test_from_str_trait() {
            assert_eq!(
                "available".parse::<TableStatus>().unwrap(),
                TableStatus::Available
            );
            assert_eq!(
                "occupied".parse::<TableStatus>().unwrap(),
                TableStatus::Occupied
            );
            assert!("invalid".parse::<TableStatus>().is_err());
        }

        #[test]
        fn test_serde_roundtrip() {
            let statuses = [
                TableStatus::Available,
                TableStatus::Occupied,
                TableStatus::Reserved,
                TableStatus::Inactive,
            ];

            for status in statuses {
                let json = serde_json::to_string(&status).unwrap();
                let deserialized: TableStatus = serde_json::from_str(&json).unwrap();
                assert_eq!(status, deserialized);
            }
        }

        #[test]
        fn test_serde_snake_case() {
            let json = serde_json::to_string(&TableStatus::Available).unwrap();
            assert_eq!(json, "\"available\"");
        }
    }
}
