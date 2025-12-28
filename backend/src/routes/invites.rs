use axum::{
    routing::{delete, get, post},
    Router,
};

use super::AppState;
use crate::controllers::invite_controller;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", post(invite_controller::create_invite))
        .route("/", get(invite_controller::list_invites))
        .route("/pending", get(invite_controller::list_pending_invites))
        .route("/{id}", get(invite_controller::get_invite))
        .route("/{id}", delete(invite_controller::cancel_invite))
        .route("/{id}/resend", post(invite_controller::resend_invite))
}

/// Public routes (no auth required)
pub fn public_routes() -> Router<AppState> {
    Router::new().route(
        "/by-token/{token}",
        get(invite_controller::get_invite_by_token),
    )
}
