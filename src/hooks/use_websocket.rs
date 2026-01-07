//! WebSocket Hook for KDS
//!
//! Real-time WebSocket connection for Kitchen Display System.
//! Handles connection, reconnection, and event processing.

use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

// ============================================================================
// Types
// ============================================================================

/// WebSocket connection status
#[derive(Debug, Clone, PartialEq, Default)]
pub enum WsStatus {
    #[default]
    Disconnected,
    Connecting,
    Connected,
    Reconnecting,
    Error(String),
}

/// WebSocket state
#[derive(Debug, Clone, Default)]
pub struct WsState {
    pub status: WsStatus,
    pub unit_id: Option<String>,
    pub last_event: Option<String>,
    pub reconnect_attempts: u32,
}

impl WsState {
    pub fn is_connected(&self) -> bool {
        matches!(self.status, WsStatus::Connected)
    }

    pub fn is_connecting(&self) -> bool {
        matches!(self.status, WsStatus::Connecting | WsStatus::Reconnecting)
    }
}

/// KDS Server Events (received from server)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
#[serde(rename_all = "snake_case")]
pub enum KdsServerEvent {
    Connected {
        unit_id: String,
        message: String,
    },
    OrderNew(KdsOrderEvent),
    OrderStatusChanged {
        order_id: String,
        old_status: String,
        new_status: String,
    },
    OrderCancelled {
        order_id: String,
        reason: Option<String>,
    },
    ItemStatusChanged {
        order_id: String,
        item_id: String,
        new_status: String,
    },
    ConfigUpdated {
        warning_minutes: i32,
        critical_minutes: i32,
    },
    Error {
        code: String,
        message: String,
    },
    Pong {
        timestamp: i64,
    },
}

/// KDS Order Event (new order notification)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KdsOrderEvent {
    pub id: String,
    pub order_number: i32,
    pub status: String,
    pub customer_reference: String,
    pub elapsed_minutes: i64,
    pub notes: Option<String>,
    pub created_at: String,
}

/// KDS Client Events (sent to server)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "payload")]
#[serde(rename_all = "snake_case")]
pub enum KdsClientEvent {
    Ping { timestamp: i64 },
    OrderStartPrep { order_id: String },
    OrderMarkReady { order_id: String },
    OrderBackToPrep { order_id: String, reason: Option<String> },
    OrderDelivered { order_id: String },
    ItemMarkReady { item_id: String },
}

// ============================================================================
// Hook
// ============================================================================

/// WebSocket hook for KDS real-time updates
///
/// # Arguments
/// * `unit_id` - The unit ID to connect to
/// * `on_event` - Callback for handling server events
///
/// # Returns
/// * `UseWebSocket` - Hook interface for WebSocket operations
pub fn use_kds_websocket(unit_id: String) -> UseKdsWebSocket {
    let state = use_signal(WsState::default);
    let events = use_signal(Vec::<KdsServerEvent>::new);

    // Store unit_id in state
    use_effect(move || {
        let unit = unit_id.clone();
        let mut state = state;
        state.write().unit_id = Some(unit);
    });

    UseKdsWebSocket { state, events }
}

/// KDS WebSocket hook return type
#[derive(Clone, Copy)]
pub struct UseKdsWebSocket {
    state: Signal<WsState>,
    events: Signal<Vec<KdsServerEvent>>,
}

impl UseKdsWebSocket {
    /// Get current connection status
    pub fn status(&self) -> WsStatus {
        (self.state)().status.clone()
    }

    /// Check if connected
    pub fn is_connected(&self) -> bool {
        (self.state)().is_connected()
    }

    /// Check if connecting
    pub fn is_connecting(&self) -> bool {
        (self.state)().is_connecting()
    }

    /// Get latest events
    pub fn events(&self) -> Vec<KdsServerEvent> {
        (self.events)().clone()
    }

    /// Get last event
    pub fn last_event(&self) -> Option<KdsServerEvent> {
        (self.events)().last().cloned()
    }

    /// Clear events
    pub fn clear_events(&mut self) {
        self.events.write().clear();
    }

    /// Connect to WebSocket (placeholder - actual implementation requires web-sys)
    pub fn connect(&mut self) {
        self.state.write().status = WsStatus::Connecting;
        // In a real implementation, this would:
        // 1. Create WebSocket connection to ws://host/_next/ws/kds/{unit_id}
        // 2. Set up onopen, onmessage, onerror, onclose handlers
        // 3. Start heartbeat ping/pong

        // For now, simulate connected after a delay
        let mut state = self.state.clone();
        spawn(async move {
            // Simulated connection delay
            #[cfg(target_arch = "wasm32")]
            {
                gloo_timers::future::TimeoutFuture::new(500).await;
            }
            state.write().status = WsStatus::Connected;
        });
    }

    /// Disconnect from WebSocket
    pub fn disconnect(&mut self) {
        self.state.write().status = WsStatus::Disconnected;
        self.state.write().reconnect_attempts = 0;
    }

    /// Send event to server (placeholder)
    pub fn send(&mut self, event: KdsClientEvent) {
        if !self.is_connected() {
            tracing::warn!("Cannot send event: WebSocket not connected");
            return;
        }

        // In a real implementation, this would serialize and send via WebSocket
        let _json = serde_json::to_string(&event);
        tracing::debug!("Would send: {:?}", event);
    }

    /// Start preparing an order
    pub fn start_prep(&mut self, order_id: String) {
        self.send(KdsClientEvent::OrderStartPrep { order_id });
    }

    /// Mark order as ready
    pub fn mark_ready(&mut self, order_id: String) {
        self.send(KdsClientEvent::OrderMarkReady { order_id });
    }

    /// Revert order back to preparing
    pub fn back_to_prep(&mut self, order_id: String, reason: Option<String>) {
        self.send(KdsClientEvent::OrderBackToPrep { order_id, reason });
    }

    /// Mark order as delivered
    pub fn mark_delivered(&mut self, order_id: String) {
        self.send(KdsClientEvent::OrderDelivered { order_id });
    }

    /// Mark individual item as ready
    pub fn mark_item_ready(&mut self, item_id: String) {
        self.send(KdsClientEvent::ItemMarkReady { item_id });
    }

    /// Send ping for heartbeat
    pub fn ping(&mut self) {
        let timestamp = chrono::Utc::now().timestamp_millis();
        self.send(KdsClientEvent::Ping { timestamp });
    }

    /// Simulate receiving an event (for testing/polling fallback)
    pub fn push_event(&mut self, event: KdsServerEvent) {
        self.events.write().push(event);
    }
}

// ============================================================================
// Polling Fallback Hook
// ============================================================================

/// Polling-based fallback for environments without WebSocket support
/// Uses server functions to periodically fetch updates
pub fn use_kds_polling(unit_id: String, interval_ms: u32) -> UseKdsPolling {
    let state = use_signal(KdsPollingState::default);
    let unit = use_signal(|| unit_id);

    // Set up polling interval
    use_effect(move || {
        let mut state = state.clone();
        let unit_id = (unit)();

        spawn(async move {
            loop {
                // Fetch active orders
                state.write().loading = true;

                match crate::server::functions::orders::get_active_orders(unit_id.clone()).await {
                    Ok(orders) => {
                        let mut s = state.write();
                        s.orders = orders;
                        s.loading = false;
                        s.error = None;
                        s.last_poll = Some(chrono::Utc::now().to_rfc3339());
                    }
                    Err(e) => {
                        let mut s = state.write();
                        s.loading = false;
                        s.error = Some(e.to_string());
                    }
                }

                // Wait for next poll
                #[cfg(target_arch = "wasm32")]
                {
                    gloo_timers::future::TimeoutFuture::new(interval_ms).await;
                }

                #[cfg(not(target_arch = "wasm32"))]
                {
                    tokio::time::sleep(std::time::Duration::from_millis(interval_ms as u64)).await;
                }
            }
        });
    });

    UseKdsPolling { state }
}

/// Polling state
#[derive(Debug, Clone, Default)]
pub struct KdsPollingState {
    pub orders: Vec<crate::shared::models::order::OrderResponse>,
    pub loading: bool,
    pub error: Option<String>,
    pub last_poll: Option<String>,
}

/// Polling hook return type
#[derive(Clone, Copy)]
pub struct UseKdsPolling {
    state: Signal<KdsPollingState>,
}

impl UseKdsPolling {
    pub fn orders(&self) -> Vec<crate::shared::models::order::OrderResponse> {
        (self.state)().orders.clone()
    }

    pub fn is_loading(&self) -> bool {
        (self.state)().loading
    }

    pub fn error(&self) -> Option<String> {
        (self.state)().error.clone()
    }

    pub fn last_poll(&self) -> Option<String> {
        (self.state)().last_poll.clone()
    }
}
