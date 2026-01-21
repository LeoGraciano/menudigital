//! Menu Digital - Dioxus Fullstack Application
//!
//! Entry point for the unified fullstack application.
//! This serves both web (SSR + WASM) and provides API endpoints
//! for mobile and desktop clients via server functions.

#![allow(non_snake_case)]

mod app;
mod components;
mod hooks;
mod pages;
mod router;
pub mod server; // Public for tests
pub mod shared; // Public for tests
mod stores;

fn main() {
    // Server-side initialization (only when server feature is enabled)
    #[cfg(feature = "server")]
    {
        // Load environment variables first
        dotenvy::dotenv().ok();

        // Initialize logging (server-side only)
        init_logging();

        // Initialize database pool before starting the app
        tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(async {
                // Initialize database pool
                if let Err(e) = server::init_pool().await {
                    tracing::error!("Failed to initialize database: {}", e);
                    std::process::exit(1);
                }
                tracing::info!("Database initialized successfully");
            });
    }

    // Launch Dioxus application
    dioxus::launch(app::App);
}

/// Initialize structured logging
///
/// Uses JSON format in production for log aggregation (ELK, Loki, etc.)
/// Uses human-readable format in development for easier debugging.
///
/// Configuration via environment variables:
/// - `RUST_LOG`: Log level filter (default: "info")
/// - `LOG_FORMAT`: "json" or "pretty" (default: auto-detect based on environment)
/// - `ENVIRONMENT`: "production", "staging", or "development"
#[cfg(feature = "server")]
fn init_logging() {
    use tracing_subscriber::{EnvFilter, fmt, layer::SubscriberExt, util::SubscriberInitExt};

    // Get log level from environment (default: info)
    let env_filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,sqlx=warn,hyper=warn,tower=warn"));

    // Determine if we should use JSON format
    let use_json = should_use_json_logging();

    if use_json {
        // JSON format for production - structured logging for log aggregation
        let json_layer = fmt::layer()
            .json()
            .with_current_span(true)
            .with_span_list(true)
            .with_file(true)
            .with_line_number(true)
            .with_thread_ids(true)
            .with_target(true);

        tracing_subscriber::registry()
            .with(env_filter)
            .with(json_layer)
            .init();

        tracing::info!(
            version = env!("CARGO_PKG_VERSION"),
            format = "json",
            "Logging initialized"
        );
    } else {
        // Pretty format for development - human-readable output
        let pretty_layer = fmt::layer()
            .pretty()
            .with_file(true)
            .with_line_number(true)
            .with_target(true);

        tracing_subscriber::registry()
            .with(env_filter)
            .with(pretty_layer)
            .init();

        tracing::info!(
            version = env!("CARGO_PKG_VERSION"),
            format = "pretty",
            "Logging initialized"
        );
    }
}

/// Determine if JSON logging should be used
///
/// Returns true if:
/// - LOG_FORMAT=json is explicitly set, OR
/// - ENVIRONMENT is "production" or "staging", OR
/// - Running in release mode without explicit LOG_FORMAT
#[cfg(feature = "server")]
fn should_use_json_logging() -> bool {
    // Check explicit LOG_FORMAT setting
    if let Ok(format) = std::env::var("LOG_FORMAT") {
        return format.to_lowercase() == "json";
    }

    // Check ENVIRONMENT
    if let Ok(env) = std::env::var("ENVIRONMENT") {
        let env_lower = env.to_lowercase();
        if env_lower == "production" || env_lower == "staging" {
            return true;
        }
        if env_lower == "development" {
            return false;
        }
    }

    // Default: JSON in release mode, pretty in debug mode
    !cfg!(debug_assertions)
}
