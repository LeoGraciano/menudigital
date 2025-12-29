//! Table Controller
//!
//! Endpoints para gerenciamento de mesas.
//!
//! Endpoints:
//! - POST   /units/{unit_id}/tables     - Criar mesa
//! - GET    /units/{unit_id}/tables     - Listar mesas
//! - GET    /units/{unit_id}/tables/{id} - Buscar mesa
//! - PUT    /units/{unit_id}/tables/{id} - Atualizar mesa
//! - PATCH  /units/{unit_id}/tables/{id}/status - Atualizar status
//! - POST   /units/{unit_id}/tables/{id}/activate - Ativar mesa
//! - POST   /units/{unit_id}/tables/{id}/deactivate - Desativar mesa
//! - POST   /units/{unit_id}/tables/{id}/regenerate-qr - Regenerar QR
//! - DELETE /units/{unit_id}/tables/{id} - Deletar mesa
//!
//! Permissões:
//! - Criar/Atualizar/Deletar: tenant_admin, manager
//! - Listar/Buscar: todos os funcionários do tenant

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use uuid::Uuid;

use crate::error::AppResult;
use crate::middleware::AuthUser;
use crate::models::table::{
    CreateTableRequest, TableFilters, TableResponse, TablesListResponse, UpdateTableRequest,
    UpdateTableStatusRequest,
};
use crate::routes::AppState;
use crate::services::{table_service, unit_service};

/// POST /units/{unit_id}/tables
/// Cria uma nova mesa
pub async fn create_table(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(unit_id): Path<Uuid>,
    Json(request): Json<CreateTableRequest>,
) -> AppResult<(StatusCode, Json<TableResponse>)> {
    // Validar permissão (tenant_admin ou manager)
    auth.require_manager()?;

    let tenant_id = auth.require_tenant_id()?;

    // Verificar se a unit existe e está ativa (retorna 404 se inativa)
    unit_service::get_active_unit_by_id(&state.pool, tenant_id, unit_id).await?;

    let table = table_service::create_table(&state.pool, tenant_id, unit_id, request).await?;

    Ok((StatusCode::CREATED, Json(table)))
}

/// GET /units/{unit_id}/tables
/// Lista mesas da unit
/// Admins veem todas as mesas, funcionários veem apenas mesas ativas
pub async fn list_tables(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(unit_id): Path<Uuid>,
    Query(filters): Query<TableFilters>,
) -> AppResult<Json<TablesListResponse>> {
    let tenant_id = auth.require_tenant_id()?;

    // Funcionários só veem mesas ativas
    let mut filters = filters;
    if !auth.can_see_inactive() {
        filters.is_active = Some(true);
    }

    let tables = table_service::list_tables(&state.pool, tenant_id, unit_id, filters).await?;

    Ok(Json(tables))
}

/// GET /units/{unit_id}/tables/{table_id}
/// Busca mesa por ID
pub async fn get_table(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((unit_id, table_id)): Path<(Uuid, Uuid)>,
) -> AppResult<Json<TableResponse>> {
    let tenant_id = auth.require_tenant_id()?;

    // Ignoramos unit_id na busca pois validamos pelo tenant
    let _ = unit_id;

    let table = table_service::get_table(&state.pool, tenant_id, table_id).await?;

    Ok(Json(table))
}

/// PUT /units/{unit_id}/tables/{table_id}
/// Atualiza mesa
pub async fn update_table(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((unit_id, table_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<UpdateTableRequest>,
) -> AppResult<Json<TableResponse>> {
    auth.require_manager()?;

    let tenant_id = auth.require_tenant_id()?;

    let _ = unit_id;

    let table = table_service::update_table(&state.pool, tenant_id, table_id, request).await?;

    Ok(Json(table))
}

/// PATCH /units/{unit_id}/tables/{table_id}/status
/// Atualiza status da mesa
pub async fn update_table_status(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((unit_id, table_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<UpdateTableStatusRequest>,
) -> AppResult<Json<TableResponse>> {
    // Qualquer funcionário pode atualizar status
    let tenant_id = auth.require_tenant_id()?;

    let _ = unit_id;

    let table =
        table_service::update_table_status(&state.pool, tenant_id, table_id, &request.status)
            .await?;

    Ok(Json(table))
}

/// POST /units/{unit_id}/tables/{table_id}/activate
/// Ativa mesa
pub async fn activate_table(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((unit_id, table_id)): Path<(Uuid, Uuid)>,
) -> AppResult<Json<TableResponse>> {
    auth.require_manager()?;

    let tenant_id = auth.require_tenant_id()?;

    let _ = unit_id;

    let table = table_service::activate_table(&state.pool, tenant_id, table_id).await?;

    Ok(Json(table))
}

/// POST /units/{unit_id}/tables/{table_id}/deactivate
/// Desativa mesa
pub async fn deactivate_table(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((unit_id, table_id)): Path<(Uuid, Uuid)>,
) -> AppResult<Json<TableResponse>> {
    auth.require_manager()?;

    let tenant_id = auth.require_tenant_id()?;

    let _ = unit_id;

    let table = table_service::deactivate_table(&state.pool, tenant_id, table_id).await?;

    Ok(Json(table))
}

/// POST /units/{unit_id}/tables/{table_id}/regenerate-qr
/// Regenera QR code da mesa
/// ATENÇÃO: Invalida sessões ativas!
pub async fn regenerate_qr_code(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((unit_id, table_id)): Path<(Uuid, Uuid)>,
) -> AppResult<Json<TableResponse>> {
    // Apenas admin pode regenerar QR (ação crítica)
    auth.require_tenant_admin()?;

    let tenant_id = auth.require_tenant_id()?;

    let _ = unit_id;

    let table = table_service::regenerate_qr_code(&state.pool, tenant_id, table_id).await?;

    Ok(Json(table))
}

/// DELETE /units/{unit_id}/tables/{table_id}
/// Deleta mesa (apenas se não tiver histórico)
pub async fn delete_table(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((unit_id, table_id)): Path<(Uuid, Uuid)>,
) -> AppResult<StatusCode> {
    auth.require_tenant_admin()?;

    let tenant_id = auth.require_tenant_id()?;

    let _ = unit_id;

    table_service::delete_table(&state.pool, tenant_id, table_id).await?;

    Ok(StatusCode::NO_CONTENT)
}
