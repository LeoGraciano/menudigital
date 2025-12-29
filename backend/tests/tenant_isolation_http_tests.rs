//! Tenant Isolation HTTP Tests
//!
//! CRITICAL: Tests that verify users from one tenant cannot access data from another tenant.
//! This is the core security requirement of a multi-tenant system.

mod common;

use common::{TestApp, fixtures};
use serde_json::json;

// ============================================================================
// USER ISOLATION TESTS
// ============================================================================

mod user_isolation_tests {
    use super::*;

    #[tokio::test]
    async fn test_tenant_admin_cannot_see_other_tenant_users() {
        let app = TestApp::new().await;

        // Login as restaurant admin
        let restaurant_token = app.login_as_restaurant_admin().await;

        // Get restaurant users
        let response = app.get_with_auth("/api/v1/users", &restaurant_token).await;

        response.assert_ok();

        let body = response.json_value();
        let users = body["users"]
            .as_array()
            .or_else(|| body["data"].as_array())
            .expect("Should return users array");

        // Verify no pub users in the list
        for user in users {
            let email = user["email"].as_str().unwrap_or("");
            assert!(
                !email.contains("pubirlandes"),
                "Restaurant admin should NOT see pub users: {}",
                email
            );
        }
    }

    #[tokio::test]
    async fn test_pub_admin_cannot_see_restaurant_users() {
        let app = TestApp::new().await;

        // Login as pub admin
        let pub_token = app.login_as_pub_admin().await;

        // Get pub users
        let response = app.get_with_auth("/api/v1/users", &pub_token).await;

        response.assert_ok();

        let body = response.json_value();
        let users = body["users"]
            .as_array()
            .or_else(|| body["data"].as_array())
            .expect("Should return users array");

        // Verify no restaurant users in the list
        for user in users {
            let email = user["email"].as_str().unwrap_or("");
            assert!(
                !email.contains("bomsabor"),
                "Pub admin should NOT see restaurant users: {}",
                email
            );
        }
    }

    #[tokio::test]
    async fn test_cannot_access_specific_user_from_other_tenant() {
        let app = TestApp::new().await;

        // Login as restaurant admin
        let restaurant_token = app.login_as_restaurant_admin().await;

        // Try to access pub admin user directly
        let pub_admin_id = fixtures::USER_PUB_ADMIN.to_string();
        let response = app
            .get_with_auth(
                &format!("/api/v1/users/{}", pub_admin_id),
                &restaurant_token,
            )
            .await;

        // Should be 404 or 403, NOT 200
        assert!(
            response.status == axum::http::StatusCode::NOT_FOUND
                || response.status == axum::http::StatusCode::FORBIDDEN,
            "Restaurant admin should NOT access pub user: {} - {}",
            response.status,
            response.body
        );
    }
}

// ============================================================================
// UNIT ISOLATION TESTS
// ============================================================================

mod unit_isolation_tests {
    use super::*;

    #[tokio::test]
    async fn test_tenant_admin_cannot_see_other_tenant_units() {
        let app = TestApp::new().await;

        // Login as restaurant admin
        let restaurant_token = app.login_as_restaurant_admin().await;

        // Get restaurant units
        let response = app.get_with_auth("/api/v1/units", &restaurant_token).await;

        response.assert_ok();

        let body = response.json_value();
        let units = body["units"]
            .as_array()
            .or_else(|| body["data"].as_array())
            .expect("Should return units array");

        // Restaurant should have units
        assert!(!units.is_empty(), "Restaurant should have units");

        // Verify no pub units (by checking IDs)
        let pub_unit_id = fixtures::UNIT_PUB.to_string();
        for unit in units {
            let id = unit["id"].as_str().unwrap_or("");
            assert!(
                id != pub_unit_id,
                "Restaurant admin should NOT see pub units"
            );
        }
    }

    #[tokio::test]
    async fn test_cannot_access_unit_from_other_tenant() {
        let app = TestApp::new().await;

        // Login as restaurant admin
        let restaurant_token = app.login_as_restaurant_admin().await;

        // Try to access pub unit directly
        let pub_unit_id = fixtures::UNIT_PUB.to_string();
        let response = app
            .get_with_auth(&format!("/api/v1/units/{}", pub_unit_id), &restaurant_token)
            .await;

        // Should be 404 or 403
        assert!(
            response.status == axum::http::StatusCode::NOT_FOUND
                || response.status == axum::http::StatusCode::FORBIDDEN,
            "Restaurant admin should NOT access pub unit: {} - {}",
            response.status,
            response.body
        );
    }
}

// ============================================================================
// TABLE ISOLATION TESTS
// ============================================================================

mod table_isolation_tests {
    use super::*;

    #[tokio::test]
    async fn test_cannot_access_tables_from_other_tenant_unit() {
        let app = TestApp::new().await;

        // Login as pub admin
        let pub_token = app.login_as_pub_admin().await;

        // Try to access restaurant unit's tables
        let restaurant_unit_id = fixtures::UNIT_RESTAURANT_CENTRO.to_string();
        let response = app
            .get_with_auth(
                &format!("/api/v1/units/{}/tables", restaurant_unit_id),
                &pub_token,
            )
            .await;

        // Should be 404 or 403
        assert!(
            response.status == axum::http::StatusCode::NOT_FOUND
                || response.status == axum::http::StatusCode::FORBIDDEN,
            "Pub admin should NOT access restaurant tables: {} - {}",
            response.status,
            response.body
        );
    }

    #[tokio::test]
    async fn test_cannot_create_table_in_other_tenant_unit() {
        let app = TestApp::new().await;

        // Login as pub admin
        let pub_token = app.login_as_pub_admin().await;

        // Try to create table in restaurant unit
        let restaurant_unit_id = fixtures::UNIT_RESTAURANT_CENTRO.to_string();
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/units/{}/tables", restaurant_unit_id),
                json!({
                    "number": "999",
                    "capacity": 4
                }),
                &pub_token,
            )
            .await;

        // Should be 404 or 403
        assert!(
            response.status == axum::http::StatusCode::NOT_FOUND
                || response.status == axum::http::StatusCode::FORBIDDEN,
            "Pub admin should NOT create table in restaurant unit: {} - {}",
            response.status,
            response.body
        );
    }
}

// ============================================================================
// AREA ISOLATION TESTS
// ============================================================================

mod area_isolation_tests {
    use super::*;

    #[tokio::test]
    async fn test_cannot_access_areas_from_other_tenant_unit() {
        let app = TestApp::new().await;

        // Login as restaurant admin
        let restaurant_token = app.login_as_restaurant_admin().await;

        // Try to access pub unit's areas
        let pub_unit_id = fixtures::UNIT_PUB.to_string();
        let response = app
            .get_with_auth(
                &format!("/api/v1/units/{}/areas", pub_unit_id),
                &restaurant_token,
            )
            .await;

        // Should be 404 or 403
        assert!(
            response.status == axum::http::StatusCode::NOT_FOUND
                || response.status == axum::http::StatusCode::FORBIDDEN,
            "Restaurant admin should NOT access pub areas: {} - {}",
            response.status,
            response.body
        );
    }
}

// ============================================================================
// INVITE ISOLATION TESTS
// ============================================================================

mod invite_isolation_tests {
    use super::*;

    #[tokio::test]
    async fn test_cannot_see_other_tenant_invites() {
        let app = TestApp::new().await;

        // Login as pub admin
        let pub_token = app.login_as_pub_admin().await;

        // Get invites
        let response = app.get_with_auth("/api/v1/invites", &pub_token).await;

        // If endpoint exists and returns invites
        if response.status == axum::http::StatusCode::OK {
            let body = response.json_value();
            if let Some(invites) = body["data"].as_array() {
                // Verify no restaurant invites
                for invite in invites {
                    let email = invite["email"].as_str().unwrap_or("");
                    assert!(
                        !email.contains("bomsabor"),
                        "Pub admin should NOT see restaurant invites: {}",
                        email
                    );
                }
            }
        }
    }

    #[tokio::test]
    async fn test_cannot_create_invite_for_other_tenant() {
        let app = TestApp::new().await;

        // Login as restaurant admin
        let restaurant_token = app.login_as_restaurant_admin().await;

        // Try to create invite with pub's unit_id
        let pub_unit_id = fixtures::UNIT_PUB.to_string();
        let response = app
            .post_json_with_auth(
                "/api/v1/invites",
                json!({
                    "email": "hacker@test.com",
                    "role": "employee",
                    "unit_id": pub_unit_id
                }),
                &restaurant_token,
            )
            .await;

        // Should fail - either 403 (forbidden) or 400 (invalid unit)
        assert!(
            response.status.is_client_error(),
            "Should not create invite with other tenant's unit: {} - {}",
            response.status,
            response.body
        );
    }
}

// ============================================================================
// PERSONA ISOLATION TESTS
// ============================================================================

mod persona_isolation_tests {
    use super::*;

    #[tokio::test]
    async fn test_cannot_see_other_tenant_personas() {
        let app = TestApp::new().await;

        // Login as pub admin
        let pub_token = app.login_as_pub_admin().await;

        // Get personas
        let response = app.get_with_auth("/api/v1/personas", &pub_token).await;

        if response.status == axum::http::StatusCode::OK {
            let body = response.json_value();
            if let Some(personas) = body["data"].as_array() {
                // Verify no restaurant personas (by ID prefix)
                let restaurant_persona_prefix = "dddd1111";
                for persona in personas {
                    let id = persona["id"].as_str().unwrap_or("");
                    assert!(
                        !id.starts_with(restaurant_persona_prefix),
                        "Pub admin should NOT see restaurant personas: {}",
                        id
                    );
                }
            }
        }
    }
}

// ============================================================================
// SUPER ADMIN TESTS
// ============================================================================

mod super_admin_tests {
    use super::*;

    #[tokio::test]
    async fn test_super_admin_can_access_all_tenants() {
        let app = TestApp::new().await;

        // Login as super admin
        let super_token = app.login_as_super_admin().await;

        // Should be able to list all tenants
        let response = app
            .get_with_auth("/api/v1/admin/tenants", &super_token)
            .await;

        response.assert_ok();

        let body = response.json_value();
        let tenants = body["tenants"]
            .as_array()
            .expect("Should return tenants array");

        // Should see multiple tenants
        assert!(
            tenants.len() >= 2,
            "Super admin should see multiple tenants"
        );
    }

    #[tokio::test]
    async fn test_tenant_admin_cannot_access_admin_routes() {
        let app = TestApp::new().await;

        // Login as restaurant admin (tenant admin)
        let tenant_token = app.login_as_restaurant_admin().await;

        // Try to access super admin route
        let response = app
            .get_with_auth("/api/v1/admin/tenants", &tenant_token)
            .await;

        // Should be 403 Forbidden
        response.assert_forbidden();
    }

    #[tokio::test]
    async fn test_employee_cannot_access_admin_routes() {
        let app = TestApp::new().await;

        // Login as waiter (employee)
        let employee_token = app.login_as_restaurant_waiter().await;

        // Try to access super admin route
        let response = app
            .get_with_auth("/api/v1/admin/tenants", &employee_token)
            .await;

        // Should be 403 Forbidden
        response.assert_forbidden();
    }
}

// ============================================================================
// CROSS-TENANT DATA MODIFICATION TESTS
// ============================================================================

mod cross_tenant_modification_tests {
    use super::*;

    #[tokio::test]
    async fn test_cannot_update_user_from_other_tenant() {
        let app = TestApp::new().await;

        // Login as restaurant admin
        let restaurant_token = app.login_as_restaurant_admin().await;

        // Try to update pub user
        let pub_user_id = fixtures::USER_PUB_ADMIN.to_string();
        let response = app
            .put_json_with_auth(
                &format!("/api/v1/users/{}", pub_user_id),
                json!({
                    "name": "Hacked Name"
                }),
                &restaurant_token,
            )
            .await;

        // Should be 404 or 403
        assert!(
            response.status == axum::http::StatusCode::NOT_FOUND
                || response.status == axum::http::StatusCode::FORBIDDEN,
            "Restaurant admin should NOT update pub user: {} - {}",
            response.status,
            response.body
        );
    }

    // NOTE: Users are never deleted via HTTP DELETE.
    // They use soft delete via PATCH /users/{id}/status with is_active=false
    // or setting deleted_at timestamp. This is by design for audit trails.
}

// ============================================================================
// SUSPENDED TENANT TESTS
// Quando um tenant está suspenso (status != 'active' e != 'trial'):
// - tenant_admin: PODE acessar (ver relatórios, situação da conta)
// - employee/waiter/etc: NÃO pode acessar (operacional) - retorna 404
// IMPORTANTE: NUNCA revelar motivo ao cliente (pagamento, suspensão, etc.)
// ============================================================================

mod suspended_tenant_tests {
    use super::*;
    use axum::http::StatusCode;

    // ========================================================================
    // TENANT ADMIN - PODE acessar mesmo com tenant suspenso
    // ========================================================================

    #[tokio::test]
    async fn test_suspended_tenant_admin_can_access_users_list() {
        let app = TestApp::new().await;
        let token = app.login_as_suspended_tenant_admin().await;

        let response = app.get_with_auth("/api/v1/users", &token).await;

        assert_eq!(
            response.status,
            StatusCode::OK,
            "Suspended tenant ADMIN should be able to access: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_suspended_tenant_admin_can_access_units() {
        let app = TestApp::new().await;
        let token = app.login_as_suspended_tenant_admin().await;

        let response = app.get_with_auth("/api/v1/units", &token).await;

        assert_eq!(
            response.status,
            StatusCode::OK,
            "Suspended tenant ADMIN should access units: {}",
            response.body
        );
    }

    // ========================================================================
    // EMPLOYEE/FUNCIONÁRIOS - NÃO podem acessar com tenant suspenso
    // ========================================================================

    #[tokio::test]
    async fn test_suspended_tenant_employee_gets_404_on_users_list() {
        let app = TestApp::new().await;
        let token = app.login_as_suspended_tenant_employee().await;

        let response = app.get_with_auth("/api/v1/users", &token).await;

        assert_eq!(
            response.status,
            StatusCode::NOT_FOUND,
            "Suspended tenant EMPLOYEE should get 404: {}",
            response.body
        );

        // Mensagem deve ser genérica - NUNCA mencionar suspensão/pagamento
        assert!(!response.body.to_lowercase().contains("suspend"));
        assert!(!response.body.to_lowercase().contains("payment"));
        assert!(!response.body.to_lowercase().contains("billing"));
    }

    #[tokio::test]
    async fn test_suspended_tenant_employee_gets_404_on_units() {
        let app = TestApp::new().await;
        let token = app.login_as_suspended_tenant_employee().await;

        let response = app.get_with_auth("/api/v1/units", &token).await;

        assert_eq!(
            response.status,
            StatusCode::NOT_FOUND,
            "Suspended tenant employee should get 404: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_suspended_tenant_employee_gets_404_on_categories() {
        let app = TestApp::new().await;
        let token = app.login_as_suspended_tenant_employee().await;

        let response = app.get_with_auth("/api/v1/categories", &token).await;

        assert_eq!(
            response.status,
            StatusCode::NOT_FOUND,
            "Suspended tenant employee should get 404: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_suspended_tenant_employee_gets_404_on_menu_items() {
        let app = TestApp::new().await;
        let token = app.login_as_suspended_tenant_employee().await;

        let response = app.get_with_auth("/api/v1/menu-items", &token).await;

        assert_eq!(
            response.status,
            StatusCode::NOT_FOUND,
            "Suspended tenant employee should get 404: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_suspended_tenant_employee_cannot_create_resources() {
        let app = TestApp::new().await;
        let token = app.login_as_suspended_tenant_employee().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/categories",
                json!({"name_pt": "Teste", "name_en": "Test"}),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::NOT_FOUND,
            "Suspended tenant employee should get 404 on POST: {}",
            response.body
        );
    }
}
