//! User HTTP Integration Tests
//!
//! Testes de integração HTTP para usuários seguindo TESTING_GUIDELINES.md
//!
//! Cobertura:
//! 1. CRUD Operations - list, read, update via HTTP (create via invites)
//! 2. Multi-tenant Isolation - tenant A não vê dados do tenant B
//! 3. Permission Tests - roles e acesso por permissão
//! 4. Authentication Tests - 401 para não autenticados
//! 5. Validation Tests - 400/422 para dados inválidos
//! 6. Error Tests - 404 para recursos inexistentes

mod common;

use axum::http::StatusCode;
use common::{TestApp, fixtures};
use serde_json::{Value, json};

// ============================================================================
// CRUD Tests
// ============================================================================

mod crud_tests {
    use super::*;

    #[tokio::test]
    async fn test_list_users() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app.get_with_auth("/api/v1/users", &token).await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        assert!(json["users"].is_array());
        assert!(json["users"].as_array().unwrap().len() > 0);
    }

    #[tokio::test]
    async fn test_list_users_with_pagination() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth("/api/v1/users?limit=5&offset=0", &token)
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        assert!(json["users"].is_array());
        assert!(json["pagination"]["limit"].as_i64() == Some(5));
    }

    #[tokio::test]
    async fn test_list_users_filter_by_role() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth("/api/v1/users?role=employee", &token)
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        let users = json["users"].as_array().unwrap();

        // All returned users should be employees
        for user in users {
            assert_eq!(user["role"], "employee");
        }
    }

    #[tokio::test]
    async fn test_get_user_by_id() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(
                &format!("/api/v1/users/{}", fixtures::USER_RESTAURANT_MANAGER),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        assert_eq!(
            json["user"]["id"],
            fixtures::USER_RESTAURANT_MANAGER.to_string()
        );
    }

    #[tokio::test]
    async fn test_get_me() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app.get_with_auth("/api/v1/users/me", &token).await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        assert_eq!(
            json["user"]["id"],
            fixtures::USER_RESTAURANT_ADMIN.to_string()
        );
        assert_eq!(json["user"]["email"], fixtures::EMAIL_RESTAURANT_ADMIN);
    }

    #[tokio::test]
    async fn test_update_user() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .put_json_with_auth(
                &format!("/api/v1/users/{}", fixtures::USER_RESTAURANT_MANAGER),
                json!({
                    "name": "Maria Atualizada",
                    "phone": "(11) 99999-0000"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        assert_eq!(json["user"]["name"], "Maria Atualizada");
    }

    #[tokio::test]
    async fn test_update_user_status() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Use a user that won't affect other tests - use the kitchen employee
        // Deactivate
        let response = app
            .patch_json_with_auth(
                &format!(
                    "/api/v1/users/{}/status",
                    fixtures::USER_RESTAURANT_EMPLOYEE_KITCHEN
                ),
                json!({
                    "is_active": false
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        assert_eq!(json["user"]["is_active"], false);

        // Reactivate to not affect other tests
        app.patch_json_with_auth(
            &format!(
                "/api/v1/users/{}/status",
                fixtures::USER_RESTAURANT_EMPLOYEE_KITCHEN
            ),
            json!({
                "is_active": true
            }),
            &token,
        )
        .await;
    }

    #[tokio::test]
    async fn test_update_user_role() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Use cashier employee to avoid affecting waiter login in other tests
        // Change role to manager
        let response = app
            .patch_json_with_auth(
                &format!(
                    "/api/v1/users/{}/role",
                    fixtures::USER_RESTAURANT_EMPLOYEE_CASHIER
                ),
                json!({
                    "role": "manager"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        assert_eq!(json["user"]["role"], "manager");

        // Revert to employee
        app.patch_json_with_auth(
            &format!(
                "/api/v1/users/{}/role",
                fixtures::USER_RESTAURANT_EMPLOYEE_CASHIER
            ),
            json!({
                "role": "employee"
            }),
            &token,
        )
        .await;
    }
}

// ============================================================================
// Permission Tests
// ============================================================================

mod permission_tests {
    use super::*;

    #[tokio::test]
    async fn test_admin_can_list_users() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app.get_with_auth("/api/v1/users", &token).await;

        assert_eq!(response.status, StatusCode::OK);
    }

    #[tokio::test]
    async fn test_manager_can_list_users() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_manager().await;

        let response = app.get_with_auth("/api/v1/users", &token).await;

        assert_eq!(response.status, StatusCode::OK);
    }

    #[tokio::test]
    async fn test_employee_cannot_list_users() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        let response = app.get_with_auth("/api/v1/users", &token).await;

        assert_eq!(response.status, StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn test_employee_can_get_own_profile() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        let response = app.get_with_auth("/api/v1/users/me", &token).await;

        assert_eq!(response.status, StatusCode::OK);
        let json: Value = response.json_value();
        assert_eq!(
            json["user"]["id"],
            fixtures::USER_RESTAURANT_EMPLOYEE_WAITER.to_string()
        );
    }

    #[tokio::test]
    async fn test_employee_cannot_get_other_user() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        let response = app
            .get_with_auth(
                &format!("/api/v1/users/{}", fixtures::USER_RESTAURANT_MANAGER),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn test_manager_cannot_update_user_role() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_manager().await;

        let response = app
            .patch_json_with_auth(
                &format!(
                    "/api/v1/users/{}/role",
                    fixtures::USER_RESTAURANT_EMPLOYEE_WAITER
                ),
                json!({
                    "role": "manager"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn test_employee_cannot_update_other_user() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        let response = app
            .put_json_with_auth(
                &format!("/api/v1/users/{}", fixtures::USER_RESTAURANT_MANAGER),
                json!({
                    "name": "Hacked Name"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn test_employee_cannot_update_user_status() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        let response = app
            .patch_json_with_auth(
                &format!("/api/v1/users/{}/status", fixtures::USER_RESTAURANT_MANAGER),
                json!({
                    "is_active": false
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::FORBIDDEN);
    }
}

// ============================================================================
// Tenant Isolation Tests
// ============================================================================

mod tenant_isolation_tests {
    use super::*;

    #[tokio::test]
    async fn test_cannot_get_user_from_other_tenant() {
        let app = TestApp::new().await;
        // User from Restaurant tenant trying to access Pub tenant's user
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(
                &format!("/api/v1/users/{}", fixtures::USER_PUB_ADMIN),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_cannot_update_user_from_other_tenant() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .put_json_with_auth(
                &format!("/api/v1/users/{}", fixtures::USER_PUB_ADMIN),
                json!({
                    "name": "Hacked User"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_list_returns_only_own_tenant_users() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app.get_with_auth("/api/v1/users", &token).await;

        assert_eq!(response.status, StatusCode::OK);
        let json: Value = response.json_value();
        let users = json["users"].as_array().unwrap();

        // Verify all users belong to the same tenant
        for user in users {
            assert_eq!(
                user["tenant_id"],
                fixtures::TENANT_RESTAURANT.to_string(),
                "User should belong to TENANT_RESTAURANT"
            );
        }
    }

    #[tokio::test]
    async fn test_pub_admin_sees_only_pub_users() {
        let app = TestApp::new().await;
        let token = app.login_as_pub_admin().await;

        let response = app.get_with_auth("/api/v1/users", &token).await;

        assert_eq!(response.status, StatusCode::OK);
        let json: Value = response.json_value();
        let users = json["users"].as_array().unwrap();

        // Verify all users belong to Pub tenant
        for user in users {
            assert_eq!(
                user["tenant_id"],
                fixtures::TENANT_PUB.to_string(),
                "User should belong to TENANT_PUB"
            );
        }
    }
}

// ============================================================================
// Authentication Tests
// ============================================================================

mod auth_tests {
    use super::*;

    #[tokio::test]
    async fn test_unauthenticated_list_fails() {
        let app = TestApp::new().await;

        let response = app.get("/api/v1/users").await;

        assert_eq!(response.status, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn test_unauthenticated_get_fails() {
        let app = TestApp::new().await;

        let response = app
            .get(&format!(
                "/api/v1/users/{}",
                fixtures::USER_RESTAURANT_ADMIN
            ))
            .await;

        assert_eq!(response.status, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn test_unauthenticated_get_me_fails() {
        let app = TestApp::new().await;

        let response = app.get("/api/v1/users/me").await;

        assert_eq!(response.status, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn test_invalid_token_fails() {
        let app = TestApp::new().await;

        let response = app
            .get_with_auth("/api/v1/users", "invalid.token.here")
            .await;

        assert_eq!(response.status, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn test_malformed_token_fails() {
        let app = TestApp::new().await;

        let response = app.get_with_auth("/api/v1/users", "not-even-a-jwt").await;

        assert_eq!(response.status, StatusCode::UNAUTHORIZED);
    }
}

// ============================================================================
// Validation Tests
// ============================================================================

mod validation_tests {
    use super::*;

    #[tokio::test]
    async fn test_invalid_user_uuid() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app.get_with_auth("/api/v1/users/not-a-uuid", &token).await;

        assert_eq!(response.status, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn test_invalid_role_value() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .patch_json_with_auth(
                &format!(
                    "/api/v1/users/{}/role",
                    fixtures::USER_RESTAURANT_EMPLOYEE_WAITER
                ),
                json!({
                    "role": "invalid_role"
                }),
                &token,
            )
            .await;

        // Should fail validation
        assert!(
            response.status == StatusCode::BAD_REQUEST
                || response.status == StatusCode::UNPROCESSABLE_ENTITY,
            "Expected 400 or 422, got: {}",
            response.status
        );
    }
}

// ============================================================================
// Error Tests
// ============================================================================

mod error_tests {
    use super::*;
    use uuid::Uuid;

    #[tokio::test]
    async fn test_get_nonexistent_user() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let nonexistent_id = Uuid::new_v4();

        let response = app
            .get_with_auth(&format!("/api/v1/users/{}", nonexistent_id), &token)
            .await;

        assert_eq!(response.status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_update_nonexistent_user() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let nonexistent_id = Uuid::new_v4();

        let response = app
            .put_json_with_auth(
                &format!("/api/v1/users/{}", nonexistent_id),
                json!({
                    "name": "Updated"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::NOT_FOUND);
    }
}

// ============================================================================
// Response Structure Tests
// ============================================================================

mod response_structure_tests {
    use super::*;

    #[tokio::test]
    async fn test_user_response_has_all_fields() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(
                &format!("/api/v1/users/{}", fixtures::USER_RESTAURANT_MANAGER),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK);
        let json: Value = response.json_value();
        let user = &json["user"];

        // Required fields
        assert!(user.get("id").is_some(), "Missing id");
        assert!(user.get("tenant_id").is_some(), "Missing tenant_id");
        assert!(user.get("name").is_some(), "Missing name");
        assert!(user.get("email").is_some(), "Missing email");
        assert!(user.get("role").is_some(), "Missing role");
        assert!(user.get("is_active").is_some(), "Missing is_active");
        assert!(user.get("created_at").is_some(), "Missing created_at");
        // Should not expose password_hash
        assert!(
            user.get("password_hash").is_none(),
            "Should not expose password_hash"
        );
    }

    #[tokio::test]
    async fn test_list_response_structure() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app.get_with_auth("/api/v1/users", &token).await;

        assert_eq!(response.status, StatusCode::OK);
        let json: Value = response.json_value();

        assert!(
            json.get("users").is_some(),
            "Response should have 'users' array"
        );
        assert!(json["users"].is_array(), "users should be an array");
    }

    #[tokio::test]
    async fn test_me_response_structure() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app.get_with_auth("/api/v1/users/me", &token).await;

        assert_eq!(response.status, StatusCode::OK);
        let json: Value = response.json_value();

        assert!(json.get("user").is_some(), "Response should have 'user'");
        assert!(json["user"].get("id").is_some(), "User should have id");
        assert!(
            json["user"].get("email").is_some(),
            "User should have email"
        );
    }
}
