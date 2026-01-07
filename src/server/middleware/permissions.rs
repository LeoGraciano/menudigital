use crate::server::error::AppError;

/// System roles (internal identifiers - never change)
/// Tenants can customize display names via TenantSettings
pub const ROLE_SUPER_ADMIN: &str = "super_admin";
pub const ROLE_TENANT_ADMIN: &str = "tenant_admin";
pub const ROLE_MANAGER: &str = "manager";
pub const ROLE_WAITER: &str = "waiter";
pub const ROLE_KITCHEN: &str = "kitchen";
pub const ROLE_CASHIER: &str = "cashier";
pub const ROLE_RECEPTION: &str = "reception";

/// Permission checks based on role hierarchy
/// These are system-level checks - display names are customizable per tenant
pub struct Permissions;

impl Permissions {
    /// Check if role is super admin (platform level)
    pub fn is_super_admin(role: &str) -> bool {
        role == ROLE_SUPER_ADMIN
    }

    /// Check if role can manage tenants (only super admin)
    pub fn can_manage_tenants(role: &str) -> bool {
        role == ROLE_SUPER_ADMIN
    }

    /// Check if role is tenant admin level or higher
    pub fn is_tenant_admin(role: &str) -> bool {
        matches!(role, ROLE_SUPER_ADMIN | ROLE_TENANT_ADMIN)
    }

    /// Check if role can manage units
    pub fn can_manage_units(role: &str) -> bool {
        matches!(role, ROLE_SUPER_ADMIN | ROLE_TENANT_ADMIN)
    }

    /// Check if role can manage users within tenant
    pub fn can_manage_users(role: &str) -> bool {
        matches!(role, ROLE_SUPER_ADMIN | ROLE_TENANT_ADMIN | ROLE_MANAGER)
    }

    /// Check if role is manager level or higher
    pub fn is_manager(role: &str) -> bool {
        matches!(role, ROLE_SUPER_ADMIN | ROLE_TENANT_ADMIN | ROLE_MANAGER)
    }

    /// Check if role can manage menu (categories, items)
    pub fn can_manage_menu(role: &str) -> bool {
        matches!(role, ROLE_SUPER_ADMIN | ROLE_TENANT_ADMIN | ROLE_MANAGER)
    }

    /// Check if role can manage tables
    pub fn can_manage_tables(role: &str) -> bool {
        matches!(role, ROLE_SUPER_ADMIN | ROLE_TENANT_ADMIN | ROLE_MANAGER)
    }

    /// Check if role can manage areas
    pub fn can_manage_areas(role: &str) -> bool {
        matches!(role, ROLE_SUPER_ADMIN | ROLE_TENANT_ADMIN | ROLE_MANAGER)
    }

    /// Check if role can create/manage tabs (comandas)
    pub fn can_manage_tabs(role: &str) -> bool {
        matches!(
            role,
            ROLE_SUPER_ADMIN | ROLE_TENANT_ADMIN | ROLE_MANAGER | ROLE_RECEPTION | ROLE_CASHIER
        )
    }

    /// Check if role can view orders
    pub fn can_view_orders(role: &str) -> bool {
        matches!(
            role,
            ROLE_SUPER_ADMIN
                | ROLE_TENANT_ADMIN
                | ROLE_MANAGER
                | ROLE_WAITER
                | ROLE_KITCHEN
                | ROLE_CASHIER
        )
    }

    /// Check if role can create orders
    pub fn can_create_orders(role: &str) -> bool {
        matches!(
            role,
            ROLE_SUPER_ADMIN | ROLE_TENANT_ADMIN | ROLE_MANAGER | ROLE_WAITER
        )
    }

    /// Check if role can update order status
    pub fn can_update_order_status(role: &str) -> bool {
        matches!(
            role,
            ROLE_SUPER_ADMIN | ROLE_TENANT_ADMIN | ROLE_MANAGER | ROLE_WAITER | ROLE_KITCHEN
        )
    }

    /// Check if role can manage payments
    pub fn can_manage_payments(role: &str) -> bool {
        matches!(
            role,
            ROLE_SUPER_ADMIN | ROLE_TENANT_ADMIN | ROLE_MANAGER | ROLE_CASHIER
        )
    }

    /// Check if role can view reports
    pub fn can_view_reports(role: &str) -> bool {
        matches!(role, ROLE_SUPER_ADMIN | ROLE_TENANT_ADMIN | ROLE_MANAGER)
    }

    /// Check if role can access KDS (Kitchen Display System)
    pub fn can_access_kds(role: &str) -> bool {
        matches!(
            role,
            ROLE_SUPER_ADMIN | ROLE_TENANT_ADMIN | ROLE_MANAGER | ROLE_KITCHEN
        )
    }

    /// Check if role can manage tenant settings
    pub fn can_manage_settings(role: &str) -> bool {
        matches!(role, ROLE_SUPER_ADMIN | ROLE_TENANT_ADMIN)
    }

    /// Check if role can manage their own tenant (settings, customizations)
    pub fn can_manage_own_tenant(role: &str) -> bool {
        matches!(role, ROLE_TENANT_ADMIN)
    }
}

/// Require specific permission or return error
pub fn require_permission<F>(role: &str, check: F, action: &str) -> Result<(), AppError>
where
    F: Fn(&str) -> bool,
{
    if check(role) {
        Ok(())
    } else {
        Err(AppError::Forbidden(format!(
            "Permission denied: cannot {}",
            action
        )))
    }
}

/// Require super admin or return error
pub fn require_super_admin(role: &str) -> Result<(), AppError> {
    require_permission(role, Permissions::is_super_admin, "access admin resources")
}

/// Require tenant admin or return error
pub fn require_tenant_admin(role: &str) -> Result<(), AppError> {
    require_permission(role, Permissions::is_tenant_admin, "manage tenant")
}

/// Require manager or return error
pub fn require_manager(role: &str) -> Result<(), AppError> {
    require_permission(role, Permissions::is_manager, "manage resources")
}
