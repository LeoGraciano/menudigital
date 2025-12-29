//! Tab HTTP Integration Tests
//!
//! Testes de integração HTTP para comandas (tabs) seguindo TESTING_GUIDELINES.md
//!
//! Cobertura:
//! 1. CRUD Operations - create, read, list via HTTP
//! 2. Tab Types - session (restaurante) e standalone (bar/pub)
//! 3. Status Transitions - open -> awaiting_payment -> paid/cancelled
//! 4. Multi-tenant Isolation - tenant A não vê dados do tenant B
//! 5. Hybrid Tenant - testa ambos os modos (session + standalone)
//! 6. Permission Tests - roles e acesso por permissão
//! 7. Authentication Tests - 401 para não autenticados
//! 8. Validation Tests - 400/422 para dados inválidos
//! 9. Tab Operations - split, merge, update fees, update location

mod common;

use axum::http::StatusCode;
use common::{TestApp, fixtures};
use serde_json::{Value, json};
use serial_test::serial;

// ============================================================================
// SESSION TAB TESTS (Restaurant Model)
// ============================================================================

mod session_tab_tests {
    use super::*;

    #[tokio::test]
    async fn test_create_session_tab() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                &format!("/api/v1/sessions/{}/tabs", fixtures::SESSION_ACTIVE),
                json!({
                    "customer_name": "Novo Cliente",
                    "customer_phone": "11999998888"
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
        assert_eq!(json["tab"]["status"], "open");
        assert_eq!(json["tab"]["type"], "session");
        assert_eq!(json["tab"]["customer_name"], "Novo Cliente");
        assert!(json["tab"]["id"].as_str().is_some());
        assert!(json["tab"]["tab_number"].as_str().is_some());
    }

    #[tokio::test]
    async fn test_create_session_tab_minimal() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Criar tab apenas com customer_name (campos opcionais vazios)
        // Usa SESSION_ANONYMOUS para evitar conflito com test_create_session_tab que usa SESSION_ACTIVE
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/sessions/{}/tabs", fixtures::SESSION_ANONYMOUS),
                json!({
                    "customer_name": "Cliente Mínimo"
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
        assert_eq!(json["tab"]["status"], "open");
        assert_eq!(json["tab"]["type"], "session");
    }

    #[tokio::test]
    async fn test_list_tabs_by_session() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(
                &format!("/api/v1/sessions/{}/tabs", fixtures::SESSION_ACTIVE),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        assert!(json["tabs"].as_array().is_some());
        // SESSION_ACTIVE tem 2 tabs: João e Maria
        let tabs = json["tabs"].as_array().unwrap();
        assert!(
            tabs.len() >= 2,
            "Expected at least 2 tabs, got {}",
            tabs.len()
        );
    }

    #[tokio::test]
    async fn test_create_session_tab_session_not_active() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Tentar criar tab em sessão fechada
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/sessions/{}/tabs", fixtures::SESSION_CLOSED),
                json!({
                    "customer_name": "Teste"
                }),
                &token,
            )
            .await;

        // Deve falhar porque sessão não está ativa
        assert!(
            response.status == StatusCode::UNPROCESSABLE_ENTITY
                || response.status == StatusCode::BAD_REQUEST,
            "Expected 422 or 400, got {}: {}",
            response.status,
            response.body
        );
    }
}

// ============================================================================
// STANDALONE TAB TESTS (Pub/Bar Model)
// ============================================================================

mod standalone_tab_tests {
    use super::*;

    #[tokio::test]
    #[serial]
    async fn test_create_standalone_tab() {
        let app = TestApp::new().await;
        let token = app.login_as_pub_admin().await;

        let response = app
            .post_json_with_auth(
                &format!("/api/v1/units/{}/tabs", fixtures::UNIT_PUB),
                json!({
                    "customer_name": "Sean Connor",
                    "customer_document": "444.555.666-77",
                    "area_id": fixtures::AREA_BAR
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
        assert_eq!(json["tab"]["status"], "open");
        assert_eq!(json["tab"]["type"], "standalone");
        assert_eq!(json["tab"]["customer_name"], "Sean Connor");
        assert_eq!(json["tab"]["customer_document"], "444.555.666-77");
    }

    #[tokio::test]
    #[serial]
    async fn test_create_standalone_tab_with_table() {
        let app = TestApp::new().await;
        let token = app.login_as_pub_admin().await;

        let response = app
            .post_json_with_auth(
                &format!("/api/v1/units/{}/tabs", fixtures::UNIT_PUB),
                json!({
                    "customer_name": "Fiona O'Malley",
                    "customer_document": "333.222.111-00",
                    "table_id": fixtures::TABLE_PUB_03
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
        assert_eq!(json["tab"]["type"], "standalone");
    }

    #[tokio::test]
    async fn test_list_open_tabs_by_unit() {
        let app = TestApp::new().await;
        let token = app.login_as_pub_admin().await;

        let response = app
            .get_with_auth(
                &format!("/api/v1/units/{}/tabs/open", fixtures::UNIT_PUB),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        assert!(json["tabs"].as_array().is_some());
        // Pub tem 2 tabs abertas: Patrick e Seamus
        let tabs = json["tabs"].as_array().unwrap();
        assert!(tabs.len() >= 2, "Expected at least 2 open tabs");

        // Verificar que todas são open
        for tab in tabs {
            assert_eq!(tab["status"], "open");
        }
    }

    #[tokio::test]
    async fn test_list_tabs_by_unit() {
        let app = TestApp::new().await;
        let token = app.login_as_pub_admin().await;

        let response = app
            .get_with_auth(
                &format!("/api/v1/units/{}/tabs", fixtures::UNIT_PUB),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        assert!(json["tabs"].as_array().is_some());
    }
}

// ============================================================================
// HYBRID TENANT TESTS (GastroBar - Both Models)
// ============================================================================

mod hybrid_tenant_tests {
    use super::*;

    #[tokio::test]
    async fn test_hybrid_session_tab() {
        let app = TestApp::new().await;
        let token = app.login_as_hybrid_admin().await;

        // GastroBar pode criar session tabs (modo restaurante)
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/sessions/{}/tabs", fixtures::SESSION_GASTRO_G01),
                json!({
                    "customer_name": "Cliente Almoço"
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
        assert_eq!(json["tab"]["type"], "session");
    }

    #[tokio::test]
    async fn test_hybrid_standalone_tab() {
        let app = TestApp::new().await;
        let token = app.login_as_hybrid_admin().await;

        // GastroBar pode criar standalone tabs (modo bar/noite)
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/units/{}/tabs", fixtures::UNIT_HYBRID),
                json!({
                    "customer_name": "Cliente Noite",
                    "customer_document": "777.888.999-00",
                    "area_id": fixtures::AREA_GASTRO_LOUNGE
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
        assert_eq!(json["tab"]["type"], "standalone");
    }

    #[tokio::test]
    async fn test_hybrid_list_open_tabs() {
        let app = TestApp::new().await;
        let token = app.login_as_hybrid_admin().await;

        let response = app
            .get_with_auth(
                &format!("/api/v1/units/{}/tabs/open", fixtures::UNIT_HYBRID),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        let tabs = json["tabs"].as_array().unwrap();

        // GastroBar tem tabs de ambos os tipos
        let has_session = tabs.iter().any(|t| t["type"] == "session");
        let has_standalone = tabs.iter().any(|t| t["type"] == "standalone");

        assert!(has_session, "Expected at least one session tab");
        assert!(has_standalone, "Expected at least one standalone tab");
    }
}

// ============================================================================
// TAB GET/STATUS TESTS
// ============================================================================

mod tab_get_status_tests {
    use super::*;

    #[tokio::test]
    async fn test_get_tab_by_id() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(&format!("/api/v1/tabs/{}", fixtures::TAB_OPEN_JOAO), &token)
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        assert_eq!(json["tab"]["id"], fixtures::TAB_OPEN_JOAO.to_string());
        assert_eq!(json["tab"]["status"], "open");
        assert_eq!(json["tab"]["customer_name"], "João Silva");
    }

    #[tokio::test]
    async fn test_get_tab_not_found() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let fake_id = "00000000-0000-0000-0000-000000000999";
        let response = app
            .get_with_auth(&format!("/api/v1/tabs/{}", fake_id), &token)
            .await;

        assert_eq!(
            response.status,
            StatusCode::NOT_FOUND,
            "Body: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_update_tab_status_to_awaiting() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Usar TAB_FOR_STATUS dedicada para evitar conflitos
        let response = app
            .patch_json_with_auth(
                &format!("/api/v1/tabs/{}/status", fixtures::TAB_FOR_STATUS),
                json!({
                    "status": "awaiting_payment"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        assert_eq!(json["tab"]["status"], "awaiting_payment");
    }

    #[tokio::test]
    async fn test_close_tab_paid() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Primeiro mover para awaiting_payment, depois fechar como paga
        // Usar TAB_MERGE_TARGET que está open e isolada
        app.patch_json_with_auth(
            &format!("/api/v1/tabs/{}/status", fixtures::TAB_MERGE_TARGET),
            json!({ "status": "awaiting_payment" }),
            &token,
        )
        .await;

        let response = app
            .patch_json_with_auth(
                &format!("/api/v1/tabs/{}/close", fixtures::TAB_MERGE_TARGET),
                json!({}),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        assert_eq!(json["tab"]["status"], "paid");
    }
}

// ============================================================================
// MULTI-TENANT ISOLATION TESTS
// ============================================================================

mod multi_tenant_tests {
    use super::*;

    #[tokio::test]
    async fn test_restaurant_cannot_see_pub_tabs() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Restaurant admin tentando ver tab do Pub
        let response = app
            .get_with_auth(
                &format!("/api/v1/tabs/{}", fixtures::TAB_PUB_PATRICK),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::NOT_FOUND,
            "Restaurant should not see Pub tabs: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_pub_cannot_see_restaurant_tabs() {
        let app = TestApp::new().await;
        let token = app.login_as_pub_admin().await;

        // Pub admin tentando ver tab do Restaurant
        let response = app
            .get_with_auth(&format!("/api/v1/tabs/{}", fixtures::TAB_OPEN_JOAO), &token)
            .await;

        assert_eq!(
            response.status,
            StatusCode::NOT_FOUND,
            "Pub should not see Restaurant tabs: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_hybrid_cannot_see_restaurant_tabs() {
        let app = TestApp::new().await;
        let token = app.login_as_hybrid_admin().await;

        // Hybrid admin tentando ver tab do Restaurant
        let response = app
            .get_with_auth(&format!("/api/v1/tabs/{}", fixtures::TAB_OPEN_JOAO), &token)
            .await;

        assert_eq!(
            response.status,
            StatusCode::NOT_FOUND,
            "Hybrid should not see Restaurant tabs: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_restaurant_cannot_list_pub_unit_tabs() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Restaurant admin tentando listar tabs da unit do Pub
        let response = app
            .get_with_auth(
                &format!("/api/v1/units/{}/tabs/open", fixtures::UNIT_PUB),
                &token,
            )
            .await;

        // Deve retornar 403 ou 404 (unit não pertence ao tenant)
        assert!(
            response.status == StatusCode::FORBIDDEN || response.status == StatusCode::NOT_FOUND,
            "Expected 403 or 404, got {}: {}",
            response.status,
            response.body
        );
    }
}

// ============================================================================
// AUTHENTICATION TESTS
// ============================================================================

mod authentication_tests {
    use super::*;
    use axum::body::Body;
    use axum::http::Method;
    use axum::http::{Request, header};

    #[tokio::test]
    async fn test_get_tab_requires_auth() {
        let app = TestApp::new().await;

        let request = Request::builder()
            .method(Method::GET)
            .uri(&format!("/api/v1/tabs/{}", fixtures::TAB_OPEN_JOAO))
            .body(Body::empty())
            .unwrap();

        let response = app.request(request).await;

        assert_eq!(
            response.status,
            StatusCode::UNAUTHORIZED,
            "Body: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_create_tab_requires_auth() {
        let app = TestApp::new().await;

        let request = Request::builder()
            .method(Method::POST)
            .uri(&format!(
                "/api/v1/sessions/{}/tabs",
                fixtures::SESSION_ACTIVE
            ))
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(json!({"customer_name": "Test"}).to_string()))
            .unwrap();

        let response = app.request(request).await;

        assert_eq!(
            response.status,
            StatusCode::UNAUTHORIZED,
            "Body: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_list_tabs_requires_auth() {
        let app = TestApp::new().await;

        let request = Request::builder()
            .method(Method::GET)
            .uri(&format!("/api/v1/units/{}/tabs/open", fixtures::UNIT_PUB))
            .body(Body::empty())
            .unwrap();

        let response = app.request(request).await;

        // API retorna 401 para token ausente
        assert_eq!(
            response.status,
            StatusCode::UNAUTHORIZED,
            "Body: {}",
            response.body
        );
    }
}

// ============================================================================
// TAB FEES TESTS
// ============================================================================

mod tab_fees_tests {
    use super::*;

    #[tokio::test]
    async fn test_update_tab_fees() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .patch_json_with_auth(
                &format!("/api/v1/tabs/{}/fees", fixtures::TAB_OPEN_MARIA),
                json!({
                    "service_fee_pct": 12.0,
                    "discount": 10.00
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        // Verifica se a resposta contém o tab
        assert!(json["tab"].is_object(), "Expected tab object in response");
        assert!(json["message"].is_string(), "Expected message in response");
    }

    #[tokio::test]
    async fn test_update_tab_fees_include_service_fee() {
        let app = TestApp::new().await;
        let token = app.login_as_pub_admin().await;

        // Pub: habilitar/desabilitar taxa de serviço
        let response = app
            .patch_json_with_auth(
                &format!("/api/v1/tabs/{}/fees", fixtures::TAB_PUB_PATRICK),
                json!({
                    "include_service_fee": false
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        assert_eq!(json["tab"]["include_service_fee"], false);
    }
}

// ============================================================================
// TAB LOCATION TESTS
// ============================================================================

mod tab_location_tests {
    use super::*;

    #[tokio::test]
    async fn test_update_tab_location_table() {
        let app = TestApp::new().await;
        let token = app.login_as_pub_admin().await;

        // Mover tab standalone para outra mesa
        let response = app
            .patch_json_with_auth(
                &format!("/api/v1/tabs/{}/location", fixtures::TAB_PUB_SEAMUS),
                json!({
                    "table_id": fixtures::TABLE_PUB_02
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
    }

    #[tokio::test]
    async fn test_update_tab_location_area() {
        let app = TestApp::new().await;
        let token = app.login_as_hybrid_admin().await;

        // Mover tab standalone para outra área
        let response = app
            .patch_json_with_auth(
                &format!(
                    "/api/v1/tabs/{}/location",
                    fixtures::TAB_GASTRO_STANDALONE_BAR
                ),
                json!({
                    "area_id": fixtures::AREA_GASTRO_TERRACO
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
    }
}

// ============================================================================
// TAB SPLIT/MERGE TESTS
// ============================================================================

mod tab_split_merge_tests {
    use super::*;

    #[tokio::test]
    async fn test_split_tab() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Dividir tab em duas
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/split", fixtures::TAB_OPEN_JOAO),
                json!({
                    "customer_name": "Amigo do João"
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
        assert!(json["new_tab"]["id"].as_str().is_some());
        assert_eq!(json["new_tab"]["status"], "open");
    }

    #[tokio::test]
    async fn test_merge_tabs() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Usar fixtures DEDICADAS para merge (TAB_FOR_MERGE_TARGET e TAB_FOR_MERGE_SOURCE)
        // Ambas estão na mesma sessão (SESSION_FOR_STATUS/VIP1) e são usadas APENAS por este teste
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/merge", fixtures::TAB_FOR_MERGE_TARGET),
                json!({
                    "source_tab_ids": [fixtures::TAB_FOR_MERGE_SOURCE]
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        assert!(
            json["target_tab"].is_object(),
            "Expected target_tab in response"
        );
    }

    #[tokio::test]
    async fn test_merge_tabs_different_sessions_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Tentar mesclar tabs de sessões diferentes deve falhar
        // TAB_OPEN_JOAO está em SESSION_ACTIVE, TAB_FOR_STATUS está em SESSION_FOR_STATUS
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/merge", fixtures::TAB_OPEN_JOAO),
                json!({
                    "source_tab_ids": [fixtures::TAB_FOR_STATUS]
                }),
                &token,
            )
            .await;

        // Deve falhar com 409 Conflict (sessões diferentes) ou 422/400
        assert!(
            response.status == StatusCode::CONFLICT
                || response.status == StatusCode::UNPROCESSABLE_ENTITY
                || response.status == StatusCode::BAD_REQUEST,
            "Expected 409, 422 or 400 for merge across sessions, got {}: {}",
            response.status,
            response.body
        );
    }
}

// ============================================================================
// VALIDATION TESTS
// ============================================================================

mod validation_tests {
    use super::*;

    #[tokio::test]
    async fn test_create_standalone_without_customer_name() {
        let app = TestApp::new().await;
        let token = app.login_as_pub_admin().await;

        // Standalone tab requer customer_name
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/units/{}/tabs", fixtures::UNIT_PUB),
                json!({
                    "customer_document": "111.222.333-44"
                }),
                &token,
            )
            .await;

        assert!(
            response.status == StatusCode::UNPROCESSABLE_ENTITY
                || response.status == StatusCode::BAD_REQUEST,
            "Expected validation error, got {}: {}",
            response.status,
            response.body
        );
    }

    #[tokio::test]
    async fn test_invalid_uuid_parameter() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth("/api/v1/tabs/not-a-valid-uuid", &token)
            .await;

        assert_eq!(
            response.status,
            StatusCode::BAD_REQUEST,
            "Body: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_invalid_status_transition() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Tentar ir de open direto para paid (precisa passar por awaiting_payment)
        let response = app
            .patch_json_with_auth(
                &format!("/api/v1/tabs/{}/status", fixtures::TAB_OPEN_MARIA),
                json!({
                    "status": "paid"
                }),
                &token,
            )
            .await;

        // Deve falhar com 409 Conflict (transição inválida)
        assert_eq!(
            response.status,
            StatusCode::CONFLICT,
            "Body: {}",
            response.body
        );
    }
}

// ============================================================================
// CLOSE UNPAID TESTS (Manager Password Required)
// ============================================================================

mod close_unpaid_tests {
    use super::*;

    #[tokio::test]
    async fn test_close_unpaid_requires_manager_password() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Fechar sem pagar requer senha de gerente
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/close-unpaid", fixtures::TAB_AWAITING),
                json!({
                    "manager_password": fixtures::TEST_PASSWORD,
                    "reason": "Cliente fugiu"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        assert_eq!(json["tab"]["status"], "closed_unpaid");
    }

    #[tokio::test]
    async fn test_close_unpaid_wrong_password() {
        let app = TestApp::new().await;
        let token = app.login_as_pub_admin().await;

        // Usar senha errada
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/close-unpaid", fixtures::TAB_PUB_PATRICK),
                json!({
                    "manager_password": "senha_errada",
                    "reason": "Teste"
                }),
                &token,
            )
            .await;

        // API retorna 403 Forbidden para senha incorreta (usuário autenticado, mas senha errada)
        assert_eq!(
            response.status,
            StatusCode::FORBIDDEN,
            "Body: {}",
            response.body
        );
    }
}
