//! Main App Component
//!
//! Root component that sets up the router and global providers.

use dioxus::prelude::*;
use crate::router::Route;

/// Main application component
#[component]
pub fn App() -> Element {
    rsx! {
        Router::<Route> {}
    }
}
