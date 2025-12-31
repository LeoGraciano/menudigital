//! KDS Controller
//!
//! HTTP handlers for KDS stations, print jobs, and KDS view operations.

use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
};
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use crate::error::{AppError, AppResult};
use crate::middleware::auth::AuthUser;
use crate::models::kds_station::{
    CreateKdsStationRequest, KdsStationQuery, KdsStationResponse, UpdateKdsStationRequest,
};
use crate::models::kds_view::{
    ExpeditionOrdersQuery, KdsStationOrdersQuery, KdsUpdateItemStatusRequest,
    KdsUpdateOrderStatusRequest,
};
use crate::models::print_job::{
    CreatePrintJobRequest, PrintJobQuery, PrintJobResponse, UpdatePrintJobStatusRequest,
};
use crate::routes::AppState;
use crate::services::kds_service;

// ============================================================================
// KDS Station Endpoints
// ============================================================================

/// POST /api/v1/kds/stations
/// Create a new KDS station
/// Requires: tenant_admin or manager
pub async fn create_station(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(payload): Json<CreateKdsStationRequest>,
) -> AppResult<impl IntoResponse> {
    auth.require_manager()?;

    let tenant_id = auth.require_tenant_id()?;

    let station = kds_service::create_station(&state.pool, tenant_id, payload).await?;

    Ok((
        StatusCode::CREATED,
        Json(json!({
            "message": "KDS station created successfully",
            "station": KdsStationResponse::from(station)
        })),
    ))
}

/// GET /api/v1/kds/stations
/// List KDS stations
/// Requires: staff or higher
pub async fn list_stations(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(query): Query<KdsStationQuery>,
) -> AppResult<impl IntoResponse> {
    auth.require_staff()?;

    let tenant_id = auth.require_tenant_id()?;

    let stations = kds_service::list_stations(&state.pool, tenant_id, query).await?;
    let response: Vec<KdsStationResponse> =
        stations.into_iter().map(KdsStationResponse::from).collect();

    Ok(Json(json!({
        "stations": response,
        "count": response.len()
    })))
}

/// GET /api/v1/kds/stations/:id
/// Get a specific KDS station
/// Requires: staff or higher
pub async fn get_station(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    auth.require_staff()?;

    let tenant_id = auth.require_tenant_id()?;

    let station = kds_service::get_station(&state.pool, id, tenant_id).await?;

    Ok(Json(json!({
        "station": KdsStationResponse::from(station)
    })))
}

/// PUT /api/v1/kds/stations/:id
/// Update a KDS station
/// Requires: tenant_admin or manager
pub async fn update_station(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateKdsStationRequest>,
) -> AppResult<impl IntoResponse> {
    auth.require_manager()?;

    let tenant_id = auth.require_tenant_id()?;

    let station = kds_service::update_station(&state.pool, id, tenant_id, payload).await?;

    Ok(Json(json!({
        "message": "KDS station updated successfully",
        "station": KdsStationResponse::from(station)
    })))
}

/// PATCH /api/v1/kds/stations/:id/activate
/// Activate a KDS station
/// Requires: tenant_admin or manager
pub async fn activate_station(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    auth.require_manager()?;

    let tenant_id = auth.require_tenant_id()?;

    let station = kds_service::activate_station(&state.pool, id, tenant_id).await?;

    Ok(Json(json!({
        "message": "KDS station activated successfully",
        "station": KdsStationResponse::from(station)
    })))
}

/// PATCH /api/v1/kds/stations/:id/deactivate
/// Deactivate a KDS station
/// Requires: tenant_admin or manager
pub async fn deactivate_station(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    auth.require_manager()?;

    let tenant_id = auth.require_tenant_id()?;

    let station = kds_service::deactivate_station(&state.pool, id, tenant_id).await?;

    Ok(Json(json!({
        "message": "KDS station deactivated successfully",
        "station": KdsStationResponse::from(station)
    })))
}

/// DELETE /api/v1/kds/stations/:id
/// Delete a KDS station
/// Requires: tenant_admin
pub async fn delete_station(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    auth.require_tenant_admin()?;

    let tenant_id = auth.require_tenant_id()?;

    kds_service::delete_station(&state.pool, id, tenant_id).await?;

    Ok(Json(json!({
        "message": "KDS station deleted successfully"
    })))
}

// ============================================================================
// Print Job Endpoints
// ============================================================================

/// POST /api/v1/kds/print-jobs
/// Create a new print job
/// Requires: staff or higher
pub async fn create_print_job(
    State(state): State<AppState>,
    auth: AuthUser,
    Json(payload): Json<CreatePrintJobRequest>,
) -> AppResult<impl IntoResponse> {
    auth.require_staff()?;

    let tenant_id = auth.require_tenant_id()?;

    let job = kds_service::create_print_job(&state.pool, tenant_id, payload).await?;

    Ok((
        StatusCode::CREATED,
        Json(json!({
            "message": "Print job created successfully",
            "job": PrintJobResponse::from(job)
        })),
    ))
}

/// GET /api/v1/kds/print-jobs
/// List print jobs
/// Requires: staff or higher
pub async fn list_print_jobs(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(query): Query<PrintJobQuery>,
) -> AppResult<impl IntoResponse> {
    auth.require_staff()?;

    let tenant_id = auth.require_tenant_id()?;

    let jobs = kds_service::list_print_jobs(&state.pool, tenant_id, query).await?;
    let response: Vec<PrintJobResponse> = jobs.into_iter().map(PrintJobResponse::from).collect();

    Ok(Json(json!({
        "jobs": response,
        "count": response.len()
    })))
}

/// GET /api/v1/kds/print-jobs/pending
/// Get pending print jobs for a unit (for printer polling)
/// Requires: staff or higher
#[derive(Debug, Deserialize)]
pub struct PendingJobsQuery {
    pub unit_id: Uuid,
}

pub async fn get_pending_print_jobs(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(query): Query<PendingJobsQuery>,
) -> AppResult<impl IntoResponse> {
    auth.require_staff()?;

    let tenant_id = auth.require_tenant_id()?;

    let jobs = kds_service::get_pending_print_jobs(&state.pool, tenant_id, query.unit_id).await?;
    let response: Vec<PrintJobResponse> = jobs.into_iter().map(PrintJobResponse::from).collect();

    Ok(Json(json!({
        "jobs": response,
        "count": response.len()
    })))
}

/// GET /api/v1/kds/print-jobs/:id
/// Get a specific print job
/// Requires: staff or higher
pub async fn get_print_job(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    auth.require_staff()?;

    let tenant_id = auth.require_tenant_id()?;

    let job = kds_service::get_print_job(&state.pool, id, tenant_id).await?;

    Ok(Json(json!({
        "job": PrintJobResponse::from(job)
    })))
}

/// PATCH /api/v1/kds/print-jobs/:id/status
/// Update print job status
/// Requires: staff or higher
pub async fn update_print_job_status(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdatePrintJobStatusRequest>,
) -> AppResult<impl IntoResponse> {
    auth.require_staff()?;

    let tenant_id = auth.require_tenant_id()?;

    let job = match payload.status {
        crate::models::print_job::PrintJobStatus::Printing => {
            kds_service::mark_job_printing(&state.pool, id, tenant_id).await?
        }
        crate::models::print_job::PrintJobStatus::Printed => {
            kds_service::mark_job_printed(&state.pool, id, tenant_id).await?
        }
        crate::models::print_job::PrintJobStatus::Failed => {
            let error_msg = payload.error_message.as_deref().unwrap_or("Unknown error");
            kds_service::mark_job_failed(&state.pool, id, tenant_id, error_msg).await?
        }
        crate::models::print_job::PrintJobStatus::Pending => {
            // Retry sets status back to pending
            kds_service::retry_print_job(&state.pool, id, tenant_id).await?
        }
    };

    Ok(Json(json!({
        "message": "Print job status updated successfully",
        "job": PrintJobResponse::from(job)
    })))
}

/// POST /api/v1/kds/print-jobs/:id/retry
/// Retry a failed print job
/// Requires: staff or higher
pub async fn retry_print_job(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    auth.require_staff()?;

    let tenant_id = auth.require_tenant_id()?;

    let job = kds_service::retry_print_job(&state.pool, id, tenant_id).await?;

    Ok(Json(json!({
        "message": "Print job queued for retry",
        "job": PrintJobResponse::from(job)
    })))
}

/// DELETE /api/v1/kds/print-jobs/:id
/// Delete a print job
/// Requires: manager or higher
pub async fn delete_print_job(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    auth.require_manager()?;

    let tenant_id = auth.require_tenant_id()?;

    kds_service::delete_print_job(&state.pool, id, tenant_id).await?;

    Ok(Json(json!({
        "message": "Print job deleted successfully"
    })))
}

/// GET /api/v1/kds/print-jobs/stats
/// Get print job statistics for a unit
/// Requires: staff or higher
#[derive(Debug, Deserialize)]
pub struct PrintJobStatsQuery {
    pub unit_id: Uuid,
}

pub async fn get_print_job_stats(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(query): Query<PrintJobStatsQuery>,
) -> AppResult<impl IntoResponse> {
    auth.require_staff()?;

    let tenant_id = auth.require_tenant_id()?;

    let stats = kds_service::get_print_job_stats(&state.pool, tenant_id, query.unit_id).await?;

    Ok(Json(json!({
        "stats": stats
    })))
}

// ============================================================================
// KDS View Endpoints (Kitchen Panel, Expedition)
// ============================================================================

/// GET /api/v1/kds/stations/:id/orders
/// Get orders for a KDS station (kitchen panel)
/// Requires: staff or higher
pub async fn list_station_orders(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(station_id): Path<Uuid>,
    Query(query): Query<KdsStationOrdersQuery>,
) -> AppResult<impl IntoResponse> {
    auth.require_staff()?;

    let tenant_id = auth.require_tenant_id()?;

    let response =
        kds_service::get_orders_for_station(&state.pool, station_id, tenant_id, &query).await?;

    Ok(Json(response))
}

/// GET /api/v1/kds/expedition/orders
/// Get ready orders for expedition (cumim/waiter panel)
/// Requires: staff or higher
#[derive(Debug, Deserialize)]
pub struct ExpeditionQuery {
    pub unit_id: Uuid,
    #[serde(default)]
    pub table_id: Option<Uuid>,
    #[serde(default)]
    pub limit: Option<i64>,
}

pub async fn list_expedition_orders(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(query): Query<ExpeditionQuery>,
) -> AppResult<impl IntoResponse> {
    auth.require_staff()?;

    let tenant_id = auth.require_tenant_id()?;

    let response = kds_service::get_expedition_orders(
        &state.pool,
        query.unit_id,
        tenant_id,
        query.table_id,
        query.limit,
    )
    .await?;

    Ok(Json(response))
}

/// GET /api/v1/kds/config
/// Get KDS time configuration for a unit
/// Requires: staff or higher
#[derive(Debug, Deserialize)]
pub struct KdsConfigQuery {
    pub unit_id: Uuid,
}

pub async fn get_kds_config(
    State(state): State<AppState>,
    auth: AuthUser,
    Query(query): Query<KdsConfigQuery>,
) -> AppResult<impl IntoResponse> {
    auth.require_staff()?;

    // Validate user has access to tenant
    let _tenant_id = auth.require_tenant_id()?;

    let config = kds_service::get_kds_config(&state.pool, query.unit_id).await?;

    Ok(Json(json!({
        "config": config
    })))
}

/// PATCH /api/v1/kds/orders/:id/status
/// Update order status via KDS (with reversion support)
/// Requires: staff or higher
pub async fn update_order_status_kds(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(order_id): Path<Uuid>,
    Json(payload): Json<KdsUpdateOrderStatusRequest>,
) -> AppResult<impl IntoResponse> {
    auth.require_staff()?;

    let tenant_id = auth.require_tenant_id()?;

    let new_status =
        kds_service::update_order_status_kds(&state.pool, order_id, tenant_id, &payload).await?;

    Ok(Json(json!({
        "message": "Order status updated successfully",
        "order_id": order_id,
        "status": new_status
    })))
}

/// PATCH /api/v1/kds/order-items/:id/status
/// Update order item status via KDS
/// Requires: staff or higher
pub async fn update_item_status_kds(
    State(state): State<AppState>,
    auth: AuthUser,
    Path(item_id): Path<Uuid>,
    Json(payload): Json<KdsUpdateItemStatusRequest>,
) -> AppResult<impl IntoResponse> {
    auth.require_staff()?;

    let tenant_id = auth.require_tenant_id()?;

    let order_id =
        kds_service::update_item_status_kds(&state.pool, item_id, tenant_id, &payload).await?;

    Ok(Json(json!({
        "message": "Order item status updated successfully",
        "item_id": item_id,
        "order_id": order_id,
        "status": payload.status
    })))
}
