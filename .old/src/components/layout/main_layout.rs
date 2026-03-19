//! Main Layout
//!
//! Primary layout for authenticated pages with sidebar and header.

use super::{Header, MobileNav, Sidebar};
use crate::hooks::use_auth_guard;
use dioxus::prelude::*;

/// Main layout for authenticated users
#[component]
pub fn MainLayout() -> Element {
    // Protect this layout - redirect to login if not authenticated
    use_auth_guard();

    // Mobile menu state
    let mut menu_open = use_signal(|| false);

    rsx! {
        div { class: "min-h-screen bg-secondary-50",
            // Desktop sidebar (hidden on mobile)
            div { class: "hidden lg:fixed lg:inset-y-0 lg:z-50 lg:flex lg:w-64 lg:flex-col",
                Sidebar {}
            }

            // Mobile header with menu button
            div { class: "lg:hidden",
                Header {
                    on_menu_click: move |_| menu_open.set(!menu_open())
                }
            }

            // Mobile navigation drawer
            if menu_open() {
                MobileNav {
                    on_close: move |_| menu_open.set(false)
                }
            }

            // Main content area
            main { class: "lg:pl-64",
                // Desktop header
                div { class: "hidden lg:block",
                    Header {
                        on_menu_click: move |_| {}
                    }
                }

                // Page content
                div { class: "px-4 py-6 sm:px-6 lg:px-8",
                    Outlet::<crate::router::Route> {}
                }
            }
        }
    }
}
