//! Menu Digital - Library
//!
//! This library exposes modules for testing and external use.
//! The main binary is in main.rs, but this lib.rs allows tests
//! to access internal modules.

pub mod server;
pub mod shared;

// Re-export commonly used types for tests (server-only)
#[cfg(feature = "server")]
pub use server::functions;
#[cfg(feature = "server")]
pub use server::models;
#[cfg(feature = "server")]
pub use server::repositories;
#[cfg(feature = "server")]
pub use server::services;
