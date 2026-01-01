//! Authentication Server Functions
//!
//! Server-side authentication logic.

use dioxus::prelude::*;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

// ============================================================================
// Types
// ============================================================================

/// Login request
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

/// Login response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoginResponse {
    pub user: AuthUser,
    pub token: String,
}

/// Authenticated user info
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct AuthUser {
    pub id: Uuid,
    pub tenant_id: Option<Uuid>,
    pub unit_id: Option<Uuid>,
    pub name: String,
    pub email: String,
    pub role: String,
    pub avatar_url: Option<String>,
}

/// Auth error
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthError {
    pub code: String,
    pub message: String,
}

// ============================================================================
// Server Functions
// ============================================================================

/// Login with email and password
#[server(Login)]
pub async fn login(email: String, password: String) -> Result<LoginResponse, ServerFnError> {
    // TODO: Implement actual authentication against backend API
    // For now, return mock data for development

    // Validate input
    if email.is_empty() || password.is_empty() {
        return Err(ServerFnError::new("Email e senha sao obrigatorios"));
    }

    // Mock authentication - replace with actual API call
    if email == "admin@menudigital.com" && password == "admin123" {
        Ok(LoginResponse {
            user: AuthUser {
                id: Uuid::new_v4(),
                tenant_id: Some(Uuid::new_v4()),
                unit_id: Some(Uuid::new_v4()),
                name: "Administrador".to_string(),
                email: email.clone(),
                role: "tenant_admin".to_string(),
                avatar_url: None,
            },
            token: "mock_jwt_token".to_string(),
        })
    } else if email == "garcom@menudigital.com" && password == "garcom123" {
        Ok(LoginResponse {
            user: AuthUser {
                id: Uuid::new_v4(),
                tenant_id: Some(Uuid::new_v4()),
                unit_id: Some(Uuid::new_v4()),
                name: "Garcom".to_string(),
                email: email.clone(),
                role: "employee".to_string(),
                avatar_url: None,
            },
            token: "mock_jwt_token_garcom".to_string(),
        })
    } else {
        Err(ServerFnError::new("Email ou senha invalidos"))
    }
}

/// Logout - invalidate session
#[server(Logout)]
pub async fn logout() -> Result<(), ServerFnError> {
    // TODO: Invalidate session/token on backend
    Ok(())
}

/// Get current authenticated user
#[server(GetCurrentUser)]
pub async fn get_current_user() -> Result<Option<AuthUser>, ServerFnError> {
    // TODO: Verify token and return user from session
    // For now, return None (not authenticated)
    Ok(None)
}

/// Refresh authentication token
#[server(RefreshToken)]
pub async fn refresh_token() -> Result<String, ServerFnError> {
    // TODO: Implement token refresh
    Err(ServerFnError::new("Token refresh not implemented"))
}
