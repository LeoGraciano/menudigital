//! Table Session HTTP Integration Tests
//!
//! Testes de integração HTTP para sessões de mesa seguindo TESTING_GUIDELINES.md
//!
//! Cobertura:
//! 1. CRUD Operations - create, read, update via HTTP
//! 2. Status Transitions - active -> awaiting_payment -> closed
//! 3. Table Transfer - transferir sessão entre mesas
//! 4. Multi-tenant Isolation - tenant A não vê dados do tenant B
//! 5. Permission Tests - roles e acesso por permissão
//! 6. Authentication Tests - 401 para não autenticados
//! 7. Validation Tests - 400/422 para dados inválidos
//! 8. Error Tests - 404/409 para recursos inexistentes ou conflitos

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
    async fn test_create_session() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Mesa 05 está disponível (sem sessão ativa)
        let response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/tables/{}/sessions",
                    fixtures::UNIT_RESTAURANT_CENTRO,
                    fixtures::TABLE_05
                ),
                json!({
                    "guests_count": 4,
                    "notes": "Aniversário"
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
        assert_eq!(json["message"], "Session created successfully");
        assert_eq!(json["session"]["status"], "active");
        assert_eq!(json["session"]["guests_count"], 4);
        assert_eq!(json["session"]["notes"], "Aniversário");
        assert!(json["session"]["id"].as_str().is_some());
        assert!(json["session"]["session_token"].as_str().is_some());
        assert_eq!(json["table"]["status"], "occupied");
    }

    #[tokio::test]
    async fn test_create_session_minimal_fields() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Usar Mesa 03 que está disponível (sessão anterior fechada)
        let response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/tables/{}/sessions",
                    fixtures::UNIT_RESTAURANT_CENTRO,
                    fixtures::TABLE_03
                ),
                json!({}),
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
        assert_eq!(json["session"]["status"], "active");
        assert!(json["session"]["guests_count"].is_null());
        assert!(json["session"]["notes"].is_null());
    }

    #[tokio::test]
    async fn test_get_active_session() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Mesa 01 tem sessão ativa (fixture)
        let response = app
            .get_with_auth(
                &format!(
                    "/api/v1/units/{}/tables/{}/sessions/active",
                    fixtures::UNIT_RESTAURANT_CENTRO,
                    fixtures::TABLE_01
                ),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        assert_eq!(json["session"]["status"], "active");
        assert_eq!(json["session"]["id"], fixtures::SESSION_ACTIVE.to_string());
    }

    #[tokio::test]
    async fn test_get_active_session_not_found() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Mesa BAR2 não tem sessão ativa (e não é usada por outros testes)
        let response = app
            .get_with_auth(
                &format!(
                    "/api/v1/units/{}/tables/{}/sessions/active",
                    fixtures::UNIT_RESTAURANT_CENTRO,
                    fixtures::TABLE_BAR2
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
    async fn test_get_session_by_id() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(
                &format!("/api/v1/sessions/{}", fixtures::SESSION_ACTIVE),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        assert_eq!(json["session"]["id"], fixtures::SESSION_ACTIVE.to_string());
        assert_eq!(json["session"]["status"], "active");
        assert!(json["table"]["number"].as_str().is_some());
        assert!(json["summary"]["total_tabs"].is_number());
    }

    #[tokio::test]
    async fn test_list_sessions() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(
                &format!(
                    "/api/v1/units/{}/sessions",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        assert!(json["sessions"].is_array());
        assert!(json["pagination"]["total"].as_i64().unwrap() >= 1);
    }

    #[tokio::test]
    async fn test_list_sessions_with_status_filter() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(
                &format!(
                    "/api/v1/units/{}/sessions?status=active",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();

        // Todas as sessões retornadas devem ter status active
        for session in json["sessions"].as_array().unwrap() {
            assert_eq!(session["status"], "active");
        }
    }
}

// ============================================================================
// Status Transition Tests
// ============================================================================

mod status_tests {
    use super::*;

    #[tokio::test]
    async fn test_update_status_to_awaiting_payment() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Usar sessão dedicada para evitar conflitos com outros testes
        let response = app
            .patch_json_with_auth(
                &format!("/api/v1/sessions/{}/status", fixtures::SESSION_FOR_STATUS),
                json!({
                    "status": "awaiting_payment"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        assert_eq!(json["message"], "Session status updated");
        assert_eq!(json["session"]["status"], "awaiting_payment");
    }

    #[tokio::test]
    async fn test_update_status_back_to_active() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Sessão 02 está em awaiting_payment
        let response = app
            .patch_json_with_auth(
                &format!("/api/v1/sessions/{}/status", fixtures::SESSION_AWAITING),
                json!({
                    "status": "active"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        assert_eq!(json["session"]["status"], "active");
    }

    #[tokio::test]
    async fn test_update_status_invalid_transition() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Não pode ir de active direto para closed - usar sessão ANONYMOUS que está active
        let response = app
            .patch_json_with_auth(
                &format!("/api/v1/sessions/{}/status", fixtures::SESSION_ANONYMOUS),
                json!({
                    "status": "closed"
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

    #[tokio::test]
    async fn test_update_status_invalid_value() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .patch_json_with_auth(
                &format!("/api/v1/sessions/{}/status", fixtures::SESSION_ACTIVE),
                json!({
                    "status": "invalid_status"
                }),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::UNPROCESSABLE_ENTITY,
            "Body: {}",
            response.body
        );
    }
}

// ============================================================================
// Transfer Tests
// ============================================================================

mod transfer_tests {
    use super::*;

    #[tokio::test]
    async fn test_transfer_session_to_another_table() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Usar sessão dedicada (V2) e transferir para V1 (disponível)
        let response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/sessions/{}/transfer-table",
                    fixtures::SESSION_FOR_TRANSFER
                ),
                json!({
                    "new_table_id": fixtures::TABLE_V1.to_string(),
                    "reason": "Cliente pediu - sol na mesa"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        assert_eq!(json["message"], "Session transferred successfully");
        assert_eq!(json["session"]["table_id"], fixtures::TABLE_V1.to_string());
        assert_eq!(json["old_table"]["status"], "available");
        assert_eq!(json["new_table"]["status"], "occupied");
        assert!(json["transfer_record"]["id"].as_str().is_some());
    }

    #[tokio::test]
    async fn test_transfer_session_to_same_table() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Usar SESSION_ACTIVE (Mesa 01) e tentar transferir para Mesa 01
        let response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/sessions/{}/transfer-table",
                    fixtures::SESSION_ACTIVE
                ),
                json!({
                    "new_table_id": fixtures::TABLE_01.to_string()
                }),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::UNPROCESSABLE_ENTITY,
            "Body: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_transfer_session_to_occupied_table() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Tentar transferir SESSION_ACTIVE (Mesa 01) para Mesa 02 que já tem sessão
        let response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/sessions/{}/transfer-table",
                    fixtures::SESSION_ACTIVE
                ),
                json!({
                    "new_table_id": fixtures::TABLE_02.to_string()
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

    #[tokio::test]
    async fn test_get_transfer_history() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(
                &format!("/api/v1/sessions/{}/transfers", fixtures::SESSION_ACTIVE),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        assert_eq!(json["session_id"], fixtures::SESSION_ACTIVE.to_string());
        assert!(json["transfers"].is_array());
    }
}

// ============================================================================
// Conflict Tests
// ============================================================================

mod conflict_tests {
    use super::*;

    #[tokio::test]
    async fn test_create_session_on_occupied_table() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Mesa 01 já tem sessão ativa
        let response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/tables/{}/sessions",
                    fixtures::UNIT_RESTAURANT_CENTRO,
                    fixtures::TABLE_01
                ),
                json!({
                    "guests_count": 2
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
// Multi-tenant Isolation Tests
// ============================================================================

mod multi_tenant_tests {
    use super::*;

    #[tokio::test]
    async fn test_cannot_access_other_tenant_session() {
        let app = TestApp::new().await;
        let pub_token = app.login_as_pub_admin().await;

        // Tentar acessar sessão do restaurante
        let response = app
            .get_with_auth(
                &format!("/api/v1/sessions/{}", fixtures::SESSION_ACTIVE),
                &pub_token,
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
    async fn test_cannot_create_session_on_other_tenant_table() {
        let app = TestApp::new().await;
        let pub_token = app.login_as_pub_admin().await;

        // Tentar criar sessão na mesa do restaurante
        let response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/tables/{}/sessions",
                    fixtures::UNIT_RESTAURANT_CENTRO,
                    fixtures::TABLE_05
                ),
                json!({}),
                &pub_token,
            )
            .await;

        // Deve retornar 403 (Forbidden) ou 404 (Not Found)
        assert!(
            response.status == StatusCode::FORBIDDEN || response.status == StatusCode::NOT_FOUND,
            "Expected 403 or 404, got {}: {}",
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
    async fn test_waiter_can_create_session() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        // Garçom pode criar sessão - usar BAR1 que está livre
        let response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/tables/{}/sessions",
                    fixtures::UNIT_RESTAURANT_CENTRO,
                    fixtures::TABLE_BAR1
                ),
                json!({
                    "guests_count": 2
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
    async fn test_waiter_cannot_list_all_sessions() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        // Garçom não pode listar todas as sessões (apenas manager+)
        let response = app
            .get_with_auth(
                &format!(
                    "/api/v1/units/{}/sessions",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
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
    async fn test_manager_can_list_sessions() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_manager().await;

        let response = app
            .get_with_auth(
                &format!(
                    "/api/v1/units/{}/sessions",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
    }
}

// ============================================================================
// Authentication Tests
// ============================================================================

mod auth_tests {
    use super::*;

    #[tokio::test]
    async fn test_unauthenticated_cannot_access_sessions() {
        let app = TestApp::new().await;

        let response = app
            .get(&format!("/api/v1/sessions/{}", fixtures::SESSION_ACTIVE))
            .await;

        assert_eq!(
            response.status,
            StatusCode::UNAUTHORIZED,
            "Body: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_unauthenticated_cannot_create_session() {
        let app = TestApp::new().await;

        let response = app
            .post_json(
                &format!(
                    "/api/v1/units/{}/tables/{}/sessions",
                    fixtures::UNIT_RESTAURANT_CENTRO,
                    fixtures::TABLE_05
                ),
                json!({
                    "guests_count": 2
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
// Not Found Tests
// ============================================================================

mod not_found_tests {
    use super::*;
    use uuid::Uuid;

    #[tokio::test]
    async fn test_session_not_found() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let fake_id = Uuid::new_v4();
        let response = app
            .get_with_auth(&format!("/api/v1/sessions/{}", fake_id), &token)
            .await;

        assert_eq!(
            response.status,
            StatusCode::NOT_FOUND,
            "Body: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_table_not_found_for_session() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let fake_table_id = Uuid::new_v4();
        let response = app
            .post_json_with_auth(
                &format!(
                    "/api/v1/units/{}/tables/{}/sessions",
                    fixtures::UNIT_RESTAURANT_CENTRO,
                    fake_table_id
                ),
                json!({}),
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
}
