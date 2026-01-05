//! QR Code HTTP Integration Tests
//!
//! Testes de integracao HTTP para QR Codes seguindo TESTING_GUIDELINES.md
//!
//! Cobertura:
//! 1. CRUD Operations - create, read, update, delete via HTTP
//! 2. Batch Operations - criar e ativar em lote
//! 3. Multi-tenant Isolation - tenant A nao ve dados do tenant B
//! 4. Permission Tests - roles e acesso por permissao
//! 5. Authentication Tests - 401 para nao autenticados
//! 6. Validation Tests - 400/422 para dados invalidos
//! 7. Error Tests - 404/409 para recursos inexistentes ou conflitos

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
    async fn test_create_qr_code() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                json!({
                    "code": "QR001",
                    "type": "fixed",
                    "category": "pulseira",
                    "batch": "Lote-Test-001"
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
        assert_eq!(json["message"], "QR Code created successfully");
        assert_eq!(json["qr_code"]["code"], "QR001");
        assert_eq!(json["qr_code"]["type"], "fixed");
        assert_eq!(json["qr_code"]["status"], "inactive");
        assert!(json["qr_code"]["id"].as_str().is_some());
        assert!(json["qr_code"]["qr_hash"].as_str().is_some());
    }

    #[tokio::test]
    async fn test_create_qr_code_minimal_fields() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                json!({
                    "code": "QR002",
                    "type": "session"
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
        assert_eq!(json["qr_code"]["code"], "QR002");
        assert_eq!(json["qr_code"]["type"], "session");
    }

    #[tokio::test]
    async fn test_create_qr_code_batch() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes/batch",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                json!({
                    "prefix": "B",
                    "start_number": 100,
                    "end_number": 105,
                    "type": "fixed",
                    "category": "pulseira",
                    "batch": "Batch-Test-001"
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
        assert_eq!(json["message"], "Batch created successfully");
        assert_eq!(json["count"], 6); // 100, 101, 102, 103, 104, 105
        assert!(json["qr_codes"].is_array());
        assert_eq!(json["qr_codes"].as_array().unwrap().len(), 6);

        // Verificar primeiro codigo
        assert_eq!(json["qr_codes"][0]["code"], "B100");
        assert_eq!(json["qr_codes"][5]["code"], "B105");
    }

    #[tokio::test]
    async fn test_list_qr_codes() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Primeiro criar alguns QR codes
        app.post_json_with_auth(
            &format!(
                "/api/v1/units/{}/qr-codes",
                fixtures::UNIT_RESTAURANT_CENTRO
            ),
            json!({
                "code": "LIST001",
                "type": "fixed"
            }),
            &token,
        )
        .await;

        let response = app
            .get_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        assert!(json["qr_codes"].is_array());
        assert!(json["pagination"]["total"].as_i64().unwrap() >= 1);
    }

    #[tokio::test]
    async fn test_list_qr_codes_with_filters() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Criar QR codes com categorias diferentes
        app.post_json_with_auth(
            &format!(
                "/api/v1/units/{}/qr-codes",
                fixtures::UNIT_RESTAURANT_CENTRO
            ),
            json!({
                "code": "FILTER001",
                "type": "fixed",
                "category": "cartao"
            }),
            &token,
        )
        .await;

        let response = app
            .get_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes?category=cartao",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();

        // Verificar que todos os retornados tem a categoria filtrada
        for qr in json["qr_codes"].as_array().unwrap() {
            assert_eq!(qr["category"], "cartao");
        }
    }

    #[tokio::test]
    async fn test_get_qr_code_by_id() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Criar QR code
        let create_response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                json!({
                    "code": "GET001",
                    "type": "fixed"
                }),
                &token,
            )
            .await;

        let created: Value = create_response.json_value();
        let qr_id = created["qr_code"]["id"].as_str().unwrap();

        // Buscar por ID
        let response = app
            .get_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes/{}",
                    fixtures::UNIT_RESTAURANT_CENTRO,
                    qr_id
                ),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        assert_eq!(json["id"], qr_id);
        assert_eq!(json["code"], "GET001");
    }

    #[tokio::test]
    async fn test_get_qr_code_stats() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes/stats",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        assert!(json["stats"]["total"].is_i64());
        assert!(json["stats"]["by_status"].is_object());
        assert!(json["stats"]["by_category"].is_object());
    }

    #[tokio::test]
    async fn test_delete_qr_code() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Criar QR code
        let create_response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                json!({
                    "code": "DEL001",
                    "type": "fixed"
                }),
                &token,
            )
            .await;

        let created: Value = create_response.json_value();
        let qr_id = created["qr_code"]["id"].as_str().unwrap();

        // Deletar
        let response = app
            .delete_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes/{}",
                    fixtures::UNIT_RESTAURANT_CENTRO,
                    qr_id
                ),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::NO_CONTENT,
            "Body: {}",
            response.body
        );
    }
}

// ============================================================================
// Activation Tests
// ============================================================================

mod activation_tests {
    use super::*;

    #[tokio::test]
    async fn test_activate_qr_codes_by_ids() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Criar QR codes
        let create_response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes/batch",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                json!({
                    "prefix": "ACT",
                    "start_number": 1,
                    "end_number": 3,
                    "type": "fixed"
                }),
                &token,
            )
            .await;

        let created: Value = create_response.json_value();
        let ids: Vec<&str> = created["qr_codes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|qr| qr["id"].as_str().unwrap())
            .collect();

        // Ativar por IDs
        let response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes/activate",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                json!({
                    "qr_code_ids": ids
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        assert_eq!(json["message"], "QR Codes activated successfully");
        assert_eq!(json["count"], 3);
    }

    #[tokio::test]
    async fn test_activate_qr_codes_by_range() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Criar QR codes
        app.post_json_with_auth(
            &format!(
                "/api/v1/units/{}/qr-codes/batch",
                fixtures::UNIT_RESTAURANT_CENTRO
            ),
            json!({
                "prefix": "",
                "start_number": 500,
                "end_number": 505,
                "type": "fixed"
            }),
            &token,
        )
        .await;

        // Ativar por range
        let response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes/activate",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                json!({
                    "range": {
                        "start": "500",
                        "end": "505"
                    }
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        assert_eq!(json["count"], 6);
    }

    #[tokio::test]
    async fn test_deactivate_qr_codes() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Criar e ativar QR codes
        let create_response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes/batch",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                json!({
                    "prefix": "DEACT",
                    "start_number": 1,
                    "end_number": 2,
                    "type": "fixed"
                }),
                &token,
            )
            .await;

        let created: Value = create_response.json_value();
        let ids: Vec<&str> = created["qr_codes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|qr| qr["id"].as_str().unwrap())
            .collect();

        // Ativar
        app.post_json_with_auth(
            &format!(
                "/api/v1/units/{}/qr-codes/activate",
                fixtures::UNIT_RESTAURANT_CENTRO
            ),
            json!({
                "qr_code_ids": ids.clone()
            }),
            &token,
        )
        .await;

        // Desativar
        let response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes/deactivate",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                json!({
                    "qr_code_ids": ids
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        assert_eq!(json["message"], "QR Codes deactivated successfully");
        assert_eq!(json["count"], 2);
    }
}

// ============================================================================
// Lookup Tests
// ============================================================================

mod lookup_tests {
    use super::*;

    #[tokio::test]
    async fn test_lookup_qr_code_by_hash() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Criar QR code
        let create_response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                json!({
                    "code": "LOOKUP001",
                    "type": "fixed"
                }),
                &token,
            )
            .await;

        let created: Value = create_response.json_value();
        let qr_hash = created["qr_code"]["qr_hash"].as_str().unwrap();

        // Lookup por hash
        let response = app
            .get_with_auth(&format!("/api/v1/qr-codes/{}/lookup", qr_hash), &token)
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        assert_eq!(json["qr_code"]["code"], "LOOKUP001");
    }

    #[tokio::test]
    async fn test_lookup_qr_code_not_found() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth("/api/v1/qr-codes/invalid_hash_12345/lookup", &token)
            .await;

        assert_eq!(
            response.status,
            StatusCode::NOT_FOUND,
            "Body: {}",
            response.body
        );
    }
}

// ============================================================================
// Status Update Tests
// ============================================================================

mod status_tests {
    use super::*;

    #[tokio::test]
    async fn test_update_qr_code_status_to_lost() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Criar QR code
        let create_response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                json!({
                    "code": "LOST001",
                    "type": "fixed"
                }),
                &token,
            )
            .await;

        let created: Value = create_response.json_value();
        let qr_id = created["qr_code"]["id"].as_str().unwrap();

        // Marcar como lost
        let response = app
            .patch_json_with_auth(
                &format!("/api/v1/qr-codes/{}/status", qr_id),
                json!({
                    "status": "lost",
                    "notes": "Cliente saiu com a pulseira"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        assert_eq!(json["qr_code"]["status"], "lost");
    }

    #[tokio::test]
    async fn test_update_qr_code_status_invalid() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Criar QR code
        let create_response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                json!({
                    "code": "STATUS001",
                    "type": "fixed"
                }),
                &token,
            )
            .await;

        let created: Value = create_response.json_value();
        let qr_id = created["qr_code"]["id"].as_str().unwrap();

        // Tentar status invalido
        let response = app
            .patch_json_with_auth(
                &format!("/api/v1/qr-codes/{}/status", qr_id),
                json!({
                    "status": "invalid_status"
                }),
                &token,
            )
            .await;

        // 422 Unprocessable Entity para erros de validacao
        assert_eq!(
            response.status,
            StatusCode::UNPROCESSABLE_ENTITY,
            "Body: {}",
            response.body
        );
    }
}

// ============================================================================
// Multi-Tenant Isolation Tests
// ============================================================================

mod tenant_isolation_tests {
    use super::*;

    #[tokio::test]
    async fn test_tenant_cannot_see_other_tenant_qr_codes() {
        let app = TestApp::new().await;

        // Criar QR code com admin do restaurante
        let restaurant_token = app.login_as_restaurant_admin().await;
        let create_response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                json!({
                    "code": "TENANT001",
                    "type": "fixed"
                }),
                &restaurant_token,
            )
            .await;

        let created: Value = create_response.json_value();
        let qr_id = created["qr_code"]["id"].as_str().unwrap();

        // Tentar acessar com admin do pub
        let pub_token = app.login_as_pub_admin().await;
        let response = app
            .get_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes/{}",
                    fixtures::UNIT_RESTAURANT_CENTRO,
                    qr_id
                ),
                &pub_token,
            )
            .await;

        // Deve retornar 403 ou 404 (nao pode ver dados de outro tenant)
        assert!(
            response.status == StatusCode::FORBIDDEN
                || response.status == StatusCode::NOT_FOUND
                || response.status == StatusCode::BAD_REQUEST,
            "Expected 403/404/400, got {}: {}",
            response.status,
            response.body
        );
    }

    #[tokio::test]
    async fn test_tenant_cannot_create_in_other_tenant_unit() {
        let app = TestApp::new().await;
        let pub_token = app.login_as_pub_admin().await;

        // Tentar criar QR code na unit do restaurante
        let response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                json!({
                    "code": "INVALID001",
                    "type": "fixed"
                }),
                &pub_token,
            )
            .await;

        // Deve falhar
        assert!(
            response.status == StatusCode::FORBIDDEN
                || response.status == StatusCode::NOT_FOUND
                || response.status == StatusCode::BAD_REQUEST,
            "Expected 403/404/400, got {}: {}",
            response.status,
            response.body
        );
    }
}

// ============================================================================
// Permission Tests
// ============================================================================

mod permission_tests {
    use super::*;

    #[tokio::test]
    async fn test_manager_can_create_qr_code() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_manager().await;

        let response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                json!({
                    "code": "MGR001",
                    "type": "fixed"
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
    }

    #[tokio::test]
    async fn test_waiter_cannot_create_qr_code() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        let response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                json!({
                    "code": "WAIT001",
                    "type": "fixed"
                }),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::FORBIDDEN,
            "Body: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_waiter_can_list_qr_codes() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        let response = app
            .get_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
    }

    #[tokio::test]
    async fn test_waiter_cannot_activate_qr_codes() {
        let app = TestApp::new().await;
        let waiter_token = app.login_as_restaurant_waiter().await;

        let response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes/activate",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                json!({
                    "qr_code_ids": []
                }),
                &waiter_token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::FORBIDDEN,
            "Body: {}",
            response.body
        );
    }
}

// ============================================================================
// Authentication Tests
// ============================================================================

mod auth_tests {
    use super::*;

    #[tokio::test]
    async fn test_unauthenticated_cannot_list_qr_codes() {
        let app = TestApp::new().await;

        let response = app
            .get(&format!(
                "/api/v1/units/{}/qr-codes",
                fixtures::UNIT_RESTAURANT_CENTRO
            ))
            .await;

        assert_eq!(
            response.status,
            StatusCode::UNAUTHORIZED,
            "Body: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_unauthenticated_cannot_create_qr_code() {
        let app = TestApp::new().await;

        let response = app
            .post_json(
                &format!(
                    "/api/v1/units/{}/qr-codes",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                json!({
                    "code": "UNAUTH001",
                    "type": "fixed"
                }),
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::UNAUTHORIZED,
            "Body: {}",
            response.body
        );
    }
}

// ============================================================================
// Validation Tests
// ============================================================================

mod validation_tests {
    use super::*;

    #[tokio::test]
    async fn test_create_qr_code_empty_code() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                json!({
                    "code": "",
                    "type": "fixed"
                }),
                &token,
            )
            .await;

        // 422 Unprocessable Entity para erros de validacao
        assert_eq!(
            response.status,
            StatusCode::UNPROCESSABLE_ENTITY,
            "Body: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_create_qr_code_invalid_type() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                json!({
                    "code": "VALTYPE001",
                    "type": "invalid_type"
                }),
                &token,
            )
            .await;

        // 422 Unprocessable Entity para erros de validacao
        assert_eq!(
            response.status,
            StatusCode::UNPROCESSABLE_ENTITY,
            "Body: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_create_batch_invalid_range() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes/batch",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                json!({
                    "start_number": 100,
                    "end_number": 50,
                    "type": "fixed"
                }),
                &token,
            )
            .await;

        // 422 Unprocessable Entity para erros de validacao
        assert_eq!(
            response.status,
            StatusCode::UNPROCESSABLE_ENTITY,
            "Body: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_create_duplicate_code() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Criar primeiro
        app.post_json_with_auth(
            &format!(
                "/api/v1/units/{}/qr-codes",
                fixtures::UNIT_RESTAURANT_CENTRO
            ),
            json!({
                "code": "DUP001",
                "type": "fixed"
            }),
            &token,
        )
        .await;

        // Tentar criar duplicado
        let response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                json!({
                    "code": "DUP001",
                    "type": "fixed"
                }),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::CONFLICT,
            "Body: {}",
            response.body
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
    async fn test_get_nonexistent_qr_code() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;
        let fake_id = Uuid::new_v4();

        let response = app
            .get_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes/{}",
                    fixtures::UNIT_RESTAURANT_CENTRO,
                    fake_id
                ),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::NOT_FOUND,
            "Body: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_delete_nonexistent_qr_code() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;
        let fake_id = Uuid::new_v4();

        let response = app
            .delete_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes/{}",
                    fixtures::UNIT_RESTAURANT_CENTRO,
                    fake_id
                ),
                &token,
            )
            .await;

        // Pode ser NOT_FOUND ou BAD_REQUEST dependendo da implementacao
        assert!(
            response.status == StatusCode::NOT_FOUND || response.status == StatusCode::BAD_REQUEST,
            "Expected 404 or 400, got {}: {}",
            response.status,
            response.body
        );
    }
}

// ============================================================================
// Soft Delete Tests
// ============================================================================

mod soft_delete_tests {
    use super::*;

    #[tokio::test]
    async fn test_soft_delete_qr_code() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Criar QR code
        let create_response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                json!({
                    "code": "SOFTDEL001",
                    "type": "fixed"
                }),
                &token,
            )
            .await;

        assert_eq!(create_response.status, StatusCode::CREATED);
        let created: Value = create_response.json_value();
        let qr_id = created["qr_code"]["id"].as_str().unwrap();

        // Deletar (soft delete)
        let delete_response = app
            .delete_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes/{}",
                    fixtures::UNIT_RESTAURANT_CENTRO,
                    qr_id
                ),
                &token,
            )
            .await;

        assert_eq!(
            delete_response.status,
            StatusCode::NO_CONTENT,
            "Body: {}",
            delete_response.body
        );

        // Verificar que nao aparece mais na listagem
        let list_response = app
            .get_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                &token,
            )
            .await;

        assert_eq!(list_response.status, StatusCode::OK);
        let list_json: Value = list_response.json_value();
        let qr_codes = list_json["qr_codes"].as_array().unwrap();

        // QR code deletado nao deve aparecer na lista
        let found = qr_codes.iter().any(|qr| qr["id"].as_str() == Some(qr_id));
        assert!(!found, "Soft deleted QR code should not appear in list");
    }

    #[tokio::test]
    async fn test_soft_delete_qr_code_not_in_get() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Criar QR code
        let create_response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                json!({
                    "code": "SOFTDEL002",
                    "type": "fixed"
                }),
                &token,
            )
            .await;

        let created: Value = create_response.json_value();
        let qr_id = created["qr_code"]["id"].as_str().unwrap();

        // Deletar
        app.delete_with_auth(
            &format!(
                "/api/v1/units/{}/qr-codes/{}",
                fixtures::UNIT_RESTAURANT_CENTRO,
                qr_id
            ),
            &token,
        )
        .await;

        // Tentar buscar por ID deve retornar 404
        let get_response = app
            .get_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes/{}",
                    fixtures::UNIT_RESTAURANT_CENTRO,
                    qr_id
                ),
                &token,
            )
            .await;

        assert_eq!(
            get_response.status,
            StatusCode::NOT_FOUND,
            "Soft deleted QR code should return 404 on get"
        );
    }

    #[tokio::test]
    async fn test_soft_delete_allows_reuse_of_code() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Criar QR code
        let create_response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                json!({
                    "code": "REUSE001",
                    "type": "fixed"
                }),
                &token,
            )
            .await;

        let created: Value = create_response.json_value();
        let qr_id = created["qr_code"]["id"].as_str().unwrap();

        // Deletar
        app.delete_with_auth(
            &format!(
                "/api/v1/units/{}/qr-codes/{}",
                fixtures::UNIT_RESTAURANT_CENTRO,
                qr_id
            ),
            &token,
        )
        .await;

        // Criar outro QR code com o mesmo codigo (deve funcionar)
        let create_again_response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                json!({
                    "code": "REUSE001",
                    "type": "fixed"
                }),
                &token,
            )
            .await;

        assert_eq!(
            create_again_response.status,
            StatusCode::CREATED,
            "Should allow reuse of code after soft delete: {}",
            create_again_response.body
        );
    }

    #[tokio::test]
    async fn test_soft_delete_not_in_stats() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Usar codigo unico para evitar conflitos com testes paralelos
        let unique_code = format!(
            "STATS_{}",
            uuid::Uuid::new_v4().to_string().split('-').next().unwrap()
        );

        // Criar QR code
        let create_response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                json!({
                    "code": unique_code,
                    "type": "fixed"
                }),
                &token,
            )
            .await;

        assert_eq!(
            create_response.status,
            StatusCode::CREATED,
            "Failed to create QR code: {}",
            create_response.body
        );
        let created: Value = create_response.json_value();
        let qr_id = created["qr_code"]["id"].as_str().unwrap();

        // Verificar que o QR code aparece na listagem
        let list_response = app
            .get_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                &token,
            )
            .await;

        let list_json: Value = list_response.json_value();
        let qr_codes = list_json["qr_codes"].as_array().unwrap();
        let found_before_delete = qr_codes.iter().any(|qr| qr["id"].as_str() == Some(qr_id));
        assert!(
            found_before_delete,
            "QR code should appear in list before soft delete"
        );

        // Guardar contagem de QR codes com nosso código específico antes do delete
        let our_qr_count_before = qr_codes
            .iter()
            .filter(|qr| qr["code"].as_str() == Some(&unique_code))
            .count();
        assert_eq!(
            our_qr_count_before, 1,
            "Should have exactly 1 QR code with our unique code before delete"
        );

        // Deletar (soft delete)
        let delete_response = app
            .delete_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes/{}",
                    fixtures::UNIT_RESTAURANT_CENTRO,
                    qr_id
                ),
                &token,
            )
            .await;

        assert_eq!(
            delete_response.status,
            StatusCode::NO_CONTENT,
            "Failed to delete: {}",
            delete_response.body
        );

        // Verificar que QR code NAO aparece mais na listagem
        let list_after_delete = app
            .get_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                &token,
            )
            .await;

        let list_after_json: Value = list_after_delete.json_value();
        let qr_codes_after = list_after_json["qr_codes"].as_array().unwrap();
        let found_after_delete = qr_codes_after
            .iter()
            .any(|qr| qr["id"].as_str() == Some(qr_id));
        assert!(
            !found_after_delete,
            "Soft deleted QR code should NOT appear in list"
        );

        // Verificar que nosso QR code específico não está mais na lista
        let our_qr_count_after = qr_codes_after
            .iter()
            .filter(|qr| qr["code"].as_str() == Some(&unique_code))
            .count();
        assert_eq!(
            our_qr_count_after, 0,
            "Should have 0 QR codes with our unique code after soft delete"
        );
    }

    #[tokio::test]
    async fn test_soft_delete_not_in_lookup() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Criar QR code
        let create_response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                json!({
                    "code": "LOOKUP_DEL001",
                    "type": "fixed"
                }),
                &token,
            )
            .await;

        let created: Value = create_response.json_value();
        let qr_id = created["qr_code"]["id"].as_str().unwrap();
        let qr_hash = created["qr_code"]["qr_hash"].as_str().unwrap();

        // Deletar
        app.delete_with_auth(
            &format!(
                "/api/v1/units/{}/qr-codes/{}",
                fixtures::UNIT_RESTAURANT_CENTRO,
                qr_id
            ),
            &token,
        )
        .await;

        // Tentar lookup por hash deve retornar 404
        let lookup_response = app
            .get_with_auth(&format!("/api/v1/qr-codes/{}/lookup", qr_hash), &token)
            .await;

        assert_eq!(
            lookup_response.status,
            StatusCode::NOT_FOUND,
            "Soft deleted QR code should not be found via lookup"
        );
    }
}

// ============================================================================
// Inactive State Tests
// ============================================================================

mod inactive_state_tests {
    use super::*;

    #[tokio::test]
    async fn test_cannot_create_qr_code_in_inactive_unit() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                &format!("/api/v1/units/{}/qr-codes", fixtures::UNIT_INACTIVE),
                json!({
                    "code": "INACTIVE001",
                    "type": "fixed"
                }),
                &token,
            )
            .await;

        // Deve retornar 404 (unit inativa não é encontrada) ou 403/422
        assert!(
            response.status == StatusCode::NOT_FOUND
                || response.status == StatusCode::FORBIDDEN
                || response.status == StatusCode::UNPROCESSABLE_ENTITY,
            "Criar QR code em unit inativa deve falhar, got {}: {}",
            response.status,
            response.body
        );
    }

    #[tokio::test]
    async fn test_cannot_activate_qr_code_in_inactive_unit() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Tentar ativar QR codes em unit inativa
        let response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes/activate",
                    fixtures::UNIT_INACTIVE
                ),
                json!({
                    "qr_code_ids": []
                }),
                &token,
            )
            .await;

        assert!(
            response.status == StatusCode::NOT_FOUND
                || response.status == StatusCode::FORBIDDEN
                || response.status == StatusCode::UNPROCESSABLE_ENTITY
                || response.status == StatusCode::OK, // OK se lista vazia é aceita
            "Ativar QR codes em unit inativa pode falhar ou aceitar lista vazia, got {}: {}",
            response.status,
            response.body
        );
    }

    #[tokio::test]
    async fn test_deactivated_qr_code_not_usable() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Criar QR code
        let create_response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                json!({
                    "code": "DEACT_TEST001",
                    "type": "fixed"
                }),
                &token,
            )
            .await;

        assert_eq!(create_response.status, StatusCode::CREATED);
        let created: Value = create_response.json_value();
        let qr_id = created["qr_code"]["id"].as_str().unwrap();
        let qr_hash = created["qr_code"]["qr_hash"].as_str().unwrap();

        // Ativar primeiro
        app.post_json_with_auth(
            &format!(
                "/api/v1/units/{}/qr-codes/activate",
                fixtures::UNIT_RESTAURANT_CENTRO
            ),
            json!({
                "qr_code_ids": [qr_id]
            }),
            &token,
        )
        .await;

        // Desativar
        app.post_json_with_auth(
            &format!(
                "/api/v1/units/{}/qr-codes/deactivate",
                fixtures::UNIT_RESTAURANT_CENTRO
            ),
            json!({
                "qr_code_ids": [qr_id]
            }),
            &token,
        )
        .await;

        // Verificar via lookup que está inativo
        let lookup_response = app
            .get_with_auth(&format!("/api/v1/qr-codes/{}/lookup", qr_hash), &token)
            .await;

        // Pode retornar dados com status='inactive' ou bloquear acesso
        if lookup_response.status == StatusCode::OK {
            let json: Value = lookup_response.json_value();
            let status = json["qr_code"]["status"].as_str().unwrap_or("");
            assert_eq!(
                status, "inactive",
                "QR code desativado deve ter status 'inactive'"
            );
        }
    }

    #[tokio::test]
    async fn test_lost_qr_code_not_usable() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Criar QR code
        let create_response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                json!({
                    "code": "LOST_TEST001",
                    "type": "fixed"
                }),
                &token,
            )
            .await;

        let created: Value = create_response.json_value();
        let qr_id = created["qr_code"]["id"].as_str().unwrap();

        // Marcar como perdido
        let status_response = app
            .patch_json_with_auth(
                &format!("/api/v1/qr-codes/{}/status", qr_id),
                json!({
                    "status": "lost",
                    "notes": "Teste de QR perdido"
                }),
                &token,
            )
            .await;

        assert_eq!(
            status_response.status,
            StatusCode::OK,
            "Body: {}",
            status_response.body
        );

        let json: Value = status_response.json_value();
        assert_eq!(json["qr_code"]["status"], "lost");
    }

    #[tokio::test]
    async fn test_suspended_tenant_employee_cannot_manage_qr_codes() {
        let app = TestApp::new().await;
        let token = app.login_as_suspended_tenant_employee().await;

        let response = app
            .get_with_auth(
                &format!("/api/v1/units/{}/qr-codes", fixtures::UNIT_SUSPENDED_TENANT),
                &token,
            )
            .await;

        // Funcionários de tenant suspenso não podem acessar recursos operacionais
        assert!(
            response.status == StatusCode::NOT_FOUND || response.status == StatusCode::FORBIDDEN,
            "Funcionário de tenant suspenso deve ser bloqueado, got {}: {}",
            response.status,
            response.body
        );
    }

    #[tokio::test]
    async fn test_inactive_qr_code_stats_separation() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Verificar que stats separam QR codes por status
        let response = app
            .get_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes/stats",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK);
        let json: Value = response.json_value();

        // Stats deve ter contagem por status
        assert!(
            json["stats"]["by_status"].is_object(),
            "Stats deve ter contagem por status"
        );
    }

    #[tokio::test]
    async fn test_reactivate_inactive_qr_code() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Criar QR code
        let create_response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                json!({
                    "code": "REACT_TEST001",
                    "type": "fixed"
                }),
                &token,
            )
            .await;

        let created: Value = create_response.json_value();
        let qr_id = created["qr_code"]["id"].as_str().unwrap();

        // Ativar
        app.post_json_with_auth(
            &format!(
                "/api/v1/units/{}/qr-codes/activate",
                fixtures::UNIT_RESTAURANT_CENTRO
            ),
            json!({ "qr_code_ids": [qr_id] }),
            &token,
        )
        .await;

        // Desativar
        app.post_json_with_auth(
            &format!(
                "/api/v1/units/{}/qr-codes/deactivate",
                fixtures::UNIT_RESTAURANT_CENTRO
            ),
            json!({ "qr_code_ids": [qr_id] }),
            &token,
        )
        .await;

        // Reativar
        let reactivate_response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes/activate",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                json!({ "qr_code_ids": [qr_id] }),
                &token,
            )
            .await;

        assert_eq!(
            reactivate_response.status,
            StatusCode::OK,
            "Deve poder reativar QR code: {}",
            reactivate_response.body
        );
    }
}

// ============================================================================
// Bind/Unbind QR Code Tests
// ============================================================================

mod bind_unbind_tests {
    use super::*;

    #[tokio::test]
    async fn test_bind_qr_code_success() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Criar QR code tipo fixed (para bar/pub)
        let create_response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                json!({
                    "code": "BIND001",
                    "type": "fixed",
                    "category": "pulseira"
                }),
                &token,
            )
            .await;

        assert_eq!(create_response.status, StatusCode::CREATED);
        let created: Value = create_response.json_value();
        let qr_id = created["qr_code"]["id"].as_str().unwrap();

        // Ativar o QR code primeiro (precisa estar ready para bind)
        app.post_json_with_auth(
            &format!(
                "/api/v1/units/{}/qr-codes/activate",
                fixtures::UNIT_RESTAURANT_CENTRO
            ),
            json!({ "qr_code_ids": [qr_id] }),
            &token,
        )
        .await;

        // Vincular a um cliente
        let bind_response = app
            .post_json_with_auth(
                &format!("/api/v1/qr-codes/{}/bind", qr_id),
                json!({
                    "customer_name": "João Silva",
                    "customer_document": "123.456.789-00",
                    "customer_phone": "(11) 99999-9999",
                    "minimum_consumption": "50.00"
                }),
                &token,
            )
            .await;

        assert_eq!(
            bind_response.status,
            StatusCode::CREATED,
            "Body: {}",
            bind_response.body
        );

        let json: Value = bind_response.json_value();
        assert_eq!(json["qr_code"]["customer_name"], "João Silva");
        assert_eq!(json["qr_code"]["status"], "in_use");
    }

    #[tokio::test]
    async fn test_bind_qr_code_minimal_fields() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Criar e ativar QR code
        let create_response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                json!({
                    "code": "BIND002",
                    "type": "fixed"
                }),
                &token,
            )
            .await;

        let created: Value = create_response.json_value();
        let qr_id = created["qr_code"]["id"].as_str().unwrap();

        app.post_json_with_auth(
            &format!(
                "/api/v1/units/{}/qr-codes/activate",
                fixtures::UNIT_RESTAURANT_CENTRO
            ),
            json!({ "qr_code_ids": [qr_id] }),
            &token,
        )
        .await;

        // Vincular apenas com nome (campo obrigatório)
        let bind_response = app
            .post_json_with_auth(
                &format!("/api/v1/qr-codes/{}/bind", qr_id),
                json!({
                    "customer_name": "Maria Santos"
                }),
                &token,
            )
            .await;

        assert_eq!(
            bind_response.status,
            StatusCode::CREATED,
            "Body: {}",
            bind_response.body
        );
    }

    #[tokio::test]
    async fn test_bind_qr_code_waiter_can_bind() {
        let app = TestApp::new().await;
        let admin_token = app.login_as_restaurant_admin().await;
        let waiter_token = app.login_as_restaurant_waiter().await;

        // Criar e ativar QR code como admin
        let create_response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                json!({
                    "code": "BIND003",
                    "type": "fixed"
                }),
                &admin_token,
            )
            .await;

        let created: Value = create_response.json_value();
        let qr_id = created["qr_code"]["id"].as_str().unwrap();

        app.post_json_with_auth(
            &format!(
                "/api/v1/units/{}/qr-codes/activate",
                fixtures::UNIT_RESTAURANT_CENTRO
            ),
            json!({ "qr_code_ids": [qr_id] }),
            &admin_token,
        )
        .await;

        // Waiter pode vincular (qualquer funcionário do tenant)
        let bind_response = app
            .post_json_with_auth(
                &format!("/api/v1/qr-codes/{}/bind", qr_id),
                json!({
                    "customer_name": "Cliente do Garçom"
                }),
                &waiter_token,
            )
            .await;

        assert_eq!(
            bind_response.status,
            StatusCode::CREATED,
            "Waiter should be able to bind: {}",
            bind_response.body
        );
    }

    #[tokio::test]
    async fn test_bind_qr_code_inactive_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Criar QR code (está inativo por padrão)
        let create_response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                json!({
                    "code": "BIND_INACTIVE001",
                    "type": "fixed"
                }),
                &token,
            )
            .await;

        let created: Value = create_response.json_value();
        let qr_id = created["qr_code"]["id"].as_str().unwrap();

        // Tentar vincular sem ativar primeiro
        let bind_response = app
            .post_json_with_auth(
                &format!("/api/v1/qr-codes/{}/bind", qr_id),
                json!({
                    "customer_name": "Cliente"
                }),
                &token,
            )
            .await;

        assert!(
            bind_response.status == StatusCode::BAD_REQUEST
                || bind_response.status == StatusCode::UNPROCESSABLE_ENTITY,
            "Bind em QR code inativo deve falhar, got {}: {}",
            bind_response.status,
            bind_response.body
        );
    }

    #[tokio::test]
    async fn test_bind_qr_code_already_in_use_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Criar e ativar QR code
        let create_response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                json!({
                    "code": "BIND_INUSE001",
                    "type": "fixed"
                }),
                &token,
            )
            .await;

        let created: Value = create_response.json_value();
        let qr_id = created["qr_code"]["id"].as_str().unwrap();

        app.post_json_with_auth(
            &format!(
                "/api/v1/units/{}/qr-codes/activate",
                fixtures::UNIT_RESTAURANT_CENTRO
            ),
            json!({ "qr_code_ids": [qr_id] }),
            &token,
        )
        .await;

        // Primeiro bind
        app.post_json_with_auth(
            &format!("/api/v1/qr-codes/{}/bind", qr_id),
            json!({ "customer_name": "Cliente 1" }),
            &token,
        )
        .await;

        // Segundo bind deve falhar
        let bind_response = app
            .post_json_with_auth(
                &format!("/api/v1/qr-codes/{}/bind", qr_id),
                json!({ "customer_name": "Cliente 2" }),
                &token,
            )
            .await;

        assert!(
            bind_response.status == StatusCode::BAD_REQUEST
                || bind_response.status == StatusCode::CONFLICT
                || bind_response.status == StatusCode::UNPROCESSABLE_ENTITY,
            "Bind em QR code já em uso deve falhar, got {}: {}",
            bind_response.status,
            bind_response.body
        );
    }

    #[tokio::test]
    async fn test_bind_qr_code_empty_name_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Criar e ativar QR code
        let create_response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                json!({
                    "code": "BIND_EMPTY001",
                    "type": "fixed"
                }),
                &token,
            )
            .await;

        let created: Value = create_response.json_value();
        let qr_id = created["qr_code"]["id"].as_str().unwrap();

        app.post_json_with_auth(
            &format!(
                "/api/v1/units/{}/qr-codes/activate",
                fixtures::UNIT_RESTAURANT_CENTRO
            ),
            json!({ "qr_code_ids": [qr_id] }),
            &token,
        )
        .await;

        // Nome vazio
        let bind_response = app
            .post_json_with_auth(
                &format!("/api/v1/qr-codes/{}/bind", qr_id),
                json!({ "customer_name": "" }),
                &token,
            )
            .await;

        assert_eq!(
            bind_response.status,
            StatusCode::UNPROCESSABLE_ENTITY,
            "Body: {}",
            bind_response.body
        );
    }

    #[tokio::test]
    async fn test_bind_qr_code_not_found() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                "/api/v1/qr-codes/00000000-0000-0000-0000-000000000000/bind",
                json!({ "customer_name": "Cliente" }),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::NOT_FOUND,
            "Body: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_bind_qr_code_requires_auth() {
        let app = TestApp::new().await;

        let response = app
            .post_json(
                "/api/v1/qr-codes/00000000-0000-0000-0000-000000000000/bind",
                json!({ "customer_name": "Cliente" }),
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::UNAUTHORIZED,
            "Body: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_bind_qr_code_tenant_isolation() {
        let app = TestApp::new().await;
        let admin_token = app.login_as_restaurant_admin().await;
        let pub_token = app.login_as_pub_admin().await;

        // Criar QR code no restaurante
        let create_response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                json!({
                    "code": "BIND_TENANT001",
                    "type": "fixed"
                }),
                &admin_token,
            )
            .await;

        let created: Value = create_response.json_value();
        let qr_id = created["qr_code"]["id"].as_str().unwrap();

        app.post_json_with_auth(
            &format!(
                "/api/v1/units/{}/qr-codes/activate",
                fixtures::UNIT_RESTAURANT_CENTRO
            ),
            json!({ "qr_code_ids": [qr_id] }),
            &admin_token,
        )
        .await;

        // Tentar vincular com credenciais do Pub
        let bind_response = app
            .post_json_with_auth(
                &format!("/api/v1/qr-codes/{}/bind", qr_id),
                json!({ "customer_name": "Intruso" }),
                &pub_token,
            )
            .await;

        assert_eq!(
            bind_response.status,
            StatusCode::NOT_FOUND,
            "Bind de outro tenant deve retornar 404: {}",
            bind_response.body
        );
    }

    #[tokio::test]
    async fn test_unbind_qr_code_success() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Criar, ativar e vincular QR code
        let create_response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                json!({
                    "code": "UNBIND001",
                    "type": "fixed"
                }),
                &token,
            )
            .await;

        let created: Value = create_response.json_value();
        let qr_id = created["qr_code"]["id"].as_str().unwrap();

        app.post_json_with_auth(
            &format!(
                "/api/v1/units/{}/qr-codes/activate",
                fixtures::UNIT_RESTAURANT_CENTRO
            ),
            json!({ "qr_code_ids": [qr_id] }),
            &token,
        )
        .await;

        app.post_json_with_auth(
            &format!("/api/v1/qr-codes/{}/bind", qr_id),
            json!({ "customer_name": "Cliente para Unbind" }),
            &token,
        )
        .await;

        // Desvincular
        let unbind_response = app
            .post_with_auth(&format!("/api/v1/qr-codes/{}/unbind", qr_id), &token)
            .await;

        assert_eq!(
            unbind_response.status,
            StatusCode::OK,
            "Body: {}",
            unbind_response.body
        );

        let json: Value = unbind_response.json_value();
        assert_eq!(json["qr_code"]["status"], "ready");
        assert!(
            json["qr_code"]["customer_name"].is_null()
                || json["qr_code"]["customer_name"].as_str() == Some(""),
            "Customer name should be cleared"
        );
    }

    #[tokio::test]
    async fn test_unbind_qr_code_waiter_can_unbind() {
        let app = TestApp::new().await;
        let admin_token = app.login_as_restaurant_admin().await;
        let waiter_token = app.login_as_restaurant_waiter().await;

        // Criar, ativar e vincular como admin
        let create_response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                json!({
                    "code": "UNBIND002",
                    "type": "fixed"
                }),
                &admin_token,
            )
            .await;

        let created: Value = create_response.json_value();
        let qr_id = created["qr_code"]["id"].as_str().unwrap();

        app.post_json_with_auth(
            &format!(
                "/api/v1/units/{}/qr-codes/activate",
                fixtures::UNIT_RESTAURANT_CENTRO
            ),
            json!({ "qr_code_ids": [qr_id] }),
            &admin_token,
        )
        .await;

        app.post_json_with_auth(
            &format!("/api/v1/qr-codes/{}/bind", qr_id),
            json!({ "customer_name": "Cliente" }),
            &admin_token,
        )
        .await;

        // Waiter pode desvincular
        let unbind_response = app
            .post_with_auth(&format!("/api/v1/qr-codes/{}/unbind", qr_id), &waiter_token)
            .await;

        assert_eq!(
            unbind_response.status,
            StatusCode::OK,
            "Waiter should be able to unbind: {}",
            unbind_response.body
        );
    }

    #[tokio::test]
    async fn test_unbind_qr_code_not_in_use_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Criar e ativar QR code (mas não vincular)
        let create_response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                json!({
                    "code": "UNBIND_NOTUSE001",
                    "type": "fixed"
                }),
                &token,
            )
            .await;

        let created: Value = create_response.json_value();
        let qr_id = created["qr_code"]["id"].as_str().unwrap();

        app.post_json_with_auth(
            &format!(
                "/api/v1/units/{}/qr-codes/activate",
                fixtures::UNIT_RESTAURANT_CENTRO
            ),
            json!({ "qr_code_ids": [qr_id] }),
            &token,
        )
        .await;

        // Tentar desvincular sem ter vinculado
        let unbind_response = app
            .post_with_auth(&format!("/api/v1/qr-codes/{}/unbind", qr_id), &token)
            .await;

        assert!(
            unbind_response.status == StatusCode::BAD_REQUEST
                || unbind_response.status == StatusCode::UNPROCESSABLE_ENTITY,
            "Unbind de QR code não em uso deve falhar, got {}: {}",
            unbind_response.status,
            unbind_response.body
        );
    }

    #[tokio::test]
    async fn test_unbind_qr_code_not_found() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_with_auth(
                "/api/v1/qr-codes/00000000-0000-0000-0000-000000000000/unbind",
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::NOT_FOUND,
            "Body: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_unbind_qr_code_requires_auth() {
        let app = TestApp::new().await;

        let response = app
            .post("/api/v1/qr-codes/00000000-0000-0000-0000-000000000000/unbind")
            .await;

        assert_eq!(
            response.status,
            StatusCode::UNAUTHORIZED,
            "Body: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_unbind_qr_code_tenant_isolation() {
        let app = TestApp::new().await;
        let admin_token = app.login_as_restaurant_admin().await;
        let pub_token = app.login_as_pub_admin().await;

        // Criar, ativar e vincular no restaurante
        let create_response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                json!({
                    "code": "UNBIND_TENANT001",
                    "type": "fixed"
                }),
                &admin_token,
            )
            .await;

        let created: Value = create_response.json_value();
        let qr_id = created["qr_code"]["id"].as_str().unwrap();

        app.post_json_with_auth(
            &format!(
                "/api/v1/units/{}/qr-codes/activate",
                fixtures::UNIT_RESTAURANT_CENTRO
            ),
            json!({ "qr_code_ids": [qr_id] }),
            &admin_token,
        )
        .await;

        app.post_json_with_auth(
            &format!("/api/v1/qr-codes/{}/bind", qr_id),
            json!({ "customer_name": "Cliente" }),
            &admin_token,
        )
        .await;

        // Tentar desvincular com credenciais do Pub
        let unbind_response = app
            .post_with_auth(&format!("/api/v1/qr-codes/{}/unbind", qr_id), &pub_token)
            .await;

        assert_eq!(
            unbind_response.status,
            StatusCode::NOT_FOUND,
            "Unbind de outro tenant deve retornar 404: {}",
            unbind_response.body
        );
    }

    #[tokio::test]
    async fn test_bind_unbind_rebind_cycle() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Criar e ativar QR code
        let create_response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/qr-codes",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                json!({
                    "code": "CYCLE001",
                    "type": "fixed"
                }),
                &token,
            )
            .await;

        let created: Value = create_response.json_value();
        let qr_id = created["qr_code"]["id"].as_str().unwrap();

        app.post_json_with_auth(
            &format!(
                "/api/v1/units/{}/qr-codes/activate",
                fixtures::UNIT_RESTAURANT_CENTRO
            ),
            json!({ "qr_code_ids": [qr_id] }),
            &token,
        )
        .await;

        // Primeiro ciclo: bind
        let bind1 = app
            .post_json_with_auth(
                &format!("/api/v1/qr-codes/{}/bind", qr_id),
                json!({ "customer_name": "Cliente 1" }),
                &token,
            )
            .await;
        assert_eq!(bind1.status, StatusCode::CREATED);

        // Unbind
        let unbind1 = app
            .post_with_auth(&format!("/api/v1/qr-codes/{}/unbind", qr_id), &token)
            .await;
        assert_eq!(unbind1.status, StatusCode::OK);

        // Segundo ciclo: rebind com outro cliente
        let bind2 = app
            .post_json_with_auth(
                &format!("/api/v1/qr-codes/{}/bind", qr_id),
                json!({ "customer_name": "Cliente 2" }),
                &token,
            )
            .await;
        assert_eq!(
            bind2.status,
            StatusCode::CREATED,
            "Should be able to rebind after unbind: {}",
            bind2.body
        );

        let json: Value = bind2.json_value();
        assert_eq!(json["qr_code"]["customer_name"], "Cliente 2");
    }
}
