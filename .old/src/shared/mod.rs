//! Menu Digital - Shared Types
//!
//! This crate contains shared types used by both backend and frontend.
//! These types are serializable and can be sent over the network.

pub mod models;

// Re-export commonly used types
pub use models::category::CategoryResponse;
pub use models::menu_item::{MenuItemResponse, TagResponse};
pub use models::tenant::{TenantPublicResponse, TenantTheme};
