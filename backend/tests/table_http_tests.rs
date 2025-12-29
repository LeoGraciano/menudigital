//! Table HTTP Integration Tests
//!
//! Testes de integração HTTP para mesas seguindo TESTING_GUIDELINES.md
//!
//! Cobertura:
//! 1. CRUD Operations - create, read, update, delete via HTTP
//! 2. Multi-tenant Isolation - tenant A não vê dados do tenant B
//! 3. Permission Tests - roles e acesso por permissão
//! 4. Authentication Tests - 401 para não autenticados
//! 5. Validation Tests - 400/422 para dados inválidos
//! 6. Error Tests - 404/409 para recursos inexistentes ou conflitos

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
    async fn test_create_table() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                &format!("/api/v1/units/{}/tables", fixtures::UNIT_RESTAURANT_CENTRO),
                json!({
                    "number": "T100",
                    "display_name": "Mesa 100",
                    "capacity": 4,
                    "location": "Salão Principal"
                }),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::CREATED,
            "Body: {}",
            response.body
        );
        let json: Value = response.json_value();
        assert_eq!(json["number"], "T100");
        assert_eq!(json["display_name"], "Mesa 100");
        assert_eq!(json["capacity"], 4);
        assert!(json["id"].as_str().is_some());
        assert!(json["qr_code_hash"].as_str().is_some());
    }

    #[tokio::test]
    async fn test_create_table_minimal_fields() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                &format!("/api/v1/units/{}/tables", fixtures::UNIT_RESTAURANT_CENTRO),
                json!({
                    "number": "T101"
                }),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::CREATED,
            "Body: {}",
            response.body
        );
        let json: Value = response.json_value();
        assert_eq!(json["number"], "T101");
    }

    #[tokio::test]
    async fn test_list_tables() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(
                &format!("/api/v1/units/{}/tables", fixtures::UNIT_RESTAURANT_CENTRO),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        assert!(json["tables"].is_array());
        assert!(json["tables"].as_array().unwrap().len() > 0);
    }

    #[tokio::test]
    async fn test_get_table_by_id() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(
                &format!(
                    "/api/v1/units/{}/tables/{}",
                    fixtures::UNIT_RESTAURANT_CENTRO,
                    fixtures::TABLE_01
                ),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        assert_eq!(json["id"], fixtures::TABLE_01.to_string());
    }

    #[tokio::test]
    async fn test_update_table() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .put_json_with_auth(
                &format!(
                    "/api/v1/units/{}/tables/{}",
                    fixtures::UNIT_RESTAURANT_CENTRO,
                    fixtures::TABLE_01
                ),
                json!({
                    "display_name": "Mesa VIP Atualizada",
                    "capacity": 8
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        assert_eq!(json["display_name"], "Mesa VIP Atualizada");
        assert_eq!(json["capacity"], 8);
    }

    #[tokio::test]
    async fn test_update_table_status() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        let response = app
            .patch_json_with_auth(
                &format!(
                    "/api/v1/units/{}/tables/{}/status",
                    fixtures::UNIT_RESTAURANT_CENTRO,
                    fixtures::TABLE_02
                ),
                json!({
                    "status": "occupied"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        assert_eq!(json["status"], "occupied");
    }

    #[tokio::test]
    async fn test_activate_table() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/tables/{}/activate",
                    fixtures::UNIT_RESTAURANT_CENTRO,
                    fixtures::TABLE_01
                ),
                json!({}),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        assert_eq!(json["is_active"], true);
    }

    #[tokio::test]
    async fn test_deactivate_table() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Usar TABLE_TEST_ACTIVATION que não tem sessão ativa e é dedicada para este teste
        let response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/tables/{}/deactivate",
                    fixtures::UNIT_RESTAURANT_CENTRO,
                    fixtures::TABLE_TEST_ACTIVATION
                ),
                json!({}),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        assert_eq!(json["is_active"], false);
    }

    #[tokio::test]
    async fn test_regenerate_qr_code() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Get original hash
        let get_response = app
            .get_with_auth(
                &format!(
                    "/api/v1/units/{}/tables/{}",
                    fixtures::UNIT_RESTAURANT_CENTRO,
                    fixtures::TABLE_04
                ),
                &token,
            )
            .await;
        let original: Value = get_response.json_value();
        let original_hash = original["qr_code_hash"].as_str().unwrap().to_string();

        // Regenerate
        let response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/tables/{}/regenerate-qr",
                    fixtures::UNIT_RESTAURANT_CENTRO,
                    fixtures::TABLE_04
                ),
                json!({}),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        let new_hash = json["qr_code_hash"].as_str().unwrap();
        assert_ne!(
            new_hash, original_hash,
            "QR code hash should change after regeneration"
        );
    }

    #[tokio::test]
    async fn test_delete_table() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Create a table to delete
        let create_response = app
            .post_json_with_auth(
                &format!("/api/v1/units/{}/tables", fixtures::UNIT_RESTAURANT_CENTRO),
                json!({
                    "number": "T999-DELETE"
                }),
                &token,
            )
            .await;

        assert_eq!(create_response.status, StatusCode::CREATED);
        let created: Value = create_response.json_value();
        let table_id = created["id"].as_str().unwrap();

        // Delete the table
        let delete_response = app
            .delete_with_auth(
                &format!(
                    "/api/v1/units/{}/tables/{}",
                    fixtures::UNIT_RESTAURANT_CENTRO,
                    table_id
                ),
                &token,
            )
            .await;

        assert_eq!(delete_response.status, StatusCode::NO_CONTENT);

        // Verify deletion
        let get_response = app
            .get_with_auth(
                &format!(
                    "/api/v1/units/{}/tables/{}",
                    fixtures::UNIT_RESTAURANT_CENTRO,
                    table_id
                ),
                &token,
            )
            .await;

        assert_eq!(get_response.status, StatusCode::NOT_FOUND);
    }
}

// ============================================================================
// Permission Tests
// ============================================================================

mod permission_tests {
    use super::*;

    #[tokio::test]
    async fn test_admin_can_create_table() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                &format!("/api/v1/units/{}/tables", fixtures::UNIT_RESTAURANT_CENTRO),
                json!({
                    "number": "T-ADMIN-CREATE"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::CREATED);
    }

    #[tokio::test]
    async fn test_manager_can_create_table() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_manager().await;

        let response = app
            .post_json_with_auth(
                &format!("/api/v1/units/{}/tables", fixtures::UNIT_RESTAURANT_CENTRO),
                json!({
                    "number": "T-MANAGER-CREATE"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::CREATED);
    }

    #[tokio::test]
    async fn test_employee_cannot_create_table() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        let response = app
            .post_json_with_auth(
                &format!("/api/v1/units/{}/tables", fixtures::UNIT_RESTAURANT_CENTRO),
                json!({
                    "number": "T-EMPLOYEE-CREATE"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn test_employee_can_list_tables() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        let response = app
            .get_with_auth(
                &format!("/api/v1/units/{}/tables", fixtures::UNIT_RESTAURANT_CENTRO),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK);
    }

    #[tokio::test]
    async fn test_employee_can_get_table() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        let response = app
            .get_with_auth(
                &format!(
                    "/api/v1/units/{}/tables/{}",
                    fixtures::UNIT_RESTAURANT_CENTRO,
                    fixtures::TABLE_01
                ),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK);
    }

    #[tokio::test]
    async fn test_employee_can_update_table_status() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        let response = app
            .patch_json_with_auth(
                &format!(
                    "/api/v1/units/{}/tables/{}/status",
                    fixtures::UNIT_RESTAURANT_CENTRO,
                    fixtures::TABLE_01
                ),
                json!({
                    "status": "available"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK);
    }

    #[tokio::test]
    async fn test_employee_cannot_update_table() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        let response = app
            .put_json_with_auth(
                &format!(
                    "/api/v1/units/{}/tables/{}",
                    fixtures::UNIT_RESTAURANT_CENTRO,
                    fixtures::TABLE_01
                ),
                json!({
                    "display_name": "Hacked Table"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn test_employee_cannot_delete_table() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        let response = app
            .delete_with_auth(
                &format!(
                    "/api/v1/units/{}/tables/{}",
                    fixtures::UNIT_RESTAURANT_CENTRO,
                    fixtures::TABLE_01
                ),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn test_employee_cannot_activate_table() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        let response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/tables/{}/activate",
                    fixtures::UNIT_RESTAURANT_CENTRO,
                    fixtures::TABLE_01
                ),
                json!({}),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn test_employee_cannot_deactivate_table() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        let response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/tables/{}/deactivate",
                    fixtures::UNIT_RESTAURANT_CENTRO,
                    fixtures::TABLE_01
                ),
                json!({}),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn test_manager_cannot_regenerate_qr() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_manager().await;

        let response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/tables/{}/regenerate-qr",
                    fixtures::UNIT_RESTAURANT_CENTRO,
                    fixtures::TABLE_01
                ),
                json!({}),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn test_manager_cannot_delete_table() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_manager().await;

        let response = app
            .delete_with_auth(
                &format!(
                    "/api/v1/units/{}/tables/{}",
                    fixtures::UNIT_RESTAURANT_CENTRO,
                    fixtures::TABLE_01
                ),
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
    async fn test_cannot_list_tables_from_other_tenant_unit() {
        let app = TestApp::new().await;
        // User from Restaurant tenant trying to access Pub tenant's unit
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(
                &format!("/api/v1/units/{}/tables", fixtures::UNIT_PUB),
                &token,
            )
            .await;

        // Should return 403 (forbidden) or 404 (unit not found for this tenant)
        assert!(
            response.status == StatusCode::FORBIDDEN || response.status == StatusCode::NOT_FOUND,
            "Expected 403 or 404, got: {}",
            response.status
        );
    }

    #[tokio::test]
    async fn test_cannot_get_table_from_other_tenant() {
        let app = TestApp::new().await;
        // User from Restaurant tenant trying to access Pub tenant's table
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(
                &format!(
                    "/api/v1/units/{}/tables/{}",
                    fixtures::UNIT_RESTAURANT_CENTRO,
                    fixtures::TABLE_PUB_01
                ),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_cannot_create_table_in_other_tenant_unit() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                &format!("/api/v1/units/{}/tables", fixtures::UNIT_PUB),
                json!({
                    "number": "HACKED-TABLE"
                }),
                &token,
            )
            .await;

        assert!(
            response.status == StatusCode::FORBIDDEN || response.status == StatusCode::NOT_FOUND,
            "Expected 403 or 404, got: {}",
            response.status
        );
    }

    #[tokio::test]
    async fn test_cannot_update_table_from_other_tenant() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .put_json_with_auth(
                &format!(
                    "/api/v1/units/{}/tables/{}",
                    fixtures::UNIT_RESTAURANT_CENTRO,
                    fixtures::TABLE_PUB_01
                ),
                json!({
                    "display_name": "Hacked Table"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_cannot_delete_table_from_other_tenant() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .delete_with_auth(
                &format!(
                    "/api/v1/units/{}/tables/{}",
                    fixtures::UNIT_RESTAURANT_CENTRO,
                    fixtures::TABLE_PUB_01
                ),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_list_returns_only_own_unit_tables() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(
                &format!("/api/v1/units/{}/tables", fixtures::UNIT_RESTAURANT_CENTRO),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK);
        let json: Value = response.json_value();
        let tables = json["tables"].as_array().unwrap();

        // Verify all tables belong to the same unit
        for table in tables {
            assert_eq!(
                table["unit_id"],
                fixtures::UNIT_RESTAURANT_CENTRO.to_string(),
                "Table should belong to UNIT_RESTAURANT_CENTRO"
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

        let response = app
            .get(&format!(
                "/api/v1/units/{}/tables",
                fixtures::UNIT_RESTAURANT_CENTRO
            ))
            .await;

        assert_eq!(response.status, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn test_unauthenticated_get_fails() {
        let app = TestApp::new().await;

        let response = app
            .get(&format!(
                "/api/v1/units/{}/tables/{}",
                fixtures::UNIT_RESTAURANT_CENTRO,
                fixtures::TABLE_01
            ))
            .await;

        assert_eq!(response.status, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn test_unauthenticated_create_fails() {
        let app = TestApp::new().await;

        let response = app
            .post_json(
                &format!("/api/v1/units/{}/tables", fixtures::UNIT_RESTAURANT_CENTRO),
                json!({
                    "number": "T-UNAUTH"
                }),
            )
            .await;

        assert_eq!(response.status, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn test_invalid_token_fails() {
        let app = TestApp::new().await;

        let response = app
            .get_with_auth(
                &format!("/api/v1/units/{}/tables", fixtures::UNIT_RESTAURANT_CENTRO),
                "invalid.token.here",
            )
            .await;

        assert_eq!(response.status, StatusCode::UNAUTHORIZED);
    }

    #[tokio::test]
    async fn test_malformed_token_fails() {
        let app = TestApp::new().await;

        let response = app
            .get_with_auth(
                &format!("/api/v1/units/{}/tables", fixtures::UNIT_RESTAURANT_CENTRO),
                "not-even-a-jwt",
            )
            .await;

        assert_eq!(response.status, StatusCode::UNAUTHORIZED);
    }
}

// ============================================================================
// Validation Tests
// ============================================================================

mod validation_tests {
    use super::*;

    #[tokio::test]
    async fn test_create_missing_number() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                &format!("/api/v1/units/{}/tables", fixtures::UNIT_RESTAURANT_CENTRO),
                json!({
                    "display_name": "Mesa sem número"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
    }

    #[tokio::test]
    async fn test_invalid_status_value() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        let response = app
            .patch_json_with_auth(
                &format!(
                    "/api/v1/units/{}/tables/{}/status",
                    fixtures::UNIT_RESTAURANT_CENTRO,
                    fixtures::TABLE_01
                ),
                json!({
                    "status": "invalid_status"
                }),
                &token,
            )
            .await;

        assert!(
            response.status == StatusCode::BAD_REQUEST
                || response.status == StatusCode::UNPROCESSABLE_ENTITY,
            "Expected 400 or 422, got: {}",
            response.status
        );
    }

    #[tokio::test]
    async fn test_invalid_unit_uuid() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth("/api/v1/units/not-a-uuid/tables", &token)
            .await;

        assert_eq!(response.status, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn test_invalid_table_uuid() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(
                &format!(
                    "/api/v1/units/{}/tables/not-a-uuid",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::BAD_REQUEST);
    }
}

// ============================================================================
// Error Tests
// ============================================================================

mod error_tests {
    use super::*;
    use uuid::Uuid;

    #[tokio::test]
    async fn test_get_nonexistent_table() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let nonexistent_id = Uuid::new_v4();

        let response = app
            .get_with_auth(
                &format!(
                    "/api/v1/units/{}/tables/{}",
                    fixtures::UNIT_RESTAURANT_CENTRO,
                    nonexistent_id
                ),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_update_nonexistent_table() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let nonexistent_id = Uuid::new_v4();

        let response = app
            .put_json_with_auth(
                &format!(
                    "/api/v1/units/{}/tables/{}",
                    fixtures::UNIT_RESTAURANT_CENTRO,
                    nonexistent_id
                ),
                json!({
                    "display_name": "Updated"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_delete_nonexistent_table() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let nonexistent_id = Uuid::new_v4();

        let response = app
            .delete_with_auth(
                &format!(
                    "/api/v1/units/{}/tables/{}",
                    fixtures::UNIT_RESTAURANT_CENTRO,
                    nonexistent_id
                ),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn test_duplicate_table_number_same_unit() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Create first table
        let response1 = app
            .post_json_with_auth(
                &format!("/api/v1/units/{}/tables", fixtures::UNIT_RESTAURANT_CENTRO),
                json!({
                    "number": "T-DUPLICATE"
                }),
                &token,
            )
            .await;

        assert_eq!(response1.status, StatusCode::CREATED);

        // Try to create duplicate
        let response2 = app
            .post_json_with_auth(
                &format!("/api/v1/units/{}/tables", fixtures::UNIT_RESTAURANT_CENTRO),
                json!({
                    "number": "T-DUPLICATE"
                }),
                &token,
            )
            .await;

        assert_eq!(response2.status, StatusCode::CONFLICT);
    }

    #[tokio::test]
    async fn test_nonexistent_unit() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let nonexistent_unit = Uuid::new_v4();

        let response = app
            .get_with_auth(
                &format!("/api/v1/units/{}/tables", nonexistent_unit),
                &token,
            )
            .await;

        // Could be 404 (unit not found) or 403 (forbidden - unit doesn't belong to tenant)
        assert!(
            response.status == StatusCode::NOT_FOUND || response.status == StatusCode::FORBIDDEN,
            "Expected 404 or 403, got: {}",
            response.status
        );
    }
}

// ============================================================================
// Response Structure Tests
// ============================================================================

mod response_structure_tests {
    use super::*;

    #[tokio::test]
    async fn test_table_response_has_all_fields() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(
                &format!(
                    "/api/v1/units/{}/tables/{}",
                    fixtures::UNIT_RESTAURANT_CENTRO,
                    fixtures::TABLE_01
                ),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK);
        let json: Value = response.json_value();

        // Required fields (based on TableResponse struct)
        assert!(json.get("id").is_some(), "Missing id");
        assert!(json.get("unit_id").is_some(), "Missing unit_id");
        assert!(json.get("number").is_some(), "Missing number");
        assert!(json.get("qr_code_hash").is_some(), "Missing qr_code_hash");
        assert!(json.get("status").is_some(), "Missing status");
        assert!(json.get("is_active").is_some(), "Missing is_active");
        assert!(json.get("created_at").is_some(), "Missing created_at");
        assert!(json.get("updated_at").is_some(), "Missing updated_at");
    }

    #[tokio::test]
    async fn test_list_response_structure() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(
                &format!("/api/v1/units/{}/tables", fixtures::UNIT_RESTAURANT_CENTRO),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK);
        let json: Value = response.json_value();

        assert!(
            json.get("tables").is_some(),
            "Response should have 'tables' array"
        );
        assert!(json["tables"].is_array(), "tables should be an array");
    }

    #[tokio::test]
    async fn test_created_response_returns_table() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                &format!("/api/v1/units/{}/tables", fixtures::UNIT_RESTAURANT_CENTRO),
                json!({
                    "number": "T-RESPONSE-TEST"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::CREATED);
        let json: Value = response.json_value();

        // Should return the created table directly
        assert!(json.get("id").is_some(), "Response should have id");
        assert_eq!(json["number"], "T-RESPONSE-TEST");
    }
}

// ============================================================================
// Inactive State Tests - Role-based visibility
// ============================================================================

mod inactive_state_tests {
    use super::*;

    #[tokio::test]
    async fn test_employee_cannot_see_inactive_tables() {
        let app = TestApp::new().await;
        // Funcionário (waiter) não deve ver mesas inativas
        let token = app.login_as_restaurant_waiter().await;

        let response = app
            .get_with_auth(
                &format!("/api/v1/units/{}/tables", fixtures::UNIT_RESTAURANT_CENTRO),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        let tables = json["tables"].as_array().unwrap();

        // Verificar que nenhuma mesa inativa é retornada para funcionários
        for table in tables {
            assert_eq!(
                table["is_active"], true,
                "Inactive table should not be visible to employee: {:?}",
                table
            );
        }

        // Verificar que a mesa inativa NÃO está na lista
        let inactive_found = tables
            .iter()
            .any(|t| t["id"] == fixtures::TABLE_INACTIVE.to_string());
        assert!(
            !inactive_found,
            "TABLE_INACTIVE should not be visible to employee"
        );
    }

    #[tokio::test]
    async fn test_admin_can_see_inactive_tables() {
        let app = TestApp::new().await;
        // Admin deve ver todas as mesas, incluindo inativas
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(
                &format!("/api/v1/units/{}/tables", fixtures::UNIT_RESTAURANT_CENTRO),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        let tables = json["tables"].as_array().unwrap();

        // Verificar que a mesa inativa está na lista para admin
        let inactive_found = tables
            .iter()
            .any(|t| t["id"] == fixtures::TABLE_INACTIVE.to_string());
        assert!(inactive_found, "TABLE_INACTIVE should be visible to admin");
    }

    #[tokio::test]
    async fn test_admin_can_filter_active_only() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Admin pode filtrar para ver apenas mesas ativas
        let response = app
            .get_with_auth(
                &format!(
                    "/api/v1/units/{}/tables?is_active=true",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        let tables = json["tables"].as_array().unwrap();

        // Verificar que nenhuma mesa inativa é retornada com filtro
        for table in tables {
            assert_eq!(
                table["is_active"], true,
                "Inactive table should not be in is_active=true listing: {:?}",
                table
            );
        }
    }

    #[tokio::test]
    async fn test_get_inactive_table_by_id_succeeds() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Admin deve conseguir ver mesa inativa por ID
        let response = app
            .get_with_auth(
                &format!(
                    "/api/v1/units/{}/tables/{}",
                    fixtures::UNIT_RESTAURANT_CENTRO,
                    fixtures::TABLE_INACTIVE
                ),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        assert_eq!(json["is_active"], false);
    }

    #[tokio::test]
    async fn test_cannot_create_session_on_inactive_table() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Tentar criar sessão em mesa inativa
        let response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/tables/{}/sessions",
                    fixtures::UNIT_RESTAURANT_CENTRO,
                    fixtures::TABLE_INACTIVE
                ),
                json!({
                    "guests_count": 4
                }),
                &token,
            )
            .await;

        // Deve falhar - mesa inativa não aceita novas sessões
        assert!(
            response.status == StatusCode::BAD_REQUEST
                || response.status == StatusCode::CONFLICT
                || response.status == StatusCode::UNPROCESSABLE_ENTITY,
            "Expected 400/409/422 for inactive table, got {}: {}",
            response.status,
            response.body
        );
    }

    #[tokio::test]
    async fn test_cannot_transfer_session_to_inactive_table() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Tentar transferir sessão ativa para mesa inativa
        let response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/sessions/{}/transfer-table",
                    fixtures::SESSION_ACTIVE
                ),
                json!({
                    "new_table_id": fixtures::TABLE_INACTIVE.to_string()
                }),
                &token,
            )
            .await;

        // Deve falhar - mesa inativa não pode receber transferências
        assert!(
            response.status == StatusCode::BAD_REQUEST
                || response.status == StatusCode::CONFLICT
                || response.status == StatusCode::UNPROCESSABLE_ENTITY,
            "Expected 400/409/422 for transfer to inactive table, got {}: {}",
            response.status,
            response.body
        );
    }

    #[tokio::test]
    async fn test_activate_inactive_table() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Ativar mesa inativa
        let response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/tables/{}/activate",
                    fixtures::UNIT_RESTAURANT_CENTRO,
                    fixtures::TABLE_INACTIVE
                ),
                json!({}),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        assert_eq!(json["is_active"], true);

        // Restaurar estado original
        app.post_json_with_auth(
            &format!(
                "/api/v1/units/{}/tables/{}/deactivate",
                fixtures::UNIT_RESTAURANT_CENTRO,
                fixtures::TABLE_INACTIVE
            ),
            json!({}),
            &token,
        )
        .await;
    }
}
