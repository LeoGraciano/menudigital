//! Unit Routes
//!
//! Routes for unit (branch/location) management.
//! Provides both tenant-scoped and admin endpoints.

use axum::{
    routing::{get, patch, post, put},
    Router,
};

use crate::controllers::unit_controller;
use crate::routes::AppState;

/// Routes for tenant users to manage their own units
/// Base path: /api/v1/units
pub fn routes() -> Router<AppState> {
    Router::new()
        .route("/", post(unit_controller::create_unit))
        .route("/", get(unit_controller::list_units))
        .route("/count", get(unit_controller::get_active_unit_count))
        .route("/{id}", get(unit_controller::get_unit))
        .route("/{id}", put(unit_controller::update_unit))
        .route("/{id}/status", patch(unit_controller::update_unit_status))
}

/// Routes for super admin to manage units across tenants
/// Base path: /api/v1/admin/tenants/{tenant_id}/units
pub fn admin_routes() -> Router<AppState> {
    Router::new()
        .route("/", post(unit_controller::create_unit_for_tenant))
        .route("/", get(unit_controller::list_units_for_tenant))
}

/// Route to get unit by ID for any tenant (super admin)
/// Base path: /api/v1/admin/units
pub fn admin_unit_routes() -> Router<AppState> {
    Router::new().route("/{id}", get(unit_controller::get_unit_any_tenant))
}
