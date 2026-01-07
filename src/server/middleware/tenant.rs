//! Tenant Context for Dioxus Fullstack
//!
//! Provides tenant context for server functions.

use uuid::Uuid;

use crate::server::error::AppError;
use crate::server::middleware::auth::AuthUser;

#[derive(Debug, Clone)]
pub struct TenantContext {
    pub tenant_id: Uuid,
    pub user_id: Uuid,
    pub role: String,
}

impl TenantContext {
    /// Create TenantContext from AuthUser
    pub fn from_auth_user(auth_user: &AuthUser) -> Result<Self, AppError> {
        let tenant_id = auth_user
            .tenant_id
            .ok_or_else(|| AppError::Forbidden("No tenant associated with user".to_string()))?;

        Ok(TenantContext {
            tenant_id,
            user_id: auth_user.user_id,
            role: auth_user.role.clone(),
        })
    }

    pub fn is_admin(&self) -> bool {
        self.role == "tenant_admin" || self.role == "super_admin"
    }

    pub fn is_manager(&self) -> bool {
        self.is_admin() || self.role == "manager"
    }

    pub fn can_manage_menu(&self) -> bool {
        self.is_manager()
    }

    pub fn can_manage_orders(&self) -> bool {
        matches!(
            self.role.as_str(),
            "super_admin" | "tenant_admin" | "manager" | "waiter" | "kitchen" | "cashier"
        )
    }

    pub fn can_manage_users(&self) -> bool {
        self.is_admin()
    }
}
