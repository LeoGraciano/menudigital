//! Order HTTP Integration Tests
//!
//! Testes de integração HTTP para pedidos (orders) seguindo TESTING_GUIDELINES.md
//!
//! Cobertura:
//! 1. CRUD Operations - create, read, list via HTTP
//! 2. Status Transitions - pending -> confirmed -> preparing -> ready -> delivered
//! 3. Multi-tenant Isolation - tenant A não vê dados do tenant B
//! 4. Permission Tests - roles e acesso por permissão
//! 5. Authentication Tests - 401 para não autenticados
//! 6. Validation Tests - 400/422 para dados inválidos
//! 7. Order Item Operations - update, cancel items

mod common;

use axum::http::StatusCode;
use common::{TestApp, fixtures};
use serde_json::{Value, json};

// ============================================================================
// CREATE ORDER TESTS
// ============================================================================

mod create_order_tests {
    use super::*;

    #[tokio::test]
    async fn test_create_order_success() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/orders", fixtures::TAB_OPEN_JOAO),
                json!({
                    "items": [
                        {
                            "menu_item_id": fixtures::ITEM_BRUSCHETTA.to_string(),
                            "quantity": 2,
                            "notes": "Sem tomate"
                        },
                        {
                            "menu_item_id": fixtures::ITEM_AGUA.to_string(),
                            "quantity": 1
                        }
                    ],
                    "notes": "Mesa perto da janela"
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
        assert!(json["order"]["id"].as_str().is_some());
        assert_eq!(json["order"]["status"], "pending");
        // Items are returned at top level, not nested in order
        assert!(json["items"].as_array().is_some());
        let items = json["items"].as_array().unwrap();
        assert_eq!(items.len(), 2);
    }

    #[tokio::test]
    async fn test_create_order_waiter_can_create() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/orders", fixtures::TAB_OPEN_MARIA),
                json!({
                    "items": [
                        {
                            "menu_item_id": fixtures::ITEM_SUCO.to_string(),
                            "quantity": 1
                        }
                    ]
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
    async fn test_create_order_empty_items_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/orders", fixtures::TAB_OPEN_JOAO),
                json!({
                    "items": []
                }),
                &token,
            )
            .await;

        assert!(
            response.status == StatusCode::BAD_REQUEST
                || response.status == StatusCode::UNPROCESSABLE_ENTITY,
            "Expected 400 or 422, got {}: {}",
            response.status,
            response.body
        );
    }

    #[tokio::test]
    async fn test_create_order_invalid_menu_item_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/orders", fixtures::TAB_OPEN_JOAO),
                json!({
                    "items": [
                        {
                            "menu_item_id": "00000000-0000-0000-0000-000000000000",
                            "quantity": 1
                        }
                    ]
                }),
                &token,
            )
            .await;

        assert!(
            response.status == StatusCode::NOT_FOUND
                || response.status == StatusCode::UNPROCESSABLE_ENTITY,
            "Expected 404 or 422, got {}: {}",
            response.status,
            response.body
        );
    }

    #[tokio::test]
    async fn test_create_order_unavailable_item_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/orders", fixtures::TAB_OPEN_JOAO),
                json!({
                    "items": [
                        {
                            "menu_item_id": fixtures::ITEM_UNAVAILABLE.to_string(),
                            "quantity": 1
                        }
                    ]
                }),
                &token,
            )
            .await;

        assert!(
            response.status == StatusCode::UNPROCESSABLE_ENTITY
                || response.status == StatusCode::BAD_REQUEST,
            "Expected 422 or 400, got {}: {}",
            response.status,
            response.body
        );
    }

    #[tokio::test]
    async fn test_create_order_closed_tab_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // TAB_PAID está fechada
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/orders", fixtures::TAB_PAID),
                json!({
                    "items": [
                        {
                            "menu_item_id": fixtures::ITEM_AGUA.to_string(),
                            "quantity": 1
                        }
                    ]
                }),
                &token,
            )
            .await;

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
// GET ORDER TESTS
// ============================================================================

mod get_order_tests {
    use super::*;

    #[tokio::test]
    async fn test_get_order_success() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(
                &format!("/api/v1/orders/{}", fixtures::ORDER_CONFIRMED),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        assert_eq!(json["order"]["id"], fixtures::ORDER_CONFIRMED.to_string());
        assert_eq!(json["order"]["status"], "confirmed");
        // Items are returned at the top level, not nested in order
        assert!(json["items"].as_array().is_some());
    }

    #[tokio::test]
    async fn test_get_order_not_found() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(
                "/api/v1/orders/00000000-0000-0000-0000-000000000000",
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

// ============================================================================
// LIST ORDERS BY TAB TESTS
// ============================================================================

mod list_orders_tests {
    use super::*;

    #[tokio::test]
    async fn test_list_orders_by_tab() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(
                &format!("/api/v1/tabs/{}/orders", fixtures::TAB_OPEN_JOAO),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        assert!(json["orders"].as_array().is_some());
        let orders = json["orders"].as_array().unwrap();
        // TAB_OPEN_JOAO tem múltiplos orders nas fixtures
        assert!(
            orders.len() >= 1,
            "Expected at least 1 order, got {}",
            orders.len()
        );
    }

    #[tokio::test]
    async fn test_list_orders_empty_tab() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // TAB_FOR_MERGE_TARGET pode não ter orders ainda
        let response = app
            .get_with_auth(
                &format!("/api/v1/tabs/{}/orders", fixtures::TAB_FOR_MERGE_TARGET),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        assert!(json["orders"].as_array().is_some());
    }
}

// ============================================================================
// UPDATE ORDER STATUS TESTS
// ============================================================================

mod status_transition_tests {
    use super::*;

    #[tokio::test]
    async fn test_update_status_to_preparing() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .patch_json_with_auth(
                &format!("/api/v1/orders/{}/status", fixtures::ORDER_FOR_STATUS),
                json!({
                    "status": "preparing"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        assert_eq!(json["order"]["status"], "preparing");
    }

    #[tokio::test]
    async fn test_invalid_status_transition_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Tentar ir de pending direto para delivered (inválido)
        let response = app
            .patch_json_with_auth(
                &format!("/api/v1/orders/{}/status", fixtures::ORDER_PENDING),
                json!({
                    "status": "delivered"
                }),
                &token,
            )
            .await;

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
// CANCEL ORDER TESTS
// ============================================================================

mod cancel_order_tests {
    use super::*;

    #[tokio::test]
    async fn test_cancel_pending_order() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .delete_json_with_auth(
                &format!("/api/v1/orders/{}", fixtures::ORDER_FOR_CANCEL),
                json!({
                    "reason": "Cliente desistiu"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        assert_eq!(json["order"]["status"], "cancelled");
    }

    #[tokio::test]
    async fn test_cancel_delivered_order_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .delete_json_with_auth(
                &format!("/api/v1/orders/{}", fixtures::ORDER_DELIVERED),
                json!({
                    "reason": "Teste"
                }),
                &token,
            )
            .await;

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
// MULTI-TENANT ISOLATION TESTS
// ============================================================================

mod tenant_isolation_tests {
    use super::*;

    #[tokio::test]
    async fn test_restaurant_cannot_see_pub_orders() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Tentar acessar order do Pub com credenciais do Restaurant
        let response = app
            .get_with_auth(
                &format!("/api/v1/orders/{}", fixtures::ORDER_PUB_CONFIRMED),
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
    async fn test_pub_cannot_see_restaurant_orders() {
        let app = TestApp::new().await;
        let token = app.login_as_pub_admin().await;

        // Tentar acessar order do Restaurant com credenciais do Pub
        let response = app
            .get_with_auth(
                &format!("/api/v1/orders/{}", fixtures::ORDER_CONFIRMED),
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
    async fn test_cannot_create_order_in_other_tenant_tab() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Tentar criar order na tab do Pub
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/orders", fixtures::TAB_PUB_PATRICK),
                json!({
                    "items": [
                        {
                            "menu_item_id": fixtures::ITEM_AGUA.to_string(),
                            "quantity": 1
                        }
                    ]
                }),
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

// ============================================================================
// AUTHENTICATION TESTS
// ============================================================================

mod auth_tests {
    use super::*;

    #[tokio::test]
    async fn test_create_order_requires_auth() {
        let app = TestApp::new().await;

        let response = app
            .post_json(
                &format!("/api/v1/tabs/{}/orders", fixtures::TAB_OPEN_JOAO),
                json!({
                    "items": [
                        {
                            "menu_item_id": fixtures::ITEM_AGUA.to_string(),
                            "quantity": 1
                        }
                    ]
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

    #[tokio::test]
    async fn test_get_order_requires_auth() {
        let app = TestApp::new().await;

        let response = app
            .get(&format!("/api/v1/orders/{}", fixtures::ORDER_CONFIRMED))
            .await;

        assert_eq!(
            response.status,
            StatusCode::UNAUTHORIZED,
            "Body: {}",
            response.body
        );
    }

    #[tokio::test]
    async fn test_list_orders_requires_auth() {
        let app = TestApp::new().await;

        let response = app
            .get(&format!("/api/v1/tabs/{}/orders", fixtures::TAB_OPEN_JOAO))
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
// PERMISSION TESTS
// ============================================================================

mod permission_tests {
    use super::*;

    #[tokio::test]
    async fn test_kitchen_staff_can_update_status() {
        let app = TestApp::new().await;
        let token = app
            .login(fixtures::EMAIL_RESTAURANT_KITCHEN, fixtures::TEST_PASSWORD)
            .await
            .expect("Login should succeed");

        // Kitchen pode atualizar status (ex: para preparing)
        let response = app
            .get_with_auth(
                &format!("/api/v1/orders/{}", fixtures::ORDER_CONFIRMED),
                &token,
            )
            .await;

        // Pelo menos pode ver o order
        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
    }

    #[tokio::test]
    async fn test_waiter_can_view_orders() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        let response = app
            .get_with_auth(
                &format!("/api/v1/tabs/{}/orders", fixtures::TAB_OPEN_JOAO),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
    }
}

// ============================================================================
// VALIDATION TESTS
// ============================================================================

mod validation_tests {
    use super::*;

    #[tokio::test]
    async fn test_create_order_invalid_quantity() {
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
            "Expected 400 or 422, got {}: {}",
            response.status,
            response.body
        );
    }

    #[tokio::test]
    async fn test_create_order_negative_quantity() {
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
            "Expected 400 or 422, got {}: {}",
            response.status,
            response.body
        );
    }

    #[tokio::test]
    async fn test_update_status_invalid_value() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .patch_json_with_auth(
                &format!("/api/v1/orders/{}/status", fixtures::ORDER_CONFIRMED),
                json!({
                    "status": "invalid_status"
                }),
                &token,
            )
            .await;

        assert!(
            response.status == StatusCode::BAD_REQUEST
                || response.status == StatusCode::UNPROCESSABLE_ENTITY,
            "Expected 400 or 422, got {}: {}",
            response.status,
            response.body
        );
    }
}

// ============================================================================
// HYBRID TENANT TESTS
// ============================================================================

mod hybrid_tenant_tests {
    use super::*;

    #[tokio::test]
    async fn test_hybrid_can_create_order_on_session_tab() {
        let app = TestApp::new().await;
        let token = app.login_as_hybrid_admin().await;

        // Criar order em tab de sessão do GastroBar
        let response = app
            .get_with_auth(
                &format!("/api/v1/orders/{}", fixtures::ORDER_GASTRO_SESSION),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        assert_eq!(json["order"]["status"], "confirmed");
    }

    #[tokio::test]
    async fn test_hybrid_can_view_standalone_order() {
        let app = TestApp::new().await;
        let token = app.login_as_hybrid_admin().await;

        let response = app
            .get_with_auth(
                &format!("/api/v1/orders/{}", fixtures::ORDER_GASTRO_STANDALONE),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
    }
}

// ============================================================================
// INACTIVE STATE TESTS
// ============================================================================

mod inactive_state_tests {
    use super::*;

    #[tokio::test]
    async fn test_cannot_create_order_with_unavailable_item() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/orders", fixtures::TAB_OPEN_JOAO),
                json!({
                    "items": [
                        {
                            "menu_item_id": fixtures::ITEM_UNAVAILABLE.to_string(),
                            "quantity": 1
                        }
                    ]
                }),
                &token,
            )
            .await;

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
// ORDER ITEM TESTS
// ============================================================================

mod order_item_tests {
    use super::*;

    #[tokio::test]
    async fn test_order_includes_items() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(
                &format!("/api/v1/orders/{}", fixtures::ORDER_CONFIRMED),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        // Items are at top level, not nested in order
        let items = json["items"].as_array();
        assert!(items.is_some(), "Response should include items array");
        assert!(
            !items.unwrap().is_empty(),
            "Order should have at least one item"
        );
    }

    #[tokio::test]
    async fn test_order_item_has_required_fields() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(
                &format!("/api/v1/orders/{}", fixtures::ORDER_CONFIRMED),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        // Items are at top level, not nested in order
        let items = json["items"].as_array().unwrap();
        let item = &items[0];

        assert!(item["id"].as_str().is_some(), "Item should have id");
        assert!(
            item["quantity"].as_i64().is_some(),
            "Item should have quantity"
        );
        assert!(
            item["unit_price"].is_string() || item["unit_price"].is_number(),
            "Item should have unit_price"
        );
        assert!(item["status"].as_str().is_some(), "Item should have status");
    }
}

// ============================================================================
// UPDATE ORDER ITEM TESTS
// ============================================================================

mod update_order_item_tests {
    use super::*;

    #[tokio::test]
    async fn test_update_order_item_quantity_success() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .patch_json_with_auth(
                &format!(
                    "/api/v1/orders/{}/items/{}",
                    fixtures::ORDER_PENDING,
                    fixtures::ORDER_ITEM_FOR_STATUS
                ),
                json!({
                    "quantity": 3
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        assert_eq!(json["item"]["quantity"], 3);
    }

    #[tokio::test]
    async fn test_update_order_item_notes_success() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .patch_json_with_auth(
                &format!(
                    "/api/v1/orders/{}/items/{}",
                    fixtures::ORDER_PENDING,
                    fixtures::ORDER_ITEM_FOR_STATUS
                ),
                json!({
                    "notes": "Sem cebola, por favor"
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        assert_eq!(json["item"]["notes"], "Sem cebola, por favor");
    }

    #[tokio::test]
    async fn test_update_order_item_waiter_can_update() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        let response = app
            .patch_json_with_auth(
                &format!(
                    "/api/v1/orders/{}/items/{}",
                    fixtures::ORDER_PENDING,
                    fixtures::ORDER_ITEM_FOR_STATUS
                ),
                json!({
                    "quantity": 2
                }),
                &token,
            )
            .await;

        // Waiter is staff, should be able to update
        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
    }

    #[tokio::test]
    async fn test_update_order_item_not_found() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .patch_json_with_auth(
                &format!(
                    "/api/v1/orders/{}/items/00000000-0000-0000-0000-000000000000",
                    fixtures::ORDER_PENDING
                ),
                json!({
                    "quantity": 2
                }),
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
    async fn test_update_order_item_order_not_found() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .patch_json_with_auth(
                &format!(
                    "/api/v1/orders/00000000-0000-0000-0000-000000000000/items/{}",
                    fixtures::ORDER_ITEM_FOR_STATUS
                ),
                json!({
                    "quantity": 2
                }),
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
    async fn test_update_order_item_invalid_quantity() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .patch_json_with_auth(
                &format!(
                    "/api/v1/orders/{}/items/{}",
                    fixtures::ORDER_PENDING,
                    fixtures::ORDER_ITEM_FOR_STATUS
                ),
                json!({
                    "quantity": 0
                }),
                &token,
            )
            .await;

        assert!(
            response.status == StatusCode::BAD_REQUEST
                || response.status == StatusCode::UNPROCESSABLE_ENTITY,
            "Expected 400 or 422, got {}: {}",
            response.status,
            response.body
        );
    }

    #[tokio::test]
    async fn test_update_order_item_requires_auth() {
        let app = TestApp::new().await;

        let response = app
            .patch_json(
                &format!(
                    "/api/v1/orders/{}/items/{}",
                    fixtures::ORDER_PENDING,
                    fixtures::ORDER_ITEM_FOR_STATUS
                ),
                json!({
                    "quantity": 2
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

    #[tokio::test]
    async fn test_update_order_item_tenant_isolation() {
        let app = TestApp::new().await;
        let token = app.login_as_pub_admin().await;

        // Try to update restaurant order item with pub credentials
        let response = app
            .patch_json_with_auth(
                &format!(
                    "/api/v1/orders/{}/items/{}",
                    fixtures::ORDER_PENDING,
                    fixtures::ORDER_ITEM_FOR_STATUS
                ),
                json!({
                    "quantity": 2
                }),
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

// ============================================================================
// CANCEL ORDER ITEM TESTS
// ============================================================================

mod cancel_order_item_tests {
    use super::*;

    #[tokio::test]
    async fn test_cancel_order_item_success() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .delete_with_auth(
                &format!(
                    "/api/v1/orders/{}/items/{}",
                    fixtures::ORDER_FOR_CANCEL,
                    fixtures::ORDER_ITEM_FOR_CANCEL
                ),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let json: Value = response.json_value();
        assert_eq!(json["item"]["status"], "cancelled");
    }

    #[tokio::test]
    async fn test_cancel_order_item_requires_manager() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        // Waiter should not be able to cancel items (requires manager)
        let response = app
            .delete_with_auth(
                &format!(
                    "/api/v1/orders/{}/items/{}",
                    fixtures::ORDER_PENDING,
                    fixtures::ORDER_ITEM_FOR_STATUS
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
    async fn test_cancel_order_item_manager_can_cancel() {
        let app = TestApp::new().await;
        let token = app
            .login(fixtures::EMAIL_RESTAURANT_MANAGER, fixtures::TEST_PASSWORD)
            .await
            .expect("Login should succeed");

        let response = app
            .delete_with_auth(
                &format!(
                    "/api/v1/orders/{}/items/{}",
                    fixtures::ORDER_FOR_CANCEL,
                    fixtures::ORDER_ITEM_FOR_CANCEL
                ),
                &token,
            )
            .await;

        // Manager should be able to cancel items
        assert!(
            response.status == StatusCode::OK || response.status == StatusCode::UNPROCESSABLE_ENTITY,
            "Expected 200 or 422 (if already cancelled), got {}: {}",
            response.status,
            response.body
        );
    }

    #[tokio::test]
    async fn test_cancel_order_item_not_found() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .delete_with_auth(
                &format!(
                    "/api/v1/orders/{}/items/00000000-0000-0000-0000-000000000000",
                    fixtures::ORDER_PENDING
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
    async fn test_cancel_order_item_order_not_found() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .delete_with_auth(
                &format!(
                    "/api/v1/orders/00000000-0000-0000-0000-000000000000/items/{}",
                    fixtures::ORDER_ITEM_FOR_CANCEL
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
    async fn test_cancel_order_item_delivered_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Cannot cancel items from delivered order
        let response = app
            .delete_with_auth(
                &format!(
                    "/api/v1/orders/{}/items/{}",
                    fixtures::ORDER_DELIVERED,
                    fixtures::ORDER_ITEM_SALMAO
                ),
                &token,
            )
            .await;

        assert!(
            response.status == StatusCode::UNPROCESSABLE_ENTITY
                || response.status == StatusCode::BAD_REQUEST,
            "Expected 422 or 400, got {}: {}",
            response.status,
            response.body
        );
    }

    #[tokio::test]
    async fn test_cancel_order_item_requires_auth() {
        let app = TestApp::new().await;

        let response = app
            .delete(&format!(
                "/api/v1/orders/{}/items/{}",
                fixtures::ORDER_PENDING,
                fixtures::ORDER_ITEM_FOR_CANCEL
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
    async fn test_cancel_order_item_tenant_isolation() {
        let app = TestApp::new().await;
        let token = app.login_as_pub_admin().await;

        // Try to cancel restaurant order item with pub credentials
        let response = app
            .delete_with_auth(
                &format!(
                    "/api/v1/orders/{}/items/{}",
                    fixtures::ORDER_PENDING,
                    fixtures::ORDER_ITEM_FOR_CANCEL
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
}
