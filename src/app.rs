//! Main App Component
//!
//! Root component that sets up the router and global providers.

use crate::router::Route;
use crate::stores::auth::AuthProvider;
use dioxus::prelude::*;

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
