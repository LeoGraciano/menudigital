//! Middleware infrastructure for authentication, authorization, and tenant isolation.
//!
//! These modules are prepared for use across the application but some components
//! are not yet integrated. They will be used as the API surface expands.

#![allow(dead_code)]

pub mod auth;
pub mod idempotency;
pub mod metrics;
pub mod permissions;
pub mod rate_limit;
pub mod request_id;
pub mod security_headers;
pub mod tenant;
