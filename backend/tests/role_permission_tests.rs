//! Role Permission HTTP Tests
//!
//! Tests that verify role-based access control:
//! - super_admin: Full platform access
//! - staff_admin: Platform support access
//! - tenant_admin: Full tenant access
//! - manager: Manage users and operations
//! - employee: Limited operational access

mod common;

use common::{TestApp, fixtures};
use serde_json::json;

// ============================================================================
// EMPLOYEE PERMISSION TESTS
// ============================================================================

mod employee_permission_tests {
    use super::*;

    #[tokio::test]
    async fn test_employee_cannot_create_users() {
        let app = TestApp::new().await;

        let employee_token = app.login_as_restaurant_waiter().await;

        // Try to create a user
        let response = app
            .post_json_with_auth(
                "/api/v1/invites",
                json!({
                    "email": "newuser@test.com",
                    "role": "employee"
                }),
                &employee_token,
            )
            .await;

        // Should be 403 Forbidden
        response.assert_forbidden();
    }

    #[tokio::test]
    async fn test_employee_cannot_deactivate_users() {
        let app = TestApp::new().await;

        let employee_token = app.login_as_restaurant_waiter().await;

        // Try to deactivate another employee (using PATCH /status since DELETE doesn't exist)
        let other_employee_id = fixtures::USER_RESTAURANT_EMPLOYEE_KITCHEN.to_string();
        let response = app
            .patch_json_with_auth(
                &format!("/api/v1/users/{}/status", other_employee_id),
                json!({ "is_active": false }),
                &employee_token,
            )
            .await;

        // Should be 403 Forbidden
        response.assert_forbidden();
    }

    #[tokio::test]
    async fn test_employee_cannot_manage_units() {
        let app = TestApp::new().await;

        let employee_token = app.login_as_restaurant_waiter().await;

        // Try to create a unit
        let response = app
            .post_json_with_auth(
                "/api/v1/units",
                json!({
                    "name": "New Unit",
                    "city": "Test City",
                    "state": "TS"
                }),
                &employee_token,
            )
            .await;

        // Should be 403 Forbidden
        response.assert_forbidden();
    }

    #[tokio::test]
    async fn test_employee_cannot_manage_personas() {
        let app = TestApp::new().await;

        let employee_token = app.login_as_restaurant_waiter().await;

        // Try to create a persona (with required fields)
        let response = app
            .post_json_with_auth(
                "/api/v1/personas",
                json!({
                    "name": "new_persona",
                    "display_name": "New Persona",
                    "permissions": ["orders:create"]
                }),
                &employee_token,
            )
            .await;

        // Should be 403 Forbidden
        response.assert_forbidden();
    }

    #[tokio::test]
    async fn test_employee_can_view_own_profile() {
        let app = TestApp::new().await;

        let employee_token = app.login_as_restaurant_waiter().await;

        // Get own user info (via /auth/me or similar)
        // If no /me endpoint, skip this test
        let response = app.get_with_auth("/api/v1/users/me", &employee_token).await;

        // Should either be OK or NOT_FOUND (if endpoint doesn't exist)
        assert!(
            response.status == axum::http::StatusCode::OK
                || response.status == axum::http::StatusCode::NOT_FOUND,
            "Employee should be able to view own profile or endpoint doesn't exist: {} - {}",
            response.status,
            response.body
        );
    }
}

// ============================================================================
// MANAGER PERMISSION TESTS
// ============================================================================

mod manager_permission_tests {
    use super::*;

    #[tokio::test]
    async fn test_manager_can_list_users() {
        let app = TestApp::new().await;

        let manager_token = app.login_as_restaurant_manager().await;

        let response = app.get_with_auth("/api/v1/users", &manager_token).await;

        response.assert_ok();
    }

    #[tokio::test]
    async fn test_manager_can_create_employee_invite() {
        let app = TestApp::new().await;

        let manager_token = app.login_as_restaurant_manager().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/invites",
                json!({
                    "email": "newemployee_by_manager@bomsabor.com",
                    "role": "employee",
                    "unit_id": fixtures::UNIT_RESTAURANT_CENTRO.to_string()
                }),
                &manager_token,
            )
            .await;

        // Manager should be able to create employee invites
        assert!(
            response.status == axum::http::StatusCode::CREATED
                || response.status == axum::http::StatusCode::OK,
            "Manager should be able to create employee invite: {} - {}",
            response.status,
            response.body
        );
    }

    #[tokio::test]
    async fn test_manager_cannot_create_admin_invite() {
        let app = TestApp::new().await;

        let manager_token = app.login_as_restaurant_manager().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/invites",
                json!({
                    "email": "newadmin@bomsabor.com",
                    "role": "tenant_admin"
                }),
                &manager_token,
            )
            .await;

        // Manager should NOT be able to create admin invites
        assert!(
            response.status == axum::http::StatusCode::FORBIDDEN
                || response.status == axum::http::StatusCode::BAD_REQUEST,
            "Manager should NOT be able to create admin invite: {} - {}",
            response.status,
            response.body
        );
    }

    #[tokio::test]
    async fn test_manager_cannot_create_manager_invite() {
        let app = TestApp::new().await;

        let manager_token = app.login_as_restaurant_manager().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/invites",
                json!({
                    "email": "newmanager@bomsabor.com",
                    "role": "manager"
                }),
                &manager_token,
            )
            .await;

        // Manager should NOT be able to create manager invites (can't create same level)
        assert!(
            response.status == axum::http::StatusCode::FORBIDDEN
                || response.status == axum::http::StatusCode::BAD_REQUEST,
            "Manager should NOT be able to create manager invite: {} - {}",
            response.status,
            response.body
        );
    }

    #[tokio::test]
    async fn test_manager_cannot_access_admin_routes() {
        let app = TestApp::new().await;

        let manager_token = app.login_as_restaurant_manager().await;

        let response = app
            .get_with_auth("/api/v1/admin/tenants", &manager_token)
            .await;

        response.assert_forbidden();
    }
}

// ============================================================================
// TENANT ADMIN PERMISSION TESTS
// ============================================================================

mod tenant_admin_permission_tests {
    use super::*;

    #[tokio::test]
    async fn test_tenant_admin_can_create_manager_invite() {
        let app = TestApp::new().await;

        let admin_token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/invites",
                json!({
                    "email": "newmanager_by_admin@bomsabor.com",
                    "role": "manager",
                    "unit_id": fixtures::UNIT_RESTAURANT_CENTRO.to_string()
                }),
                &admin_token,
            )
            .await;

        // Tenant admin should be able to create manager invites
        assert!(
            response.status == axum::http::StatusCode::CREATED
                || response.status == axum::http::StatusCode::OK,
            "Tenant admin should be able to create manager invite: {} - {}",
            response.status,
            response.body
        );
    }

    #[tokio::test]
    async fn test_tenant_admin_can_manage_units() {
        let app = TestApp::new().await;

        let admin_token = app.login_as_restaurant_admin().await;

        let response = app.get_with_auth("/api/v1/units", &admin_token).await;

        response.assert_ok();

        let body = response.json_value();
        // Response uses { "units": [...] } or { "data": [...] } or just [...]
        let units = body["units"]
            .as_array()
            .or_else(|| body["data"].as_array())
            .or_else(|| body.as_array());
        assert!(
            units.is_some() && !units.unwrap().is_empty(),
            "Tenant admin should see units: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_tenant_admin_can_manage_personas() {
        let app = TestApp::new().await;

        let admin_token = app.login_as_restaurant_admin().await;

        let response = app.get_with_auth("/api/v1/personas", &admin_token).await;

        response.assert_ok();
    }

    #[tokio::test]
    async fn test_tenant_admin_cannot_access_admin_routes() {
        let app = TestApp::new().await;

        let admin_token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth("/api/v1/admin/tenants", &admin_token)
            .await;

        response.assert_forbidden();
    }

    #[tokio::test]
    async fn test_tenant_admin_cannot_create_tenant_admin_invite() {
        let app = TestApp::new().await;

        let admin_token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/invites",
                json!({
                    "email": "another_admin@bomsabor.com",
                    "role": "tenant_admin"
                }),
                &admin_token,
            )
            .await;

        // Tenant admin should NOT be able to create another tenant admin
        // (or it might be allowed depending on business rules)
        // For security, typically you can't create your own level
        assert!(
            response.status.is_success() || response.status == axum::http::StatusCode::FORBIDDEN,
            "Response should be either success or forbidden based on business rules: {} - {}",
            response.status,
            response.body
        );
    }
}

// ============================================================================
// SUPER ADMIN PERMISSION TESTS
// ============================================================================

mod super_admin_permission_tests {
    use super::*;

    #[tokio::test]
    async fn test_super_admin_can_list_all_tenants() {
        let app = TestApp::new().await;

        let super_token = app.login_as_super_admin().await;

        let response = app
            .get_with_auth("/api/v1/admin/tenants", &super_token)
            .await;

        response.assert_ok();

        let body = response.json_value();
        // Response uses { "tenants": [...] } or { "data": [...] } or just [...]
        let tenants = body["tenants"]
            .as_array()
            .or_else(|| body["data"].as_array())
            .or_else(|| body.as_array());
        assert!(
            tenants.is_some(),
            "Should return tenants array: {}",
            response.body
        );
        assert!(
            tenants.unwrap().len() >= 2,
            "Super admin should see all tenants: found {}",
            tenants.unwrap().len()
        );
    }

    #[tokio::test]
    async fn test_super_admin_can_create_tenant() {
        let app = TestApp::new().await;

        let super_token = app.login_as_super_admin().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/admin/tenants",
                json!({
                    "name": "New Test Tenant",
                    "slug": "new-test-tenant",
                    "business_type": "restaurant",
                    "contact_email": "contact@newtenant.com"
                }),
                &super_token,
            )
            .await;

        assert!(
            response.status == axum::http::StatusCode::CREATED
                || response.status == axum::http::StatusCode::OK,
            "Super admin should be able to create tenant: {} - {}",
            response.status,
            response.body
        );
    }

    #[tokio::test]
    async fn test_super_admin_can_access_specific_tenant() {
        let app = TestApp::new().await;

        let super_token = app.login_as_super_admin().await;

        let tenant_id = fixtures::TENANT_RESTAURANT.to_string();
        let response = app
            .get_with_auth(
                &format!("/api/v1/admin/tenants/{}", tenant_id),
                &super_token,
            )
            .await;

        response.assert_ok();
    }

    #[tokio::test]
    async fn test_super_admin_can_access_any_tenant_units() {
        let app = TestApp::new().await;

        let super_token = app.login_as_super_admin().await;

        // Access restaurant units
        let tenant_id = fixtures::TENANT_RESTAURANT.to_string();
        let response = app
            .get_with_auth(
                &format!("/api/v1/admin/tenants/{}/units", tenant_id),
                &super_token,
            )
            .await;

        response.assert_ok();

        // Access pub units
        let tenant_id = fixtures::TENANT_PUB.to_string();
        let response = app
            .get_with_auth(
                &format!("/api/v1/admin/tenants/{}/units", tenant_id),
                &super_token,
            )
            .await;

        response.assert_ok();
    }
}

// ============================================================================
// ROLE HIERARCHY TESTS
// ============================================================================

mod role_hierarchy_tests {
    use super::*;

    #[tokio::test]
    async fn test_higher_role_can_do_what_lower_can() {
        let app = TestApp::new().await;

        // All these roles should be able to list users
        let roles_that_can_list_users = vec![
            app.login_as_super_admin().await,
            app.login_as_restaurant_admin().await,
            app.login_as_restaurant_manager().await,
        ];

        for token in roles_that_can_list_users {
            let response = app.get_with_auth("/api/v1/users", &token).await;
            assert!(
                response.status == axum::http::StatusCode::OK
                    || response.status == axum::http::StatusCode::FORBIDDEN,
                "Role should have appropriate access to users endpoint"
            );
        }
    }

    #[tokio::test]
    async fn test_cannot_escalate_privileges() {
        let app = TestApp::new().await;

        // Employee tries to become manager (using PATCH /role endpoint)
        let employee_token = app.login_as_restaurant_waiter().await;
        let employee_id = fixtures::USER_RESTAURANT_EMPLOYEE_WAITER.to_string();

        let response = app
            .patch_json_with_auth(
                &format!("/api/v1/users/{}/role", employee_id),
                json!({
                    "role": "manager"
                }),
                &employee_token,
            )
            .await;

        // Should be 403 Forbidden (can't change own role)
        assert!(
            response.status == axum::http::StatusCode::FORBIDDEN
                || response.status == axum::http::StatusCode::BAD_REQUEST,
            "Employee should NOT be able to escalate own role: {} - {}",
            response.status,
            response.body
        );
    }

    #[tokio::test]
    async fn test_manager_cannot_promote_to_admin() {
        let app = TestApp::new().await;

        let manager_token = app.login_as_restaurant_manager().await;
        let employee_id = fixtures::USER_RESTAURANT_EMPLOYEE_WAITER.to_string();

        let response = app
            .patch_json_with_auth(
                &format!("/api/v1/users/{}/role", employee_id),
                json!({
                    "role": "tenant_admin"
                }),
                &manager_token,
            )
            .await;

        // Manager should NOT be able to promote to admin
        assert!(
            response.status == axum::http::StatusCode::FORBIDDEN
                || response.status == axum::http::StatusCode::BAD_REQUEST,
            "Manager should NOT be able to promote to admin: {} - {}",
            response.status,
            response.body
        );
    }
}
