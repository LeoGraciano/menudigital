//! Order Controller
//!
//! HTTP handlers for order operations.

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
};
use serde_json::json;
use uuid::Uuid;

use crate::error::AppResult;
use crate::middleware::auth::AuthUser;
use crate::models::{
    CancelOrderRequest, CreateOrderRequest, OrderFilter, UpdateOrderItemRequest,
    UpdateOrderStatusRequest,
};
use crate::routes::AppState;
use crate::services::order_service::OrderService;

/// Create order in a tab
pub async fn create_order(
    State(state): State<AppState>,
    Path(tab_id): Path<Uuid>,
    auth: AuthUser,
    Json(req): Json<CreateOrderRequest>,
) -> AppResult<impl IntoResponse> {
    auth.require_staff()?;
    let tenant_id = auth.require_tenant_id()?;

    let result =
        OrderService::create_order(&state.pool, tab_id, tenant_id, auth.user_id, req).await?;

    Ok((
        StatusCode::CREATED,
        Json(json!({
            "message": "Order created successfully",
            "order": result.order,
            "items": result.items
        })),
    ))
}

/// Get order by ID
pub async fn get_order(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    auth: AuthUser,
) -> AppResult<impl IntoResponse> {
    auth.require_staff()?;
    let tenant_id = auth.require_tenant_id()?;

    let result = OrderService::get_order(&state.pool, id, tenant_id).await?;

    Ok((
        StatusCode::OK,
        Json(json!({
            "order": result.order,
            "items": result.items
        })),
    ))
}

/// List orders by tab
pub async fn list_by_tab(
    State(state): State<AppState>,
    Path(tab_id): Path<Uuid>,
    auth: AuthUser,
    Query(filter): Query<OrderFilter>,
) -> AppResult<impl IntoResponse> {
    auth.require_staff()?;
    let tenant_id = auth.require_tenant_id()?;

    let result = OrderService::list_by_tab(&state.pool, tab_id, tenant_id, filter).await?;

    Ok((
        StatusCode::OK,
        Json(json!({
            "orders": result.orders,
            "pagination": result.pagination
        })),
    ))
}

/// Update order status
pub async fn update_status(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    auth: AuthUser,
    Json(req): Json<UpdateOrderStatusRequest>,
) -> AppResult<impl IntoResponse> {
    auth.require_staff()?;
    let tenant_id = auth.require_tenant_id()?;

    let order = OrderService::update_status(&state.pool, id, tenant_id, &auth.role, req).await?;

    Ok((
        StatusCode::OK,
        Json(json!({
            "message": "Order status updated",
            "order": order
        })),
    ))
}

/// Cancel order
pub async fn cancel_order(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    auth: AuthUser,
    Json(req): Json<CancelOrderRequest>,
) -> AppResult<impl IntoResponse> {
    auth.require_manager()?;
    let tenant_id = auth.require_tenant_id()?;

    let order = OrderService::cancel_order(&state.pool, id, tenant_id, &auth.role, req).await?;

    Ok((
        StatusCode::OK,
        Json(json!({
            "message": "Order cancelled",
            "order": order
        })),
    ))
}

/// Update order item
pub async fn update_item(
    State(state): State<AppState>,
    Path((order_id, item_id)): Path<(Uuid, Uuid)>,
    auth: AuthUser,
    Json(req): Json<UpdateOrderItemRequest>,
) -> AppResult<impl IntoResponse> {
    auth.require_staff()?;
    let tenant_id = auth.require_tenant_id()?;

    let item = OrderService::update_item(&state.pool, order_id, item_id, tenant_id, req).await?;

    Ok((
        StatusCode::OK,
        Json(json!({
            "message": "Order item updated",
            "item": item
        })),
    ))
}

/// Cancel order item
pub async fn cancel_item(
    State(state): State<AppState>,
    Path((order_id, item_id)): Path<(Uuid, Uuid)>,
    auth: AuthUser,
) -> AppResult<impl IntoResponse> {
    auth.require_manager()?;
    let tenant_id = auth.require_tenant_id()?;

    let item =
        OrderService::cancel_item(&state.pool, order_id, item_id, tenant_id, &auth.role).await?;

    Ok((
        StatusCode::OK,
        Json(json!({
            "message": "Order item cancelled",
            "item": item
        })),
    ))
}
