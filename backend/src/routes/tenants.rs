use axum::{
    routing::{get, patch, post, put},
    Router,
};

use crate::controllers::tenant_controller;
use crate::routes::AppState;

/// Tenant routes (Super Admin only)
/// Note: Tenants cannot be deleted once created - only edited or suspended
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", post(tenant_controller::create_tenant))
        .route("/", get(tenant_controller::list_tenants))
        .route("/{id}", get(tenant_controller::get_tenant))
        .route("/slug/{slug}", get(tenant_controller::get_tenant_by_slug))
        .route("/{id}", put(tenant_controller::update_tenant))
        .route(
            "/{id}/settings",
            put(tenant_controller::update_tenant_settings),
        )
        .route(
            "/{id}/status",
            patch(tenant_controller::update_tenant_status),
        )
        .route(
            "/{id}/subscription",
            patch(tenant_controller::update_tenant_subscription),
        )
}
