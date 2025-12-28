use axum::{routing::get, Router};

use super::AppState;
use crate::controllers::health_controller;

pub fn routes() -> Router<AppState> {
    Router::new().route("/health", get(health_controller::check))
}
