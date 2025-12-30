//! Order Routes
//!
//! Route definitions for order endpoints.

use axum::{
    Router,
    routing::{delete, get, patch, post},
};

use crate::controllers::order_controller;
use crate::routes::AppState;

/// Routes nested under /tabs/{tab_id}/orders
pub fn tab_nested_routes() -> Router<AppState> {
    Router::new()
        .route("/", post(order_controller::create_order))
        .route("/", get(order_controller::list_by_tab))
}

/// Standalone order routes under /orders
pub fn order_routes() -> Router<AppState> {
    Router::new()
        .route("/{id}", get(order_controller::get_order))
        .route("/{id}/status", patch(order_controller::update_status))
        .route("/{id}", delete(order_controller::cancel_order))
        .route(
            "/{order_id}/items/{item_id}",
            patch(order_controller::update_item),
        )
        .route(
            "/{order_id}/items/{item_id}",
            delete(order_controller::cancel_item),
        )
}
