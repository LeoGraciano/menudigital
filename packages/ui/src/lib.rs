//! Menu Digital UI Package
//!
//! Frontend components, pages, stores, and hooks.

#![allow(non_snake_case)]
#![allow(dead_code)]

pub mod components;
pub mod hooks;
pub mod pages;
pub mod router;
pub mod stores;

// Re-export the application router Route for use in web/desktop/mobile
pub use router::Route;
