//! REST Orders Endpoints — `/api/orders/*`

use axum::{
    Json, Router,
    extract::{Path, Query},
    http::HeaderMap,
    routing::{get, patch},
};
use serde::Deserialize;
use std::str::FromStr;
use uuid::Uuid;

use crate::{
    db::get_pool,
    middleware::auth::extract_auth_from_bearer,
    models::{
        OrderFilter,
        order::Order,
        order_item::OrderItemWithMenuItem,
        OrderListItem,
    },
    repositories::{
        order_item_repository::OrderItemRepository,
        order_repository::OrderRepository,
        tab_repository::TabRepository,
        table_repository,
    },
    shared::models::order::{
        OrderDestination, OrderItemResponse, OrderResponse, OrderStatus, UpdateOrderStatusRequest,
    },
};

use super::ApiError;

// ============================================================================
// Query params
// ============================================================================

#[derive(Deserialize)]
pub struct ListOrdersParams {
    pub unit_id: String,
}

// ============================================================================
// Router
// ============================================================================

pub fn router() -> Router {
    Router::new()
        .route("/", get(list_orders))
        .route("/{id}", get(get_order))
        .route("/{id}/status", patch(update_status))
}

// ============================================================================
// Shared helpers
// ============================================================================

fn map_items(items: Vec<OrderItemWithMenuItem>) -> Vec<OrderItemResponse> {
    items
        .into_iter()
        .map(|item| OrderItemResponse {
            id: item.id.to_string(),
            menu_item_id: item.menu_item_id.to_string(),
            menu_item_name: if item.menu_item_name.is_empty() {
                "Item".to_string()
            } else {
                item.menu_item_name
            },
            quantity: item.quantity,
            unit_price: item.unit_price,
            total_price: item.total_price,
            notes: item.notes,
            status: OrderStatus::from_str(&item.status).unwrap_or(OrderStatus::Pending),
            destination: OrderDestination::from_str(&item.destination).unwrap_or_default(),
        })
        .collect()
}

fn calc_destination(items: &[OrderItemResponse]) -> OrderDestination {
    let has_kitchen = items.iter().any(|i| {
        i.destination == OrderDestination::Kitchen || i.destination == OrderDestination::Both
    });
    let has_bar = items.iter().any(|i| {
        i.destination == OrderDestination::Bar || i.destination == OrderDestination::Both
    });
    match (has_kitchen, has_bar) {
        (true, true) => OrderDestination::Both,
        (false, true) => OrderDestination::Bar,
        _ => OrderDestination::Kitchen,
    }
}

async fn resolve_table_info(
    pool: &sqlx::PgPool,
    tab_id: Option<Uuid>,
) -> (Option<i32>, Option<String>) {
    let Some(tid) = tab_id else { return (None, None) };
    if let Ok(Some(tab)) = TabRepository::find_by_id(pool, tid).await {
        if let Some(table_id) = tab.current_table_id {
            if let Ok(Some(table)) = table_repository::find_by_id(pool, table_id).await {
                let name = table.display_name.clone().unwrap_or_else(|| table.get_display_name());
                return (table.number.parse().ok(), Some(name));
            }
        }
    }
    (None, None)
}

fn list_item_to_response(
    item: &OrderListItem,
    item_responses: Vec<OrderItemResponse>,
    table_number: Option<i32>,
    table_name: Option<String>,
) -> OrderResponse {
    let destination = calc_destination(&item_responses);
    OrderResponse {
        id: item.id.to_string(),
        tab_id: item.tab_id.map(|id| id.to_string()).unwrap_or_default(),
        order_number: item.order_number,
        status: OrderStatus::from_str(&item.status).unwrap_or(OrderStatus::Pending),
        destination,
        items: item_responses,
        notes: item.notes.clone(),
        subtotal: item.subtotal,
        created_at: item.created_at.map(|dt| dt.to_rfc3339()).unwrap_or_default(),
        updated_at: item
            .updated_at
            .map(|dt| dt.to_rfc3339())
            .unwrap_or_else(|| item.created_at.map(|dt| dt.to_rfc3339()).unwrap_or_default()),
        table_number,
        table_name,
        customer_name: item.customer_name.clone(),
    }
}

fn order_to_response(
    order: &Order,
    item_responses: Vec<OrderItemResponse>,
    table_number: Option<i32>,
    table_name: Option<String>,
) -> OrderResponse {
    let destination = calc_destination(&item_responses);
    OrderResponse {
        id: order.id.to_string(),
        tab_id: order.tab_id.map(|id| id.to_string()).unwrap_or_default(),
        order_number: order.order_number,
        status: OrderStatus::from_str(&order.status).unwrap_or(OrderStatus::Pending),
        destination,
        items: item_responses,
        notes: order.notes.clone(),
        subtotal: order.subtotal,
        created_at: order.created_at.map(|dt| dt.to_rfc3339()).unwrap_or_default(),
        updated_at: order
            .updated_at
            .map(|dt| dt.to_rfc3339())
            .unwrap_or_else(|| order.created_at.map(|dt| dt.to_rfc3339()).unwrap_or_default()),
        table_number,
        table_name,
        customer_name: order.customer_name.clone(),
    }
}

// ============================================================================
// Handlers
// ============================================================================

async fn list_orders(
    headers: HeaderMap,
    Query(params): Query<ListOrdersParams>,
) -> Result<Json<Vec<OrderResponse>>, ApiError> {
    let auth = extract_auth_from_bearer(
        headers.get("authorization").and_then(|v| v.to_str().ok()),
    )
    .await
    .map_err(ApiError::from)?;

    let unit_uuid = Uuid::parse_str(&params.unit_id)
        .map_err(|_| ApiError::bad_request("unit_id inválido"))?;

    let tenant_id = auth.require_tenant().map_err(ApiError::from)?;

    let pool = get_pool().map_err(|e| ApiError::internal(e.to_string()))?;

    let mut all_responses = Vec::new();

    for status in ["pending", "confirmed", "preparing", "ready"] {
        let filter = OrderFilter { status: Some(status.to_string()), ..Default::default() };
        let orders = OrderRepository::list_by_unit(pool, unit_uuid, tenant_id, &filter)
            .await
            .map_err(|e| ApiError::internal(e.to_string()))?;

        for order in orders {
            let items = OrderItemRepository::find_by_order_with_menu_item(pool, order.id)
                .await
                .map_err(|e| ApiError::internal(e.to_string()))?;

            let item_responses = map_items(items);
            let (table_number, table_name) = resolve_table_info(pool, order.tab_id).await;

            all_responses.push(list_item_to_response(
                &order,
                item_responses,
                table_number,
                table_name,
            ));
        }
    }

    Ok(Json(all_responses))
}

async fn get_order(
    headers: HeaderMap,
    Path(id): Path<Uuid>,
) -> Result<Json<OrderResponse>, ApiError> {
    let auth = extract_auth_from_bearer(
        headers.get("authorization").and_then(|v| v.to_str().ok()),
    )
    .await
    .map_err(ApiError::from)?;

    let tenant_id = auth.require_tenant().map_err(ApiError::from)?;

    let pool = get_pool().map_err(|e| ApiError::internal(e.to_string()))?;

    let order = OrderRepository::find_by_id(pool, id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .ok_or_else(|| ApiError::not_found("Pedido não encontrado"))?;

    if order.tenant_id != tenant_id {
        return Err(ApiError::not_found("Pedido não encontrado"));
    }

    let items = OrderItemRepository::find_by_order_with_menu_item(pool, order.id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    let item_responses = map_items(items);
    let (table_number, table_name) = resolve_table_info(pool, order.tab_id).await;

    Ok(Json(order_to_response(&order, item_responses, table_number, table_name)))
}

async fn update_status(
    headers: HeaderMap,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateOrderStatusRequest>,
) -> Result<Json<OrderResponse>, ApiError> {
    let auth = extract_auth_from_bearer(
        headers.get("authorization").and_then(|v| v.to_str().ok()),
    )
    .await
    .map_err(ApiError::from)?;

    let tenant_id = auth.require_tenant().map_err(ApiError::from)?;

    let pool = get_pool().map_err(|e| ApiError::internal(e.to_string()))?;

    let current = OrderRepository::find_by_id(pool, id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?
        .ok_or_else(|| ApiError::not_found("Pedido não encontrado"))?;

    if current.tenant_id != tenant_id {
        return Err(ApiError::not_found("Pedido não encontrado"));
    }

    let current_status = OrderStatus::from_str(&current.status).unwrap_or(OrderStatus::Pending);
    if !current_status.can_transition_to(body.status) {
        return Err(ApiError::bad_request(format!(
            "Transição de status inválida: {} -> {}",
            current_status.as_str(),
            body.status.as_str()
        )));
    }

    let order = OrderRepository::update_status(pool, id, body.status.as_str())
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    let items = OrderItemRepository::find_by_order_with_menu_item(pool, order.id)
        .await
        .map_err(|e| ApiError::internal(e.to_string()))?;

    let item_responses = map_items(items);
    let (table_number, table_name) = resolve_table_info(pool, order.tab_id).await;

    Ok(Json(order_to_response(&order, item_responses, table_number, table_name)))
}
