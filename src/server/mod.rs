//! Server-side modules for Dioxus Fullstack
//!
//! This module contains all server-side logic including:
//! - Server Functions (RPC endpoints)
//! - Database repositories
//! - Business logic services
//! - Models and DTOs
//! - Authentication and middleware

pub mod functions;

// Server-only modules (not compiled for WASM)
#[cfg(not(target_arch = "wasm32"))]
pub mod config;
#[cfg(not(target_arch = "wasm32"))]
pub mod db;
#[cfg(not(target_arch = "wasm32"))]
pub mod error;
#[cfg(not(target_arch = "wasm32"))]
pub mod models;
#[cfg(not(target_arch = "wasm32"))]
pub mod repositories;
#[cfg(not(target_arch = "wasm32"))]
pub mod services;
#[cfg(not(target_arch = "wasm32"))]
pub mod middleware;
#[cfg(not(target_arch = "wasm32"))]
pub mod websocket;

// Re-export for convenience
#[cfg(not(target_arch = "wasm32"))]
pub use error::{AppError, AppResult};
#[cfg(not(target_arch = "wasm32"))]
pub use db::{get_pool, init_pool};
