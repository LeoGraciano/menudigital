//! KDS Routes
//!
//! Routes for KDS stations, print jobs, and KDS view operations.

use axum::{
    Router,
    routing::{delete, get, patch, post, put},
};

use crate::controllers::kds_controller;
use crate::routes::AppState;

pub fn routes() -> Router<AppState> {
    Router::new()
        // KDS Stations
        .route("/stations", get(kds_controller::list_stations))
        .route("/stations", post(kds_controller::create_station))
        .route("/stations/{id}", get(kds_controller::get_station))
        .route("/stations/{id}", put(kds_controller::update_station))
        .route("/stations/{id}", delete(kds_controller::delete_station))
        .route(
            "/stations/{id}/activate",
            patch(kds_controller::activate_station),
        )
        .route(
            "/stations/{id}/deactivate",
            patch(kds_controller::deactivate_station),
        )
        // KDS Station Orders (Kitchen Panel)
        .route(
            "/stations/{id}/orders",
            get(kds_controller::list_station_orders),
        )
        // Print Jobs
        .route("/print-jobs", get(kds_controller::list_print_jobs))
        .route("/print-jobs", post(kds_controller::create_print_job))
        .route(
            "/print-jobs/pending",
            get(kds_controller::get_pending_print_jobs),
        )
        .route(
            "/print-jobs/stats",
            get(kds_controller::get_print_job_stats),
        )
        .route("/print-jobs/{id}", get(kds_controller::get_print_job))
        .route("/print-jobs/{id}", delete(kds_controller::delete_print_job))
        .route(
            "/print-jobs/{id}/status",
            patch(kds_controller::update_print_job_status),
        )
        .route(
            "/print-jobs/{id}/retry",
            post(kds_controller::retry_print_job),
        )
        // KDS View Operations
        .route("/config", get(kds_controller::get_kds_config))
        .route(
            "/expedition/orders",
            get(kds_controller::list_expedition_orders),
        )
        .route(
            "/orders/{id}/status",
            patch(kds_controller::update_order_status_kds),
        )
        .route(
            "/order-items/{id}/status",
            patch(kds_controller::update_item_status_kds),
        )
}
