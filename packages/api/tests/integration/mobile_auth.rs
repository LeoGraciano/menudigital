//! Integration tests for Mobile Auth (T2.5)
//!
//! Tests the middleware helpers and DTO types for mobile authentication.
//! The actual `mobile_login` and `mobile_refresh` server functions require
//! a running Dioxus server context and are tested manually / via the REST API.
//!
//! These tests cover:
//! - `extract_bearer_token` middleware helper
//! - `MobileAuthResponse` / `MobileRefreshResponse` serialization
//! - `AuthUser` DTO construction from DB users
//!
//! Run: cargo test -p api --test integration_tests integration::mobile_auth

use api::functions::auth::{AuthUser, MobileAuthResponse, MobileRefreshResponse};
use api::middleware::auth::extract_bearer_token;

// ============================================================================
// Bearer token extraction tests
// ============================================================================

#[test]
fn test_extract_bearer_token_valid() {
    let result = extract_bearer_token(Some("Bearer my.jwt.token"));
    assert_eq!(result, Some("my.jwt.token".to_string()));
}

#[test]
fn test_extract_bearer_token_with_whitespace() {
    let result = extract_bearer_token(Some("Bearer   my.jwt.token  "));
    assert_eq!(result, Some("my.jwt.token".to_string()));
}

#[test]
fn test_extract_bearer_token_missing_scheme() {
    let result = extract_bearer_token(Some("my.jwt.token"));
    assert!(result.is_none(), "Should not parse token without 'Bearer ' prefix");
}

#[test]
fn test_extract_bearer_token_wrong_scheme() {
    let result = extract_bearer_token(Some("Basic dXNlcjpwYXNz"));
    assert!(result.is_none(), "Should not parse Basic auth as Bearer");
}

#[test]
fn test_extract_bearer_token_empty_header() {
    let result = extract_bearer_token(Some("Bearer "));
    assert!(result.is_none(), "Should return None for empty Bearer token");
}

#[test]
fn test_extract_bearer_token_none_header() {
    let result = extract_bearer_token(None);
    assert!(result.is_none(), "Should return None when header is missing");
}

#[test]
fn test_extract_bearer_token_lowercase_bearer() {
    // "Bearer" is case-sensitive per RFC 7235
    let result = extract_bearer_token(Some("bearer my.token"));
    assert!(result.is_none(), "Bearer scheme is case-sensitive");
}

// ============================================================================
// MobileAuthResponse serialization tests
// ============================================================================

#[test]
fn test_mobile_auth_response_serialization() {
    let response = MobileAuthResponse {
        user: AuthUser {
            id: "user-id".to_string(),
            tenant_id: Some("tenant-id".to_string()),
            unit_id: None,
            name: "João Silva".to_string(),
            email: "joao@bomsabor.com".to_string(),
            role: "employee".to_string(),
            avatar_url: None,
            personas: vec!["waiter".to_string()],
        },
        access_token: "access.jwt.token".to_string(),
        refresh_token: "refresh.jwt.token".to_string(),
        expires_in: 900,
    };

    let json = serde_json::to_string(&response).expect("Should serialize");
    let parsed: serde_json::Value = serde_json::from_str(&json).expect("Should parse");

    assert_eq!(parsed["access_token"], "access.jwt.token");
    assert_eq!(parsed["refresh_token"], "refresh.jwt.token");
    assert_eq!(parsed["expires_in"], 900);
    assert_eq!(parsed["user"]["email"], "joao@bomsabor.com");
    assert_eq!(parsed["user"]["personas"][0], "waiter");
}

#[test]
fn test_mobile_refresh_response_serialization() {
    let response = MobileRefreshResponse {
        access_token: "new.access.token".to_string(),
        expires_in: 900,
    };

    let json = serde_json::to_string(&response).expect("Should serialize");
    let parsed: serde_json::Value = serde_json::from_str(&json).expect("Should parse");

    assert_eq!(parsed["access_token"], "new.access.token");
    assert_eq!(parsed["expires_in"], 900);
}

#[test]
fn test_mobile_auth_response_deserialization() {
    let json = r#"{
        "user": {
            "id": "u1",
            "tenant_id": null,
            "unit_id": null,
            "name": "Admin",
            "email": "admin@example.com",
            "role": "platform_admin",
            "avatar_url": null,
            "personas": []
        },
        "access_token": "tok",
        "refresh_token": "ref",
        "expires_in": 3600
    }"#;

    let response: MobileAuthResponse = serde_json::from_str(json).expect("Should deserialize");
    assert_eq!(response.expires_in, 3600);
    assert_eq!(response.user.role, "platform_admin");
    assert!(response.user.personas.is_empty());
}

// ============================================================================
// Auth user construction from DB records
// ============================================================================

#[tokio::test]
async fn test_auth_user_from_fixture_user() {
    use api::repositories::user_repository;
    use crate::common::create_test_pool;
    use uuid::Uuid;

    let pool = create_test_pool().await;

    let user_id = Uuid::parse_str("11111111-0000-0000-0000-000000000001").unwrap();
    let user = user_repository::find_by_id(&pool, user_id)
        .await
        .expect("query failed")
        .expect("user not found");

    // Simulate building AuthUser from DB record (as mobile_login does)
    let auth_user = AuthUser {
        id: user.id.to_string(),
        tenant_id: user.tenant_id.map(|id| id.to_string()),
        unit_id: user.unit_id.map(|id| id.to_string()),
        name: user.name.clone(),
        email: user.email.clone(),
        role: user.role.clone(),
        avatar_url: user.avatar_url.clone(),
        personas: vec![],
    };

    assert!(!auth_user.id.is_empty());
    assert!(!auth_user.email.is_empty());
    assert!(!auth_user.role.is_empty());
    assert!(auth_user.tenant_id.is_some());
}
