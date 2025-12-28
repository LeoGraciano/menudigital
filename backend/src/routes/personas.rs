use axum::{
    routing::{delete, get, post, put},
    Router,
};

use super::AppState;
use crate::controllers::persona_controller;

pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", get(persona_controller::list_personas))
        .route("/", post(persona_controller::create_persona))
        .route("/active", get(persona_controller::list_active_personas))
        .route("/{id}", get(persona_controller::get_persona))
        .route("/{id}", put(persona_controller::update_persona))
        .route("/{id}", delete(persona_controller::delete_persona))
}
