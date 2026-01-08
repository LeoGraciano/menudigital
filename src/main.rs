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
mod server;
mod shared;
mod stores;

fn main() {
    // Server-side initialization
    #[cfg(not(target_arch = "wasm32"))]
    {
        // Initialize logging (server-side only)
        tracing_subscriber::fmt::init();

        // Load environment variables
        dotenvy::dotenv().ok();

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
