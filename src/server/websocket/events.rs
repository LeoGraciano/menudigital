//! WebSocket Events
//!
//! Event types for WebSocket communication.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::server::models::kds_view::{KdsConfigResponse, KdsOrderResponse};

// ============================================================================
// Server Events (sent to clients)
// ============================================================================

/// Events sent from server to KDS clients
#[derive(Debug, Clone, Serialize)]
#[serde(tag = "type", content = "payload")]
#[serde(rename_all = "snake_case")]
pub enum KdsServerEvent {
    /// Connection established successfully
    Connected {
        unit_id: Uuid,
        message: String,
    },
    /// New order confirmed and ready for preparation
    OrderNew(Box<KdsOrderResponse>),
    /// Order status changed
    OrderStatusChanged {
        order_id: Uuid,
        old_status: String,
        new_status: String,
    },
    /// Order cancelled
    OrderCancelled {
        order_id: Uuid,
        reason: Option<String>,
    },
    /// Individual item status changed
    ItemStatusChanged {
        order_id: Uuid,
        item_id: Uuid,
        new_status: String,
    },
    /// KDS configuration updated
    ConfigUpdated(KdsConfigResponse),
    /// Error message
    Error {
        code: String,
        message: String,
    },
    /// Heartbeat response (pong)
    Pong {
        timestamp: i64,
    },
}

// ============================================================================
// Client Events (received from clients)
// ============================================================================

/// Events received from KDS clients
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", content = "payload")]
#[serde(rename_all = "snake_case")]
pub enum KdsClientEvent {
    /// Heartbeat request (ping)
    Ping {
        timestamp: i64,
    },
    /// Start preparing an order (confirmed → preparing)
    OrderStartPrep {
        order_id: Uuid,
    },
    /// Mark order as ready (preparing → ready)
    OrderMarkReady {
        order_id: Uuid,
    },
    /// Revert order back to preparing (ready → preparing)
    OrderBackToPrep {
        order_id: Uuid,
        #[serde(default)]
        reason: Option<String>,
    },
    /// Mark order as delivered (ready → delivered)
    OrderDelivered {
        order_id: Uuid,
    },
    /// Mark individual item as ready
    ItemMarkReady {
        item_id: Uuid,
    },
}

// ============================================================================
// Internal Events (for hub communication)
// ============================================================================

/// Internal message for hub communication
#[derive(Debug, Clone)]
pub enum HubMessage {
    /// Broadcast event to all clients in a unit
    Broadcast {
        unit_id: Uuid,
        event: KdsServerEvent,
    },
    /// Send event to a specific client
    Send {
        client_id: Uuid,
        event: KdsServerEvent,
    },
    /// Client connected
    ClientConnected {
        client_id: Uuid,
        unit_id: Uuid,
        tenant_id: Uuid,
    },
    /// Client disconnected
    ClientDisconnected {
        client_id: Uuid,
    },
}

impl KdsServerEvent {
    /// Serialize event to JSON string
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }
}

impl KdsClientEvent {
    /// Parse event from JSON string
    pub fn from_json(json: &str) -> Result<Self, serde_json::Error> {
        serde_json::from_str(json)
    }
}
