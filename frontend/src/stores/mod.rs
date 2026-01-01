//! State Stores
//!
//! Global state management using Dioxus Signals.

pub mod auth;

pub use auth::{use_auth, AuthState, AuthStatus};
