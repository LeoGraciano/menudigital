use axum::{Router, middleware};
use sqlx::PgPool;
use std::sync::Arc;

use crate::config::Config;
use crate::middleware::{IdempotencyCache, idempotency_middleware};
use crate::websocket::KdsHub;

mod areas;
mod auth;
mod categories;
mod health;
mod invites;
mod kds;
mod menu_items;
mod orders;
mod personas;
mod public;
mod qr_codes;
mod table_sessions;
mod tables;
mod tabs;
mod tags;
mod tenants;
mod units;
mod users;

#[derive(Clone)]
pub struct AppState {
    pub pool: PgPool,
    pub config: Arc<Config>,
    pub idempotency_cache: Arc<IdempotencyCache>,
    pub kds_hub: Option<Arc<KdsHub>>,
}

impl AppState {
    pub fn new(pool: PgPool, config: Config) -> Self {
        Self {
            pool,
            config: Arc::new(config),
            idempotency_cache: Arc::new(IdempotencyCache::new()),
            kds_hub: None,
        }
    }

    pub fn with_kds_hub(mut self, kds_hub: Arc<KdsHub>) -> Self {
        self.kds_hub = Some(kds_hub);
        self
    }
}

pub fn api_routes(idempotency_cache: Arc<IdempotencyCache>) -> Router<AppState> {
    // Routes that need idempotency protection (mutating operations)
    let protected_routes = Router::new()
        // Admin routes (Super Admin)
        .nest("/admin/tenants", tenants::routes())
        .nest("/admin/tenants/{tenant_id}/units", units::admin_routes())
        .nest("/admin/units", units::admin_unit_routes())
        // Tenant routes (authenticated)
        .nest("/units", units::routes())
        .nest("/units/{unit_id}/tables", tables::routes())
        .nest(
            "/units/{unit_id}/tables/{table_id}/sessions",
            table_sessions::table_nested_routes(),
        )
        .nest(
            "/units/{unit_id}/sessions",
            table_sessions::unit_sessions_routes(),
        )
        .nest("/sessions", table_sessions::session_routes())
        .nest("/sessions/{session_id}/tabs", tabs::session_nested_routes())
        .nest("/units/{unit_id}/tabs", tabs::unit_nested_routes())
        .nest("/tabs", tabs::tab_routes())
        .nest("/tabs/{tab_id}/orders", orders::tab_nested_routes())
        .nest("/orders", orders::order_routes())
        .nest("/units/{unit_id}/areas", areas::routes())
        .nest("/units/{unit_id}/qr-codes", qr_codes::unit_routes())
        .nest("/qr-codes", qr_codes::global_routes())
        .nest("/users", users::routes())
        .nest("/invites", invites::routes())
        .nest("/personas", personas::routes())
        // Menu routes
        .nest("/categories", categories::routes())
        .nest(
            "/categories/{category_id}",
            menu_items::category_items_routes(),
        )
        .nest("/menu-items", menu_items::routes())
        .nest("/tags", tags::routes())
        // KDS routes
        .nest("/kds", kds::routes())
        // Apply idempotency middleware to all protected routes
        .layer(middleware::from_fn_with_state(
            idempotency_cache,
            idempotency_middleware,
        ));

    // Combine with routes that don't need idempotency protection
    Router::new()
        .merge(health::routes())
        .nest("/auth", auth::routes())
        // Public routes (no auth) - for public menu access
        .nest("/public", public::routes())
        // Public invite routes (no auth)
        .nest("/invites", invites::public_routes())
        .merge(protected_routes)
}
