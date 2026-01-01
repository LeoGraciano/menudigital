//! WebSocket Events
//!
//! Event types for WebSocket communication between server and clients.

use serde::{Deserialize, Serialize};

// ============================================================================
// Server Events (sent to clients)
// ============================================================================

/// Events sent from server to KDS clients
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
#[serde(rename_all = "snake_case")]
pub enum KdsServerEvent {
    /// Connection established successfully
    Connected { unit_id: String, message: String },

    /// New order confirmed and ready for preparation
    OrderNew {
        order_id: String,
        order_number: i32,
        table_number: Option<String>,
        customer_name: Option<String>,
        destination: String,
        items_count: i32,
    },

    /// Order status changed
    OrderStatusChanged {
        order_id: String,
        old_status: String,
        new_status: String,
    },

    /// Order cancelled
    OrderCancelled {
        order_id: String,
        reason: Option<String>,
    },

    /// Individual item status changed
    ItemStatusChanged {
        order_id: String,
        item_id: String,
        new_status: String,
    },

    /// Error message
    Error { code: String, message: String },

    /// Heartbeat response (pong)
    Pong { timestamp: i64 },
}

// ============================================================================
// Client Events (received from clients)
// ============================================================================

/// Events received from KDS clients
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
#[serde(rename_all = "snake_case")]
pub enum KdsClientEvent {
    /// Heartbeat request (ping)
    Ping { timestamp: i64 },

    /// Start preparing an order (confirmed -> preparing)
    OrderStartPrep { order_id: String },

    /// Mark order as ready (preparing -> ready)
    OrderMarkReady { order_id: String },

    /// Revert order back to preparing (ready -> preparing)
    OrderBackToPrep {
        order_id: String,
        #[serde(default)]
        reason: Option<String>,
    },

    /// Mark order as delivered (ready -> delivered)
    OrderDelivered { order_id: String },

    /// Mark individual item as ready
    ItemMarkReady { item_id: String },
}

impl KdsServerEvent {
    /// Serialize event to JSON string
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }

    /// Parse event from JSON string
    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }
}

impl KdsClientEvent {
    /// Serialize event to JSON string
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }

    /// Parse event from JSON string
    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }
}
