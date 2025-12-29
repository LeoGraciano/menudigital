//! Area Controller
//!
//! Endpoints HTTP para gerenciamento de áreas (bar/pub).
//!
//! Rotas:
//! - POST   /units/{unit_id}/areas - Criar área
//! - GET    /units/{unit_id}/areas - Listar áreas
//! - GET    /units/{unit_id}/areas/{id} - Buscar área
//! - PUT    /units/{unit_id}/areas/{id} - Atualizar área
//! - PATCH  /units/{unit_id}/areas/{id}/status - Ativar/desativar
//! - PUT    /units/{unit_id}/areas/order - Reordenar áreas
//! - DELETE /units/{unit_id}/areas/{id} - Deletar área

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use serde::Deserialize;
use uuid::Uuid;

use crate::error::AppResult;
use crate::middleware::AuthUser;
use crate::models::area::{Area, AreaFilters, CreateAreaRequest, UpdateAreaRequest};
use crate::routes::AppState;
use crate::services::{area_service, unit_service};

/// POST /units/{unit_id}/areas
/// Cria uma nova área
pub async fn create_area(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(unit_id): Path<Uuid>,
    Json(request): Json<CreateAreaRequest>,
) -> AppResult<(StatusCode, Json<Area>)> {
    auth.require_manager()?;
    let tenant_id = auth.require_tenant_id()?;

    // Verificar se a unit existe e está ativa (retorna 404 se inativa)
    unit_service::get_active_unit_by_id(&state.pool, tenant_id, unit_id).await?;

    let area = area_service::create_area(&state.pool, tenant_id, unit_id, request).await?;

    Ok((StatusCode::CREATED, Json(area)))
}

/// GET /units/{unit_id}/areas
/// Lista áreas por unit
pub async fn list_areas(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(unit_id): Path<Uuid>,
    Query(filters): Query<AreaFilters>,
) -> AppResult<Json<Vec<Area>>> {
    let tenant_id = auth.require_tenant_id()?;

    let areas = area_service::list_areas(&state.pool, tenant_id, unit_id, filters).await?;

    Ok(Json(areas))
}

/// GET /units/{unit_id}/areas/{id}
/// Busca área por ID
pub async fn get_area(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((unit_id, id)): Path<(Uuid, Uuid)>,
) -> AppResult<Json<Area>> {
    let tenant_id = auth.require_tenant_id()?;

    // unit_id é usado para validação de contexto (o serviço valida tenant_id)
    let _ = unit_id;

    let area = area_service::get_area(&state.pool, id, tenant_id).await?;

    Ok(Json(area))
}

/// PUT /units/{unit_id}/areas/{id}
/// Atualiza área
pub async fn update_area(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((unit_id, id)): Path<(Uuid, Uuid)>,
    Json(request): Json<UpdateAreaRequest>,
) -> AppResult<Json<Area>> {
    auth.require_manager()?;
    let tenant_id = auth.require_tenant_id()?;

    let _ = unit_id;

    let area = area_service::update_area(&state.pool, id, tenant_id, request).await?;

    Ok(Json(area))
}

/// Request para ativar/desativar área
#[derive(Deserialize)]
pub struct SetActiveRequest {
    pub is_active: bool,
}

/// PATCH /units/{unit_id}/areas/{id}/status
/// Ativa/desativa área
pub async fn set_area_status(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((unit_id, id)): Path<(Uuid, Uuid)>,
    Json(request): Json<SetActiveRequest>,
) -> AppResult<Json<Area>> {
    auth.require_manager()?;
    let tenant_id = auth.require_tenant_id()?;

    let _ = unit_id;

    let area = area_service::set_area_active(&state.pool, id, tenant_id, request.is_active).await?;

    Ok(Json(area))
}

/// Request para reordenar áreas
#[derive(Deserialize)]
pub struct ReorderAreasRequest {
    /// Lista de (area_id, nova_ordem)
    pub orders: Vec<AreaOrderItem>,
}

#[derive(Deserialize)]
pub struct AreaOrderItem {
    pub id: Uuid,
    pub order: i32,
}

/// PUT /units/{unit_id}/areas/order
/// Reordena áreas
pub async fn reorder_areas(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(unit_id): Path<Uuid>,
    Json(request): Json<ReorderAreasRequest>,
) -> AppResult<StatusCode> {
    auth.require_manager()?;
    let tenant_id = auth.require_tenant_id()?;

    let orders: Vec<(Uuid, i32)> = request.orders.iter().map(|o| (o.id, o.order)).collect();

    area_service::reorder_areas(&state.pool, tenant_id, unit_id, orders).await?;

    Ok(StatusCode::NO_CONTENT)
}

/// DELETE /units/{unit_id}/areas/{id}
/// Deleta área
pub async fn delete_area(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((unit_id, id)): Path<(Uuid, Uuid)>,
) -> AppResult<StatusCode> {
    auth.require_manager()?;
    let tenant_id = auth.require_tenant_id()?;

    let _ = unit_id;

    area_service::delete_area(&state.pool, id, tenant_id).await?;

    Ok(StatusCode::NO_CONTENT)
}
