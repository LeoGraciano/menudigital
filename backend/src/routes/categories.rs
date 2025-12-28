//! Category Routes
//!
//! Routes for category management.

use axum::{
    Router,
    routing::{delete, get, patch, post, put},
};

use crate::controllers::category_controller;
use crate::routes::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        // Stats (before :id to avoid conflict)
        .route("/stats", get(category_controller::get_category_stats))
        // Reorder (before :id to avoid conflict)
        .route("/reorder", post(category_controller::reorder_categories))
        // CRUD
        .route("/", get(category_controller::list_categories))
        .route("/", post(category_controller::create_category))
        .route("/{id}", get(category_controller::get_category))
        .route("/{id}", put(category_controller::update_category))
        .route("/{id}", delete(category_controller::delete_category))
        // Subcategories
        .route(
            "/{id}/subcategories",
            get(category_controller::get_subcategories),
        )
        // Status
        .route(
            "/{id}/activate",
            patch(category_controller::activate_category),
        )
        .route(
            "/{id}/deactivate",
            patch(category_controller::deactivate_category),
        )
}
