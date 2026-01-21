//! Server-side modules for Dioxus Fullstack
//!
//! This module contains all server-side logic including:
//! - Server Functions (RPC endpoints)
//! - Database repositories
//! - Business logic services
//! - Models and DTOs
//! - Authentication and middleware

pub mod functions;

// Server-only modules (only compiled when "server" feature is enabled)
#[cfg(feature = "server")]
pub mod config;
#[cfg(feature = "server")]
pub mod db;
#[cfg(feature = "server")]
pub mod error;
#[cfg(feature = "server")]
pub mod events;
#[cfg(feature = "server")]
pub mod middleware;
#[cfg(feature = "server")]
pub mod models;
#[cfg(feature = "server")]
pub mod repositories;
#[cfg(feature = "server")]
pub mod services;
#[cfg(feature = "server")]
pub mod session;

// Re-export for convenience
#[cfg(feature = "server")]
pub use db::{get_pool, init_pool};
