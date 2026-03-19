//! Integration Tests Entry Point
//!
//! This file serves as the entry point for integration tests.
//! Tests are organized in the `integration/` directory.
//!
//! Following Dioxus 0.7 testing patterns:
//! - Server-side tests use `#[cfg(feature = "server")]`
//! - Component tests use `dioxus-ssr` for rendering
//! - Integration tests require database (use Docker)
//!
//! Run all tests: cargo test
//! Run integration tests only: cargo test --test integration_tests
//! Run ignored (database) tests: cargo test --test integration_tests -- --ignored
//!
//! Environment variables:
//! - TEST_DATABASE_URL: PostgreSQL connection string for tests
//! - DATABASE_URL: Fallback if TEST_DATABASE_URL not set

#[cfg(feature = "server")]
mod integration;

#[cfg(feature = "server")]
mod common;

// Re-export test modules for organization
#[cfg(feature = "server")]
pub use integration::*;
