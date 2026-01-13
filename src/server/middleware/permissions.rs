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

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    mod role_checks {
        use super::*;

        #[test]
        fn test_is_super_admin() {
            assert!(Permissions::is_super_admin(ROLE_SUPER_ADMIN));
            assert!(!Permissions::is_super_admin(ROLE_TENANT_ADMIN));
            assert!(!Permissions::is_super_admin(ROLE_MANAGER));
            assert!(!Permissions::is_super_admin(ROLE_WAITER));
            assert!(!Permissions::is_super_admin("unknown"));
        }

        #[test]
        fn test_is_tenant_admin() {
            assert!(Permissions::is_tenant_admin(ROLE_SUPER_ADMIN));
            assert!(Permissions::is_tenant_admin(ROLE_TENANT_ADMIN));
            assert!(!Permissions::is_tenant_admin(ROLE_MANAGER));
            assert!(!Permissions::is_tenant_admin(ROLE_WAITER));
        }

        #[test]
        fn test_is_manager() {
            assert!(Permissions::is_manager(ROLE_SUPER_ADMIN));
            assert!(Permissions::is_manager(ROLE_TENANT_ADMIN));
            assert!(Permissions::is_manager(ROLE_MANAGER));
            assert!(!Permissions::is_manager(ROLE_WAITER));
            assert!(!Permissions::is_manager(ROLE_KITCHEN));
            assert!(!Permissions::is_manager(ROLE_CASHIER));
        }
    }

    mod tenant_management {
        use super::*;

        #[test]
        fn test_can_manage_tenants() {
            // Only super admin can manage tenants
            assert!(Permissions::can_manage_tenants(ROLE_SUPER_ADMIN));
            assert!(!Permissions::can_manage_tenants(ROLE_TENANT_ADMIN));
            assert!(!Permissions::can_manage_tenants(ROLE_MANAGER));
        }

        #[test]
        fn test_can_manage_units() {
            assert!(Permissions::can_manage_units(ROLE_SUPER_ADMIN));
            assert!(Permissions::can_manage_units(ROLE_TENANT_ADMIN));
            assert!(!Permissions::can_manage_units(ROLE_MANAGER));
            assert!(!Permissions::can_manage_units(ROLE_WAITER));
        }

        #[test]
        fn test_can_manage_settings() {
            assert!(Permissions::can_manage_settings(ROLE_SUPER_ADMIN));
            assert!(Permissions::can_manage_settings(ROLE_TENANT_ADMIN));
            assert!(!Permissions::can_manage_settings(ROLE_MANAGER));
        }

        #[test]
        fn test_can_manage_own_tenant() {
            // Only tenant_admin (not super_admin)
            assert!(Permissions::can_manage_own_tenant(ROLE_TENANT_ADMIN));
            assert!(!Permissions::can_manage_own_tenant(ROLE_SUPER_ADMIN));
            assert!(!Permissions::can_manage_own_tenant(ROLE_MANAGER));
        }
    }

    mod user_management {
        use super::*;

        #[test]
        fn test_can_manage_users() {
            assert!(Permissions::can_manage_users(ROLE_SUPER_ADMIN));
            assert!(Permissions::can_manage_users(ROLE_TENANT_ADMIN));
            assert!(Permissions::can_manage_users(ROLE_MANAGER));
            assert!(!Permissions::can_manage_users(ROLE_WAITER));
            assert!(!Permissions::can_manage_users(ROLE_KITCHEN));
            assert!(!Permissions::can_manage_users(ROLE_CASHIER));
        }
    }

    mod menu_management {
        use super::*;

        #[test]
        fn test_can_manage_menu() {
            assert!(Permissions::can_manage_menu(ROLE_SUPER_ADMIN));
            assert!(Permissions::can_manage_menu(ROLE_TENANT_ADMIN));
            assert!(Permissions::can_manage_menu(ROLE_MANAGER));
            assert!(!Permissions::can_manage_menu(ROLE_WAITER));
            assert!(!Permissions::can_manage_menu(ROLE_KITCHEN));
        }

        #[test]
        fn test_can_manage_tables() {
            assert!(Permissions::can_manage_tables(ROLE_SUPER_ADMIN));
            assert!(Permissions::can_manage_tables(ROLE_TENANT_ADMIN));
            assert!(Permissions::can_manage_tables(ROLE_MANAGER));
            assert!(!Permissions::can_manage_tables(ROLE_WAITER));
        }

        #[test]
        fn test_can_manage_areas() {
            assert!(Permissions::can_manage_areas(ROLE_SUPER_ADMIN));
            assert!(Permissions::can_manage_areas(ROLE_TENANT_ADMIN));
            assert!(Permissions::can_manage_areas(ROLE_MANAGER));
            assert!(!Permissions::can_manage_areas(ROLE_WAITER));
        }
    }

    mod order_operations {
        use super::*;

        #[test]
        fn test_can_view_orders() {
            assert!(Permissions::can_view_orders(ROLE_SUPER_ADMIN));
            assert!(Permissions::can_view_orders(ROLE_TENANT_ADMIN));
            assert!(Permissions::can_view_orders(ROLE_MANAGER));
            assert!(Permissions::can_view_orders(ROLE_WAITER));
            assert!(Permissions::can_view_orders(ROLE_KITCHEN));
            assert!(Permissions::can_view_orders(ROLE_CASHIER));
            assert!(!Permissions::can_view_orders(ROLE_RECEPTION));
        }

        #[test]
        fn test_can_create_orders() {
            assert!(Permissions::can_create_orders(ROLE_SUPER_ADMIN));
            assert!(Permissions::can_create_orders(ROLE_TENANT_ADMIN));
            assert!(Permissions::can_create_orders(ROLE_MANAGER));
            assert!(Permissions::can_create_orders(ROLE_WAITER));
            assert!(!Permissions::can_create_orders(ROLE_KITCHEN));
            assert!(!Permissions::can_create_orders(ROLE_CASHIER));
        }

        #[test]
        fn test_can_update_order_status() {
            assert!(Permissions::can_update_order_status(ROLE_SUPER_ADMIN));
            assert!(Permissions::can_update_order_status(ROLE_TENANT_ADMIN));
            assert!(Permissions::can_update_order_status(ROLE_MANAGER));
            assert!(Permissions::can_update_order_status(ROLE_WAITER));
            assert!(Permissions::can_update_order_status(ROLE_KITCHEN));
            assert!(!Permissions::can_update_order_status(ROLE_CASHIER));
        }
    }

    mod tab_and_payment {
        use super::*;

        #[test]
        fn test_can_manage_tabs() {
            assert!(Permissions::can_manage_tabs(ROLE_SUPER_ADMIN));
            assert!(Permissions::can_manage_tabs(ROLE_TENANT_ADMIN));
            assert!(Permissions::can_manage_tabs(ROLE_MANAGER));
            assert!(Permissions::can_manage_tabs(ROLE_RECEPTION));
            assert!(Permissions::can_manage_tabs(ROLE_CASHIER));
            assert!(!Permissions::can_manage_tabs(ROLE_WAITER));
            assert!(!Permissions::can_manage_tabs(ROLE_KITCHEN));
        }

        #[test]
        fn test_can_manage_payments() {
            assert!(Permissions::can_manage_payments(ROLE_SUPER_ADMIN));
            assert!(Permissions::can_manage_payments(ROLE_TENANT_ADMIN));
            assert!(Permissions::can_manage_payments(ROLE_MANAGER));
            assert!(Permissions::can_manage_payments(ROLE_CASHIER));
            assert!(!Permissions::can_manage_payments(ROLE_WAITER));
            assert!(!Permissions::can_manage_payments(ROLE_KITCHEN));
        }
    }

    mod kds_and_reports {
        use super::*;

        #[test]
        fn test_can_access_kds() {
            assert!(Permissions::can_access_kds(ROLE_SUPER_ADMIN));
            assert!(Permissions::can_access_kds(ROLE_TENANT_ADMIN));
            assert!(Permissions::can_access_kds(ROLE_MANAGER));
            assert!(Permissions::can_access_kds(ROLE_KITCHEN));
            assert!(!Permissions::can_access_kds(ROLE_WAITER));
            assert!(!Permissions::can_access_kds(ROLE_CASHIER));
        }

        #[test]
        fn test_can_view_reports() {
            assert!(Permissions::can_view_reports(ROLE_SUPER_ADMIN));
            assert!(Permissions::can_view_reports(ROLE_TENANT_ADMIN));
            assert!(Permissions::can_view_reports(ROLE_MANAGER));
            assert!(!Permissions::can_view_reports(ROLE_WAITER));
            assert!(!Permissions::can_view_reports(ROLE_KITCHEN));
            assert!(!Permissions::can_view_reports(ROLE_CASHIER));
        }
    }

    mod require_functions {
        use super::*;

        #[test]
        fn test_require_super_admin_success() {
            assert!(require_super_admin(ROLE_SUPER_ADMIN).is_ok());
        }

        #[test]
        fn test_require_super_admin_failure() {
            assert!(require_super_admin(ROLE_TENANT_ADMIN).is_err());
            assert!(require_super_admin(ROLE_MANAGER).is_err());
            assert!(require_super_admin(ROLE_WAITER).is_err());
        }

        #[test]
        fn test_require_tenant_admin_success() {
            assert!(require_tenant_admin(ROLE_SUPER_ADMIN).is_ok());
            assert!(require_tenant_admin(ROLE_TENANT_ADMIN).is_ok());
        }

        #[test]
        fn test_require_tenant_admin_failure() {
            assert!(require_tenant_admin(ROLE_MANAGER).is_err());
            assert!(require_tenant_admin(ROLE_WAITER).is_err());
        }

        #[test]
        fn test_require_manager_success() {
            assert!(require_manager(ROLE_SUPER_ADMIN).is_ok());
            assert!(require_manager(ROLE_TENANT_ADMIN).is_ok());
            assert!(require_manager(ROLE_MANAGER).is_ok());
        }

        #[test]
        fn test_require_manager_failure() {
            assert!(require_manager(ROLE_WAITER).is_err());
            assert!(require_manager(ROLE_KITCHEN).is_err());
            assert!(require_manager(ROLE_CASHIER).is_err());
        }

        #[test]
        fn test_require_permission_custom() {
            let result =
                require_permission(ROLE_WAITER, Permissions::can_create_orders, "create orders");
            assert!(result.is_ok());

            let result = require_permission(
                ROLE_KITCHEN,
                Permissions::can_create_orders,
                "create orders",
            );
            assert!(result.is_err());
        }
    }

    mod role_hierarchy {
        use super::*;

        /// Test that super_admin has all permissions
        #[test]
        fn test_super_admin_has_all_permissions() {
            let role = ROLE_SUPER_ADMIN;

            assert!(Permissions::is_super_admin(role));
            assert!(Permissions::is_tenant_admin(role));
            assert!(Permissions::is_manager(role));
            assert!(Permissions::can_manage_tenants(role));
            assert!(Permissions::can_manage_units(role));
            assert!(Permissions::can_manage_users(role));
            assert!(Permissions::can_manage_menu(role));
            assert!(Permissions::can_manage_tables(role));
            assert!(Permissions::can_manage_areas(role));
            assert!(Permissions::can_manage_tabs(role));
            assert!(Permissions::can_view_orders(role));
            assert!(Permissions::can_create_orders(role));
            assert!(Permissions::can_update_order_status(role));
            assert!(Permissions::can_manage_payments(role));
            assert!(Permissions::can_view_reports(role));
            assert!(Permissions::can_access_kds(role));
            assert!(Permissions::can_manage_settings(role));
        }

        /// Test that waiter has limited permissions
        #[test]
        fn test_waiter_limited_permissions() {
            let role = ROLE_WAITER;

            assert!(!Permissions::is_super_admin(role));
            assert!(!Permissions::is_tenant_admin(role));
            assert!(!Permissions::is_manager(role));
            assert!(!Permissions::can_manage_tenants(role));
            assert!(!Permissions::can_manage_units(role));
            assert!(!Permissions::can_manage_users(role));
            assert!(!Permissions::can_manage_menu(role));
            assert!(!Permissions::can_manage_tables(role));
            assert!(!Permissions::can_manage_tabs(role));
            assert!(!Permissions::can_manage_payments(role));
            assert!(!Permissions::can_view_reports(role));
            assert!(!Permissions::can_access_kds(role));

            // Waiter CAN do these
            assert!(Permissions::can_view_orders(role));
            assert!(Permissions::can_create_orders(role));
            assert!(Permissions::can_update_order_status(role));
        }

        /// Test that kitchen has specific permissions
        #[test]
        fn test_kitchen_specific_permissions() {
            let role = ROLE_KITCHEN;

            // Kitchen can view orders and update status
            assert!(Permissions::can_view_orders(role));
            assert!(Permissions::can_update_order_status(role));
            assert!(Permissions::can_access_kds(role));

            // But cannot create orders or manage payments
            assert!(!Permissions::can_create_orders(role));
            assert!(!Permissions::can_manage_payments(role));
            assert!(!Permissions::can_manage_tabs(role));
        }
    }
}
