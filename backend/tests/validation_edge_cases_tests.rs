//! Validation Edge Cases Tests
//!
//! Tests for edge cases in validation following TESTING_GUIDELINES.md:
//! - Invalid UUID format (Section 3, line 216-225)
//! - Expired token (Section 5, line 813-824)
//! - Super admin cross-tenant access (Section 2, line 108)
//! - Field size validation (Section 3, line 467)
//!
//! Cobertura:
//! - [x] Invalid UUID format returns 400
//! - [x] Expired token returns 401
//! - [x] Super admin can access any tenant's resources
//! - [x] Field too long returns 400
//! - [x] Field too short returns 400

mod common;

use axum::http::StatusCode;
use common::{fixtures, TestApp};
use serde_json::{json, Value};

// ============================================================================
// INVALID UUID FORMAT TESTS
// All endpoints should return 400 BAD_REQUEST for invalid UUIDs
// ============================================================================

mod invalid_uuid_tests {
    use super::*;

    #[tokio::test]
    async fn test_get_tag_with_invalid_uuid_returns_400() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth("/api/v1/tags/not-a-valid-uuid", &token)
            .await;

        assert_eq!(
            response.status,
            StatusCode::BAD_REQUEST,
            "Invalid UUID should return 400. Body: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_get_category_with_invalid_uuid_returns_400() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth("/api/v1/categories/xyz-invalid-uuid", &token)
            .await;

        assert_eq!(
            response.status,
            StatusCode::BAD_REQUEST,
            "Invalid UUID should return 400. Body: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_get_menu_item_with_invalid_uuid_returns_400() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth("/api/v1/menu-items/!!!invalid!!!", &token)
            .await;

        assert_eq!(
            response.status,
            StatusCode::BAD_REQUEST,
            "Invalid UUID should return 400. Body: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_get_order_with_invalid_uuid_returns_400() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth("/api/v1/orders/12345", &token)
            .await;

        assert_eq!(
            response.status,
            StatusCode::BAD_REQUEST,
            "Invalid UUID should return 400. Body: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_get_tab_with_invalid_uuid_returns_400() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth("/api/v1/tabs/abc", &token)
            .await;

        assert_eq!(
            response.status,
            StatusCode::BAD_REQUEST,
            "Invalid UUID should return 400. Body: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_get_session_with_invalid_uuid_returns_400() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth("/api/v1/sessions/invalid-uuid-format", &token)
            .await;

        assert_eq!(
            response.status,
            StatusCode::BAD_REQUEST,
            "Invalid UUID should return 400. Body: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_get_user_with_invalid_uuid_returns_400() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth("/api/v1/users/user123", &token)
            .await;

        assert_eq!(
            response.status,
            StatusCode::BAD_REQUEST,
            "Invalid UUID should return 400. Body: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_get_kds_station_with_invalid_uuid_returns_400() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth("/api/v1/kds/stations/invalid", &token)
            .await;

        assert_eq!(
            response.status,
            StatusCode::BAD_REQUEST,
            "Invalid UUID should return 400. Body: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_update_with_invalid_uuid_in_body_returns_400() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Try to create order with invalid menu_item_id
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/orders", fixtures::TAB_OPEN_JOAO),
                json!({
                    "items": [
                        {
                            "menu_item_id": "not-a-uuid",
                            "quantity": 1
                        }
                    ]
                }),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::BAD_REQUEST,
            "Invalid UUID in body should return 400. Body: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_delete_with_invalid_uuid_returns_400() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .delete_with_auth("/api/v1/tags/delete-me-123", &token)
            .await;

        assert_eq!(
            response.status,
            StatusCode::BAD_REQUEST,
            "Invalid UUID in DELETE should return 400. Body: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_patch_with_invalid_uuid_returns_400() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .patch_json_with_auth(
                "/api/v1/tags/patch-invalid",
                json!({"is_active": false}),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::BAD_REQUEST,
            "Invalid UUID in PATCH should return 400. Body: {}",
            response.body
        );
    }
}

// ============================================================================
// EXPIRED TOKEN TESTS
// ============================================================================

mod expired_token_tests {
    use super::*;

    #[tokio::test]
    async fn test_expired_token_returns_401() {
        let app = TestApp::new().await;

        // This is an obviously expired/invalid JWT token
        // (The signature is invalid, but even if valid, the exp claim would be in the past)
        let expired_token = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.\
            eyJzdWIiOiIxMjM0NTY3ODkwIiwiZXhwIjoxfQ.\
            invalid_signature_here";

        let response = app
            .get_with_auth("/api/v1/tags", expired_token)
            .await;

        assert_eq!(
            response.status,
            StatusCode::UNAUTHORIZED,
            "Expired/invalid token should return 401. Body: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_malformed_token_returns_401() {
        let app = TestApp::new().await;

        let response = app
            .get_with_auth("/api/v1/tags", "not.a.jwt")
            .await;

        assert_eq!(
            response.status,
            StatusCode::UNAUTHORIZED,
            "Malformed token should return 401. Body: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_empty_token_returns_401() {
        let app = TestApp::new().await;

        let response = app.get_with_auth("/api/v1/tags", "").await;

        assert_eq!(
            response.status,
            StatusCode::UNAUTHORIZED,
            "Empty token should return 401. Body: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_token_with_invalid_signature_returns_401() {
        let app = TestApp::new().await;

        // Valid JWT structure but with wrong signature
        let token_wrong_sig = "eyJhbGciOiJIUzI1NiIsInR5cCI6IkpXVCJ9.\
            eyJzdWIiOiJ0ZXN0IiwiZXhwIjo5OTk5OTk5OTk5fQ.\
            wrongsignature";

        let response = app
            .get_with_auth("/api/v1/tags", token_wrong_sig)
            .await;

        assert_eq!(
            response.status,
            StatusCode::UNAUTHORIZED,
            "Token with wrong signature should return 401. Body: {}",
            response.body
        );
    }
}

// ============================================================================
// SUPER ADMIN CROSS-TENANT ACCESS TESTS
// Super admin should be able to access resources from any tenant
// ============================================================================

mod super_admin_cross_tenant_tests {
    use super::*;

    #[tokio::test]
    async fn test_super_admin_can_list_all_tenants() {
        let app = TestApp::new().await;
        let token = app.login_as_super_admin().await;

        let response = app.get_with_auth("/api/v1/tenants", &token).await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let body: Value = response.json();
        let empty_vec = vec![];
        let tenants = body["tenants"].as_array().unwrap_or(&empty_vec);

        // Should see multiple tenants
        assert!(
            tenants.len() >= 3,
            "Super admin should see all tenants. Found: {}",
            tenants.len()
        );
    }

    #[tokio::test]
    async fn test_super_admin_can_get_restaurant_tenant() {
        let app = TestApp::new().await;
        let token = app.login_as_super_admin().await;

        let response = app
            .get_with_auth(
                &format!("/api/v1/tenants/{}", fixtures::TENANT_RESTAURANT),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
    }

    #[tokio::test]
    async fn test_super_admin_can_get_pub_tenant() {
        let app = TestApp::new().await;
        let token = app.login_as_super_admin().await;

        let response = app
            .get_with_auth(
                &format!("/api/v1/tenants/{}", fixtures::TENANT_PUB),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
    }

    #[tokio::test]
    async fn test_super_admin_can_get_hybrid_tenant() {
        let app = TestApp::new().await;
        let token = app.login_as_super_admin().await;

        let response = app
            .get_with_auth(
                &format!("/api/v1/tenants/{}", fixtures::TENANT_HYBRID),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
    }

    #[tokio::test]
    async fn test_super_admin_can_list_users_across_tenants() {
        let app = TestApp::new().await;
        let token = app.login_as_super_admin().await;

        // List all users (super admin sees all)
        let response = app.get_with_auth("/api/v1/users", &token).await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let body: Value = response.json();
        let empty_vec = vec![];
        let users = body["users"].as_array().unwrap_or(&empty_vec);

        // Should see users from multiple tenants
        assert!(
            users.len() >= 5,
            "Super admin should see users from all tenants. Found: {}",
            users.len()
        );
    }

    #[tokio::test]
    async fn test_super_admin_can_create_tenant() {
        let app = TestApp::new().await;
        let token = app.login_as_super_admin().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/tenants",
                json!({
                    "name": "Test Tenant Created by Super Admin",
                    "slug": "test-super-admin-tenant",
                    "business_type": "restaurant"
                }),
                &token,
            )
            .await;

        // Should succeed or conflict if already exists
        assert!(
            response.status == StatusCode::CREATED || response.status == StatusCode::CONFLICT,
            "Super admin should be able to create tenants. Got: {} - {}",
            response.status,
            response.body
        );
    }

    #[tokio::test]
    async fn test_tenant_admin_cannot_access_other_tenant() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Restaurant admin trying to get Pub's details
        let response = app
            .get_with_auth(
                &format!("/api/v1/tenants/{}", fixtures::TENANT_PUB),
                &token,
            )
            .await;

        // Should be forbidden or not found
        assert!(
            response.status == StatusCode::FORBIDDEN
                || response.status == StatusCode::NOT_FOUND,
            "Tenant admin should not access other tenant. Got: {}",
            response.status
        );
    }

    #[tokio::test]
    async fn test_tenant_admin_cannot_list_all_tenants() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app.get_with_auth("/api/v1/tenants", &token).await;

        // Should be forbidden or only return own tenant
        if response.status == StatusCode::OK {
            let body: Value = response.json();
            let empty_vec = vec![];
            let tenants = body["tenants"].as_array().unwrap_or(&empty_vec);

            // Should only see own tenant (1) or forbidden
            assert!(
                tenants.len() <= 1,
                "Tenant admin should only see own tenant"
            );
        } else {
            assert_eq!(response.status, StatusCode::FORBIDDEN);
        }
    }
}

// ============================================================================
// FIELD SIZE VALIDATION TESTS
// ============================================================================

mod field_size_validation_tests {
    use super::*;

    #[tokio::test]
    async fn test_create_tag_with_name_too_long_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Name with 256+ characters
        let long_name = "a".repeat(256);

        let response = app
            .post_json_with_auth(
                "/api/v1/tags",
                json!({
                    "name": long_name,
                    "display_name_pt": "Nome Muito Longo"
                }),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::BAD_REQUEST,
            "Name too long should return 400. Body: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_create_category_with_name_too_long_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let long_name = "b".repeat(300);

        let response = app
            .post_json_with_auth(
                "/api/v1/categories",
                json!({
                    "name_pt": long_name,
                    "display_order": 1
                }),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::BAD_REQUEST,
            "Name too long should return 400. Body: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_create_user_with_email_too_long_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Email with 300+ characters
        let long_email = format!("{}@example.com", "x".repeat(300));

        let response = app
            .post_json_with_auth(
                "/api/v1/users",
                json!({
                    "name": "Test User",
                    "email": long_email,
                    "password": fixtures::TEST_PASSWORD,
                    "role": "employee"
                }),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::BAD_REQUEST,
            "Email too long should return 400. Body: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_create_menu_item_with_description_too_long_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Description with 5000+ characters
        let long_description = "c".repeat(5000);

        let response = app
            .post_json_with_auth(
                "/api/v1/menu-items",
                json!({
                    "category_id": fixtures::CATEGORY_ENTRADAS.to_string(),
                    "name_pt": "Item Teste",
                    "description_pt": long_description,
                    "price": 10.00
                }),
                &token,
            )
            .await;

        assert!(
            response.status == StatusCode::BAD_REQUEST
                || response.status == StatusCode::UNPROCESSABLE_ENTITY,
            "Description too long should fail. Got: {} - {}",
            response.status,
            response.body
        );
    }

    #[tokio::test]
    async fn test_create_tag_with_empty_name_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/tags",
                json!({
                    "name": "",
                    "display_name_pt": "Display Name"
                }),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::BAD_REQUEST,
            "Empty name should return 400. Body: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_create_category_with_empty_name_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/categories",
                json!({
                    "name_pt": "",
                    "display_order": 1
                }),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::BAD_REQUEST,
            "Empty name should return 400. Body: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_create_user_with_empty_email_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/users",
                json!({
                    "name": "Test User",
                    "email": "",
                    "password": fixtures::TEST_PASSWORD,
                    "role": "employee"
                }),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::BAD_REQUEST,
            "Empty email should return 400. Body: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_create_user_with_invalid_email_format_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/users",
                json!({
                    "name": "Test User",
                    "email": "not-an-email",
                    "password": fixtures::TEST_PASSWORD,
                    "role": "employee"
                }),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::BAD_REQUEST,
            "Invalid email format should return 400. Body: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_create_order_with_zero_quantity_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/orders", fixtures::TAB_OPEN_JOAO),
                json!({
                    "items": [
                        {
                            "menu_item_id": fixtures::ITEM_AGUA.to_string(),
                            "quantity": 0
                        }
                    ]
                }),
                &token,
            )
            .await;

        assert!(
            response.status == StatusCode::BAD_REQUEST
                || response.status == StatusCode::UNPROCESSABLE_ENTITY,
            "Zero quantity should fail. Got: {} - {}",
            response.status,
            response.body
        );
    }

    #[tokio::test]
    async fn test_create_order_with_negative_quantity_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/orders", fixtures::TAB_OPEN_JOAO),
                json!({
                    "items": [
                        {
                            "menu_item_id": fixtures::ITEM_AGUA.to_string(),
                            "quantity": -1
                        }
                    ]
                }),
                &token,
            )
            .await;

        assert!(
            response.status == StatusCode::BAD_REQUEST
                || response.status == StatusCode::UNPROCESSABLE_ENTITY,
            "Negative quantity should fail. Got: {} - {}",
            response.status,
            response.body
        );
    }

    #[tokio::test]
    async fn test_create_menu_item_with_negative_price_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/menu-items",
                json!({
                    "category_id": fixtures::CATEGORY_ENTRADAS.to_string(),
                    "name_pt": "Item Preco Negativo",
                    "price": -10.00
                }),
                &token,
            )
            .await;

        assert!(
            response.status == StatusCode::BAD_REQUEST
                || response.status == StatusCode::UNPROCESSABLE_ENTITY,
            "Negative price should fail. Got: {} - {}",
            response.status,
            response.body
        );
    }

    #[tokio::test]
    async fn test_create_kds_station_with_warning_greater_than_critical_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/kds/stations",
                json!({
                    "unit_id": fixtures::UNIT_RESTAURANT_CENTRO.to_string(),
                    "name": "Invalid Timing Station",
                    "type": "kitchen",
                    "warning_minutes": 30,  // Greater than critical
                    "critical_minutes": 15
                }),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::BAD_REQUEST,
            "Warning > critical should fail. Body: {}",
            response.body
        );
    }
}

// ============================================================================
// ADDITIONAL EDGE CASES
// ============================================================================

mod additional_edge_cases_tests {
    use super::*;

    #[tokio::test]
    async fn test_create_with_missing_required_field() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Missing name_pt (required)
        let response = app
            .post_json_with_auth(
                "/api/v1/categories",
                json!({
                    "display_order": 1
                }),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::BAD_REQUEST,
            "Missing required field should return 400. Body: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_update_with_null_for_required_field_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .patch_json_with_auth(
                &format!("/api/v1/categories/{}", fixtures::CATEGORY_ENTRADAS),
                json!({
                    "name_pt": null
                }),
                &token,
            )
            .await;

        // Should fail or ignore null values
        if response.status == StatusCode::OK {
            let body: Value = response.json();
            // If OK, the field should not have been set to null
            assert!(
                body["category"]["name_pt"].is_string(),
                "Required field should not become null"
            );
        } else {
            assert_eq!(
                response.status,
                StatusCode::BAD_REQUEST,
                "Setting required field to null should fail"
            );
        }
    }

    #[tokio::test]
    async fn test_create_with_extra_unknown_fields_ignored() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/tags",
                json!({
                    "name": "test-extra-fields",
                    "display_name_pt": "Test Extra Fields",
                    "unknown_field_1": "should be ignored",
                    "another_unknown": 12345
                }),
                &token,
            )
            .await;

        // Should either succeed (ignoring unknown fields) or fail
        // Most APIs ignore unknown fields
        assert!(
            response.status == StatusCode::CREATED || response.status == StatusCode::BAD_REQUEST,
            "Unknown fields should be ignored or rejected. Got: {}",
            response.status
        );
    }

    #[tokio::test]
    async fn test_update_nonexistent_resource_returns_404() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let fake_id = "00000000-0000-0000-0000-000000000999";
        let response = app
            .patch_json_with_auth(
                &format!("/api/v1/tags/{}", fake_id),
                json!({"is_active": false}),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::NOT_FOUND,
            "Update nonexistent should return 404. Body: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_delete_nonexistent_resource_returns_404() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let fake_id = "00000000-0000-0000-0000-000000000888";
        let response = app
            .delete_with_auth(&format!("/api/v1/tags/{}", fake_id), &token)
            .await;

        assert_eq!(
            response.status,
            StatusCode::NOT_FOUND,
            "Delete nonexistent should return 404. Body: {}",
            response.body
        );
    }
}
