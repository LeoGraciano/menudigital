//! QR Code Routes
//!
//! Rotas para gerenciamento de QR Codes.
//!
//! Base Unit: /units/{unit_id}/qr-codes
//! Base Global: /qr-codes
//!
//! Endpoints por Unit:
//! - POST   /                    - Criar QR Code
//! - POST   /batch               - Criar lote
//! - GET    /                    - Listar QR Codes
//! - GET    /{qr_code_id}        - Buscar QR Code
//! - POST   /activate            - Ativar QR Codes
//! - POST   /deactivate          - Desativar QR Codes
//! - GET    /stats               - Estatisticas
//! - GET    /{qr_code_id}/history - Historico
//! - DELETE /{qr_code_id}        - Deletar
//!
//! Endpoints globais:
//! - POST   /{qr_code_id}/bind   - Vincular a cliente
//! - POST   /{qr_code_id}/unbind - Desvincular
//! - PATCH  /{qr_code_id}/status - Atualizar status
//! - GET    /{qr_hash}/lookup    - Buscar por hash

use axum::{
    Router,
    routing::{delete, get, patch, post},
};

use crate::controllers::qr_code_controller;
use crate::routes::AppState;

/// Rotas de QR Codes por unit (dentro de /units/{unit_id}/qr-codes)
pub fn unit_routes() -> Router<AppState> {
    Router::new()
        .route("/", post(qr_code_controller::create_qr_code))
        .route("/batch", post(qr_code_controller::create_qr_code_batch))
        .route("/", get(qr_code_controller::list_qr_codes))
        .route("/stats", get(qr_code_controller::get_qr_code_stats))
        .route("/activate", post(qr_code_controller::activate_qr_codes))
        .route("/deactivate", post(qr_code_controller::deactivate_qr_codes))
        .route("/{qr_code_id}", get(qr_code_controller::get_qr_code))
        .route(
            "/{qr_code_id}/history",
            get(qr_code_controller::get_qr_code_history),
        )
        .route("/{qr_code_id}", delete(qr_code_controller::delete_qr_code))
}

/// Rotas globais de QR Codes (dentro de /qr-codes)
pub fn global_routes() -> Router<AppState> {
    Router::new()
        .route("/{qr_code_id}/bind", post(qr_code_controller::bind_qr_code))
        .route(
            "/{qr_code_id}/unbind",
            post(qr_code_controller::unbind_qr_code),
        )
        .route(
            "/{qr_code_id}/status",
            patch(qr_code_controller::update_qr_code_status),
        )
        .route("/{qr_hash}/lookup", get(qr_code_controller::lookup_qr_code))
}
