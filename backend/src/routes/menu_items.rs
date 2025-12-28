//! Menu Item Routes
//!
//! Routes for menu item management.

use axum::{
    Router,
    routing::{delete, get, patch, post, put},
};

use crate::controllers::menu_item_controller;
use crate::routes::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        // Stats (before :id to avoid conflict)
        .route("/stats", get(menu_item_controller::get_menu_item_stats))
        // Reorder (before :id to avoid conflict)
        .route("/reorder", post(menu_item_controller::reorder_menu_items))
        // Featured items
        .route("/featured", get(menu_item_controller::list_featured_items))
        // Search
        .route("/search", get(menu_item_controller::search_menu_items))
        // CRUD
        .route("/", get(menu_item_controller::list_menu_items))
        .route("/", post(menu_item_controller::create_menu_item))
        .route("/{id}", get(menu_item_controller::get_menu_item))
        .route("/{id}", put(menu_item_controller::update_menu_item))
        .route("/{id}", delete(menu_item_controller::delete_menu_item))
        // Status updates
        .route(
            "/{id}/availability",
            patch(menu_item_controller::set_availability),
        )
        .route("/{id}/featured", patch(menu_item_controller::set_featured))
        .route(
            "/{id}/promotional-price",
            patch(menu_item_controller::set_promotional_price),
        )
}

/// Routes for menu items under categories
pub fn category_items_routes() -> Router<AppState> {
    Router::new().route("/items", get(menu_item_controller::list_items_by_category))
}
