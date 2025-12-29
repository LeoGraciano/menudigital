pub mod auth;
pub mod idempotency;
pub mod permissions;
pub mod tenant;

pub use auth::AuthUser;
pub use idempotency::{IDEMPOTENCY_KEY_HEADER, IdempotencyCache, idempotency_middleware};
pub use permissions::{Permissions, require_permission};
pub use tenant::TenantContext;

// Re-export UserRole from models for convenience
pub use crate::models::user::UserRole;
