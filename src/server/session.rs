//! Session Management
//!
//! Server-side session handling types and helpers.
//! NOTE: Currently disabled while we evaluate Dioxus 0.7 session integration options.
//! The auth module falls back to JWT-based authentication.
//!
//! This module is prepared for when server-side sessions are implemented.
//! Currently all authentication is handled via JWT tokens.

#![allow(dead_code)]

use serde::{Deserialize, Serialize};
use thiserror::Error;
use uuid::Uuid;

use dioxus::prelude::ServerFnError;

/// Session keys for stored data
pub mod keys {
    pub const USER_ID: &str = "user_id";
    pub const TENANT_ID: &str = "tenant_id";
    pub const UNIT_ID: &str = "unit_id";
    pub const ROLE: &str = "role";
    pub const PERSONAS: &str = "personas";
    pub const USER_NAME: &str = "user_name";
    pub const USER_EMAIL: &str = "user_email";
}

/// Session errors
#[derive(Error, Debug)]
pub enum SessionError {
    #[error("Not authenticated")]
    NotAuthenticated,

    #[error("Session expired")]
    SessionExpired,

    #[error("Session error: {0}")]
    Internal(String),

    #[error("Invalid session data")]
    InvalidData,

    #[error("Sessions not enabled")]
    NotEnabled,
}

impl From<SessionError> for ServerFnError {
    fn from(err: SessionError) -> Self {
        ServerFnError::new(err.to_string())
    }
}

/// Authenticated user data stored in session
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionUser {
    pub id: Uuid,
    pub tenant_id: Option<Uuid>,
    pub unit_id: Option<Uuid>,
    pub name: String,
    pub email: String,
    pub role: String,
    pub personas: Vec<String>,
}

impl SessionUser {
    /// Check if user is a super admin (can access any tenant)
    pub fn is_super_admin(&self) -> bool {
        self.role == "super_admin"
    }

    /// Check if user is a staff admin
    pub fn is_staff_admin(&self) -> bool {
        self.role == "staff_admin" || self.role == "super_admin"
    }

    /// Check if user is a tenant admin
    pub fn is_tenant_admin(&self) -> bool {
        matches!(
            self.role.as_str(),
            "tenant_admin" | "tenant_staff" | "super_admin" | "staff_admin"
        )
    }

    /// Check if user has a specific persona
    pub fn has_persona(&self, persona: &str) -> bool {
        self.personas.iter().any(|p| p == persona)
    }

    /// Check if user can access a specific tenant
    pub fn can_access_tenant(&self, tenant_id: Uuid) -> bool {
        self.is_super_admin() || self.tenant_id == Some(tenant_id)
    }

    /// Check if user can access a specific unit
    pub fn can_access_unit(&self, unit_id: Uuid) -> bool {
        self.is_super_admin() || self.unit_id.is_none() || self.unit_id == Some(unit_id)
    }
}

/// Get the authenticated user from the current session
///
/// NOTE: Currently returns NotEnabled as sessions are not yet integrated.
/// The auth module uses JWT-based authentication as fallback.
pub async fn get_session_user() -> Result<Option<SessionUser>, SessionError> {
    // Sessions not enabled - auth.rs uses JWT fallback
    Err(SessionError::NotEnabled)
}

/// Require an authenticated user, returning error if not authenticated
pub async fn require_session_user() -> Result<SessionUser, SessionError> {
    // Sessions not enabled - auth.rs uses JWT fallback
    Err(SessionError::NotEnabled)
}

/// Save user data to session after login
///
/// NOTE: Currently a no-op as sessions are not yet integrated.
pub async fn save_user_to_session(_user: &SessionUser) -> Result<(), SessionError> {
    // Sessions not enabled - auth.rs uses JWT which stores auth in tokens
    Ok(())
}

/// Clear the session (logout)
///
/// NOTE: Currently a no-op as sessions are not yet integrated.
pub async fn clear_session() -> Result<(), SessionError> {
    // Sessions not enabled - logout handled by client clearing tokens
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_session_user_is_super_admin() {
        let user = SessionUser {
            id: Uuid::new_v4(),
            tenant_id: None,
            unit_id: None,
            name: "Admin".to_string(),
            email: "admin@test.com".to_string(),
            role: "super_admin".to_string(),
            personas: vec![],
        };
        assert!(user.is_super_admin());
        assert!(user.is_staff_admin());
        assert!(user.is_tenant_admin());
    }

    #[test]
    fn test_session_user_tenant_access() {
        let tenant_id = Uuid::new_v4();
        let other_tenant = Uuid::new_v4();

        let user = SessionUser {
            id: Uuid::new_v4(),
            tenant_id: Some(tenant_id),
            unit_id: None,
            name: "User".to_string(),
            email: "user@test.com".to_string(),
            role: "employee".to_string(),
            personas: vec!["waiter".to_string()],
        };

        assert!(user.can_access_tenant(tenant_id));
        assert!(!user.can_access_tenant(other_tenant));
        assert!(user.has_persona("waiter"));
        assert!(!user.has_persona("kitchen"));
    }

    #[test]
    fn test_super_admin_can_access_any_tenant() {
        let user = SessionUser {
            id: Uuid::new_v4(),
            tenant_id: None,
            unit_id: None,
            name: "Super".to_string(),
            email: "super@test.com".to_string(),
            role: "super_admin".to_string(),
            personas: vec![],
        };

        let any_tenant = Uuid::new_v4();
        assert!(user.can_access_tenant(any_tenant));
    }
}
