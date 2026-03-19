//! Custom Hooks
//!
//! Reusable hooks for common patterns in the application.
//!
//! Hooks:
//! - use_auth_guard: Redirects unauthenticated users to login
//! - use_auth_guard_with_role: Guards routes requiring specific roles
//! - use_auth_guard_with_persona: Guards routes requiring specific personas
//!
//! Some hooks are prepared for future use and may not be called externally yet.

#![allow(dead_code)]

mod use_auth_guard;

pub use use_auth_guard::{
    use_auth_guard, use_auth_guard_with_persona, use_auth_guard_with_personas,
    use_auth_guard_with_role,
};
