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

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    mod tab_type {
        use super::*;

        #[test]
        fn test_display() {
            assert_eq!(TabType::Session.to_string(), "session");
            assert_eq!(TabType::Standalone.to_string(), "standalone");
        }

        #[test]
        fn test_from_str() {
            assert_eq!("session".parse::<TabType>().unwrap(), TabType::Session);
            assert_eq!(
                "standalone".parse::<TabType>().unwrap(),
                TabType::Standalone
            );
        }

        #[test]
        fn test_from_str_case_insensitive() {
            assert_eq!("SESSION".parse::<TabType>().unwrap(), TabType::Session);
            assert_eq!(
                "Standalone".parse::<TabType>().unwrap(),
                TabType::Standalone
            );
        }

        #[test]
        fn test_from_str_invalid() {
            assert!("invalid".parse::<TabType>().is_err());
            assert!("".parse::<TabType>().is_err());
        }

        #[test]
        fn test_as_str() {
            assert_eq!(TabType::Session.as_str(), "session");
            assert_eq!(TabType::Standalone.as_str(), "standalone");
        }

        #[test]
        fn test_serde_roundtrip() {
            for tab_type in [TabType::Session, TabType::Standalone] {
                let json = serde_json::to_string(&tab_type).unwrap();
                let deserialized: TabType = serde_json::from_str(&json).unwrap();
                assert_eq!(tab_type, deserialized);
            }
        }
    }

    mod tab_status {
        use super::*;

        #[test]
        fn test_display() {
            assert_eq!(TabStatus::Open.to_string(), "open");
            assert_eq!(TabStatus::AwaitingPayment.to_string(), "awaiting_payment");
            assert_eq!(TabStatus::Paid.to_string(), "paid");
            assert_eq!(TabStatus::Cancelled.to_string(), "cancelled");
            assert_eq!(TabStatus::Merged.to_string(), "merged");
            assert_eq!(TabStatus::ClosedUnpaid.to_string(), "closed_unpaid");
        }

        #[test]
        fn test_from_str() {
            assert_eq!("open".parse::<TabStatus>().unwrap(), TabStatus::Open);
            assert_eq!(
                "awaiting_payment".parse::<TabStatus>().unwrap(),
                TabStatus::AwaitingPayment
            );
            assert_eq!("paid".parse::<TabStatus>().unwrap(), TabStatus::Paid);
            assert_eq!(
                "cancelled".parse::<TabStatus>().unwrap(),
                TabStatus::Cancelled
            );
            assert_eq!("merged".parse::<TabStatus>().unwrap(), TabStatus::Merged);
            assert_eq!(
                "closed_unpaid".parse::<TabStatus>().unwrap(),
                TabStatus::ClosedUnpaid
            );
        }

        #[test]
        fn test_from_str_case_insensitive() {
            assert_eq!("OPEN".parse::<TabStatus>().unwrap(), TabStatus::Open);
            assert_eq!(
                "Awaiting_Payment".parse::<TabStatus>().unwrap(),
                TabStatus::AwaitingPayment
            );
        }

        #[test]
        fn test_from_str_invalid() {
            assert!("invalid".parse::<TabStatus>().is_err());
            assert!("".parse::<TabStatus>().is_err());
        }

        #[test]
        fn test_as_str() {
            assert_eq!(TabStatus::Open.as_str(), "open");
            assert_eq!(TabStatus::AwaitingPayment.as_str(), "awaiting_payment");
            assert_eq!(TabStatus::Paid.as_str(), "paid");
            assert_eq!(TabStatus::Cancelled.as_str(), "cancelled");
            assert_eq!(TabStatus::Merged.as_str(), "merged");
            assert_eq!(TabStatus::ClosedUnpaid.as_str(), "closed_unpaid");
        }

        #[test]
        fn test_is_terminal() {
            // Terminal states
            assert!(TabStatus::Paid.is_terminal());
            assert!(TabStatus::Cancelled.is_terminal());
            assert!(TabStatus::Merged.is_terminal());
            assert!(TabStatus::ClosedUnpaid.is_terminal());

            // Non-terminal states
            assert!(!TabStatus::Open.is_terminal());
            assert!(!TabStatus::AwaitingPayment.is_terminal());
        }

        #[test]
        fn test_can_accept_orders() {
            // Only open tabs can accept orders
            assert!(TabStatus::Open.can_accept_orders());

            // All other states cannot accept orders
            assert!(!TabStatus::AwaitingPayment.can_accept_orders());
            assert!(!TabStatus::Paid.can_accept_orders());
            assert!(!TabStatus::Cancelled.can_accept_orders());
            assert!(!TabStatus::Merged.can_accept_orders());
            assert!(!TabStatus::ClosedUnpaid.can_accept_orders());
        }

        #[test]
        fn test_serde_roundtrip() {
            let statuses = [
                TabStatus::Open,
                TabStatus::AwaitingPayment,
                TabStatus::Paid,
                TabStatus::Cancelled,
                TabStatus::Merged,
                TabStatus::ClosedUnpaid,
            ];

            for status in statuses {
                let json = serde_json::to_string(&status).unwrap();
                let deserialized: TabStatus = serde_json::from_str(&json).unwrap();
                assert_eq!(status, deserialized);
            }
        }

        #[test]
        fn test_serde_snake_case() {
            let json = serde_json::to_string(&TabStatus::AwaitingPayment).unwrap();
            assert_eq!(json, "\"awaiting_payment\"");
        }
    }
}
