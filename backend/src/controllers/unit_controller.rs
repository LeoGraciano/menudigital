//! Unit Controller
//!
//! HTTP handlers for unit (branch/location) management.
//! Units belong to tenants and can be managed by tenant admins and managers.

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
use crate::middleware::permissions::Permissions;
use crate::models::unit::{
    CreateUnitRequest, UnitDetailResponse, UnitResponse, UpdateUnitRequest, UpdateUnitStatusRequest,
};
use crate::routes::AppState;
use crate::services::unit_service;

#[derive(Debug, Deserialize)]
pub struct ListUnitsQuery {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
    pub active_only: Option<bool>,
}

/// Create a new unit
/// Requires: tenant_admin or super_admin
pub async fn create_unit(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Json(payload): Json<CreateUnitRequest>,
) -> AppResult<impl IntoResponse> {
    // Check permission
    if !Permissions::can_manage_units(&auth_user.role) {
        return Err(AppError::Forbidden(
            "You don't have permission to create units".to_string(),
        ));
    }

    // Get tenant_id from auth user (super_admin must specify in path)
    let tenant_id = auth_user.tenant_id.ok_or_else(|| {
        AppError::Forbidden("Super admin must use tenant-specific endpoint".to_string())
    })?;

    let unit = unit_service::create_unit(
        &state.pool,
        tenant_id,
        &payload.name,
        payload.full_address.as_deref(),
        payload.city.as_deref(),
        payload.state.as_deref(),
        payload.zip_code.as_deref(),
        payload.phone.as_deref(),
        payload.operating_hours,
    )
    .await?;

    Ok((
        StatusCode::CREATED,
        Json(json!({
            "message": "Unit created successfully",
            "unit": UnitResponse::from(unit)
        })),
    ))
}

/// Create a unit for a specific tenant (Super Admin only)
pub async fn create_unit_for_tenant(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Path(tenant_id): Path<Uuid>,
    Json(payload): Json<CreateUnitRequest>,
) -> AppResult<impl IntoResponse> {
    // Check permission - only super admin can create for other tenants
    if !Permissions::can_manage_tenants(&auth_user.role) {
        return Err(AppError::Forbidden(
            "You don't have permission to create units for other tenants".to_string(),
        ));
    }

    let unit = unit_service::create_unit(
        &state.pool,
        tenant_id,
        &payload.name,
        payload.full_address.as_deref(),
        payload.city.as_deref(),
        payload.state.as_deref(),
        payload.zip_code.as_deref(),
        payload.phone.as_deref(),
        payload.operating_hours,
    )
    .await?;

    Ok((
        StatusCode::CREATED,
        Json(json!({
            "message": "Unit created successfully",
            "unit": UnitResponse::from(unit)
        })),
    ))
}

/// List units for the authenticated user's tenant
/// Admins see all units (active and inactive), employees see only active units by default
pub async fn list_units(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Query(query): Query<ListUnitsQuery>,
) -> AppResult<impl IntoResponse> {
    let tenant_id = auth_user.tenant_id.ok_or_else(|| {
        AppError::Forbidden("Super admin must use tenant-specific endpoint".to_string())
    })?;

    let limit = query.limit.unwrap_or(20).min(100);
    let offset = query.offset.unwrap_or(0);

    // Funcionários só veem unidades ativas por padrão
    // Admins veem todas, mas podem filtrar com active_only=true
    let show_active_only = if auth_user.can_see_inactive() {
        query.active_only.unwrap_or(false)
    } else {
        true // Funcionários sempre veem apenas ativas
    };

    if show_active_only {
        let units = unit_service::list_active_units(&state.pool, tenant_id).await?;
        let unit_responses: Vec<UnitResponse> = units.into_iter().map(UnitResponse::from).collect();

        Ok(Json(json!({
            "units": unit_responses,
            "total": unit_responses.len()
        })))
    } else {
        let (units, total) =
            unit_service::list_units(&state.pool, tenant_id, limit, offset).await?;
        let unit_responses: Vec<UnitResponse> = units.into_iter().map(UnitResponse::from).collect();

        Ok(Json(json!({
            "units": unit_responses,
            "pagination": {
                "total": total,
                "limit": limit,
                "offset": offset
            }
        })))
    }
}

/// List units for a specific tenant (Super Admin only)
pub async fn list_units_for_tenant(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Path(tenant_id): Path<Uuid>,
    Query(query): Query<ListUnitsQuery>,
) -> AppResult<impl IntoResponse> {
    // Check permission
    if !Permissions::can_manage_tenants(&auth_user.role) {
        return Err(AppError::Forbidden(
            "You don't have permission to view other tenants' units".to_string(),
        ));
    }

    let limit = query.limit.unwrap_or(20).min(100);
    let offset = query.offset.unwrap_or(0);

    let (units, total) = unit_service::list_units(&state.pool, tenant_id, limit, offset).await?;
    let unit_responses: Vec<UnitResponse> = units.into_iter().map(UnitResponse::from).collect();

    Ok(Json(json!({
        "units": unit_responses,
        "pagination": {
            "total": total,
            "limit": limit,
            "offset": offset
        }
    })))
}

/// Get a unit by ID
pub async fn get_unit(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    let tenant_id = auth_user.tenant_id.ok_or_else(|| {
        AppError::Forbidden("Super admin must use tenant-specific endpoint".to_string())
    })?;

    let unit = unit_service::get_unit_by_id(&state.pool, tenant_id, id).await?;

    // Return detailed response for admins/managers
    if Permissions::can_manage_units(&auth_user.role) {
        Ok(Json(json!({
            "unit": UnitDetailResponse::from(unit)
        })))
    } else {
        Ok(Json(json!({
            "unit": UnitResponse::from(unit)
        })))
    }
}

/// Get a unit by ID for any tenant (Super Admin only)
pub async fn get_unit_any_tenant(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    // Check permission
    if !Permissions::can_manage_tenants(&auth_user.role) {
        return Err(AppError::Forbidden(
            "You don't have permission to view units from other tenants".to_string(),
        ));
    }

    let unit = unit_service::get_unit_by_id_any_tenant(&state.pool, id).await?;

    Ok(Json(json!({
        "unit": UnitDetailResponse::from(unit)
    })))
}

/// Update a unit
pub async fn update_unit(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateUnitRequest>,
) -> AppResult<impl IntoResponse> {
    // Check permission
    if !Permissions::can_manage_units(&auth_user.role) {
        return Err(AppError::Forbidden(
            "You don't have permission to update units".to_string(),
        ));
    }

    let tenant_id = auth_user.tenant_id.ok_or_else(|| {
        AppError::Forbidden("Super admin must use tenant-specific endpoint".to_string())
    })?;

    let unit = unit_service::update_unit(
        &state.pool,
        tenant_id,
        id,
        &payload.name,
        payload.full_address.as_deref(),
        payload.city.as_deref(),
        payload.state.as_deref(),
        payload.zip_code.as_deref(),
        payload.phone.as_deref(),
        payload.operating_hours,
        payload.settings,
    )
    .await?;

    Ok(Json(json!({
        "message": "Unit updated successfully",
        "unit": UnitDetailResponse::from(unit)
    })))
}

/// Update unit status (activate/deactivate)
pub async fn update_unit_status(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateUnitStatusRequest>,
) -> AppResult<impl IntoResponse> {
    // Check permission
    if !Permissions::can_manage_units(&auth_user.role) {
        return Err(AppError::Forbidden(
            "You don't have permission to update unit status".to_string(),
        ));
    }

    let tenant_id = auth_user.tenant_id.ok_or_else(|| {
        AppError::Forbidden("Super admin must use tenant-specific endpoint".to_string())
    })?;

    let unit =
        unit_service::update_unit_status(&state.pool, tenant_id, id, payload.is_active).await?;

    let status_msg = if payload.is_active {
        "Unit activated successfully"
    } else {
        "Unit deactivated successfully"
    };

    Ok(Json(json!({
        "message": status_msg,
        "unit": UnitResponse::from(unit)
    })))
}

/// Get active unit count for billing purposes
pub async fn get_active_unit_count(
    State(state): State<AppState>,
    auth_user: AuthUser,
) -> AppResult<impl IntoResponse> {
    // Check permission
    if !Permissions::is_tenant_admin(&auth_user.role) {
        return Err(AppError::Forbidden(
            "You don't have permission to view billing information".to_string(),
        ));
    }

    let tenant_id = auth_user.tenant_id.ok_or_else(|| {
        AppError::Forbidden("Super admin must use tenant-specific endpoint".to_string())
    })?;

    let count = unit_service::get_active_unit_count(&state.pool, tenant_id).await?;

    Ok(Json(json!({
        "active_units": count
    })))
}
