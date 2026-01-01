//! User Types
//!
//! Shared user-related types for authentication and authorization.

use serde::{Deserialize, Serialize};

/// System roles
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UserRole {
    SuperAdmin,  // Platform level - console only
    StaffAdmin,  // Platform level - can manage tenants
    TenantAdmin, // Tenant level - full access to tenant
    TenantStaff, // Tenant level - assists admin, limited high-impact actions
    Manager,     // Tenant level - manages units/staff
    Employee,    // Tenant level - has personas
}

impl UserRole {
    pub fn as_str(&self) -> &'static str {
        match self {
            UserRole::SuperAdmin => "super_admin",
            UserRole::StaffAdmin => "staff_admin",
            UserRole::TenantAdmin => "tenant_admin",
            UserRole::TenantStaff => "tenant_staff",
            UserRole::Manager => "manager",
            UserRole::Employee => "employee",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "super_admin" => Some(UserRole::SuperAdmin),
            "staff_admin" => Some(UserRole::StaffAdmin),
            "tenant_admin" => Some(UserRole::TenantAdmin),
            "tenant_staff" => Some(UserRole::TenantStaff),
            "manager" => Some(UserRole::Manager),
            "employee" => Some(UserRole::Employee),
            _ => None,
        }
    }

    /// Check if this role is platform level
    pub fn is_platform_role(&self) -> bool {
        matches!(self, UserRole::SuperAdmin | UserRole::StaffAdmin)
    }

    /// Check if this role requires a tenant
    pub fn requires_tenant(&self) -> bool {
        !self.is_platform_role()
    }

    /// Check if this role can be created via invite
    pub fn can_be_invited(&self) -> bool {
        !matches!(self, UserRole::SuperAdmin)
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
            UserRole::SuperAdmin => vec![UserRole::StaffAdmin, UserRole::TenantAdmin],
            UserRole::StaffAdmin => vec![UserRole::TenantAdmin],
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
