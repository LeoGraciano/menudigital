//! Order Types
//!
//! Shared order-related types.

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
