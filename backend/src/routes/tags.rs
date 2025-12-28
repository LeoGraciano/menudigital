//! Tag Routes
//!
//! Routes for tag management.

use axum::{
    Router,
    routing::{delete, get, patch, post, put},
};

use crate::controllers::tag_controller;
use crate::routes::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        // CRUD
        .route("/", get(tag_controller::list_tags))
        .route("/", post(tag_controller::create_tag))
        .route("/{id}", get(tag_controller::get_tag))
        .route("/{id}", put(tag_controller::update_tag))
        .route("/{id}", delete(tag_controller::delete_tag))
        // Status
        .route("/{id}/activate", patch(tag_controller::activate_tag))
        .route("/{id}/deactivate", patch(tag_controller::deactivate_tag))
}
