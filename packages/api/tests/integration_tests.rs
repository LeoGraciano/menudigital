//! Integration Tests for api package
//! Requires a running PostgreSQL instance.
//! Set TEST_DATABASE_URL or DATABASE_URL environment variable.
//! Run: cargo test -p api --test integration_tests

mod common;
mod integration;
