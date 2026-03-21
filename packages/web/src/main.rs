//! Menu Digital - Web Entry Point
//!
//! Dioxus Fullstack web application.
//! Server-side: initializes DB pool and serves the app.
//! Client-side (WASM): hydrates the SSR'd HTML.

#![allow(non_snake_case)]

use dioxus::prelude::*;
#[cfg(feature = "server")]
use dioxus::server::DioxusRouterExt;
use ui::Route;
use ui::components::ui::{ToastContainer, ToastStore};
use ui::stores::auth::AuthProvider;
use ui::stores::{CartProvider, OrdersProvider, UnitContextProvider};

const FAVICON: Asset = asset!("/assets/favicon.ico");
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

fn main() {
    #[cfg(feature = "server")]
    {
        dotenvy::dotenv().ok();
        init_logging();

        // Use dioxus::serve to mount REST API alongside the Dioxus app
        dioxus::serve(|| async {
            // Init DB pool (OnceCell — safe to call repeatedly during hot-reload)
            match api::db::init_pool().await {
                Ok(()) => tracing::info!("Database initialized successfully"),
                Err(api::db::DbError::AlreadyInitialized) => {
                    tracing::debug!("Database pool already initialized");
                }
                Err(e) => {
                    tracing::error!("Failed to initialize database: {}", e);
                    std::process::exit(1);
                }
            }

            let router = axum::Router::new()
                .merge(api::rest::create_rest_router())
                .serve_dioxus_application(dioxus::ServeConfig::new(), App);

            Ok(router)
        });
    }

    #[cfg(not(feature = "server"))]
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    use_context_provider(ToastStore::new);

    rsx! {
        document::Link { rel: "icon", href: FAVICON }
        document::Link { rel: "stylesheet", href: TAILWIND_CSS }

        AuthProvider {
            UnitContextProvider {
                CartProvider {
                    OrdersProvider {
                        Router::<Route> {}
                        ToastContainer {}
                    }
                }
            }
        }
    }
}

#[cfg(feature = "server")]
fn init_logging() {
    use tracing_subscriber::{EnvFilter, fmt, layer::SubscriberExt, util::SubscriberInitExt};

    let env_filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info,sqlx=warn,hyper=warn,tower=warn"));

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
        "Menu Digital starting up"
    );
}
