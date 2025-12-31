use std::net::SocketAddr;
use std::sync::Arc;

use axum::Router;
use sqlx::postgres::PgPoolOptions;
use tower_http::{cors::CorsLayer, trace::TraceLayer};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

mod config;
mod controllers;
mod domain;
mod error;
mod middleware;
mod models;
mod repositories;
mod routes;
mod services;
mod websocket;

use config::Config;
use routes::AppState;
use websocket::{handler::WsState, KdsHub};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "menudigital_backend=debug,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Load configuration
    dotenvy::dotenv().ok();
    let config = Config::from_env()?;

    // Create database connection pool
    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&config.database_url)
        .await?;

    // Run migrations
    sqlx::migrate!("./migrations").run(&pool).await?;

    tracing::info!("Database connected and migrations applied");

    // Create KDS Hub for WebSocket
    let kds_hub = Arc::new(KdsHub::new());

    // Build application state with KDS Hub
    let app_state = AppState::new(pool.clone(), config.clone()).with_kds_hub(kds_hub.clone());

    // Create WebSocket state
    let ws_state = WsState {
        pool: pool.clone(),
        kds_hub: kds_hub.clone(),
        jwt_secret: config.jwt_secret.clone(),
    };

    // Build router
    // Note: WebSocket routes have their own state (WsState), so we merge them separately
    let ws_router = websocket::handler::ws_routes(ws_state);

    let app = Router::new()
        .nest(
            "/api/v1",
            routes::api_routes(app_state.idempotency_cache.clone()),
        )
        .with_state(app_state)
        .nest("/ws", ws_router)
        .layer(TraceLayer::new_for_http())
        .layer(CorsLayer::permissive()); // TODO: Configure properly for production

    // Start server
    let addr = SocketAddr::from(([0, 0, 0, 0], config.port));
    tracing::info!("Server listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
