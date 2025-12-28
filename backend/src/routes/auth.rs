use axum::{routing::post, Router};

use super::AppState;
use crate::controllers::auth_controller;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/login", post(auth_controller::login))
        .route("/refresh", post(auth_controller::refresh_token))
        .route("/logout", post(auth_controller::logout))
        .route("/accept-invite", post(auth_controller::accept_invite))
}
