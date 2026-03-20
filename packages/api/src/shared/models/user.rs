//! User Types
//!
//! Shared user-related types for authentication and authorization.

use serde::{Deserialize, Serialize};

/// System roles
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UserRole {
    PlatformAdmin,  // Platform level - manages tenants, no tenant bypass
    TenantAdmin, // Tenant level - full access to tenant (company admin)
    TenantStaff, // Tenant level - assists admin, limited high-impact actions
    Manager,     // Tenant level - manages units/staff
    Employee,    // Tenant level - has personas
}

impl UserRole {
    pub fn as_str(&self) -> &'static str {
        match self {
            UserRole::PlatformAdmin => "platform_admin",
            UserRole::TenantAdmin => "tenant_admin",
            UserRole::TenantStaff => "tenant_staff",
            UserRole::Manager => "manager",
            UserRole::Employee => "employee",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "platform_admin" => Some(UserRole::PlatformAdmin),
            "tenant_admin" => Some(UserRole::TenantAdmin),
            "tenant_staff" => Some(UserRole::TenantStaff),
            "manager" => Some(UserRole::Manager),
            "employee" => Some(UserRole::Employee),
            _ => None,
        }
    }

    /// Check if this role is platform level
    pub fn is_platform_role(&self) -> bool {
        matches!(self, UserRole::PlatformAdmin)
    }

    /// Check if this role requires a tenant
    pub fn requires_tenant(&self) -> bool {
        !self.is_platform_role()
    }

    /// Check if this role can be created via invite
    pub fn can_be_invited(&self) -> bool {
        true
    }

    /// Check if this role can have personas
    pub fn can_have_personas(&self) -> bool {
        matches!(self, UserRole::Employee)
    }

    /// Check if this role can be assigned to a unit
    pub fn can_have_unit(&self) -> bool {
        matches!(self, UserRole::Manager | UserRole::Employee)
    }

    /// Get roles that this role can invite
    pub fn can_invite_roles(&self) -> Vec<UserRole> {
        match self {
            UserRole::PlatformAdmin => vec![UserRole::TenantAdmin],
            UserRole::TenantAdmin => {
                vec![UserRole::TenantStaff, UserRole::Manager, UserRole::Employee]
            }
            UserRole::TenantStaff => vec![UserRole::Manager, UserRole::Employee],
            UserRole::Manager => vec![UserRole::Employee],
            UserRole::Employee => vec![],
        }
    }
}

impl std::fmt::Display for UserRole {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

impl std::str::FromStr for UserRole {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        UserRole::from_str(s).ok_or_else(|| format!("Invalid user role: {}", s))
    }
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_display() {
        assert_eq!(UserRole::PlatformAdmin.to_string(), "platform_admin");
        assert_eq!(UserRole::TenantAdmin.to_string(), "tenant_admin");
        assert_eq!(UserRole::TenantStaff.to_string(), "tenant_staff");
        assert_eq!(UserRole::Manager.to_string(), "manager");
        assert_eq!(UserRole::Employee.to_string(), "employee");
    }

    #[test]
    fn test_from_str() {
        assert_eq!(
            UserRole::from_str("platform_admin"),
            Some(UserRole::PlatformAdmin)
        );
        assert_eq!(
            UserRole::from_str("tenant_admin"),
            Some(UserRole::TenantAdmin)
        );
        assert_eq!(
            UserRole::from_str("tenant_staff"),
            Some(UserRole::TenantStaff)
        );
        assert_eq!(UserRole::from_str("manager"), Some(UserRole::Manager));
        assert_eq!(UserRole::from_str("employee"), Some(UserRole::Employee));
    }

    #[test]
    fn test_from_str_invalid() {
        assert_eq!(UserRole::from_str("invalid"), None);
        assert_eq!(UserRole::from_str(""), None);
        assert_eq!(UserRole::from_str("super_admin"), None);
    }

    #[test]
    fn test_parse_trait() {
        assert_eq!("platform_admin".parse::<UserRole>().unwrap(), UserRole::PlatformAdmin);
        assert_eq!("manager".parse::<UserRole>().unwrap(), UserRole::Manager);
        assert!("super_admin".parse::<UserRole>().is_err());
        assert!("invalid".parse::<UserRole>().is_err());
    }

    #[test]
    fn test_as_str() {
        assert_eq!(UserRole::PlatformAdmin.as_str(), "platform_admin");
        assert_eq!(UserRole::TenantAdmin.as_str(), "tenant_admin");
        assert_eq!(UserRole::TenantStaff.as_str(), "tenant_staff");
        assert_eq!(UserRole::Manager.as_str(), "manager");
        assert_eq!(UserRole::Employee.as_str(), "employee");
    }

    #[test]
    fn test_is_platform_role() {
        assert!(UserRole::PlatformAdmin.is_platform_role());
        assert!(!UserRole::TenantAdmin.is_platform_role());
        assert!(!UserRole::TenantStaff.is_platform_role());
        assert!(!UserRole::Manager.is_platform_role());
        assert!(!UserRole::Employee.is_platform_role());
    }

    #[test]
    fn test_requires_tenant() {
        assert!(!UserRole::PlatformAdmin.requires_tenant());
        assert!(UserRole::TenantAdmin.requires_tenant());
        assert!(UserRole::TenantStaff.requires_tenant());
        assert!(UserRole::Manager.requires_tenant());
        assert!(UserRole::Employee.requires_tenant());
    }

    #[test]
    fn test_can_be_invited() {
        assert!(UserRole::PlatformAdmin.can_be_invited());
        assert!(UserRole::TenantAdmin.can_be_invited());
        assert!(UserRole::TenantStaff.can_be_invited());
        assert!(UserRole::Manager.can_be_invited());
        assert!(UserRole::Employee.can_be_invited());
    }

    #[test]
    fn test_can_have_personas() {
        assert!(UserRole::Employee.can_have_personas());
        assert!(!UserRole::PlatformAdmin.can_have_personas());
        assert!(!UserRole::TenantAdmin.can_have_personas());
        assert!(!UserRole::TenantStaff.can_have_personas());
        assert!(!UserRole::Manager.can_have_personas());
    }

    #[test]
    fn test_can_have_unit() {
        assert!(UserRole::Manager.can_have_unit());
        assert!(UserRole::Employee.can_have_unit());
        assert!(!UserRole::PlatformAdmin.can_have_unit());
        assert!(!UserRole::TenantAdmin.can_have_unit());
        assert!(!UserRole::TenantStaff.can_have_unit());
    }

    #[test]
    fn test_can_invite_roles_platform_admin() {
        let roles = UserRole::PlatformAdmin.can_invite_roles();
        assert!(roles.contains(&UserRole::TenantAdmin));
        assert!(!roles.contains(&UserRole::PlatformAdmin));
        assert!(!roles.contains(&UserRole::Employee));
    }

    #[test]
    fn test_can_invite_roles_tenant_admin() {
        let roles = UserRole::TenantAdmin.can_invite_roles();
        assert!(roles.contains(&UserRole::TenantStaff));
        assert!(roles.contains(&UserRole::Manager));
        assert!(roles.contains(&UserRole::Employee));
        assert!(!roles.contains(&UserRole::PlatformAdmin));
        assert!(!roles.contains(&UserRole::TenantAdmin));
    }

    #[test]
    fn test_can_invite_roles_manager() {
        let roles = UserRole::Manager.can_invite_roles();
        assert!(roles.contains(&UserRole::Employee));
        assert_eq!(roles.len(), 1);
    }

    #[test]
    fn test_can_invite_roles_employee() {
        let roles = UserRole::Employee.can_invite_roles();
        assert!(roles.is_empty());
    }

    #[test]
    fn test_serde_roundtrip() {
        let roles = [
            UserRole::PlatformAdmin,
            UserRole::TenantAdmin,
            UserRole::TenantStaff,
            UserRole::Manager,
            UserRole::Employee,
        ];

        for role in roles {
            let json = serde_json::to_string(&role).unwrap();
            let deserialized: UserRole = serde_json::from_str(&json).unwrap();
            assert_eq!(role, deserialized);
        }
    }

    #[test]
    fn test_serde_snake_case() {
        let json = serde_json::to_string(&UserRole::TenantAdmin).unwrap();
        assert_eq!(json, "\"tenant_admin\"");
    }
}
