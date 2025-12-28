//! Area Routes
//!
//! Rotas para gerenciamento de áreas (bar/pub).
//!
//! Base: /units/{unit_id}/areas

use axum::{
    Router,
    routing::{delete, get, patch, post, put},
};

use crate::controllers::area_controller;
use crate::routes::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        // POST /units/{unit_id}/areas - Criar área
        .route("/", post(area_controller::create_area))
        // GET /units/{unit_id}/areas - Listar áreas
        .route("/", get(area_controller::list_areas))
        // PUT /units/{unit_id}/areas/order - Reordenar áreas (deve vir antes de /{id})
        .route("/order", put(area_controller::reorder_areas))
        // GET /units/{unit_id}/areas/{id} - Buscar área
        .route("/{id}", get(area_controller::get_area))
        // PUT /units/{unit_id}/areas/{id} - Atualizar área
        .route("/{id}", put(area_controller::update_area))
        // PATCH /units/{unit_id}/areas/{id}/status - Ativar/desativar
        .route("/{id}/status", patch(area_controller::set_area_status))
        // DELETE /units/{unit_id}/areas/{id} - Deletar
        .route("/{id}", delete(area_controller::delete_area))
}
