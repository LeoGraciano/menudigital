//! Menu Digital Mobile App
//!
//! Dioxus mobile application. Uses the REST API for all backend communication.
//! Authenticates via Bearer tokens (stored in-memory; production should use
//! platform-specific secure storage).
//!
//! Build:
//!   Android: dx serve --platform android
//!   iOS:     dx serve --platform ios

#![allow(non_snake_case)]

use dioxus::prelude::*;

mod client;
mod cache;
mod printing;
mod screens;
mod state;

use screens::{cart::CartScreen, login::LoginScreen, menu::MenuScreen, orders::OrderHistoryScreen, scan::ScanScreen, tables::TablesScreen};
use state::{AuthProvider, AuthStatus, CartProvider, use_auth};

// ============================================================================
// Entry point
// ============================================================================

fn main() {
    dioxus::launch(App);
}

// ============================================================================
// Root app — switches between auth and main layout
// ============================================================================

#[component]
fn App() -> Element {
    rsx! {
        AuthProvider {
            CartProvider {
                AuthGate {}
            }
        }
    }
}

/// Renders login or home layout depending on auth state
#[component]
fn AuthGate() -> Element {
    let auth = use_auth();

    match auth() {
        AuthStatus::LoggedOut => rsx! { LoginScreen {} },
        AuthStatus::LoggedIn(_) => rsx! { HomeLayout {} },
    }
}

// ============================================================================
// Home layout — bottom navigation bar + active screen
// ============================================================================

/// Active tab in the bottom nav
#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Tables,
    Menu,
    Cart,
    Orders,
    Scan,
}

#[component]
fn HomeLayout() -> Element {
    let auth = use_auth();
    let cart = state::use_cart();
    let mut active_tab = use_signal(|| Tab::Tables);

    let on_logout = move |_| {
        let token = match auth() {
            AuthStatus::LoggedIn(ref s) => s.access_token.clone(),
            _ => return,
        };
        spawn(async move {
            let _ = client::logout(&token).await;
        });
        auth.clone().set(AuthStatus::LoggedOut);
    };

    let cart_count: i32 = cart().iter().map(|i| i.quantity).sum();

    rsx! {
        div { style: "display:flex;flex-direction:column;height:100vh;",

            // Top bar
            div { style: "padding:12px 16px;background:#1e40af;color:white;display:flex;justify-content:space-between;align-items:center;",
                span { style: "font-weight:bold;font-size:16px;", "Menu Digital" }
                button {
                    style: "padding:6px 12px;background:rgba(255,255,255,0.2);color:white;border:none;border-radius:6px;cursor:pointer;font-size:13px;",
                    onclick: on_logout,
                    "Sair"
                }
            }

            // Main content
            div { style: "flex:1;overflow:hidden;",
                match active_tab() {
                    Tab::Tables => rsx! { TablesScreen {} },
                    Tab::Menu => rsx! { MenuScreen {} },
                    Tab::Cart => rsx! { CartScreen {} },
                    Tab::Orders => rsx! { OrderHistoryScreen {} },
                    Tab::Scan => rsx! { ScanScreen {} },
                }
            }

            // Bottom navigation
            div { style: "display:flex;background:white;border-top:1px solid #e5e7eb;",
                NavTab {
                    label: "Mesas",
                    icon: "🪑",
                    active: active_tab() == Tab::Tables,
                    onclick: move |_| active_tab.set(Tab::Tables),
                }
                NavTab {
                    label: "Menu",
                    icon: "🍽️",
                    active: active_tab() == Tab::Menu,
                    onclick: move |_| active_tab.set(Tab::Menu),
                }
                NavTab {
                    label: if cart_count > 0 { format!("Carrinho ({})", cart_count) } else { "Carrinho".to_string() },
                    icon: "🛒",
                    active: active_tab() == Tab::Cart,
                    onclick: move |_| active_tab.set(Tab::Cart),
                }
                NavTab {
                    label: "Pedidos",
                    icon: "📋",
                    active: active_tab() == Tab::Orders,
                    onclick: move |_| active_tab.set(Tab::Orders),
                }
                NavTab {
                    label: "QR Scan",
                    icon: "📷",
                    active: active_tab() == Tab::Scan,
                    onclick: move |_| active_tab.set(Tab::Scan),
                }
            }
        }
    }
}

#[component]
fn NavTab(
    label: String,
    icon: &'static str,
    active: bool,
    onclick: EventHandler<MouseEvent>,
) -> Element {
    let color = if active { "#2563eb" } else { "#6b7280" };
    let font_weight = if active { "bold" } else { "normal" };

    rsx! {
        button {
            style: "flex:1;padding:10px 4px;background:none;border:none;cursor:pointer;display:flex;flex-direction:column;align-items:center;gap:2px;color:{color};font-weight:{font_weight};",
            onclick,
            span { style: "font-size:20px;", "{icon}" }
            span { style: "font-size:10px;", "{label}" }
        }
    }
}
