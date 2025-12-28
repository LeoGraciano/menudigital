//! Table Routes
//!
//! Rotas para gerenciamento de mesas.
//!
//! Base: /units/{unit_id}/tables
//!
//! Endpoints:
//! - POST   /                    - Criar mesa
//! - GET    /                    - Listar mesas
//! - GET    /{table_id}          - Buscar mesa
//! - PUT    /{table_id}          - Atualizar mesa
//! - PATCH  /{table_id}/status   - Atualizar status
//! - POST   /{table_id}/activate - Ativar mesa
//! - POST   /{table_id}/deactivate - Desativar mesa
//! - POST   /{table_id}/regenerate-qr - Regenerar QR
//! - DELETE /{table_id}          - Deletar mesa

use axum::{
    routing::{delete, get, patch, post, put},
    Router,
};

use crate::controllers::table_controller;
use crate::routes::AppState;

/// Rotas de mesas (dentro de /units/{unit_id}/tables)
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", post(table_controller::create_table))
        .route("/", get(table_controller::list_tables))
        .route("/{table_id}", get(table_controller::get_table))
        .route("/{table_id}", put(table_controller::update_table))
        .route(
            "/{table_id}/status",
            patch(table_controller::update_table_status),
        )
        .route(
            "/{table_id}/activate",
            post(table_controller::activate_table),
        )
        .route(
            "/{table_id}/deactivate",
            post(table_controller::deactivate_table),
        )
        .route(
            "/{table_id}/regenerate-qr",
            post(table_controller::regenerate_qr_code),
        )
        .route("/{table_id}", delete(table_controller::delete_table))
}
