//! Menu Digital - Web Entry Point
//!
//! Dioxus Fullstack web application.
//! Server-side: initializes DB pool and serves the app.
//! Client-side (WASM): hydrates the SSR'd HTML.

#![allow(non_snake_case)]

use dioxus::prelude::*;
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

        tokio::runtime::Builder::new_multi_thread()
            .enable_all()
            .build()
            .unwrap()
            .block_on(async {
                if let Err(e) = api::db::init_pool().await {
                    tracing::error!("Failed to initialize database: {}", e);
                    std::process::exit(1);
                }
                tracing::info!("Database initialized successfully");
            });
    }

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
