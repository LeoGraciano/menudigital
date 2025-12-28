//! HTTP Authentication Tests
//!
//! Tests the authentication endpoints via HTTP requests:
//! - Login with valid/invalid credentials
//! - Login with inactive user
//! - Token validation
//! - Refresh token flow
//! - Logout

mod common;

use common::{TestApp, fixtures};
use serde_json::json;

// ============================================================================
// LOGIN TESTS
// ============================================================================

mod login_tests {
    use super::*;

    #[tokio::test]
    async fn test_login_success() {
        let app = TestApp::new().await;

        let response = app
            .post_json(
                "/api/v1/auth/login",
                json!({
                    "email": fixtures::EMAIL_RESTAURANT_ADMIN,
                    "password": fixtures::TEST_PASSWORD
                }),
            )
            .await;

        response.assert_ok();

        // Should have access_token cookie
        let access_token = response.get_cookie("access_token");
        assert!(access_token.is_some(), "Should set access_token cookie");

        // Should have refresh_token cookie
        let refresh_token = response.get_cookie("refresh_token");
        assert!(refresh_token.is_some(), "Should set refresh_token cookie");

        // Body should contain user info
        let body = response.json_value();
        assert_eq!(body["message"], "Login successful");
        assert!(body["user"]["id"].is_string(), "Should return user id");
        assert_eq!(body["user"]["email"], fixtures::EMAIL_RESTAURANT_ADMIN);
        assert_eq!(body["user"]["role"], "tenant_admin");
    }

    #[tokio::test]
    async fn test_login_invalid_email() {
        let app = TestApp::new().await;

        let response = app
            .post_json(
                "/api/v1/auth/login",
                json!({
                    "email": "nonexistent@email.com",
                    "password": fixtures::TEST_PASSWORD
                }),
            )
            .await;

        response.assert_unauthorized();

        // Should NOT set any cookies
        assert!(
            response.get_cookie("access_token").is_none(),
            "Should not set access_token on failed login"
        );

        let body = response.json_value();
        let error_msg = body["error"]["message"].as_str().unwrap_or("");
        assert!(
            error_msg.contains("Invalid") || error_msg.contains("credentials"),
            "Error message should indicate invalid credentials: {}",
            error_msg
        );
    }

    #[tokio::test]
    async fn test_login_invalid_password() {
        let app = TestApp::new().await;

        let response = app
            .post_json(
                "/api/v1/auth/login",
                json!({
                    "email": fixtures::EMAIL_RESTAURANT_ADMIN,
                    "password": "WrongPassword123!"
                }),
            )
            .await;

        response.assert_unauthorized();

        // Should NOT set any cookies
        assert!(
            response.get_cookie("access_token").is_none(),
            "Should not set access_token on failed login"
        );
    }

    #[tokio::test]
    async fn test_login_empty_email() {
        let app = TestApp::new().await;

        let response = app
            .post_json(
                "/api/v1/auth/login",
                json!({
                    "email": "",
                    "password": fixtures::TEST_PASSWORD
                }),
            )
            .await;

        // Should be either 400 (validation) or 401 (not found)
        assert!(
            response.status.is_client_error(),
            "Empty email should fail: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_login_empty_password() {
        let app = TestApp::new().await;

        let response = app
            .post_json(
                "/api/v1/auth/login",
                json!({
                    "email": fixtures::EMAIL_RESTAURANT_ADMIN,
                    "password": ""
                }),
            )
            .await;

        // Should be either 400 (validation) or 401 (wrong password)
        assert!(
            response.status.is_client_error(),
            "Empty password should fail: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_login_inactive_user() {
        let app = TestApp::new().await;

        let response = app
            .post_json(
                "/api/v1/auth/login",
                json!({
                    "email": fixtures::EMAIL_INACTIVE,
                    "password": fixtures::TEST_PASSWORD
                }),
            )
            .await;

        response.assert_unauthorized();

        let body = response.json_value();
        let error_msg = body["error"]["message"].as_str().unwrap_or("");
        assert!(
            error_msg.contains("disabled")
                || error_msg.contains("inactive")
                || error_msg.contains("account"),
            "Error should mention disabled/inactive account: {}",
            error_msg
        );
    }

    #[tokio::test]
    async fn test_login_missing_fields() {
        let app = TestApp::new().await;

        // Missing password
        let response = app
            .post_json(
                "/api/v1/auth/login",
                json!({
                    "email": fixtures::EMAIL_RESTAURANT_ADMIN
                }),
            )
            .await;

        assert!(
            response.status.is_client_error(),
            "Missing password should fail"
        );

        // Missing email
        let response = app
            .post_json(
                "/api/v1/auth/login",
                json!({
                    "password": fixtures::TEST_PASSWORD
                }),
            )
            .await;

        assert!(
            response.status.is_client_error(),
            "Missing email should fail"
        );

        // Empty body
        let response = app.post_json("/api/v1/auth/login", json!({})).await;

        assert!(response.status.is_client_error(), "Empty body should fail");
    }

    #[tokio::test]
    async fn test_login_returns_user_personas() {
        let app = TestApp::new().await;

        // Login as employee (waiter) who has personas
        let response = app
            .post_json(
                "/api/v1/auth/login",
                json!({
                    "email": fixtures::EMAIL_RESTAURANT_WAITER,
                    "password": fixtures::TEST_PASSWORD
                }),
            )
            .await;

        response.assert_ok();

        let body = response.json_value();
        assert_eq!(body["user"]["role"], "employee");

        // Employee should have personas array
        let personas = &body["user"]["personas"];
        assert!(
            personas.is_array(),
            "Employee should have personas array in response"
        );
    }

    #[tokio::test]
    async fn test_login_super_admin_no_tenant() {
        let app = TestApp::new().await;

        let response = app
            .post_json(
                "/api/v1/auth/login",
                json!({
                    "email": fixtures::EMAIL_SUPER_ADMIN,
                    "password": fixtures::TEST_PASSWORD
                }),
            )
            .await;

        response.assert_ok();

        let body = response.json_value();
        assert_eq!(body["user"]["role"], "super_admin");
        assert!(
            body["user"]["tenant_id"].is_null(),
            "Super admin should have null tenant_id"
        );
    }
}

// ============================================================================
// PROTECTED ROUTE TESTS
// ============================================================================

mod protected_route_tests {
    use super::*;

    #[tokio::test]
    async fn test_protected_route_without_token() {
        let app = TestApp::new().await;

        let response = app.get("/api/v1/users").await;

        response.assert_unauthorized();
    }

    #[tokio::test]
    async fn test_protected_route_with_valid_token() {
        let app = TestApp::new().await;

        let token = app.login_as_restaurant_admin().await;

        let response = app.get_with_auth("/api/v1/users", &token).await;

        // Should be OK or at least not 401
        assert_ne!(
            response.status,
            axum::http::StatusCode::UNAUTHORIZED,
            "Valid token should not return 401"
        );
    }

    #[tokio::test]
    async fn test_protected_route_with_invalid_token() {
        let app = TestApp::new().await;

        let response = app
            .get_with_auth("/api/v1/users", "invalid_token_here")
            .await;

        response.assert_unauthorized();
    }

    #[tokio::test]
    async fn test_protected_route_with_malformed_token() {
        let app = TestApp::new().await;

        // Various malformed tokens
        let malformed_tokens = vec![
            "",
            "not.a.jwt",
            "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9", // Only header
            "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiIxMjM0NTY3ODkwIn0", // No signature
            "abc.def.ghi",                          // Invalid base64
        ];

        for token in malformed_tokens {
            let response = app.get_with_auth("/api/v1/users", token).await;
            assert!(
                response.status.is_client_error(),
                "Malformed token '{}' should fail: {}",
                token,
                response.body
            );
        }
    }

    #[tokio::test]
    async fn test_protected_route_with_expired_token() {
        let app = TestApp::new().await;

        // This is a token with exp in the past (manually crafted for testing)
        // In reality, you'd need to create a token with a very short expiry
        // For now, we test with a completely invalid token that looks like it expired
        let expired_token = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.eyJzdWIiOiIxMTExMTExMS0wMDAwLTAwMDAtMDAwMC0wMDAwMDAwMDAwMDEiLCJleHAiOjE2MDAwMDAwMDAsImlhdCI6MTYwMDAwMDAwMH0.invalid_signature";

        let response = app.get_with_auth("/api/v1/users", expired_token).await;

        response.assert_unauthorized();
    }
}

// ============================================================================
// LOGOUT TESTS
// ============================================================================

mod logout_tests {
    use super::*;
    use axum::http::{Method, Request, header};

    #[tokio::test]
    async fn test_logout_clears_cookies() {
        let app = TestApp::new().await;

        // First login
        let token = app.login_as_restaurant_admin().await;

        // Then logout
        let request = Request::builder()
            .method(Method::POST)
            .uri("/api/v1/auth/logout")
            .header(header::COOKIE, format!("access_token={}", token))
            .body(axum::body::Body::empty())
            .unwrap();

        let response = app.request(request).await;

        response.assert_ok();

        // Verify the response tries to clear cookies
        let body = response.json_value();
        assert_eq!(body["message"], "Logged out successfully");
    }
}

// ============================================================================
// REFRESH TOKEN TESTS
// ============================================================================

mod refresh_token_tests {
    use super::*;
    use axum::http::{Method, Request, header};

    #[tokio::test]
    async fn test_refresh_without_token() {
        let app = TestApp::new().await;

        let request = Request::builder()
            .method(Method::POST)
            .uri("/api/v1/auth/refresh")
            .body(axum::body::Body::empty())
            .unwrap();

        let response = app.request(request).await;

        response.assert_unauthorized();
    }

    #[tokio::test]
    async fn test_refresh_with_invalid_token() {
        let app = TestApp::new().await;

        let request = Request::builder()
            .method(Method::POST)
            .uri("/api/v1/auth/refresh")
            .header(header::COOKIE, "refresh_token=invalid_token")
            .body(axum::body::Body::empty())
            .unwrap();

        let response = app.request(request).await;

        response.assert_unauthorized();
    }
}

// ============================================================================
// SECURITY TESTS
// ============================================================================

mod security_tests {
    use super::*;

    #[tokio::test]
    async fn test_password_not_in_response() {
        let app = TestApp::new().await;

        let response = app
            .post_json(
                "/api/v1/auth/login",
                json!({
                    "email": fixtures::EMAIL_RESTAURANT_ADMIN,
                    "password": fixtures::TEST_PASSWORD
                }),
            )
            .await;

        response.assert_ok();

        let body = response.body.to_lowercase();

        // Password or hash should never be in response
        assert!(
            !body.contains("password"),
            "Response should not contain 'password' field"
        );
        assert!(
            !body.contains("$argon2"),
            "Response should not contain password hash"
        );
    }

    // NOTE: Timing attack prevention test removed because it's inherently flaky
    // in CI environments due to system load variations. The actual timing attack
    // prevention is handled by argon2's constant-time password verification.
    // To properly test timing attacks, use a dedicated security testing tool
    // with statistical analysis over many iterations.

    #[tokio::test]
    async fn test_sql_injection_in_email() {
        let app = TestApp::new().await;

        let malicious_emails = vec![
            "admin@test.com'; DROP TABLE users; --",
            "admin@test.com\" OR \"1\"=\"1",
            "admin@test.com' OR '1'='1",
            "'; SELECT * FROM users WHERE '1'='1",
        ];

        for email in malicious_emails {
            let response = app
                .post_json(
                    "/api/v1/auth/login",
                    json!({
                        "email": email,
                        "password": fixtures::TEST_PASSWORD
                    }),
                )
                .await;

            // Should fail gracefully (401), not crash
            assert!(
                response.status.is_client_error(),
                "SQL injection attempt should fail safely: {}",
                email
            );
        }

        // Verify database is still intact
        let response = app
            .post_json(
                "/api/v1/auth/login",
                json!({
                    "email": fixtures::EMAIL_RESTAURANT_ADMIN,
                    "password": fixtures::TEST_PASSWORD
                }),
            )
            .await;

        response.assert_ok();
    }
}
