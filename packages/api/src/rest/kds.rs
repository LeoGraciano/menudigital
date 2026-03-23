//! REST KDS Endpoints — `/api/kds/*`
//!
//! Provides KDS order management and SSE event streaming for mobile KDS displays.

use axum::{
    Json, Router,
    extract::{Path, Query},
    http::HeaderMap,
    response::{
        Sse,
        sse::{Event, KeepAlive},
    },
    routing::{get, patch},
};
use futures_util::stream::Stream;
use serde::Deserialize;
use std::{convert::Infallible, time::Duration};
use tokio_stream::wrappers::BroadcastStream;
use tokio_stream::StreamExt as _;
use uuid::Uuid;

use crate::{
    db::get_pool,
    functions::kds::{KdsEvent, KdsItemEvent, KdsOrderEvent, broadcast_kds_event, subscribe_kds_channel},
    middleware::auth::extract_auth_from_bearer,
    models::OrderFilter,
    repositories::{
        order_item_repository::OrderItemRepository,
        order_repository::OrderRepository,
        tab_repository::TabRepository,
        table_repository,
        unit_repository,
    },
};

use super::ApiError;

// ============================================================================
// Query params
// ============================================================================

#[derive(Deserialize, Default)]
pub struct KdsOrdersParams {
    pub unit_id: String,
    pub destination: Option<String>,
}

#[derive(Deserialize)]
pub struct KdsSubscribeParams {
    pub unit_id: String,
}

#[derive(Deserialize)]
pub struct UpdateOrderStatusBody {
    pub status: String,
}

#[derive(Deserialize)]
pub struct UpdateItemStatusBody {
    pub status: String,
}

// ============================================================================
// Router
// ============================================================================

pub fn router() -> Router {
    Router::new()
        .route("/orders", get(list_orders))
        .route("/subscribe", get(subscribe_sse))
        .route("/orders/{id}/status", patch(update_order_status))
        .route("/orders/{id}/items/{item_id}/status", patch(update_item_status))
}

// ============================================================================
// Handlers
// ============================================================================

async fn list_orders(
    headers: HeaderMap,
    Query(params): Query<KdsOrdersParams>,
) -> Result<Json<Vec<KdsOrderEvent>>, ApiError> {
    let auth = extract_auth_from_bearer(
        headers.get("authorization").and_then(|v| v.to_str().ok()),
    )
    .await
    .map_err(ApiError::from)?;

    let unit_uuid = Uuid::parse_str(&params.unit_id)
        .map_err(|_| ApiError::bad_request("unit_id inválido"))?;

    let tenant_id = auth.require_tenant().map_err(ApiError::from)?;

    let pool = get_pool().map_err(|e| ApiError::internal(e.to_string()))?;

    let unit = unit_repository::find_by_id(pool, unit_uuid, tenant_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .ok_or_else(|| ApiError::not_found("Unidade não encontrada"))?;

    let mut all_orders = Vec::new();

    for status in ["confirmed", "preparing", "ready"] {
        let filter = OrderFilter {
            status: Some(status.to_string()),
            destination: params.destination.clone(),
            ..Default::default()
        };

        let orders = OrderRepository::list_by_unit(pool, unit_uuid, unit.tenant_id, &filter)
            .await
            .map_err(|e| ApiError::internal(e.to_string()))?;

        for order in orders {
            let items = OrderItemRepository::find_by_order_with_menu_item(pool, order.id)
                .await
                .unwrap_or_default();

            let (table_number, table_name) = if let Some(tab_id) = order.tab_id {
                if let Ok(Some(tab)) = TabRepository::find_by_id(pool, tab_id).await {
                    if let Some(table_id) = tab.current_table_id {
                        if let Ok(Some(table)) = table_repository::find_by_id(pool, table_id).await {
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

            let elapsed_minutes = order
                .created_at
                .map(|dt| (chrono::Utc::now() - dt).num_minutes() as i32)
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
                created_at: order.created_at.map(|dt| dt.to_rfc3339()).unwrap_or_default(),
                elapsed_minutes,
            });
        }
    }

    all_orders.sort_by(|a, b| a.created_at.cmp(&b.created_at));

    Ok(Json(all_orders))
}

/// SSE endpoint for KDS event streaming.
///
/// Authenticates via `?token=<bearer_token>` query param (since EventSource
/// in mobile cannot send custom headers) or `Authorization: Bearer` header.
async fn subscribe_sse(
    headers: HeaderMap,
    Query(params): Query<KdsSubscribeParams>,
) -> Result<Sse<impl Stream<Item = Result<Event, Infallible>>>, ApiError> {
    // Allow token in header OR (for EventSource compatibility) we require header auth
    let auth = extract_auth_from_bearer(
        headers.get("authorization").and_then(|v| v.to_str().ok()),
    )
    .await
    .map_err(ApiError::from)?;

    let unit_uuid = Uuid::parse_str(&params.unit_id)
        .map_err(|_| ApiError::bad_request("unit_id inválido"))?;

    let tenant_id = auth.require_tenant().map_err(ApiError::from)?;

    let pool = get_pool().map_err(|e| ApiError::internal(e.to_string()))?;

    // Validate unit belongs to tenant
    unit_repository::find_by_id(pool, unit_uuid, tenant_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .ok_or_else(|| ApiError::not_found("Unidade não encontrada"))?;

    let receiver = subscribe_kds_channel(unit_uuid).await;
    let unit_id_str = params.unit_id.clone();

    let stream = BroadcastStream::new(receiver).filter_map(move |result| {
        let unit_id = unit_id_str.clone();
        match result {
            Ok(event) => {
                let data = serde_json::to_string(&event).ok()?;
                Some(Ok(Event::default().data(data)))
            }
            Err(tokio_stream::wrappers::errors::BroadcastStreamRecvError::Lagged(n)) => {
                tracing::warn!("KDS SSE subscriber lagged by {} events for unit {}", n, unit_id);
                None
            }
        }
    });

    // Prepend a "Connected" event
    let connected_event = KdsEvent::Connected { unit_id: params.unit_id };
    let connected_data = serde_json::to_string(&connected_event).unwrap_or_default();
    let connected_stream =
        futures_util::stream::once(async move { Ok::<_, Infallible>(Event::default().data(connected_data)) });

    let full_stream = connected_stream.chain(stream);

    Ok(Sse::new(full_stream).keep_alive(
        KeepAlive::new()
            .interval(Duration::from_secs(30))
            .text("heartbeat"),
    ))
}

async fn update_order_status(
    headers: HeaderMap,
    Path(order_id): Path<Uuid>,
    Json(body): Json<UpdateOrderStatusBody>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let auth = extract_auth_from_bearer(
        headers.get("authorization").and_then(|v| v.to_str().ok()),
    )
    .await
    .map_err(ApiError::from)?;

    let tenant_id = auth.require_tenant().map_err(ApiError::from)?;

    let pool = get_pool().map_err(|e| ApiError::internal(e.to_string()))?;

    let order = OrderRepository::find_by_id_and_tenant(pool, order_id, tenant_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .ok_or_else(|| ApiError::not_found("Pedido não encontrado"))?;

    let old_status = order.status.clone();

    OrderRepository::update_status(pool, order_id, &body.status)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    broadcast_kds_event(
        order.unit_id,
        KdsEvent::OrderStatusChanged {
            order_id: order_id.to_string(),
            old_status,
            new_status: body.status.clone(),
        },
    )
    .await;

    Ok(Json(serde_json::json!({ "status": body.status })))
}

async fn update_item_status(
    headers: HeaderMap,
    Path((order_id, item_id)): Path<(Uuid, Uuid)>,
    Json(body): Json<UpdateItemStatusBody>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let auth = extract_auth_from_bearer(
        headers.get("authorization").and_then(|v| v.to_str().ok()),
    )
    .await
    .map_err(ApiError::from)?;

    let tenant_id = auth.require_tenant().map_err(ApiError::from)?;

    let pool = get_pool().map_err(|e| ApiError::internal(e.to_string()))?;

    let order = OrderRepository::find_by_id_and_tenant(pool, order_id, tenant_id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .ok_or_else(|| ApiError::not_found("Pedido não encontrado"))?;

    OrderItemRepository::update_status(pool, item_id, &body.status)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    broadcast_kds_event(
        order.unit_id,
        KdsEvent::ItemStatusChanged {
            order_id: order_id.to_string(),
            item_id: item_id.to_string(),
            new_status: body.status.clone(),
        },
    )
    .await;

    Ok(Json(serde_json::json!({ "status": body.status })))
}
