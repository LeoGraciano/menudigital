//! Tab Routes
//!
//! Routes for tab (comanda) operations.
//!
//! Route Groups:
//! - Session nested: /sessions/:session_id/tabs
//! - Unit nested: /units/:unit_id/tabs
//! - Standalone: /tabs/:id

use axum::{
    Router,
    routing::{get, patch, post},
};

use crate::controllers::tab_controller;
use crate::routes::AppState;

/// Routes nested under sessions: /sessions/:session_id/tabs
pub fn session_nested_routes() -> Router<AppState> {
    Router::new()
        .route("/", post(tab_controller::create_in_session))
        .route("/", get(tab_controller::list_by_session))
}

/// Routes nested under units: /units/:unit_id/tabs
pub fn unit_nested_routes() -> Router<AppState> {
    Router::new()
        .route("/", post(tab_controller::create_standalone))
        .route("/", get(tab_controller::list_by_unit))
        .route("/open", get(tab_controller::list_open))
}

/// Standalone tab routes: /tabs/:id
pub fn tab_routes() -> Router<AppState> {
    Router::new()
        .route("/{id}", get(tab_controller::get_by_id))
        .route("/{id}/status", patch(tab_controller::update_status))
        .route("/{id}/close", patch(tab_controller::close_paid))
        .route("/{id}/close-unpaid", post(tab_controller::close_unpaid))
        .route("/{id}/location", patch(tab_controller::update_location))
        .route("/{id}/fees", patch(tab_controller::update_fees))
        .route("/{id}/split", post(tab_controller::split))
        .route("/{id}/merge", post(tab_controller::merge))
        .route("/{id}/transfer-items", post(tab_controller::transfer_items))
        .route("/{id}/split-item", post(tab_controller::split_item))
}
