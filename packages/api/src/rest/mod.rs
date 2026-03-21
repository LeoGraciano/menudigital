//! REST API Router — Mobile and Integration Clients
//!
//! Exposes the same business logic as the Dioxus server functions via standard
//! HTTP/JSON endpoints. Mobile apps use `Authorization: Bearer <token>` instead
//! of the cookie-based auth used by the web frontend.
//!
//! Routes:
//!   POST   /api/auth/login          — mobile login
//!   POST   /api/auth/refresh        — refresh access token
//!   POST   /api/auth/logout         — revoke session
//!   GET    /api/auth/me             — current user
//!   GET    /api/tables              — list tables  (?unit_id=)
//!   GET    /api/tables/:id          — single table
//!   GET    /api/orders              — list active orders (?unit_id=)
//!   GET    /api/orders/:id          — single order
//!   PATCH  /api/orders/:id/status   — update order status
//!   GET    /api/menu/categories     — list categories (?unit_id=)
//!   GET    /api/menu/items          — list menu items (?unit_id=&category_id=)
//!   GET    /api/kds/orders          — KDS order list (?unit_id=)
//!   GET    /api/kds/subscribe       — SSE stream (?unit_id=)
//!   PATCH  /api/kds/orders/:id/status              — update order status
//!   PATCH  /api/kds/orders/:id/items/:iid/status   — update item status
//!   GET    /api/dashboard/stats     — dashboard statistics
//!   POST   /api/notifications/register   — register FCM/APNs device token (T5.1)
//!   POST   /api/notifications/unregister — unregister device token (T5.1)
//!   GET    /api/qr/:hash            — look up QR code by hash (T5.3)

pub mod auth;
pub mod dashboard;
pub mod kds;
pub mod menu;
pub mod notifications;
pub mod orders;
pub mod qr;
pub mod tables;

use axum::{
    Router,
    http::{StatusCode, header},
    response::{IntoResponse, Response},
};
use serde::Serialize;
use tower_http::cors::{Any, CorsLayer};

// ============================================================================
// Error type for REST handlers
// ============================================================================

/// REST API error — maps to an HTTP status + JSON body
pub struct ApiError {
    pub status: StatusCode,
    pub message: String,
}

impl ApiError {
    pub fn unauthorized(msg: impl Into<String>) -> Self {
        Self { status: StatusCode::UNAUTHORIZED, message: msg.into() }
    }

    pub fn not_found(msg: impl Into<String>) -> Self {
        Self { status: StatusCode::NOT_FOUND, message: msg.into() }
    }

    pub fn bad_request(msg: impl Into<String>) -> Self {
        Self { status: StatusCode::BAD_REQUEST, message: msg.into() }
    }

    pub fn internal(msg: impl Into<String>) -> Self {
        Self { status: StatusCode::INTERNAL_SERVER_ERROR, message: msg.into() }
    }
}

impl From<dioxus::prelude::ServerFnError> for ApiError {
    fn from(e: dioxus::prelude::ServerFnError) -> Self {
        let msg = e.to_string();
        // Map common auth messages to 401
        if msg.contains("autenticad") || msg.contains("Sessão") || msg.contains("Token") {
            return Self::unauthorized(msg);
        }
        Self::internal(msg)
    }
}

impl From<crate::error::AppError> for ApiError {
    fn from(e: crate::error::AppError) -> Self {
        let status = match e.status_code() {
            401 => StatusCode::UNAUTHORIZED,
            403 => StatusCode::FORBIDDEN,
            404 => StatusCode::NOT_FOUND,
            400 => StatusCode::BAD_REQUEST,
            409 => StatusCode::CONFLICT,
            422 => StatusCode::UNPROCESSABLE_ENTITY,
            410 => StatusCode::GONE,
            _ => StatusCode::INTERNAL_SERVER_ERROR,
        };
        Self { status, message: e.user_message() }
    }
}

#[derive(Serialize)]
struct ErrorBody {
    error: String,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let body = serde_json::to_vec(&ErrorBody { error: self.message })
            .unwrap_or_else(|_| b"{\"error\":\"internal error\"}".to_vec());

        (
            self.status,
            [(header::CONTENT_TYPE, "application/json")],
            body,
        )
            .into_response()
    }
}

// ============================================================================
// Router
// ============================================================================

/// Build the REST API router.
///
/// Meant to be merged into the main Axum router alongside the Dioxus app.
pub fn create_rest_router() -> Router {
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    Router::new()
        .nest("/api/auth", auth::router())
        .nest("/api/tables", tables::router())
        .nest("/api/orders", orders::router())
        .nest("/api/menu", menu::router())
        .nest("/api/kds", kds::router())
        .nest("/api/dashboard", dashboard::router())
        .nest("/api/notifications", notifications::router())
        .nest("/api/qr", qr::router())
        .layer(cors)
}
