//! Menu Digital - Shared Types
//!
//! This crate contains shared types used by both backend and frontend.
//! These types are serializable and can be sent over the network.

pub mod models;
pub mod websocket;

// Re-export commonly used types
pub use models::category::{CategoryResponse, CategoryWithChildren};
pub use models::menu_item::{ItemDestination, MenuItemResponse, TagResponse};
pub use models::order::{OrderDestination, OrderStatus};
pub use models::tab::{TabStatus, TabType};
pub use models::table::TableStatus;
pub use models::tenant::{TenantPublicResponse, TenantTheme};
pub use models::user::UserRole;
