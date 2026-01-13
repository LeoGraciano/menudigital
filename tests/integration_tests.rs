//! Integration Tests Entry Point
//!
//! This file serves as the entry point for integration tests.
//! Tests are organized in the `integration/` directory.
//!
//! Run all tests: cargo test
//! Run integration tests only: cargo test --test integration_tests
//! Run ignored (database) tests: cargo test --test integration_tests -- --ignored
//!
//! Environment variables:
//! - TEST_DATABASE_URL: PostgreSQL connection string for tests
//! - DATABASE_URL: Fallback if TEST_DATABASE_URL not set

mod integration;

// Re-export test modules for organization
pub use integration::*;
