//! Menu Digital API Package
//!
//! Backend server functions, services, repositories, and models.

#![allow(non_snake_case)]

// Shared DTOs (available on both client and server)
pub mod shared;

// Server functions (RPC endpoints - available on both sides via #[server] macro)
pub mod functions;

// Server-only modules
#[cfg(feature = "server")]
pub mod config;
#[cfg(feature = "server")]
pub mod db;
#[cfg(feature = "server")]
pub mod error;
#[cfg(feature = "server")]
pub mod middleware;
#[cfg(feature = "server")]
pub mod models;
#[cfg(feature = "server")]
pub mod repositories;
#[cfg(feature = "server")]
pub mod rest;
#[cfg(feature = "server")]
pub mod services;
#[cfg(feature = "server")]
pub mod events;

// Re-export for convenience
#[cfg(feature = "server")]
pub use db::{get_pool, init_pool};
