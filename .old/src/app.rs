//! Main App Component
//!
//! Root component that sets up the router and global providers.

use crate::components::ui::{ToastContainer, ToastStore};
use crate::router::Route;
use crate::stores::UnitContextProvider;
use crate::stores::auth::AuthProvider;
use crate::stores::cart::CartProvider;
use dioxus::prelude::*;

/// Main application component
#[component]
pub fn App() -> Element {
    // Provide toast store globally
    use_context_provider(ToastStore::new);

    rsx! {
        head {
            link { href: asset!("/public/tailwind.css"), rel: "stylesheet" }
        }
        AuthProvider {
            UnitContextProvider {
                CartProvider {
                    Router::<Route> {}
                    ToastContainer {}
                }
            }
        }
    }
}
