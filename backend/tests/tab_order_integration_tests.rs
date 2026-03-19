//! ⚠️ **CÓDIGO LEGADO - NÃO USADO**
//!
//! Este arquivo contém testes do antigo backend Axum (API REST separada).
//! O projeto atual usa Dioxus Fullstack unificado em `src/server/`.
//!
//! **Status:** Mantido apenas para referência histórica.
//! **Não é executado:** Não está configurado no Cargo.toml.
//!
//! Para testes atuais, consulte:
//! - `tests/integration/repository_tests.rs`
//! - `tests/integration/endpoints_tests.rs`
//!
//! ---
//!
//! Tab-Order Integration Tests (LEGADO)
//!
//! Tests for integration between Tabs and Orders modules.
//! These tests cover business rules from PRD.md that require both modules.
//!
//! Following TESTING_GUIDELINES.md:
//! - Integration tests (cross-module dependencies)
//! - Business rules validation
//! - Session isolation for operations
//!
//! Resolves Technical Debt:
//! - DT-001: Transfer items entre tabs
//! - DT-002: Split item (dividir pizza)

mod common;

use common::{TestApp, fixtures::*};
use serde_json::json;

// ============================================================================
// TRANSFER ITEMS - SESSION VALIDATION
// ============================================================================

mod transfer_items_session_tests {
    use super::*;

    /// PRD 4.2 Cenário 7: Transfer items entre tabs DA MESMA SESSÃO
    ///
    /// Regra: Transfer items só é permitido entre tabs da mesma sessão.
    /// Tabs de sessões diferentes não podem compartilhar itens.
    #[tokio::test]
    async fn test_transfer_items_same_session_success() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Setup: Criar 2 tabs na mesma sessão
        // Usar SESSION_RESTAURANT_TABLE_1 (Mesa 1 do restaurante)

        // Tab 1: João
        let tab1_response = app
            .post_json_with_auth(
                &format!("/api/v1/sessions/{}/tabs", SESSION_RESTAURANT_TABLE_1),
                json!({
                    "customer_name": "João Silva"
                }),
                &token,
            )
            .await;
        tab1_response.assert_ok();
        let tab1_json = tab1_response.json_value();
        let tab1_id = tab1_json["id"].as_str().unwrap();

        // Tab 2: Maria
        let tab2_response = app
            .post_json_with_auth(
                "/api/v1/tabs",
                json!({
                    "session_id": SESSION_RESTAURANT_TABLE_1,
                    "customer_name": "Maria Santos",
                    "type": "session"
                }),
                &token,
            )
            .await;
        tab2_response.assert_ok();
        let tab2_json = tab2_response.json_value();
        let tab2_id = tab2_json["id"].as_str().unwrap();

        // Criar pedido na Tab 1
        let order_response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/orders", tab1_id),
                json!({
                    "items": [
                        {
                            "menu_item_id": MENU_ITEM_BOLINHO,
                            "quantity": 4,
                            "unit_price": 15.00,
                            "notes": "Sem cebola"
                        }
                    ],
                    "notes": "Pedido para João"
                }),
                &token,
            )
            .await;
        order_response.assert_ok();
        let order_json = order_response.json_value();
        let order_items = order_json["items"].as_array().unwrap();
        let order_item_id = order_items[0]["id"].as_str().unwrap();

        // Transfer 2 bolinhos da Tab 1 para Tab 2
        let transfer_response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/transfer-items", tab1_id),
                json!({
                    "target_tab_id": tab2_id,
                    "items": [
                        {
                            "order_item_id": order_item_id,
                            "quantity": 2
                        }
                    ],
                    "reason": "Maria vai pagar 2 bolinhos"
                }),
                &token,
            )
            .await;

        // Should succeed - same session
        transfer_response.assert_ok();
        let body = transfer_response.json_value();

        assert!(body["message"].as_str().unwrap().contains("transferred"));

        // Verify source tab still has 2 items
        let source_tab = &body["source_tab"];
        assert!(source_tab["total"].as_f64().unwrap() > 0.0);

        // Verify target tab received 2 items
        let target_tab = &body["target_tab"];
        assert!(target_tab["total"].as_f64().unwrap() >= 30.0); // 2 * 15.00
    }

    /// PRD 4.2 Cenário 7: Transfer items entre SESSÕES DIFERENTES deve falhar
    ///
    /// Regra: Não é permitido transferir itens entre tabs de sessões diferentes.
    /// Isso previne erros operacionais e mantém a integridade da sessão.
    #[tokio::test]
    async fn test_transfer_items_different_sessions_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Tab 1: Sessão da Mesa 1
        let tab1_response = app
            .post_json_with_auth(
                "/api/v1/tabs",
                json!({
                    "session_id": SESSION_RESTAURANT_TABLE_1,
                    "customer_name": "João Silva",
                    "type": "session"
                }),
                &token,
            )
            .await;
        tab1_response.assert_ok();
        let tab1_json = tab1_response.json_value();
        let tab1_id = tab1_json["id"].as_str().unwrap();

        // Tab 2: Sessão da Mesa 2 (DIFERENTE)
        let tab2_response = app
            .post_json_with_auth(
                "/api/v1/tabs",
                json!({
                    "session_id": SESSION_RESTAURANT_TABLE_2,
                    "customer_name": "Maria Santos",
                    "type": "session"
                }),
                &token,
            )
            .await;
        tab2_response.assert_ok();
        let tab2_json = tab2_response.json_value();
        let tab2_id = tab2_json["id"].as_str().unwrap();

        // Criar pedido na Tab 1
        let order_response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/orders", tab1_id),
                json!({
                    "items": [
                        {
                            "menu_item_id": MENU_ITEM_BOLINHO,
                            "quantity": 4,
                            "unit_price": 15.00
                        }
                    ]
                }),
                &token,
            )
            .await;
        order_response.assert_ok();
        let order_json = order_response.json_value();
        let order_items = order_json["items"].as_array().unwrap();
        let order_item_id = order_items[0]["id"].as_str().unwrap();

        // Try to transfer items between DIFFERENT sessions
        let transfer_response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/transfer-items", tab1_id),
                json!({
                    "target_tab_id": tab2_id,
                    "items": [
                        {
                            "order_item_id": order_item_id,
                            "quantity": 2
                        }
                    ]
                }),
                &token,
            )
            .await;

        // Should FAIL with 422 Unprocessable Entity
        assert_eq!(transfer_response.status.as_u16(), 422);
        let body = transfer_response.json_value();

        // Error message should mention different sessions
        let error = body["error"].as_str().unwrap().to_lowercase();
        assert!(
            error.contains("session") || error.contains("different") || error.contains("same"),
            "Expected error about different sessions, got: {}",
            error
        );
    }

    /// Caso especial: Standalone tabs não têm sessão
    /// Transfer entre standalone tabs deve funcionar (ambos sem session_id)
    #[tokio::test]
    async fn test_transfer_items_between_standalone_tabs_success() {
        let app = TestApp::new().await;

        // Login no tenant Pub (usa standalone tabs)
        let token = app.login_as_pub_admin().await;

        // Tab 1: Standalone
        let tab1_response = app
            .post_json_with_auth(
                "/api/v1/tabs",
                json!({
                    "customer_name": "Patrick McGuire",
                    "type": "standalone",
                    "table_id": TABLE_PUB_TABLE_1
                }),
                &token,
            )
            .await;
        tab1_response.assert_ok();
        let tab1_json = tab1_response.json_value();
        let tab1_id = tab1_json["id"].as_str().unwrap();

        // Tab 2: Standalone
        let tab2_response = app
            .post_json_with_auth(
                "/api/v1/tabs",
                json!({
                    "customer_name": "Sean Murphy",
                    "type": "standalone",
                    "table_id": TABLE_PUB_TABLE_2
                }),
                &token,
            )
            .await;
        tab2_response.assert_ok();
        let tab2_json = tab2_response.json_value();
        let tab2_id = tab2_json["id"].as_str().unwrap();

        // Criar pedido na Tab 1
        let order_response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/orders", tab1_id),
                json!({
                    "items": [
                        {
                            "menu_item_id": MENU_ITEM_PUB_GUINNESS,
                            "quantity": 3,
                            "unit_price": 18.00
                        }
                    ]
                }),
                &token,
            )
            .await;
        order_response.assert_ok();
        let order_json = order_response.json_value();
        let order_items = order_json["items"].as_array().unwrap();
        let order_item_id = order_items[0]["id"].as_str().unwrap();

        // Transfer entre standalone tabs (ambos sem session)
        let transfer_response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/transfer-items", tab1_id),
                json!({
                    "target_tab_id": tab2_id,
                    "items": [
                        {
                            "order_item_id": order_item_id,
                            "quantity": 1
                        }
                    ],
                    "reason": "Sean vai pagar uma Guinness"
                }),
                &token,
            )
            .await;

        // Should succeed - both standalone (no session restriction)
        transfer_response.assert_ok();
    }

    /// Caso inválido: Transfer de tab com sessão para tab standalone
    /// (ou vice-versa) deve falhar
    #[tokio::test]
    async fn test_transfer_session_to_standalone_fails() {
        let app = TestApp::new().await;

        // Hybrid tenant tem ambos tipos
        let token = app.login_as_hybrid_admin().await;

        // Tab 1: Session tab
        let tab1_response = app
            .post_json_with_auth(
                "/api/v1/tabs",
                json!({
                    "session_id": SESSION_HYBRID_TABLE_1,
                    "customer_name": "Session Customer",
                    "type": "session"
                }),
                &token,
            )
            .await;
        tab1_response.assert_ok();
        let tab1_json = tab1_response.json_value();
        let tab1_id = tab1_json["id"].as_str().unwrap();

        // Tab 2: Standalone tab
        let tab2_response = app
            .post_json_with_auth(
                "/api/v1/tabs",
                json!({
                    "customer_name": "Standalone Customer",
                    "type": "standalone",
                    "table_id": TABLE_HYBRID_BAR_1
                }),
                &token,
            )
            .await;
        tab2_response.assert_ok();
        let tab2_json = tab2_response.json_value();
        let tab2_id = tab2_json["id"].as_str().unwrap();

        // Criar pedido na session tab
        let order_response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/orders", tab1_id),
                json!({
                    "items": [
                        {
                            "menu_item_id": MENU_ITEM_BOLINHO,
                            "quantity": 2,
                            "unit_price": 15.00
                        }
                    ]
                }),
                &token,
            )
            .await;
        order_response.assert_ok();
        let order_json = order_response.json_value();
        let order_items = order_json["items"].as_array().unwrap();
        let order_item_id = order_items[0]["id"].as_str().unwrap();

        // Try to transfer from session tab to standalone tab
        let transfer_response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/transfer-items", tab1_id),
                json!({
                    "target_tab_id": tab2_id,
                    "items": [
                        {
                            "order_item_id": order_item_id,
                            "quantity": 1
                        }
                    ]
                }),
                &token,
            )
            .await;

        // Should FAIL - cannot mix session and standalone
        assert_eq!(transfer_response.status.as_u16(), 422);
    }
}

// ============================================================================
// SPLIT ITEM - QUANTITY VALIDATION
// ============================================================================

mod split_item_integration_tests {
    use super::*;

    /// PRD 4.2 Cenário 6: Split item (dividir pizza entre tabs)
    ///
    /// Regra: Um item pode ser dividido entre tabs, criando novos order_items
    /// na tab de destino. A quantidade do item original é reduzida.
    #[tokio::test]
    async fn test_split_item_success() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Setup: 2 tabs na mesma sessão
        let tab1_response = app
            .post_json_with_auth(
                "/api/v1/tabs",
                json!({
                    "session_id": SESSION_RESTAURANT_TABLE_1,
                    "customer_name": "João",
                    "type": "session"
                }),
                &token,
            )
            .await;
        tab1_response.assert_ok();
        let tab1_json = tab1_response.json_value();
        let tab1_id = tab1_json["id"].as_str().unwrap();

        let tab2_response = app
            .post_json_with_auth(
                "/api/v1/tabs",
                json!({
                    "session_id": SESSION_RESTAURANT_TABLE_1,
                    "customer_name": "Maria",
                    "type": "session"
                }),
                &token,
            )
            .await;
        tab2_response.assert_ok();
        let tab2_json = tab2_response.json_value();
        let tab2_id = tab2_json["id"].as_str().unwrap();

        // Pedir 4 pizzas na Tab 1
        let order_response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/orders", tab1_id),
                json!({
                    "items": [
                        {
                            "menu_item_id": MENU_ITEM_BOLINHO,
                            "quantity": 4,
                            "unit_price": 15.00,
                            "notes": "Pizza grande"
                        }
                    ]
                }),
                &token,
            )
            .await;
        order_response.assert_ok();
        let order_json = order_response.json_value();
        let order_items = order_json["items"].as_array().unwrap();
        let order_item_id = order_items[0]["id"].as_str().unwrap();

        // Split: 2 pizzas vão para Tab 2
        let split_response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/split-item", tab1_id),
                json!({
                    "target_tab_id": tab2_id,
                    "order_item_id": order_item_id,
                    "quantity": 2,
                    "reason": "Maria vai pagar 2 pizzas"
                }),
                &token,
            )
            .await;

        // Should succeed
        split_response.assert_ok();
        let body = split_response.json_value();

        assert!(body["message"].as_str().unwrap().contains("split"));

        // Verify source tab now has 2 items (was 4, split 2)
        let source_tab = &body["source_tab"];
        assert!(source_tab["total"].as_f64().unwrap() >= 30.0); // 2 * 15.00

        // Verify target tab received 2 items
        let target_tab = &body["target_tab"];
        assert!(target_tab["total"].as_f64().unwrap() >= 30.0); // 2 * 15.00

        // Verify split history
        let splits = body["splits"].as_array().unwrap();
        assert_eq!(splits.len(), 1);
        assert_eq!(splits[0]["quantity"].as_i64().unwrap(), 2);
    }

    /// Split mais que a quantidade disponível deve falhar
    #[tokio::test]
    async fn test_split_item_exceeds_quantity_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Setup
        let tab1_response = app
            .post_json_with_auth(
                "/api/v1/tabs",
                json!({
                    "session_id": SESSION_RESTAURANT_TABLE_1,
                    "customer_name": "João",
                    "type": "session"
                }),
                &token,
            )
            .await;
        tab1_response.assert_ok();
        let tab1_json = tab1_response.json_value();
        let tab1_id = tab1_json["id"].as_str().unwrap();

        let tab2_response = app
            .post_json_with_auth(
                "/api/v1/tabs",
                json!({
                    "session_id": SESSION_RESTAURANT_TABLE_1,
                    "customer_name": "Maria",
                    "type": "session"
                }),
                &token,
            )
            .await;
        tab2_response.assert_ok();
        let tab2_json = tab2_response.json_value();
        let tab2_id = tab2_json["id"].as_str().unwrap();

        // Pedir apenas 2 itens
        let order_response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/orders", tab1_id),
                json!({
                    "items": [
                        {
                            "menu_item_id": MENU_ITEM_BOLINHO,
                            "quantity": 2,
                            "unit_price": 15.00
                        }
                    ]
                }),
                &token,
            )
            .await;
        order_response.assert_ok();
        let order_json = order_response.json_value();
        let order_items = order_json["items"].as_array().unwrap();
        let order_item_id = order_items[0]["id"].as_str().unwrap();

        // Try to split 5 (more than available)
        let split_response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/split-item", tab1_id),
                json!({
                    "target_tab_id": tab2_id,
                    "order_item_id": order_item_id,
                    "quantity": 5
                }),
                &token,
            )
            .await;

        // Should FAIL with 422 or 409
        assert!(split_response.status.as_u16() >= 400);
        let body = split_response.json_value();

        let error = body["error"].as_str().unwrap().to_lowercase();
        assert!(
            error.contains("quantity")
                || error.contains("insufficient")
                || error.contains("exceed"),
            "Expected error about quantity, got: {}",
            error
        );
    }

    /// Split entre sessões diferentes deve falhar (mesma regra de transfer)
    #[tokio::test]
    async fn test_split_item_different_sessions_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Tab 1: Session 1
        let tab1_response = app
            .post_json_with_auth(
                "/api/v1/tabs",
                json!({
                    "session_id": SESSION_RESTAURANT_TABLE_1,
                    "customer_name": "João",
                    "type": "session"
                }),
                &token,
            )
            .await;
        tab1_response.assert_ok();
        let tab1_json = tab1_response.json_value();
        let tab1_id = tab1_json["id"].as_str().unwrap();

        // Tab 2: Session 2 (DIFFERENT)
        let tab2_response = app
            .post_json_with_auth(
                "/api/v1/tabs",
                json!({
                    "session_id": SESSION_RESTAURANT_TABLE_2,
                    "customer_name": "Maria",
                    "type": "session"
                }),
                &token,
            )
            .await;
        tab2_response.assert_ok();
        let tab2_json = tab2_response.json_value();
        let tab2_id = tab2_json["id"].as_str().unwrap();

        // Create order
        let order_response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/orders", tab1_id),
                json!({
                    "items": [
                        {
                            "menu_item_id": MENU_ITEM_BOLINHO,
                            "quantity": 4,
                            "unit_price": 15.00
                        }
                    ]
                }),
                &token,
            )
            .await;
        order_response.assert_ok();
        let order_json = order_response.json_value();
        let order_items = order_json["items"].as_array().unwrap();
        let order_item_id = order_items[0]["id"].as_str().unwrap();

        // Try to split across different sessions
        let split_response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/split-item", tab1_id),
                json!({
                    "target_tab_id": tab2_id,
                    "order_item_id": order_item_id,
                    "quantity": 2
                }),
                &token,
            )
            .await;

        // Should FAIL
        assert_eq!(split_response.status.as_u16(), 422);
    }
}

// ============================================================================
// TAB OPERATIONS WITH ORDERS - BUSINESS RULES
// ============================================================================

mod tab_with_orders_business_rules_tests {
    use super::*;

    /// PRD: Tab com pedidos não pode ser cancelada sem motivo
    ///
    /// Regra: Uma tab que tem pedidos associados não pode ser simplesmente
    /// deletada ou cancelada. Isso previne perda de dados e problemas contábeis.
    #[tokio::test]
    async fn test_cannot_delete_tab_with_orders() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Criar tab
        let tab_response = app
            .post_json_with_auth(
                "/api/v1/tabs",
                json!({
                    "session_id": SESSION_RESTAURANT_TABLE_1,
                    "customer_name": "João Silva",
                    "type": "session"
                }),
                &token,
            )
            .await;
        tab_response.assert_ok();
        let tab_json = tab_response.json_value();
        let tab_id = tab_json["id"].as_str().unwrap();

        // Criar pedido na tab
        let order_response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/orders", tab_id),
                json!({
                    "items": [
                        {
                            "menu_item_id": MENU_ITEM_BOLINHO,
                            "quantity": 2,
                            "unit_price": 15.00
                        }
                    ]
                }),
                &token,
            )
            .await;
        order_response.assert_ok();

        // Try to DELETE the tab
        let delete_response = app
            .delete_with_auth(&format!("/api/v1/tabs/{}", tab_id), &token)
            .await;

        // Should FAIL with 409 Conflict or 422 Unprocessable
        assert!(
            delete_response.status.as_u16() == 409 || delete_response.status.as_u16() == 422,
            "Expected 409 or 422, got {}",
            delete_response.status.as_u16()
        );

        let body = delete_response.json_value();
        let error = body["error"].as_str().unwrap().to_lowercase();
        assert!(
            error.contains("order") || error.contains("items") || error.contains("cannot"),
            "Expected error about orders, got: {}",
            error
        );
    }

    /// Tab sem pedidos pode ser cancelada/deletada
    #[tokio::test]
    async fn test_can_delete_tab_without_orders() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Criar tab
        let tab_response = app
            .post_json_with_auth(
                "/api/v1/tabs",
                json!({
                    "session_id": SESSION_RESTAURANT_TABLE_1,
                    "customer_name": "João Silva",
                    "type": "session"
                }),
                &token,
            )
            .await;
        tab_response.assert_ok();
        let tab_json = tab_response.json_value();
        let tab_id = tab_json["id"].as_str().unwrap();

        // NÃO criar pedidos

        // Try to DELETE the tab (should succeed)
        let delete_response = app
            .delete_with_auth(&format!("/api/v1/tabs/{}", tab_id), &token)
            .await;

        // Should succeed or return 204
        assert!(
            delete_response.status.as_u16() == 200 || delete_response.status.as_u16() == 204,
            "Expected 200 or 204, got {}",
            delete_response.status.as_u16()
        );
    }

    /// Recalcular totais da tab ao modificar pedidos
    ///
    /// Quando items são adicionados/removidos, o total da tab deve ser recalculado
    #[tokio::test]
    async fn test_tab_total_recalculated_after_order_changes() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Criar tab
        let tab_response = app
            .post_json_with_auth(
                "/api/v1/tabs",
                json!({
                    "session_id": SESSION_RESTAURANT_TABLE_1,
                    "customer_name": "João Silva",
                    "type": "session"
                }),
                &token,
            )
            .await;
        tab_response.assert_ok();
        let tab_json = tab_response.json_value();
        let tab_id = tab_json["id"].as_str().unwrap();

        // Get initial tab (total should be 0)
        let initial_tab = app
            .get_with_auth(&format!("/api/v1/tabs/{}", tab_id), &token)
            .await;
        initial_tab.assert_ok();
        let initial_total = initial_tab.json_value()["total"].as_f64().unwrap();
        assert_eq!(initial_total, 0.0);

        // Add order with 2 items @ 15.00 each
        let order_response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/orders", tab_id),
                json!({
                    "items": [
                        {
                            "menu_item_id": MENU_ITEM_BOLINHO,
                            "quantity": 2,
                            "unit_price": 15.00
                        }
                    ]
                }),
                &token,
            )
            .await;
        order_response.assert_ok();

        // Get tab again (total should be 30.00)
        let updated_tab = app
            .get_with_auth(&format!("/api/v1/tabs/{}", tab_id), &token)
            .await;
        updated_tab.assert_ok();
        let updated_total = updated_tab.json_value()["total"].as_f64().unwrap();
        assert!(
            (updated_total - 30.0).abs() < 0.01,
            "Expected total ~30.00, got {}",
            updated_total
        );

        // Add another order with 1 item @ 25.00
        let order2_response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/orders", tab_id),
                json!({
                    "items": [
                        {
                            "menu_item_id": MENU_ITEM_BOLINHO,
                            "quantity": 1,
                            "unit_price": 25.00
                        }
                    ]
                }),
                &token,
            )
            .await;
        order2_response.assert_ok();

        // Get tab final (total should be 55.00 = 30 + 25)
        let final_tab = app
            .get_with_auth(&format!("/api/v1/tabs/{}", tab_id), &token)
            .await;
        final_tab.assert_ok();
        let final_total = final_tab.json_value()["total"].as_f64().unwrap();
        assert!(
            (final_total - 55.0).abs() < 0.01,
            "Expected total ~55.00, got {}",
            final_total
        );
    }
}
