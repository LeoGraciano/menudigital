//! KDS Hub
//!
//! Manages WebSocket connections for KDS clients.
//! Each unit has its own "room" for broadcasting events.

use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::{broadcast, RwLock};
use uuid::Uuid;

use super::events::{HubMessage, KdsServerEvent};

/// Maximum number of events to buffer in broadcast channel
const BROADCAST_CAPACITY: usize = 100;

/// Client connection info
#[derive(Debug, Clone)]
pub struct ClientInfo {
    pub client_id: Uuid,
    pub unit_id: Uuid,
    pub tenant_id: Uuid,
    pub connected_at: chrono::DateTime<chrono::Utc>,
}

/// Unit room for broadcasting events
struct UnitRoom {
    /// Broadcast sender for this unit
    sender: broadcast::Sender<KdsServerEvent>,
    /// Connected clients in this unit
    clients: HashMap<Uuid, ClientInfo>,
}

impl UnitRoom {
    fn new() -> Self {
        let (sender, _) = broadcast::channel(BROADCAST_CAPACITY);
        Self {
            sender,
            clients: HashMap::new(),
        }
    }
}

/// KDS Hub manages all WebSocket connections
#[derive(Clone)]
pub struct KdsHub {
    /// Rooms by unit_id
    rooms: Arc<RwLock<HashMap<Uuid, UnitRoom>>>,
}

impl Default for KdsHub {
    fn default() -> Self {
        Self::new()
    }
}

impl KdsHub {
    /// Create a new KDS Hub
    pub fn new() -> Self {
        Self {
            rooms: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Register a new client connection
    pub async fn register_client(
        &self,
        client_id: Uuid,
        unit_id: Uuid,
        tenant_id: Uuid,
    ) -> broadcast::Receiver<KdsServerEvent> {
        let mut rooms = self.rooms.write().await;

        let room = rooms.entry(unit_id).or_insert_with(UnitRoom::new);

        let client_info = ClientInfo {
            client_id,
            unit_id,
            tenant_id,
            connected_at: chrono::Utc::now(),
        };

        room.clients.insert(client_id, client_info);

        tracing::info!(
            client_id = %client_id,
            unit_id = %unit_id,
            "KDS client connected"
        );

        room.sender.subscribe()
    }

    /// Unregister a client connection
    pub async fn unregister_client(&self, client_id: Uuid, unit_id: Uuid) {
        let mut rooms = self.rooms.write().await;

        if let Some(room) = rooms.get_mut(&unit_id) {
            room.clients.remove(&client_id);

            tracing::info!(
                client_id = %client_id,
                unit_id = %unit_id,
                "KDS client disconnected"
            );

            // Clean up empty rooms
            if room.clients.is_empty() {
                rooms.remove(&unit_id);
                tracing::debug!(unit_id = %unit_id, "Removed empty unit room");
            }
        }
    }

    /// Broadcast event to all clients in a unit
    pub async fn broadcast(&self, unit_id: Uuid, event: KdsServerEvent) {
        let rooms = self.rooms.read().await;

        if let Some(room) = rooms.get(&unit_id) {
            // send() returns error if no receivers, which is fine
            let _ = room.sender.send(event);
        }
    }

    /// Broadcast event to all clients in a unit (by tenant_id for multi-unit broadcast)
    pub async fn broadcast_to_tenant(&self, tenant_id: Uuid, event: KdsServerEvent) {
        let rooms = self.rooms.read().await;

        for room in rooms.values() {
            // Check if any client in this room belongs to the tenant
            let belongs_to_tenant = room
                .clients
                .values()
                .any(|client| client.tenant_id == tenant_id);

            if belongs_to_tenant {
                let _ = room.sender.send(event.clone());
            }
        }
    }

    /// Get count of connected clients
    pub async fn client_count(&self) -> usize {
        let rooms = self.rooms.read().await;
        rooms.values().map(|r| r.clients.len()).sum()
    }

    /// Get count of connected clients in a unit
    pub async fn unit_client_count(&self, unit_id: Uuid) -> usize {
        let rooms = self.rooms.read().await;
        rooms
            .get(&unit_id)
            .map(|r| r.clients.len())
            .unwrap_or(0)
    }

    /// Get list of connected clients in a unit
    pub async fn get_unit_clients(&self, unit_id: Uuid) -> Vec<ClientInfo> {
        let rooms = self.rooms.read().await;
        rooms
            .get(&unit_id)
            .map(|r| r.clients.values().cloned().collect())
            .unwrap_or_default()
    }

    /// Check if a unit has any connected clients
    pub async fn has_clients(&self, unit_id: Uuid) -> bool {
        let rooms = self.rooms.read().await;
        rooms
            .get(&unit_id)
            .map(|r| !r.clients.is_empty())
            .unwrap_or(false)
    }

    /// Process a hub message
    pub async fn process_message(&self, message: HubMessage) {
        match message {
            HubMessage::Broadcast { unit_id, event } => {
                self.broadcast(unit_id, event).await;
            }
            HubMessage::Send { client_id, event } => {
                // For direct send, we need to find the client's unit and broadcast
                // (in a real implementation, we'd have direct client channels)
                let rooms = self.rooms.read().await;
                for room in rooms.values() {
                    if room.clients.contains_key(&client_id) {
                        let _ = room.sender.send(event);
                        break;
                    }
                }
            }
            HubMessage::ClientConnected {
                client_id,
                unit_id,
                tenant_id,
            } => {
                let _ = self.register_client(client_id, unit_id, tenant_id).await;
            }
            HubMessage::ClientDisconnected { client_id } => {
                // Find and remove client from any room
                let mut rooms = self.rooms.write().await;
                let mut unit_to_cleanup = None;

                for (unit_id, room) in rooms.iter_mut() {
                    if room.clients.remove(&client_id).is_some() {
                        if room.clients.is_empty() {
                            unit_to_cleanup = Some(*unit_id);
                        }
                        break;
                    }
                }

                if let Some(unit_id) = unit_to_cleanup {
                    rooms.remove(&unit_id);
                }
            }
        }
    }
}

// ============================================================================
// Helper functions for broadcasting common events
// ============================================================================

impl KdsHub {
    /// Broadcast new order event
    pub async fn broadcast_order_new(
        &self,
        unit_id: Uuid,
        order: crate::server::models::kds_view::KdsOrderResponse,
    ) {
        let event = KdsServerEvent::OrderNew(Box::new(order));
        self.broadcast(unit_id, event).await;
    }

    /// Broadcast order status changed event
    pub async fn broadcast_order_status_changed(
        &self,
        unit_id: Uuid,
        order_id: Uuid,
        old_status: String,
        new_status: String,
    ) {
        let event = KdsServerEvent::OrderStatusChanged {
            order_id,
            old_status,
            new_status,
        };
        self.broadcast(unit_id, event).await;
    }

    /// Broadcast order cancelled event
    pub async fn broadcast_order_cancelled(
        &self,
        unit_id: Uuid,
        order_id: Uuid,
        reason: Option<String>,
    ) {
        let event = KdsServerEvent::OrderCancelled { order_id, reason };
        self.broadcast(unit_id, event).await;
    }

    /// Broadcast item status changed event
    pub async fn broadcast_item_status_changed(
        &self,
        unit_id: Uuid,
        order_id: Uuid,
        item_id: Uuid,
        new_status: String,
    ) {
        let event = KdsServerEvent::ItemStatusChanged {
            order_id,
            item_id,
            new_status,
        };
        self.broadcast(unit_id, event).await;
    }

    /// Broadcast config updated event
    pub async fn broadcast_config_updated(
        &self,
        unit_id: Uuid,
        config: crate::server::models::kds_view::KdsConfigResponse,
    ) {
        let event = KdsServerEvent::ConfigUpdated(config);
        self.broadcast(unit_id, event).await;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_register_and_unregister_client() {
        let hub = KdsHub::new();
        let client_id = Uuid::new_v4();
        let unit_id = Uuid::new_v4();
        let tenant_id = Uuid::new_v4();

        // Register
        let _rx = hub.register_client(client_id, unit_id, tenant_id).await;
        assert_eq!(hub.client_count().await, 1);
        assert_eq!(hub.unit_client_count(unit_id).await, 1);

        // Unregister
        hub.unregister_client(client_id, unit_id).await;
        assert_eq!(hub.client_count().await, 0);
        assert_eq!(hub.unit_client_count(unit_id).await, 0);
    }

    #[tokio::test]
    async fn test_broadcast_to_unit() {
        let hub = KdsHub::new();
        let unit_id = Uuid::new_v4();
        let tenant_id = Uuid::new_v4();

        // Register two clients in same unit
        let client1 = Uuid::new_v4();
        let client2 = Uuid::new_v4();

        let mut rx1 = hub.register_client(client1, unit_id, tenant_id).await;
        let mut rx2 = hub.register_client(client2, unit_id, tenant_id).await;

        // Broadcast
        let event = KdsServerEvent::Pong {
            timestamp: chrono::Utc::now().timestamp(),
        };
        hub.broadcast(unit_id, event).await;

        // Both should receive
        assert!(rx1.try_recv().is_ok());
        assert!(rx2.try_recv().is_ok());
    }

    #[tokio::test]
    async fn test_different_units_isolated() {
        let hub = KdsHub::new();
        let unit1 = Uuid::new_v4();
        let unit2 = Uuid::new_v4();
        let tenant_id = Uuid::new_v4();

        let client1 = Uuid::new_v4();
        let client2 = Uuid::new_v4();

        let mut rx1 = hub.register_client(client1, unit1, tenant_id).await;
        let mut rx2 = hub.register_client(client2, unit2, tenant_id).await;

        // Broadcast to unit1 only
        let event = KdsServerEvent::Pong {
            timestamp: chrono::Utc::now().timestamp(),
        };
        hub.broadcast(unit1, event).await;

        // Only client1 should receive
        assert!(rx1.try_recv().is_ok());
        assert!(rx2.try_recv().is_err());
    }
}
