//! Table Session Routes
//!
//! Rotas para gerenciamento de sessões de mesa.
//!
//! Endpoints aninhados em tables:
//! - POST /units/{unit_id}/tables/{table_id}/sessions - Abrir sessão
//! - GET  /units/{unit_id}/tables/{table_id}/sessions/active - Sessão ativa
//!
//! Endpoints de sessão direta:
//! - GET   /sessions/{id} - Buscar sessão por ID
//! - PATCH /sessions/{id}/status - Atualizar status
//! - POST  /sessions/{id}/transfer-table - Transferir mesa
//! - GET   /sessions/{id}/transfers - Histórico de transferências
//!
//! Endpoints de listagem:
//! - GET /units/{unit_id}/sessions - Listar sessões da unidade

use axum::{
    Router,
    routing::{get, patch, post},
};

use crate::controllers::table_session_controller;
use crate::routes::AppState;

/// Rotas de sessões aninhadas em tables (dentro de /units/{unit_id}/tables/{table_id}/sessions)
pub fn table_nested_routes() -> Router<AppState> {
    Router::new()
        .route("/", post(table_session_controller::create_session))
        .route("/active", get(table_session_controller::get_active_session))
}

/// Rotas diretas de sessões (/sessions)
pub fn session_routes() -> Router<AppState> {
    Router::new()
        .route("/{session_id}", get(table_session_controller::get_session))
        .route(
            "/{session_id}/status",
            patch(table_session_controller::update_session_status),
        )
        .route(
            "/{session_id}/transfer-table",
            post(table_session_controller::transfer_session),
        )
        .route(
            "/{session_id}/transfers",
            get(table_session_controller::get_transfer_history),
        )
}

/// Rotas de listagem de sessões por unidade (/units/{unit_id}/sessions)
pub fn unit_sessions_routes() -> Router<AppState> {
    Router::new().route("/", get(table_session_controller::list_sessions))
}
