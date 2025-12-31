//! Menu Digital Backend Library
//!
//! This library exposes the core modules for the menu digital backend.
//! Used by both the main binary and integration tests.

pub mod config;
pub mod controllers;
pub mod domain;
pub mod error;
pub mod middleware;
pub mod models;
pub mod repositories;
pub mod routes;
pub mod services;
pub mod websocket;
