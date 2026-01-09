//! Middleware infrastructure for authentication, authorization, and tenant isolation.
//!
//! These modules are prepared for use across the application but some components
//! are not yet integrated. They will be used as the API surface expands.

#![allow(dead_code)]

pub mod auth;
pub mod idempotency;
pub mod permissions;
pub mod tenant;
