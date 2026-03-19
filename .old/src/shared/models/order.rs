//! Order Types
//!
//! Shared order-related types.

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

/// Order status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum OrderStatus {
    Pending,
    Confirmed,
    Preparing,
    Ready,
    Delivered,
    Cancelled,
    Rejected,
}

impl std::fmt::Display for OrderStatus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OrderStatus::Pending => write!(f, "pending"),
            OrderStatus::Confirmed => write!(f, "confirmed"),
            OrderStatus::Preparing => write!(f, "preparing"),
            OrderStatus::Ready => write!(f, "ready"),
            OrderStatus::Delivered => write!(f, "delivered"),
            OrderStatus::Cancelled => write!(f, "cancelled"),
            OrderStatus::Rejected => write!(f, "rejected"),
        }
    }
}

impl std::str::FromStr for OrderStatus {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "pending" => Ok(OrderStatus::Pending),
            "confirmed" => Ok(OrderStatus::Confirmed),
            "preparing" => Ok(OrderStatus::Preparing),
            "ready" => Ok(OrderStatus::Ready),
            "delivered" => Ok(OrderStatus::Delivered),
            "cancelled" => Ok(OrderStatus::Cancelled),
            "rejected" => Ok(OrderStatus::Rejected),
            _ => Err(format!("Invalid order status: {}", s)),
        }
    }
}

impl OrderStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            OrderStatus::Pending => "pending",
            OrderStatus::Confirmed => "confirmed",
            OrderStatus::Preparing => "preparing",
            OrderStatus::Ready => "ready",
            OrderStatus::Delivered => "delivered",
            OrderStatus::Cancelled => "cancelled",
            OrderStatus::Rejected => "rejected",
        }
    }

    /// Check if status transition is valid
    pub fn can_transition_to(&self, to: OrderStatus) -> bool {
        match (self, to) {
            // From pending
            (OrderStatus::Pending, OrderStatus::Confirmed) => true,
            (OrderStatus::Pending, OrderStatus::Cancelled) => true,
            (OrderStatus::Pending, OrderStatus::Rejected) => true,
            // From confirmed
            (OrderStatus::Confirmed, OrderStatus::Preparing) => true,
            (OrderStatus::Confirmed, OrderStatus::Cancelled) => true,
            // From preparing
            (OrderStatus::Preparing, OrderStatus::Ready) => true,
            (OrderStatus::Preparing, OrderStatus::Cancelled) => true,
            // From ready
            (OrderStatus::Ready, OrderStatus::Delivered) => true,
            // Reversion: allow kitchen to revert ready back to preparing
            (OrderStatus::Ready, OrderStatus::Preparing) => true,
            // Terminal states - no transitions allowed
            (OrderStatus::Delivered, _) => false,
            (OrderStatus::Cancelled, _) => false,
            (OrderStatus::Rejected, _) => false,
            // All other transitions are invalid
            _ => false,
        }
    }

    /// Check if this is a terminal state
    pub fn is_terminal(&self) -> bool {
        matches!(
            self,
            OrderStatus::Delivered | OrderStatus::Cancelled | OrderStatus::Rejected
        )
    }
}

/// Order destination (where it should be prepared)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum OrderDestination {
    #[default]
    Kitchen,
    Bar,
    Both,
}

impl std::fmt::Display for OrderDestination {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            OrderDestination::Kitchen => write!(f, "kitchen"),
            OrderDestination::Bar => write!(f, "bar"),
            OrderDestination::Both => write!(f, "both"),
        }
    }
}

impl std::str::FromStr for OrderDestination {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().as_str() {
            "kitchen" => Ok(OrderDestination::Kitchen),
            "bar" => Ok(OrderDestination::Bar),
            "both" => Ok(OrderDestination::Both),
            _ => Err(format!("Invalid order destination: {}", s)),
        }
    }
}

impl OrderDestination {
    pub fn as_str(&self) -> &'static str {
        match self {
            OrderDestination::Kitchen => "kitchen",
            OrderDestination::Bar => "bar",
            OrderDestination::Both => "both",
        }
    }
}

// ============================================================================
// Response Types (for frontend consumption)
// ============================================================================

/// Order response for frontend
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OrderResponse {
    pub id: String,
    pub tab_id: String,
    pub order_number: i32,
    pub status: OrderStatus,
    pub destination: OrderDestination,
    pub items: Vec<OrderItemResponse>,
    pub notes: Option<String>,
    pub subtotal: Decimal,
    pub created_at: String,
    pub updated_at: String,
    /// Table info (if from session tab)
    pub table_number: Option<i32>,
    pub table_name: Option<String>,
    /// Customer info
    pub customer_name: Option<String>,
}

/// Order item response
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OrderItemResponse {
    pub id: String,
    pub menu_item_id: String,
    pub menu_item_name: String,
    pub quantity: i32,
    pub unit_price: Decimal,
    pub total_price: Decimal,
    pub notes: Option<String>,
    pub status: OrderStatus,
    pub destination: OrderDestination,
}

/// Request to create a new order
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateOrderRequest {
    pub tab_id: String,
    pub items: Vec<CreateOrderItemRequest>,
    pub notes: Option<String>,
}

/// Request to add an item to order
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateOrderItemRequest {
    pub menu_item_id: String,
    pub quantity: i32,
    pub notes: Option<String>,
}

/// Request to update order status
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateOrderStatusRequest {
    pub status: OrderStatus,
}

/// Summary of orders for a tab
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TabOrdersSummary {
    pub tab_id: String,
    pub total_orders: i32,
    pub pending_orders: i32,
    pub preparing_orders: i32,
    pub ready_orders: i32,
    pub delivered_orders: i32,
    pub total_amount: Decimal,
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    mod order_status {
        use super::*;

        #[test]
        fn test_display() {
            assert_eq!(OrderStatus::Pending.to_string(), "pending");
            assert_eq!(OrderStatus::Confirmed.to_string(), "confirmed");
            assert_eq!(OrderStatus::Preparing.to_string(), "preparing");
            assert_eq!(OrderStatus::Ready.to_string(), "ready");
            assert_eq!(OrderStatus::Delivered.to_string(), "delivered");
            assert_eq!(OrderStatus::Cancelled.to_string(), "cancelled");
            assert_eq!(OrderStatus::Rejected.to_string(), "rejected");
        }

        #[test]
        fn test_from_str() {
            assert_eq!(
                "pending".parse::<OrderStatus>().unwrap(),
                OrderStatus::Pending
            );
            assert_eq!(
                "confirmed".parse::<OrderStatus>().unwrap(),
                OrderStatus::Confirmed
            );
            assert_eq!(
                "preparing".parse::<OrderStatus>().unwrap(),
                OrderStatus::Preparing
            );
            assert_eq!("ready".parse::<OrderStatus>().unwrap(), OrderStatus::Ready);
            assert_eq!(
                "delivered".parse::<OrderStatus>().unwrap(),
                OrderStatus::Delivered
            );
            assert_eq!(
                "cancelled".parse::<OrderStatus>().unwrap(),
                OrderStatus::Cancelled
            );
            assert_eq!(
                "rejected".parse::<OrderStatus>().unwrap(),
                OrderStatus::Rejected
            );
        }

        #[test]
        fn test_from_str_case_insensitive() {
            assert_eq!(
                "PENDING".parse::<OrderStatus>().unwrap(),
                OrderStatus::Pending
            );
            assert_eq!(
                "Confirmed".parse::<OrderStatus>().unwrap(),
                OrderStatus::Confirmed
            );
            assert_eq!(
                "PREPARING".parse::<OrderStatus>().unwrap(),
                OrderStatus::Preparing
            );
        }

        #[test]
        fn test_from_str_invalid() {
            assert!("invalid".parse::<OrderStatus>().is_err());
            assert!("".parse::<OrderStatus>().is_err());
        }

        #[test]
        fn test_as_str() {
            assert_eq!(OrderStatus::Pending.as_str(), "pending");
            assert_eq!(OrderStatus::Confirmed.as_str(), "confirmed");
            assert_eq!(OrderStatus::Preparing.as_str(), "preparing");
            assert_eq!(OrderStatus::Ready.as_str(), "ready");
            assert_eq!(OrderStatus::Delivered.as_str(), "delivered");
            assert_eq!(OrderStatus::Cancelled.as_str(), "cancelled");
            assert_eq!(OrderStatus::Rejected.as_str(), "rejected");
        }

        #[test]
        fn test_is_terminal() {
            // Terminal states
            assert!(OrderStatus::Delivered.is_terminal());
            assert!(OrderStatus::Cancelled.is_terminal());
            assert!(OrderStatus::Rejected.is_terminal());

            // Non-terminal states
            assert!(!OrderStatus::Pending.is_terminal());
            assert!(!OrderStatus::Confirmed.is_terminal());
            assert!(!OrderStatus::Preparing.is_terminal());
            assert!(!OrderStatus::Ready.is_terminal());
        }

        #[test]
        fn test_valid_transitions_from_pending() {
            let pending = OrderStatus::Pending;
            assert!(pending.can_transition_to(OrderStatus::Confirmed));
            assert!(pending.can_transition_to(OrderStatus::Cancelled));
            assert!(pending.can_transition_to(OrderStatus::Rejected));

            // Invalid transitions
            assert!(!pending.can_transition_to(OrderStatus::Preparing));
            assert!(!pending.can_transition_to(OrderStatus::Ready));
            assert!(!pending.can_transition_to(OrderStatus::Delivered));
        }

        #[test]
        fn test_valid_transitions_from_confirmed() {
            let confirmed = OrderStatus::Confirmed;
            assert!(confirmed.can_transition_to(OrderStatus::Preparing));
            assert!(confirmed.can_transition_to(OrderStatus::Cancelled));

            // Invalid transitions
            assert!(!confirmed.can_transition_to(OrderStatus::Pending));
            assert!(!confirmed.can_transition_to(OrderStatus::Ready));
            assert!(!confirmed.can_transition_to(OrderStatus::Delivered));
        }

        #[test]
        fn test_valid_transitions_from_preparing() {
            let preparing = OrderStatus::Preparing;
            assert!(preparing.can_transition_to(OrderStatus::Ready));
            assert!(preparing.can_transition_to(OrderStatus::Cancelled));

            // Invalid transitions
            assert!(!preparing.can_transition_to(OrderStatus::Pending));
            assert!(!preparing.can_transition_to(OrderStatus::Confirmed));
            assert!(!preparing.can_transition_to(OrderStatus::Delivered));
        }

        #[test]
        fn test_valid_transitions_from_ready() {
            let ready = OrderStatus::Ready;
            assert!(ready.can_transition_to(OrderStatus::Delivered));
            assert!(ready.can_transition_to(OrderStatus::Preparing)); // Reversion allowed

            // Invalid transitions
            assert!(!ready.can_transition_to(OrderStatus::Pending));
            assert!(!ready.can_transition_to(OrderStatus::Confirmed));
            assert!(!ready.can_transition_to(OrderStatus::Cancelled));
        }

        #[test]
        fn test_no_transitions_from_terminal_states() {
            for terminal in [
                OrderStatus::Delivered,
                OrderStatus::Cancelled,
                OrderStatus::Rejected,
            ] {
                for target in [
                    OrderStatus::Pending,
                    OrderStatus::Confirmed,
                    OrderStatus::Preparing,
                    OrderStatus::Ready,
                    OrderStatus::Delivered,
                    OrderStatus::Cancelled,
                    OrderStatus::Rejected,
                ] {
                    assert!(
                        !terminal.can_transition_to(target),
                        "{:?} should not transition to {:?}",
                        terminal,
                        target
                    );
                }
            }
        }

        #[test]
        fn test_serde_roundtrip() {
            let statuses = [
                OrderStatus::Pending,
                OrderStatus::Confirmed,
                OrderStatus::Preparing,
                OrderStatus::Ready,
                OrderStatus::Delivered,
                OrderStatus::Cancelled,
                OrderStatus::Rejected,
            ];

            for status in statuses {
                let json = serde_json::to_string(&status).unwrap();
                let deserialized: OrderStatus = serde_json::from_str(&json).unwrap();
                assert_eq!(status, deserialized);
            }
        }

        #[test]
        fn test_serde_snake_case() {
            // Verify serde uses snake_case
            let json = serde_json::to_string(&OrderStatus::Pending).unwrap();
            assert_eq!(json, "\"pending\"");
        }
    }

    mod order_destination {
        use super::*;

        #[test]
        fn test_display() {
            assert_eq!(OrderDestination::Kitchen.to_string(), "kitchen");
            assert_eq!(OrderDestination::Bar.to_string(), "bar");
            assert_eq!(OrderDestination::Both.to_string(), "both");
        }

        #[test]
        fn test_from_str() {
            assert_eq!(
                "kitchen".parse::<OrderDestination>().unwrap(),
                OrderDestination::Kitchen
            );
            assert_eq!(
                "bar".parse::<OrderDestination>().unwrap(),
                OrderDestination::Bar
            );
            assert_eq!(
                "both".parse::<OrderDestination>().unwrap(),
                OrderDestination::Both
            );
        }

        #[test]
        fn test_from_str_case_insensitive() {
            assert_eq!(
                "KITCHEN".parse::<OrderDestination>().unwrap(),
                OrderDestination::Kitchen
            );
            assert_eq!(
                "Bar".parse::<OrderDestination>().unwrap(),
                OrderDestination::Bar
            );
            assert_eq!(
                "BOTH".parse::<OrderDestination>().unwrap(),
                OrderDestination::Both
            );
        }

        #[test]
        fn test_from_str_invalid() {
            assert!("invalid".parse::<OrderDestination>().is_err());
            assert!("".parse::<OrderDestination>().is_err());
        }

        #[test]
        fn test_as_str() {
            assert_eq!(OrderDestination::Kitchen.as_str(), "kitchen");
            assert_eq!(OrderDestination::Bar.as_str(), "bar");
            assert_eq!(OrderDestination::Both.as_str(), "both");
        }

        #[test]
        fn test_default() {
            assert_eq!(OrderDestination::default(), OrderDestination::Kitchen);
        }

        #[test]
        fn test_serde_roundtrip() {
            let destinations = [
                OrderDestination::Kitchen,
                OrderDestination::Bar,
                OrderDestination::Both,
            ];

            for dest in destinations {
                let json = serde_json::to_string(&dest).unwrap();
                let deserialized: OrderDestination = serde_json::from_str(&json).unwrap();
                assert_eq!(dest, deserialized);
            }
        }

        #[test]
        fn test_serde_lowercase() {
            // Verify serde uses lowercase
            let json = serde_json::to_string(&OrderDestination::Kitchen).unwrap();
            assert_eq!(json, "\"kitchen\"");
        }
    }
}
