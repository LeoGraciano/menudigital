//! WebSocket Handler
//!
//! Handles WebSocket connections and message processing.

use axum::{
    extract::{
        ws::{Message, WebSocket, WebSocketUpgrade},
        Path, Query, State,
    },
    response::IntoResponse,
};
use futures::{SinkExt, StreamExt};
use serde::Deserialize;
use sqlx::PgPool;
use std::sync::Arc;
use uuid::Uuid;

use super::events::{KdsClientEvent, KdsServerEvent};
use super::kds_hub::KdsHub;
use crate::error::AppError;
use crate::middleware::auth::verify_jwt;
use crate::models::kds_view::KdsUpdateOrderStatusRequest;

/// Query parameters for WebSocket connection
#[derive(Debug, Deserialize)]
pub struct WsQuery {
    /// JWT token for authentication
    pub token: String,
}

/// WebSocket application state
#[derive(Clone)]
pub struct WsState {
    pub pool: PgPool,
    pub kds_hub: Arc<KdsHub>,
    pub jwt_secret: String,
}

/// WebSocket upgrade handler for KDS
pub async fn kds_websocket_handler(
    ws: WebSocketUpgrade,
    Path(unit_id): Path<Uuid>,
    Query(query): Query<WsQuery>,
    State(state): State<WsState>,
) -> Result<impl IntoResponse, AppError> {
    // Verify JWT token
    let claims = verify_jwt(&query.token, &state.jwt_secret)
        .map_err(|_| AppError::Unauthorized("Invalid token".to_string()))?;

    let tenant_id = claims
        .tenant_id
        .ok_or_else(|| AppError::Unauthorized("Token missing tenant_id".to_string()))?;

    let user_id = claims.sub;

    // Validate user has access to this unit
    let unit_exists = sqlx::query_scalar::<_, bool>(
        "SELECT EXISTS(SELECT 1 FROM units WHERE id = $1 AND tenant_id = $2)",
    )
    .bind(unit_id)
    .bind(tenant_id)
    .fetch_one(&state.pool)
    .await
    .map_err(|_| AppError::Internal("Database error".to_string()))?;

    if !unit_exists {
        return Err(AppError::NotFound("Unit not found".to_string()));
    }

    tracing::info!(
        user_id = %user_id,
        unit_id = %unit_id,
        tenant_id = %tenant_id,
        "WebSocket connection request"
    );

    // Upgrade to WebSocket
    Ok(ws.on_upgrade(move |socket| {
        handle_kds_socket(socket, unit_id, tenant_id, user_id, state)
    }))
}

/// Handle a KDS WebSocket connection
async fn handle_kds_socket(
    socket: WebSocket,
    unit_id: Uuid,
    tenant_id: Uuid,
    user_id: Uuid,
    state: WsState,
) {
    let client_id = Uuid::new_v4();

    // Split socket into sender and receiver
    let (mut sender, mut receiver) = socket.split();

    // Register client with hub
    let mut hub_rx = state
        .kds_hub
        .register_client(client_id, unit_id, tenant_id)
        .await;

    // Send connected event
    let connected_event = KdsServerEvent::Connected {
        unit_id,
        message: "Connected to KDS".to_string(),
    };
    if let Ok(json) = connected_event.to_json() {
        let _ = sender.send(Message::Text(json.into())).await;
    }

    // Spawn task to forward hub events to client
    let mut send_task = tokio::spawn(async move {
        while let Ok(event) = hub_rx.recv().await {
            if let Ok(json) = event.to_json() {
                if sender.send(Message::Text(json.into())).await.is_err() {
                    break;
                }
            }
        }
    });

    // Clone state for receive task
    let pool = state.pool.clone();
    let kds_hub = state.kds_hub.clone();

    // Process incoming messages
    let mut recv_task = tokio::spawn(async move {
        while let Some(result) = receiver.next().await {
            match result {
                Ok(Message::Text(text)) => {
                    if let Err(e) = process_client_message(
                        &text,
                        unit_id,
                        tenant_id,
                        &pool,
                        &kds_hub,
                    )
                    .await
                    {
                        tracing::warn!(error = %e, "Error processing client message");
                    }
                }
                Ok(Message::Ping(data)) => {
                    // Pong is handled automatically by axum
                    tracing::trace!("Received ping");
                }
                Ok(Message::Close(_)) => {
                    tracing::info!(client_id = %client_id, "Client closed connection");
                    break;
                }
                Err(e) => {
                    tracing::warn!(error = %e, "WebSocket error");
                    break;
                }
                _ => {}
            }
        }
    });

    // Wait for either task to complete
    tokio::select! {
        _ = &mut send_task => {
            recv_task.abort();
        }
        _ = &mut recv_task => {
            send_task.abort();
        }
    }

    // Unregister client
    state.kds_hub.unregister_client(client_id, unit_id).await;

    tracing::info!(
        client_id = %client_id,
        unit_id = %unit_id,
        "WebSocket connection closed"
    );
}

/// Process a client message
async fn process_client_message(
    text: &str,
    unit_id: Uuid,
    tenant_id: Uuid,
    pool: &PgPool,
    kds_hub: &KdsHub,
) -> Result<(), AppError> {
    let event = KdsClientEvent::from_json(text)
        .map_err(|e| AppError::Validation(format!("Invalid message: {}", e)))?;

    match event {
        KdsClientEvent::Ping { timestamp } => {
            // Respond with pong (broadcast to trigger send)
            let pong = KdsServerEvent::Pong { timestamp };
            kds_hub.broadcast(unit_id, pong).await;
        }

        KdsClientEvent::OrderStartPrep { order_id } => {
            let request = KdsUpdateOrderStatusRequest {
                status: "preparing".to_string(),
                reason: None,
            };
            let result =
                crate::services::kds_service::update_order_status_kds(pool, order_id, tenant_id, &request)
                    .await;

            match result {
                Ok(new_status) => {
                    kds_hub
                        .broadcast_order_status_changed(
                            unit_id,
                            order_id,
                            "confirmed".to_string(),
                            new_status,
                        )
                        .await;
                }
                Err(e) => {
                    tracing::warn!(error = %e, order_id = %order_id, "Failed to start prep");
                }
            }
        }

        KdsClientEvent::OrderMarkReady { order_id } => {
            let request = KdsUpdateOrderStatusRequest {
                status: "ready".to_string(),
                reason: None,
            };
            let result =
                crate::services::kds_service::update_order_status_kds(pool, order_id, tenant_id, &request)
                    .await;

            match result {
                Ok(new_status) => {
                    kds_hub
                        .broadcast_order_status_changed(
                            unit_id,
                            order_id,
                            "preparing".to_string(),
                            new_status,
                        )
                        .await;
                }
                Err(e) => {
                    tracing::warn!(error = %e, order_id = %order_id, "Failed to mark ready");
                }
            }
        }

        KdsClientEvent::OrderBackToPrep { order_id, reason } => {
            let request = KdsUpdateOrderStatusRequest {
                status: "preparing".to_string(),
                reason,
            };
            let result =
                crate::services::kds_service::update_order_status_kds(pool, order_id, tenant_id, &request)
                    .await;

            match result {
                Ok(new_status) => {
                    kds_hub
                        .broadcast_order_status_changed(
                            unit_id,
                            order_id,
                            "ready".to_string(),
                            new_status,
                        )
                        .await;
                }
                Err(e) => {
                    tracing::warn!(error = %e, order_id = %order_id, "Failed to revert to prep");
                }
            }
        }

        KdsClientEvent::OrderDelivered { order_id } => {
            let request = KdsUpdateOrderStatusRequest {
                status: "delivered".to_string(),
                reason: None,
            };
            let result =
                crate::services::kds_service::update_order_status_kds(pool, order_id, tenant_id, &request)
                    .await;

            match result {
                Ok(new_status) => {
                    kds_hub
                        .broadcast_order_status_changed(
                            unit_id,
                            order_id,
                            "ready".to_string(),
                            new_status,
                        )
                        .await;
                }
                Err(e) => {
                    tracing::warn!(error = %e, order_id = %order_id, "Failed to mark delivered");
                }
            }
        }

        KdsClientEvent::ItemMarkReady { item_id } => {
            let request = crate::models::kds_view::KdsUpdateItemStatusRequest {
                status: "ready".to_string(),
            };
            let result =
                crate::services::kds_service::update_item_status_kds(pool, item_id, tenant_id, &request)
                    .await;

            match result {
                Ok(order_id) => {
                    kds_hub
                        .broadcast_item_status_changed(
                            unit_id,
                            order_id,
                            item_id,
                            "ready".to_string(),
                        )
                        .await;
                }
                Err(e) => {
                    tracing::warn!(error = %e, item_id = %item_id, "Failed to mark item ready");
                }
            }
        }
    }

    Ok(())
}

/// Create WebSocket routes
pub fn ws_routes(state: WsState) -> axum::Router {
    use axum::routing::get;

    axum::Router::new()
        .route("/kds/{unit_id}", get(kds_websocket_handler))
        .with_state(state)
}
