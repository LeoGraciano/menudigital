//! Table Session Controller
//!
//! Endpoints para gerenciamento de sessões de mesa.
//!
//! Endpoints:
//! - POST   /units/{unit_id}/tables/{table_id}/sessions - Abrir sessão
//! - GET    /units/{unit_id}/tables/{table_id}/sessions/active - Sessão ativa
//! - GET    /sessions/{id} - Buscar sessão por ID
//! - PATCH  /sessions/{id}/status - Atualizar status
//! - POST   /sessions/{id}/transfer-table - Transferir mesa
//! - GET    /units/{unit_id}/sessions - Listar sessões
//! - GET    /sessions/{id}/transfers - Histórico de transferências
//!
//! Permissões:
//! - Criar: admin, manager, waiter
//! - Listar/Buscar: admin, manager, waiter, cashier
//! - Atualizar status: admin, manager, cashier
//! - Transferir: admin, manager, waiter

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use uuid::Uuid;

use crate::error::AppResult;
use crate::middleware::AuthUser;
use crate::models::table_session::{
    ActiveSessionResponse, CreateSessionRequest, CreateSessionResponse, SessionDetailResponse,
    SessionFilters, SessionsListResponse, TransferHistoryResponse, TransferSessionRequest,
    TransferSessionResponse, UpdateSessionStatusRequest, UpdateSessionStatusResponse,
};
use crate::routes::AppState;
use crate::services::{table_session_service, unit_service};

/// POST /units/{unit_id}/tables/{table_id}/sessions
/// Abre uma nova sessão na mesa
pub async fn create_session(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((unit_id, table_id)): Path<(Uuid, Uuid)>,
    Json(request): Json<CreateSessionRequest>,
) -> AppResult<(StatusCode, Json<CreateSessionResponse>)> {
    // Permissão: admin, manager, waiter
    auth.require_staff()?;

    let tenant_id = auth.require_tenant_id()?;

    // Verificar se a unit existe e está ativa (retorna 404 se inativa)
    unit_service::get_active_unit_by_id(&state.pool, tenant_id, unit_id).await?;

    let response =
        table_session_service::create_session(&state.pool, tenant_id, unit_id, table_id, request)
            .await?;

    Ok((StatusCode::CREATED, Json(response)))
}

/// GET /units/{unit_id}/tables/{table_id}/sessions/active
/// Busca a sessão ativa de uma mesa
pub async fn get_active_session(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((unit_id, table_id)): Path<(Uuid, Uuid)>,
) -> AppResult<Json<ActiveSessionResponse>> {
    // Qualquer funcionário pode consultar
    let tenant_id = auth.require_tenant_id()?;

    let response =
        table_session_service::get_active_session(&state.pool, tenant_id, unit_id, table_id)
            .await?;

    Ok(Json(response))
}

/// GET /sessions/{session_id}
/// Busca sessão por ID com detalhes
pub async fn get_session(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(session_id): Path<Uuid>,
) -> AppResult<Json<SessionDetailResponse>> {
    let tenant_id = auth.require_tenant_id()?;

    let response =
        table_session_service::get_session_by_id(&state.pool, tenant_id, session_id).await?;

    Ok(Json(response))
}

/// PATCH /sessions/{session_id}/status
/// Atualiza status da sessão
pub async fn update_session_status(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(session_id): Path<Uuid>,
    Json(request): Json<UpdateSessionStatusRequest>,
) -> AppResult<Json<UpdateSessionStatusResponse>> {
    // Permissão: admin, manager, cashier
    auth.require_cashier()?;

    let tenant_id = auth.require_tenant_id()?;

    let response =
        table_session_service::update_session_status(&state.pool, tenant_id, session_id, request)
            .await?;

    Ok(Json(response))
}

/// POST /sessions/{session_id}/transfer-table
/// Transfere sessão para outra mesa
pub async fn transfer_session(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(session_id): Path<Uuid>,
    Json(request): Json<TransferSessionRequest>,
) -> AppResult<Json<TransferSessionResponse>> {
    // Permissão: admin, manager, waiter
    auth.require_staff()?;

    let tenant_id = auth.require_tenant_id()?;
    let user_id = auth.user_id;

    let response = table_session_service::transfer_session(
        &state.pool,
        tenant_id,
        session_id,
        user_id,
        request,
    )
    .await?;

    Ok(Json(response))
}

/// GET /units/{unit_id}/sessions
/// Lista sessões de uma unidade
pub async fn list_sessions(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(unit_id): Path<Uuid>,
    Query(filters): Query<SessionFilters>,
) -> AppResult<Json<SessionsListResponse>> {
    // Permissão: admin, manager
    auth.require_manager()?;

    let tenant_id = auth.require_tenant_id()?;

    let response =
        table_session_service::list_sessions(&state.pool, tenant_id, unit_id, filters).await?;

    Ok(Json(response))
}

/// GET /sessions/{session_id}/transfers
/// Lista histórico de transferências de uma sessão
pub async fn get_transfer_history(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(session_id): Path<Uuid>,
) -> AppResult<Json<TransferHistoryResponse>> {
    // Permissão: admin, manager
    auth.require_manager()?;

    let tenant_id = auth.require_tenant_id()?;

    let response =
        table_session_service::get_transfer_history(&state.pool, tenant_id, session_id).await?;

    Ok(Json(response))
}
