//! User Routes
//!
//! Routes for user management within tenants.
//! Includes self-service routes and admin routes.
//! Note: User creation is done via invites (see invites.rs)

use axum::{
    routing::{get, patch, put},
    Router,
};

use crate::controllers::user_controller;
use crate::routes::AppState;

/// Routes for user management
/// Base path: /api/v1/users
pub fn routes() -> Router<AppState> {
    Router::new()
        // Self-service routes
        .route("/me", get(user_controller::get_me))
        .route("/me/password", put(user_controller::change_password))
        // Admin routes
        .route("/", get(user_controller::list_users))
        .route(
            "/stats/active-count",
            get(user_controller::get_active_user_count),
        )
        .route("/{id}", get(user_controller::get_user))
        .route("/{id}", put(user_controller::update_user))
        .route("/{id}/role", patch(user_controller::update_user_role))
        .route("/{id}/personas", put(user_controller::update_user_personas))
        .route("/{id}/status", patch(user_controller::update_user_status))
        .route("/{id}/password", put(user_controller::reset_user_password))
}
