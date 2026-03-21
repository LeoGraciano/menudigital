//! Menu Digital Mobile — Library target for integration tests.
//!
//! This crate is primarily a binary (see `main.rs`). This `lib.rs` re-exports
//! the modules so that files in `tests/` can access them via `mobile::*`.

pub mod client;
pub mod cache;
pub mod printing;
pub mod screens;
pub mod state;
