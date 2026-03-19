//! KDS Server Functions with Streaming
//!
//! Kitchen Display System using Dioxus Streaming (SSE) instead of WebSocket.
//! This provides a simpler, more maintainable real-time connection.

use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

#[cfg(feature = "server")]
use uuid::Uuid;

#[cfg(feature = "server")]
use crate::server::functions::auth::validate_auth;

// ============================================================================
// Types
// ============================================================================

/// KDS event types sent via streaming
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", content = "data")]
pub enum KdsEvent {
    /// Connection established
    Connected { unit_id: String },

    /// New order arrived
    OrderNew(KdsOrderEvent),

    /// Order status changed
    OrderStatusChanged {
        order_id: String,
        old_status: String,
        new_status: String,
    },

    /// Individual item status changed
    ItemStatusChanged {
        order_id: String,
        item_id: String,
        new_status: String,
    },

    /// Order cancelled
    OrderCancelled {
        order_id: String,
        reason: Option<String>,
    },

    /// Heartbeat to keep connection alive
    Heartbeat { timestamp: i64 },

    /// Error event
    Error { code: String, message: String },
}

/// Order data for KDS display
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KdsOrderEvent {
    pub id: String,
    pub order_number: i32,
    pub status: String,
    pub destination: String,
    pub table_number: Option<i32>,
    pub table_name: Option<String>,
    pub customer_name: Option<String>,
    pub items: Vec<KdsItemEvent>,
    pub created_at: String,
    pub elapsed_minutes: i32,
}

/// Item data for KDS display
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct KdsItemEvent {
    pub id: String,
    pub name: String,
    pub quantity: i32,
    pub status: String,
    pub notes: Option<String>,
    pub destination: String,
}

// ============================================================================
// Broadcast Channel (shared state for KDS events)
// Server-only - these types/functions don't compile to WASM
// ============================================================================

#[cfg(feature = "server")]
mod broadcast_impl {
    use super::*;
    use once_cell::sync::Lazy;
    use std::collections::HashMap;
    use std::sync::Arc;
    use tokio::sync::{RwLock, broadcast};

    /// Type alias for KDS channel map to reduce complexity
    type KdsChannelMap = HashMap<Uuid, broadcast::Sender<KdsEvent>>;

    /// Global KDS channels per unit
    static KDS_CHANNELS: Lazy<Arc<RwLock<KdsChannelMap>>> =
        Lazy::new(|| Arc::new(RwLock::new(HashMap::new())));

    /// Get or create a broadcast channel for a unit
    pub async fn get_unit_channel(unit_id: Uuid) -> broadcast::Sender<KdsEvent> {
        let channels = KDS_CHANNELS.read().await;
        if let Some(sender) = channels.get(&unit_id) {
            return sender.clone();
        }
        drop(channels);

        // Create new channel if not exists
        let mut channels = KDS_CHANNELS.write().await;
        let (sender, _) = broadcast::channel(100);
        channels.insert(unit_id, sender.clone());
        sender
    }

    /// Broadcast a KDS event to all subscribers of a unit
    pub async fn broadcast_kds_event(unit_id: Uuid, event: KdsEvent) {
        let sender = get_unit_channel(unit_id).await;
        // Ignore send errors (no subscribers)
        let _ = sender.send(event);
    }
}

#[cfg(feature = "server")]
pub use broadcast_impl::broadcast_kds_event;

// ============================================================================
// Server Functions
// ============================================================================

/// Subscribe to KDS events for a unit
///
/// Returns a stream of KDS events (SSE). The client should call this
/// and iterate over the stream to receive real-time updates.
#[server]
pub async fn subscribe_kds(access_token: String, unit_id: String) -> Result<(), ServerFnError> {
    // Validate authentication
    let _auth = validate_auth(&access_token).await?;

    // Note: Dioxus 0.7 Streaming requires specific setup.
    // For now, we return a placeholder. The actual streaming implementation
    // will be done when we verify Dioxus 0.7 streaming API.
    //
    // The pattern would be:
    // ```
    // #[server]
    // pub async fn subscribe_kds(unit_id: String) -> Streaming<KdsEvent, JsonEncoding> {
    //     let unit_uuid = Uuid::parse_str(&unit_id)?;
    //     let sender = get_unit_channel(unit_uuid).await;
    //     let mut receiver = sender.subscribe();
    //
    //     Streaming::spawn(move |tx| async move {
    //         loop {
    //             match receiver.recv().await {
    //                 Ok(event) => {
    //                     if tx.unbounded_send(event).is_err() {
    //                         break;
    //                     }
    //                 }
    //                 Err(_) => break,
    //             }
    //         }
    //     })
    // }
    // ```

    let _unit_uuid =
        Uuid::parse_str(&unit_id).map_err(|_| ServerFnError::new("Invalid unit ID"))?;

    // Placeholder - streaming will be implemented based on Dioxus API
    Ok(())
}

/// Get current KDS orders for a unit
#[server]
pub async fn get_kds_orders(
    access_token: String,
    unit_id: String,
    destination: Option<String>,
) -> Result<Vec<KdsOrderEvent>, ServerFnError> {
    use crate::server::{
        db::get_pool,
        models::OrderFilter,
        repositories::{
            order_item_repository::OrderItemRepository, order_repository::OrderRepository,
            tab_repository::TabRepository, table_repository, unit_repository,
        },
    };

    // Validate authentication
    let auth = validate_auth(&access_token).await?;

    let unit_uuid =
        Uuid::parse_str(&unit_id).map_err(|_| ServerFnError::new("ID de unidade inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Get unit with tenant validation
    let unit = unit_repository::find_by_id(pool, unit_uuid, auth.require_tenant()?)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao buscar unidade: {}", e)))?
        .ok_or_else(|| ServerFnError::new("Unidade não encontrada"))?;

    // Get active orders (confirmed, preparing, ready)
    let mut all_orders = Vec::new();

    for status in ["confirmed", "preparing", "ready"] {
        let filter = OrderFilter {
            status: Some(status.to_string()),
            destination: destination.clone(),
            ..Default::default()
        };

        let orders = OrderRepository::list_by_unit(pool, unit_uuid, unit.tenant_id, &filter)
            .await
            .map_err(|e| ServerFnError::new(format!("Erro ao buscar pedidos: {}", e)))?;

        for order in orders {
            // Get items
            let items = OrderItemRepository::find_by_order_with_menu_item(pool, order.id)
                .await
                .unwrap_or_default();

            // Get table info
            let (table_number, table_name) = if let Some(tab_id) = order.tab_id {
                if let Ok(Some(tab)) = TabRepository::find_by_id(pool, tab_id).await {
                    if let Some(table_id) = tab.current_table_id {
                        if let Ok(Some(table)) = table_repository::find_by_id(pool, table_id).await
                        {
                            let display_name = table
                                .display_name
                                .clone()
                                .unwrap_or_else(|| table.get_display_name());
                            (table.number.parse().ok(), Some(display_name))
                        } else {
                            (None, None)
                        }
                    } else {
                        (None, None)
                    }
                } else {
                    (None, None)
                }
            } else {
                (None, None)
            };

            // Calculate elapsed time
            let elapsed_minutes = order
                .created_at
                .map(|dt| {
                    let now = chrono::Utc::now();
                    (now - dt).num_minutes() as i32
                })
                .unwrap_or(0);

            let item_events: Vec<KdsItemEvent> = items
                .into_iter()
                .map(|item| KdsItemEvent {
                    id: item.id.to_string(),
                    name: item.menu_item_name,
                    quantity: item.quantity,
                    status: item.status,
                    notes: item.notes,
                    destination: item.destination,
                })
                .collect();

            // Calculate order destination from items
            let order_destination = if item_events.iter().all(|i| i.destination == "kitchen") {
                "kitchen"
            } else if item_events.iter().all(|i| i.destination == "bar") {
                "bar"
            } else {
                "both"
            };

            all_orders.push(KdsOrderEvent {
                id: order.id.to_string(),
                order_number: order.order_number,
                status: order.status,
                destination: order_destination.to_string(),
                table_number,
                table_name,
                customer_name: order.customer_name,
                items: item_events,
                created_at: order
                    .created_at
                    .map(|dt| dt.to_rfc3339())
                    .unwrap_or_default(),
                elapsed_minutes,
            });
        }
    }

    // Sort by creation time (oldest first for FIFO)
    all_orders.sort_by(|a, b| a.created_at.cmp(&b.created_at));

    Ok(all_orders)
}

/// Start preparing an order (confirmed → preparing)
#[server]
pub async fn kds_start_prep(access_token: String, order_id: String) -> Result<(), ServerFnError> {
    use crate::server::{db::get_pool, repositories::order_repository::OrderRepository};

    // Validate authentication
    let auth = validate_auth(&access_token).await?;

    let order_uuid =
        Uuid::parse_str(&order_id).map_err(|_| ServerFnError::new("ID de pedido inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Get current order with tenant validation
    let order = OrderRepository::find_by_id_and_tenant(pool, order_uuid, auth.require_tenant()?)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro: {}", e)))?
        .ok_or_else(|| ServerFnError::new("Pedido não encontrado"))?;

    // Validate transition
    if order.status != "confirmed" && order.status != "pending" {
        return Err(ServerFnError::new(format!(
            "Pedido não pode ser iniciado (status atual: {})",
            order.status
        )));
    }

    // Update status
    OrderRepository::update_status(pool, order_uuid, "preparing")
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao atualizar: {}", e)))?;

    // Broadcast event
    broadcast_kds_event(
        order.unit_id,
        KdsEvent::OrderStatusChanged {
            order_id: order_id.clone(),
            old_status: order.status,
            new_status: "preparing".to_string(),
        },
    )
    .await;

    Ok(())
}

/// Mark order as ready (preparing → ready)
#[server]
pub async fn kds_mark_ready(access_token: String, order_id: String) -> Result<(), ServerFnError> {
    use crate::server::{db::get_pool, repositories::order_repository::OrderRepository};

    // Validate authentication
    let auth = validate_auth(&access_token).await?;

    let order_uuid =
        Uuid::parse_str(&order_id).map_err(|_| ServerFnError::new("ID de pedido inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    let order = OrderRepository::find_by_id_and_tenant(pool, order_uuid, auth.require_tenant()?)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro: {}", e)))?
        .ok_or_else(|| ServerFnError::new("Pedido não encontrado"))?;

    if order.status != "preparing" {
        return Err(ServerFnError::new(format!(
            "Pedido não pode ser marcado como pronto (status atual: {})",
            order.status
        )));
    }

    OrderRepository::update_status(pool, order_uuid, "ready")
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao atualizar: {}", e)))?;

    broadcast_kds_event(
        order.unit_id,
        KdsEvent::OrderStatusChanged {
            order_id: order_id.clone(),
            old_status: order.status,
            new_status: "ready".to_string(),
        },
    )
    .await;

    Ok(())
}

/// Mark order as delivered (ready → delivered)
#[server]
pub async fn kds_mark_delivered(
    access_token: String,
    order_id: String,
) -> Result<(), ServerFnError> {
    use crate::server::{db::get_pool, repositories::order_repository::OrderRepository};

    // Validate authentication
    let auth = validate_auth(&access_token).await?;

    let order_uuid =
        Uuid::parse_str(&order_id).map_err(|_| ServerFnError::new("ID de pedido inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    let order = OrderRepository::find_by_id_and_tenant(pool, order_uuid, auth.require_tenant()?)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro: {}", e)))?
        .ok_or_else(|| ServerFnError::new("Pedido não encontrado"))?;

    if order.status != "ready" {
        return Err(ServerFnError::new(format!(
            "Pedido não pode ser entregue (status atual: {})",
            order.status
        )));
    }

    OrderRepository::update_status(pool, order_uuid, "delivered")
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao atualizar: {}", e)))?;

    broadcast_kds_event(
        order.unit_id,
        KdsEvent::OrderStatusChanged {
            order_id: order_id.clone(),
            old_status: order.status,
            new_status: "delivered".to_string(),
        },
    )
    .await;

    Ok(())
}

/// Revert order back to preparing (ready → preparing)
#[server]
pub async fn kds_back_to_prep(
    access_token: String,
    order_id: String,
    reason: Option<String>,
) -> Result<(), ServerFnError> {
    use crate::server::{db::get_pool, repositories::order_repository::OrderRepository};

    // Validate authentication
    let auth = validate_auth(&access_token).await?;

    let order_uuid =
        Uuid::parse_str(&order_id).map_err(|_| ServerFnError::new("ID de pedido inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    let order = OrderRepository::find_by_id_and_tenant(pool, order_uuid, auth.require_tenant()?)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro: {}", e)))?
        .ok_or_else(|| ServerFnError::new("Pedido não encontrado"))?;

    if order.status != "ready" {
        return Err(ServerFnError::new(format!(
            "Pedido não pode voltar para preparo (status atual: {})",
            order.status
        )));
    }

    OrderRepository::update_status(pool, order_uuid, "preparing")
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao atualizar: {}", e)))?;

    // Log reason if provided
    if let Some(ref r) = reason {
        tracing::info!("Order {} returned to prep: {}", order_id, r);
    }

    broadcast_kds_event(
        order.unit_id,
        KdsEvent::OrderStatusChanged {
            order_id: order_id.clone(),
            old_status: order.status,
            new_status: "preparing".to_string(),
        },
    )
    .await;

    Ok(())
}

/// Mark individual item as ready
#[server]
pub async fn kds_mark_item_ready(
    access_token: String,
    order_id: String,
    item_id: String,
) -> Result<(), ServerFnError> {
    use crate::server::{
        db::get_pool,
        repositories::{
            order_item_repository::OrderItemRepository, order_repository::OrderRepository,
        },
    };

    // Validate authentication
    let auth = validate_auth(&access_token).await?;

    let order_uuid =
        Uuid::parse_str(&order_id).map_err(|_| ServerFnError::new("ID de pedido inválido"))?;
    let item_uuid =
        Uuid::parse_str(&item_id).map_err(|_| ServerFnError::new("ID de item inválido"))?;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    // Get order with tenant validation
    let order = OrderRepository::find_by_id_and_tenant(pool, order_uuid, auth.require_tenant()?)
        .await
        .map_err(|e| ServerFnError::new(format!("Erro: {}", e)))?
        .ok_or_else(|| ServerFnError::new("Pedido não encontrado"))?;

    // Update item status
    OrderItemRepository::update_status(pool, item_uuid, "ready")
        .await
        .map_err(|e| ServerFnError::new(format!("Erro ao atualizar item: {}", e)))?;

    broadcast_kds_event(
        order.unit_id,
        KdsEvent::ItemStatusChanged {
            order_id: order_id.clone(),
            item_id: item_id.clone(),
            new_status: "ready".to_string(),
        },
    )
    .await;

    Ok(())
}
