//! WebSocket Handler
//!
//! Handles WebSocket connections for KDS (Kitchen Display System).
//!
//! TODO: Implement WebSocket handler for Dioxus Fullstack.
//! The current implementation was designed for standalone Axum and needs
//! to be adapted for Dioxus's integrated server.
//!
//! Options for Dioxus WebSocket:
//! 1. Use Dioxus's built-in server extension capabilities
//! 2. Use tokio-tungstenite directly with custom route
//! 3. Integrate with axum routes via Dioxus config

use sqlx::PgPool;
use std::sync::Arc;
use uuid::Uuid;

use super::events::{KdsClientEvent, KdsServerEvent};
use super::kds_hub::KdsHub;
use crate::server::error::AppError;
use crate::server::middleware::auth::verify_jwt;
use crate::server::models::kds_view::{KdsUpdateOrderStatusRequest, KdsUpdateItemStatusRequest};

/// WebSocket application state
#[derive(Clone)]
pub struct WsState {
    pub pool: PgPool,
    pub kds_hub: Arc<KdsHub>,
    pub jwt_secret: String,
}

impl WsState {
    pub fn new(pool: PgPool, jwt_secret: String) -> Self {
        Self {
            pool,
            kds_hub: Arc::new(KdsHub::new()),
            jwt_secret,
        }
    }
}

/// Process a client message (can be called from WebSocket handler)
pub async fn process_client_message(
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
            let pong = KdsServerEvent::Pong { timestamp };
            kds_hub.broadcast(unit_id, pong).await;
        }

        KdsClientEvent::OrderStartPrep { order_id } => {
            let request = KdsUpdateOrderStatusRequest {
                status: "preparing".to_string(),
                reason: None,
            };
            let result = crate::server::services::kds_service::update_order_status_kds(
                pool, order_id, tenant_id, &request, Some(kds_hub),
            ).await;

            if let Err(e) = result {
                tracing::warn!(error = %e, order_id = %order_id, "Failed to start prep");
            }
        }

        KdsClientEvent::OrderMarkReady { order_id } => {
            let request = KdsUpdateOrderStatusRequest {
                status: "ready".to_string(),
                reason: None,
            };
            let result = crate::server::services::kds_service::update_order_status_kds(
                pool, order_id, tenant_id, &request, Some(kds_hub),
            ).await;

            if let Err(e) = result {
                tracing::warn!(error = %e, order_id = %order_id, "Failed to mark ready");
            }
        }

        KdsClientEvent::OrderBackToPrep { order_id, reason } => {
            let request = KdsUpdateOrderStatusRequest {
                status: "preparing".to_string(),
                reason,
            };
            let result = crate::server::services::kds_service::update_order_status_kds(
                pool, order_id, tenant_id, &request, Some(kds_hub),
            ).await;

            if let Err(e) = result {
                tracing::warn!(error = %e, order_id = %order_id, "Failed to revert to prep");
            }
        }

        KdsClientEvent::OrderDelivered { order_id } => {
            let request = KdsUpdateOrderStatusRequest {
                status: "delivered".to_string(),
                reason: None,
            };
            let result = crate::server::services::kds_service::update_order_status_kds(
                pool, order_id, tenant_id, &request, Some(kds_hub),
            ).await;

            if let Err(e) = result {
                tracing::warn!(error = %e, order_id = %order_id, "Failed to mark delivered");
            }
        }

        KdsClientEvent::ItemMarkReady { item_id } => {
            let request = KdsUpdateItemStatusRequest {
                status: "ready".to_string(),
            };
            let result = crate::server::services::kds_service::update_item_status_kds(
                pool, item_id, tenant_id, &request, Some(kds_hub),
            ).await;

            if let Err(e) = result {
                tracing::warn!(error = %e, item_id = %item_id, "Failed to mark item ready");
            }
        }
    }

    Ok(())
}

/// Validate WebSocket connection request
pub async fn validate_ws_connection(
    token: &str,
    unit_id: Uuid,
    pool: &PgPool,
    jwt_secret: &str,
) -> Result<(Uuid, Uuid), AppError> {
    // Verify JWT token
    let claims = verify_jwt(token, jwt_secret)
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
    .fetch_one(pool)
    .await
    .map_err(|_| AppError::Internal("Database error".to_string()))?;

    if !unit_exists {
        return Err(AppError::NotFound("Unit not found".to_string()));
    }

    Ok((tenant_id, user_id))
}
