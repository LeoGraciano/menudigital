pub mod auth;
pub mod permissions;
pub mod tenant;

pub use auth::AuthUser;
pub use permissions::{require_permission, Permissions};
pub use tenant::TenantContext;

// Re-export UserRole from models for convenience
pub use crate::models::user::UserRole;
