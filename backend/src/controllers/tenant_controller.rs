use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::IntoResponse,
    Json,
};
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use crate::error::{AppError, AppResult};
use crate::middleware::auth::AuthUser;
use crate::middleware::permissions::Permissions;
use crate::models::tenant::{CreateTenantRequest, TenantResponse};
use crate::models::tenant_config::TenantSettings;
use crate::routes::AppState;
use crate::services::tenant_service;

#[derive(Debug, Deserialize)]
pub struct ListTenantsQuery {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateTenantRequest {
    pub name: String,
    pub business_type: String,
    pub cnpj: Option<String>,
    pub contact_email: String,
    pub phone: Option<String>,
    pub logo_url: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateStatusRequest {
    pub status: String,
}

#[derive(Debug, Deserialize)]
pub struct UpdateSubscriptionRequest {
    pub subscription_plan: String,
    pub billing_type: String,
    pub payment_mode: String,
}

/// Create a new tenant (Super Admin only)
pub async fn create_tenant(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Json(payload): Json<CreateTenantRequest>,
) -> AppResult<impl IntoResponse> {
    // Check permission
    if !Permissions::can_manage_tenants(&auth_user.role) {
        return Err(AppError::Forbidden(
            "You don't have permission to create tenants".to_string(),
        ));
    }

    let tenant = tenant_service::create_tenant(
        &state.pool,
        &payload.slug,
        &payload.name,
        &payload.business_type,
        payload.cnpj.as_deref(),
        &payload.contact_email,
        payload.phone.as_deref(),
    )
    .await?;

    Ok((
        StatusCode::CREATED,
        Json(json!({
            "message": "Tenant created successfully",
            "tenant": TenantResponse::from(tenant)
        })),
    ))
}

/// List all tenants (Super Admin only)
pub async fn list_tenants(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Query(query): Query<ListTenantsQuery>,
) -> AppResult<impl IntoResponse> {
    // Check permission
    if !Permissions::can_manage_tenants(&auth_user.role) {
        return Err(AppError::Forbidden(
            "You don't have permission to list tenants".to_string(),
        ));
    }

    let limit = query.limit.unwrap_or(20).min(100);
    let offset = query.offset.unwrap_or(0);

    let (tenants, total) = tenant_service::list_tenants(&state.pool, limit, offset).await?;

    let tenant_responses: Vec<TenantResponse> =
        tenants.into_iter().map(TenantResponse::from).collect();

    Ok(Json(json!({
        "tenants": tenant_responses,
        "pagination": {
            "total": total,
            "limit": limit,
            "offset": offset
        }
    })))
}

/// Get a tenant by ID (Super Admin only)
pub async fn get_tenant(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Path(id): Path<Uuid>,
) -> AppResult<impl IntoResponse> {
    // Check permission
    if !Permissions::can_manage_tenants(&auth_user.role) {
        return Err(AppError::Forbidden(
            "You don't have permission to view tenants".to_string(),
        ));
    }

    let tenant = tenant_service::get_tenant_by_id(&state.pool, id).await?;

    Ok(Json(json!({
        "tenant": TenantResponse::from(tenant)
    })))
}

/// Get a tenant by slug (Super Admin only)
pub async fn get_tenant_by_slug(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Path(slug): Path<String>,
) -> AppResult<impl IntoResponse> {
    // Check permission
    if !Permissions::can_manage_tenants(&auth_user.role) {
        return Err(AppError::Forbidden(
            "You don't have permission to view tenants".to_string(),
        ));
    }

    let tenant = tenant_service::get_tenant_by_slug(&state.pool, &slug).await?;

    Ok(Json(json!({
        "tenant": TenantResponse::from(tenant)
    })))
}

/// Update a tenant (Super Admin only)
/// Note: Tenants cannot be deleted, only suspended via status update
pub async fn update_tenant(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateTenantRequest>,
) -> AppResult<impl IntoResponse> {
    // Check permission
    if !Permissions::can_manage_tenants(&auth_user.role) {
        return Err(AppError::Forbidden(
            "You don't have permission to update tenants".to_string(),
        ));
    }

    let tenant = tenant_service::update_tenant(
        &state.pool,
        id,
        &payload.name,
        &payload.business_type,
        payload.cnpj.as_deref(),
        &payload.contact_email,
        payload.phone.as_deref(),
        payload.logo_url.as_deref(),
    )
    .await?;

    Ok(Json(json!({
        "message": "Tenant updated successfully",
        "tenant": TenantResponse::from(tenant)
    })))
}

/// Update tenant settings (Super Admin or Tenant Admin)
/// Tenant Admin can only update their own tenant's settings
pub async fn update_tenant_settings(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Path(id): Path<Uuid>,
    Json(settings): Json<TenantSettings>,
) -> AppResult<impl IntoResponse> {
    // Super Admin can update any tenant
    // Tenant Admin can only update their own tenant
    if !Permissions::can_manage_tenants(&auth_user.role) {
        if auth_user.tenant_id != Some(id) || !Permissions::can_manage_own_tenant(&auth_user.role) {
            return Err(AppError::Forbidden(
                "You don't have permission to update tenant settings".to_string(),
            ));
        }
    }

    let tenant = tenant_service::update_tenant_settings(&state.pool, id, settings).await?;

    Ok(Json(json!({
        "message": "Tenant settings updated successfully",
        "tenant": TenantResponse::from(tenant)
    })))
}

/// Update tenant status (Super Admin only)
/// Use this to suspend/reactivate tenants instead of deleting
pub async fn update_tenant_status(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateStatusRequest>,
) -> AppResult<impl IntoResponse> {
    // Check permission
    if !Permissions::can_manage_tenants(&auth_user.role) {
        return Err(AppError::Forbidden(
            "You don't have permission to update tenant status".to_string(),
        ));
    }

    let tenant = tenant_service::update_tenant_status(&state.pool, id, &payload.status).await?;

    Ok(Json(json!({
        "message": "Tenant status updated successfully",
        "tenant": TenantResponse::from(tenant)
    })))
}

/// Update tenant subscription (Super Admin only)
pub async fn update_tenant_subscription(
    State(state): State<AppState>,
    auth_user: AuthUser,
    Path(id): Path<Uuid>,
    Json(payload): Json<UpdateSubscriptionRequest>,
) -> AppResult<impl IntoResponse> {
    // Check permission
    if !Permissions::can_manage_tenants(&auth_user.role) {
        return Err(AppError::Forbidden(
            "You don't have permission to update tenant subscription".to_string(),
        ));
    }

    let tenant = tenant_service::update_tenant_subscription(
        &state.pool,
        id,
        &payload.subscription_plan,
        &payload.billing_type,
        &payload.payment_mode,
    )
    .await?;

    Ok(Json(json!({
        "message": "Tenant subscription updated successfully",
        "tenant": TenantResponse::from(tenant)
    })))
}
