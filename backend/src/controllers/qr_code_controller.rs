//! QR Code Controller
//!
//! Endpoints para gerenciamento de QR Codes.
//!
//! Endpoints por Unit:
//! - POST   /units/{unit_id}/qr-codes           - Criar QR Code
//! - POST   /units/{unit_id}/qr-codes/batch     - Criar lote de QR Codes
//! - GET    /units/{unit_id}/qr-codes           - Listar QR Codes
//! - GET    /units/{unit_id}/qr-codes/{id}      - Buscar QR Code
//! - POST   /units/{unit_id}/qr-codes/activate  - Ativar QR Codes
//! - POST   /units/{unit_id}/qr-codes/deactivate - Desativar QR Codes
//! - GET    /units/{unit_id}/qr-codes/stats     - Estatisticas
//! - GET    /units/{unit_id}/qr-codes/{id}/history - Historico de uso
//! - DELETE /units/{unit_id}/qr-codes/{id}      - Deletar QR Code
//!
//! Endpoints globais (por tenant):
//! - POST   /qr-codes/{id}/bind      - Vincular a cliente
//! - POST   /qr-codes/{id}/unbind    - Desvincular de cliente
//! - PATCH  /qr-codes/{id}/status    - Atualizar status (lost/damaged/retired)
//! - GET    /qr-codes/{qr_hash}/lookup - Buscar por hash (scan)
//!
//! Permissoes:
//! - Criar/Ativar/Desativar: admin, manager
//! - Listar/Buscar/Stats: admin, manager, cashier
//! - Bind/Unbind: admin, manager, cashier, reception
//! - Lookup: todos os funcionarios

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use uuid::Uuid;

use crate::error::AppResult;
use crate::middleware::AuthUser;
use crate::models::qr_code::{
    ActivateQrCodesRequest, ActivateQrCodesResponse, BindQrCodeRequest, BindQrCodeResponse,
    CreateQrCodeBatchRequest, CreateQrCodeBatchResponse, CreateQrCodeRequest, CreateQrCodeResponse,
    DeactivateQrCodesRequest, DeactivateQrCodesResponse, LookupQrCodeResponse, QrCodeFilters,
    QrCodeHistoryResponse, QrCodeResponse, QrCodeStatsResponse, QrCodesListResponse,
    UnbindQrCodeResponse, UpdateQrCodeStatusRequest, UpdateQrCodeStatusResponse,
};
use crate::routes::AppState;
use crate::services::qr_code_service;

// ============================================================================
// Unit-scoped Endpoints
// ============================================================================

/// POST /units/{unit_id}/qr-codes
/// Cria um novo QR Code
pub async fn create_qr_code(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(unit_id): Path<Uuid>,
    Json(request): Json<CreateQrCodeRequest>,
) -> AppResult<(StatusCode, Json<CreateQrCodeResponse>)> {
    // Apenas admin ou manager podem criar
    auth.require_manager()?;

    let tenant_id = auth.require_tenant_id()?;

    let response =
        qr_code_service::create_qr_code(&state.pool, tenant_id, unit_id, request).await?;

    Ok((StatusCode::CREATED, Json(response)))
}

/// POST /units/{unit_id}/qr-codes/batch
/// Cria lote de QR Codes
pub async fn create_qr_code_batch(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(unit_id): Path<Uuid>,
    Json(request): Json<CreateQrCodeBatchRequest>,
) -> AppResult<(StatusCode, Json<CreateQrCodeBatchResponse>)> {
    auth.require_manager()?;

    let tenant_id = auth.require_tenant_id()?;

    let response =
        qr_code_service::create_qr_code_batch(&state.pool, tenant_id, unit_id, request).await?;

    Ok((StatusCode::CREATED, Json(response)))
}

/// GET /units/{unit_id}/qr-codes
/// Lista QR Codes da unit
pub async fn list_qr_codes(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(unit_id): Path<Uuid>,
    Query(filters): Query<QrCodeFilters>,
) -> AppResult<Json<QrCodesListResponse>> {
    // Qualquer funcionario do tenant pode listar
    let tenant_id = auth.require_tenant_id()?;

    let response = qr_code_service::list_qr_codes(&state.pool, tenant_id, unit_id, filters).await?;

    Ok(Json(response))
}

/// GET /units/{unit_id}/qr-codes/{qr_code_id}
/// Busca QR Code por ID
pub async fn get_qr_code(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((unit_id, qr_code_id)): Path<(Uuid, Uuid)>,
) -> AppResult<Json<QrCodeResponse>> {
    // Qualquer funcionario do tenant pode buscar
    let tenant_id = auth.require_tenant_id()?;

    let response =
        qr_code_service::get_qr_code(&state.pool, tenant_id, unit_id, qr_code_id).await?;

    Ok(Json(response))
}

/// POST /units/{unit_id}/qr-codes/activate
/// Ativa QR Codes
pub async fn activate_qr_codes(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(unit_id): Path<Uuid>,
    Json(request): Json<ActivateQrCodesRequest>,
) -> AppResult<Json<ActivateQrCodesResponse>> {
    auth.require_manager()?;

    let tenant_id = auth.require_tenant_id()?;
    let user_id = auth.user_id;

    let response =
        qr_code_service::activate_qr_codes(&state.pool, tenant_id, unit_id, user_id, request)
            .await?;

    Ok(Json(response))
}

/// POST /units/{unit_id}/qr-codes/deactivate
/// Desativa QR Codes
pub async fn deactivate_qr_codes(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(unit_id): Path<Uuid>,
    Json(request): Json<DeactivateQrCodesRequest>,
) -> AppResult<Json<DeactivateQrCodesResponse>> {
    auth.require_manager()?;

    let tenant_id = auth.require_tenant_id()?;
    let user_id = auth.user_id;

    let response =
        qr_code_service::deactivate_qr_codes(&state.pool, tenant_id, unit_id, user_id, request)
            .await?;

    Ok(Json(response))
}

/// GET /units/{unit_id}/qr-codes/stats
/// Estatisticas de QR Codes
pub async fn get_qr_code_stats(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(unit_id): Path<Uuid>,
) -> AppResult<Json<QrCodeStatsResponse>> {
    auth.require_manager()?;

    let tenant_id = auth.require_tenant_id()?;

    let response = qr_code_service::get_qr_code_stats(&state.pool, tenant_id, unit_id).await?;

    Ok(Json(response))
}

/// GET /units/{unit_id}/qr-codes/{qr_code_id}/history
/// Historico de uso de um QR Code
pub async fn get_qr_code_history(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((unit_id, qr_code_id)): Path<(Uuid, Uuid)>,
) -> AppResult<Json<QrCodeHistoryResponse>> {
    auth.require_manager()?;

    let tenant_id = auth.require_tenant_id()?;

    let response =
        qr_code_service::get_qr_code_history(&state.pool, tenant_id, unit_id, qr_code_id).await?;

    Ok(Json(response))
}

/// DELETE /units/{unit_id}/qr-codes/{qr_code_id}
/// Soft delete de QR Code (mantém histórico)
pub async fn delete_qr_code(
    State(state): State<AppState>,
    auth: AuthUser,
    Path((unit_id, qr_code_id)): Path<(Uuid, Uuid)>,
) -> AppResult<StatusCode> {
    auth.require_tenant_admin()?;

    let tenant_id = auth.require_tenant_id()?;
    let user_id = auth.user_id;

    qr_code_service::delete_qr_code(&state.pool, tenant_id, unit_id, qr_code_id, user_id).await?;

    Ok(StatusCode::NO_CONTENT)
}

// ============================================================================
// Global Endpoints (Tenant-scoped)
// ============================================================================

/// POST /qr-codes/{qr_code_id}/bind
/// Vincula QR Code a cliente (cria Tab)
pub async fn bind_qr_code(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(qr_code_id): Path<Uuid>,
    Json(request): Json<BindQrCodeRequest>,
) -> AppResult<(StatusCode, Json<BindQrCodeResponse>)> {
    // Qualquer funcionario do tenant pode vincular
    let tenant_id = auth.require_tenant_id()?;
    let user_id = auth.user_id;

    let response =
        qr_code_service::bind_qr_code(&state.pool, tenant_id, qr_code_id, user_id, request).await?;

    Ok((StatusCode::CREATED, Json(response)))
}

/// POST /qr-codes/{qr_code_id}/unbind
/// Desvincula QR Code de cliente
pub async fn unbind_qr_code(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(qr_code_id): Path<Uuid>,
) -> AppResult<Json<UnbindQrCodeResponse>> {
    // Qualquer funcionario do tenant pode desvincular
    let tenant_id = auth.require_tenant_id()?;
    let user_id = auth.user_id;

    let response =
        qr_code_service::unbind_qr_code(&state.pool, tenant_id, qr_code_id, user_id).await?;

    Ok(Json(response))
}

/// PATCH /qr-codes/{qr_code_id}/status
/// Atualiza status do QR Code (lost, damaged, retired)
pub async fn update_qr_code_status(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(qr_code_id): Path<Uuid>,
    Json(request): Json<UpdateQrCodeStatusRequest>,
) -> AppResult<Json<UpdateQrCodeStatusResponse>> {
    auth.require_manager()?;

    let tenant_id = auth.require_tenant_id()?;
    let user_id = auth.user_id;

    let response = qr_code_service::update_qr_code_status(
        &state.pool,
        tenant_id,
        qr_code_id,
        user_id,
        request,
    )
    .await?;

    Ok(Json(response))
}

/// GET /qr-codes/{qr_hash}/lookup
/// Busca QR Code por hash (usado ao escanear)
pub async fn lookup_qr_code(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(qr_hash): Path<String>,
) -> AppResult<Json<LookupQrCodeResponse>> {
    // Qualquer funcionario pode fazer lookup
    auth.require_tenant_id()?;

    let response = qr_code_service::lookup_qr_code(&state.pool, &qr_hash).await?;

    Ok(Json(response))
}
