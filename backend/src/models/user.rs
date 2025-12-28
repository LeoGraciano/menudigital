//! User Model
//!
//! Represents users of the system with different roles and permissions.
//!
//! Role hierarchy:
//! - Platform level: super_admin (console only), staff_admin
//! - Tenant level: tenant_admin, tenant_staff, manager, employee
//!
//! tenant_staff: Pode auxiliar tenant_admin em algumas funcoes administrativas
//! mas nao tem acesso a funcoes de alto impacto.
//!
//! Employees have personas (waiter, kitchen, bar, cashier, reception, expeditor)
//! that define their permissions. A user can have multiple personas.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use sqlx::FromRow;
use uuid::Uuid;

/// System roles
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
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

/// User entity
#[derive(Debug, Clone, Serialize, FromRow)]
pub struct User {
    pub id: Uuid,
    pub tenant_id: Option<Uuid>,
    pub unit_id: Option<Uuid>,
    pub name: String,
    pub email: String,
    #[serde(skip_serializing)]
    pub password_hash: String,
    pub phone: Option<String>,
    pub role: String,
    pub avatar_url: Option<String>,
    pub permissions: Option<serde_json::Value>,
    pub is_active: bool,
    pub last_access_at: Option<DateTime<Utc>>,
    pub created_by: Option<Uuid>,
    pub invite_id: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl User {
    /// Get the role as enum
    pub fn get_role(&self) -> Option<UserRole> {
        UserRole::from_str(&self.role)
    }

    /// Check if user is platform level
    pub fn is_platform_user(&self) -> bool {
        matches!(self.role.as_str(), "super_admin" | "staff_admin")
    }

    /// Check if user is super admin
    pub fn is_super_admin(&self) -> bool {
        self.role == "super_admin"
    }

    /// Check if user is staff admin
    pub fn is_staff_admin(&self) -> bool {
        self.role == "staff_admin"
    }

    /// Check if user is tenant admin
    pub fn is_tenant_admin(&self) -> bool {
        self.role == "tenant_admin"
    }

    /// Check if user is manager
    pub fn is_manager(&self) -> bool {
        self.role == "manager"
    }

    /// Check if user is employee
    pub fn is_employee(&self) -> bool {
        self.role == "employee"
    }

    /// Check if user can manage tenant
    pub fn can_manage_tenant(&self) -> bool {
        matches!(
            self.role.as_str(),
            "super_admin" | "staff_admin" | "tenant_admin"
        )
    }

    /// Check if user can manage users in tenant
    pub fn can_manage_users(&self) -> bool {
        matches!(
            self.role.as_str(),
            "super_admin" | "staff_admin" | "tenant_admin" | "manager"
        )
    }
}

/// Request to create a user via invite acceptance
#[derive(Debug, Deserialize)]
pub struct AcceptInviteRequest {
    pub token: String,
    pub name: String,
    pub password: String,
    pub phone: Option<String>,
}

/// Request to create a user within a tenant (admin creating staff)
#[derive(Debug, Deserialize)]
pub struct CreateTenantUserRequest {
    pub name: String,
    pub email: String,
    pub password: String,
    pub phone: Option<String>,
    pub role: String,
    pub unit_id: Option<Uuid>,
    pub persona_ids: Option<Vec<Uuid>>,
}

/// Request to update a user
#[derive(Debug, Deserialize)]
pub struct UpdateUserRequest {
    pub name: String,
    pub phone: Option<String>,
    pub avatar_url: Option<String>,
    pub unit_id: Option<Uuid>,
}

/// Request to update user role
#[derive(Debug, Deserialize)]
pub struct UpdateUserRoleRequest {
    pub role: String,
    pub unit_id: Option<Uuid>,
    pub persona_ids: Option<Vec<Uuid>>,
}

/// Request to update user status
#[derive(Debug, Deserialize)]
pub struct UpdateUserStatusRequest {
    pub is_active: bool,
}

/// Request to change password
#[derive(Debug, Deserialize)]
pub struct ChangePasswordRequest {
    pub current_password: String,
    pub new_password: String,
}

/// Request to reset password (admin action)
#[derive(Debug, Deserialize)]
pub struct ResetPasswordRequest {
    pub new_password: String,
}

/// Login request
#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

/// Public response for user data
#[derive(Debug, Serialize)]
pub struct UserResponse {
    pub id: Uuid,
    pub tenant_id: Option<Uuid>,
    pub unit_id: Option<Uuid>,
    pub name: String,
    pub email: String,
    pub phone: Option<String>,
    pub role: String,
    pub avatar_url: Option<String>,
    pub is_active: bool,
    pub personas: Vec<PersonaInfo>,
}

/// Persona info for user response
#[derive(Debug, Serialize, Clone, FromRow)]
pub struct PersonaInfo {
    pub id: Uuid,
    pub name: String,
    pub display_name: String,
}

impl User {
    pub fn to_response(self, personas: Vec<PersonaInfo>) -> UserResponse {
        UserResponse {
            id: self.id,
            tenant_id: self.tenant_id,
            unit_id: self.unit_id,
            name: self.name,
            email: self.email,
            phone: self.phone,
            role: self.role,
            avatar_url: self.avatar_url,
            is_active: self.is_active,
            personas,
        }
    }
}

/// Detailed response for admins (includes permissions and metadata)
#[derive(Debug, Serialize)]
pub struct UserDetailResponse {
    pub id: Uuid,
    pub tenant_id: Option<Uuid>,
    pub unit_id: Option<Uuid>,
    pub name: String,
    pub email: String,
    pub phone: Option<String>,
    pub role: String,
    pub avatar_url: Option<String>,
    pub permissions: Option<serde_json::Value>,
    pub is_active: bool,
    pub last_access_at: Option<DateTime<Utc>>,
    pub created_by: Option<Uuid>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub personas: Vec<PersonaInfo>,
}

impl User {
    pub fn to_detail_response(self, personas: Vec<PersonaInfo>) -> UserDetailResponse {
        UserDetailResponse {
            id: self.id,
            tenant_id: self.tenant_id,
            unit_id: self.unit_id,
            name: self.name,
            email: self.email,
            phone: self.phone,
            role: self.role,
            avatar_url: self.avatar_url,
            permissions: self.permissions,
            is_active: self.is_active,
            last_access_at: self.last_access_at,
            created_by: self.created_by,
            created_at: self.created_at,
            updated_at: self.updated_at,
            personas,
        }
    }
}
