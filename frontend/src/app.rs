//! Main App Component
//!
//! Root component that sets up the router and global providers.

use dioxus::prelude::*;
use crate::router::Route;
use crate::stores::auth::AuthProvider;

/// Main application component
#[component]
pub fn App() -> Element {
    rsx! {
        head {
            link { href: asset!("/public/tailwind.css"), rel: "stylesheet" }
        }
        AuthProvider {
            Router::<Route> {}
        }
    }
}
