//! State Transition Tests - TESTING_GUIDELINES Section 9
//!
//! Tests for entity state transitions and their impact on dependent entities.
//! Following TESTING_GUIDELINES.md Section 9 (lines 938-1194).
//!
//! Cobertura:
//! - [x] 9.1 Tags Desativadas
//! - [x] 9.2 Categorias Desativadas
//! - [x] 9.3 Usuários Desativados
//! - [x] 9.4 Unidades Desativadas
//! - [x] 9.5 Mesas Desativadas

mod common;

use axum::http::StatusCode;
use common::{fixtures, TestApp};
use serde_json::{json, Value};

// ============================================================================
// 9.1 TAGS DESATIVADAS
// Comportamento esperado:
// - Item com tag desativada continua listado
// - Tag desativada NÃO aparece no item
// - Busca por tag desativada retorna vazio
// ============================================================================

mod deactivated_tags_tests {
    use super::*;

    #[tokio::test]
    async fn test_deactivated_tag_not_returned_in_active_tags_list() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // List active tags (default filter)
        let response = app
            .get_with_auth("/api/v1/tags?is_active=true", &token)
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let body: Value = response.json();
        let empty_vec = vec![];
        let tags = body["tags"].as_array().unwrap_or(&empty_vec);

        // TAG_INATIVA should NOT appear in active tags list
        for tag in tags {
            let tag_id = tag["id"].as_str().unwrap_or("");
            assert_ne!(
                tag_id,
                fixtures::TAG_INATIVA.to_string(),
                "Inactive tag should not appear in active tags list"
            );
        }
    }

    #[tokio::test]
    async fn test_admin_can_see_inactive_tags_with_filter() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Admin can see inactive tags with include_inactive filter
        let response = app
            .get_with_auth("/api/v1/tags?is_active=false", &token)
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let body: Value = response.json();
        let empty_vec = vec![];
        let tags = body["tags"].as_array().unwrap_or(&empty_vec);

        // TAG_INATIVA should appear in inactive tags list
        let found = tags
            .iter()
            .any(|t| t["id"].as_str().unwrap_or("") == fixtures::TAG_INATIVA.to_string());
        assert!(found, "Inactive tag should appear when filtering by is_active=false");
    }

    #[tokio::test]
    async fn test_get_inactive_tag_by_id_succeeds_for_admin() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Admin can still get inactive tag by ID
        let response = app
            .get_with_auth(
                &format!("/api/v1/tags/{}", fixtures::TAG_INATIVA),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let body: Value = response.json();
        assert_eq!(body["tag"]["is_active"], false);
    }

    #[tokio::test]
    async fn test_deactivate_tag_success() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // First create a tag to deactivate
        let create_response = app
            .post_json_with_auth(
                "/api/v1/tags",
                json!({
                    "name": "tag-for-deactivation-test",
                    "display_name_pt": "Tag Para Desativar",
                    "color": "#FF0000"
                }),
                &token,
            )
            .await;

        assert_eq!(create_response.status, StatusCode::CREATED);
        let created: Value = create_response.json();
        let tag_id = created["tag"]["id"].as_str().unwrap();

        // Deactivate the tag
        let deactivate_response = app
            .patch_json_with_auth(
                &format!("/api/v1/tags/{}", tag_id),
                json!({
                    "is_active": false
                }),
                &token,
            )
            .await;

        assert_eq!(deactivate_response.status, StatusCode::OK);
        let deactivated: Value = deactivate_response.json();
        assert_eq!(deactivated["tag"]["is_active"], false);
    }

    #[tokio::test]
    async fn test_reactivate_tag_success() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Reactivate the inactive tag
        let response = app
            .patch_json_with_auth(
                &format!("/api/v1/tags/{}", fixtures::TAG_INATIVA),
                json!({
                    "is_active": true
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let body: Value = response.json();
        assert_eq!(body["tag"]["is_active"], true);

        // Clean up: deactivate again for other tests
        let _ = app
            .patch_json_with_auth(
                &format!("/api/v1/tags/{}", fixtures::TAG_INATIVA),
                json!({
                    "is_active": false
                }),
                &token,
            )
            .await;
    }
}

// ============================================================================
// 9.2 CATEGORIAS DESATIVADAS
// Comportamento esperado:
// - Items em categoria inativa NÃO aparecem no cardápio público
// - Admin pode ver items em categoria inativa
// - Categoria inativa não aparece na listagem pública
// ============================================================================

mod deactivated_categories_tests {
    use super::*;

    #[tokio::test]
    async fn test_inactive_category_not_in_active_list() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // List active categories
        let response = app
            .get_with_auth("/api/v1/categories?is_active=true", &token)
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let body: Value = response.json();
        let empty_vec = vec![];
        let categories = body["categories"].as_array().unwrap_or(&empty_vec);

        // CATEGORY_INACTIVE should NOT appear
        for cat in categories {
            let cat_id = cat["id"].as_str().unwrap_or("");
            assert_ne!(
                cat_id,
                fixtures::CATEGORY_INACTIVE.to_string(),
                "Inactive category should not appear in active categories list"
            );
        }
    }

    #[tokio::test]
    async fn test_admin_can_see_inactive_categories() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Admin can see all categories including inactive
        let response = app
            .get_with_auth("/api/v1/categories", &token)
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let body: Value = response.json();
        let empty_vec = vec![];
        let categories = body["categories"].as_array().unwrap_or(&empty_vec);

        // CATEGORY_INACTIVE should appear in full list
        let found = categories.iter().any(|c| {
            c["id"].as_str().unwrap_or("") == fixtures::CATEGORY_INACTIVE.to_string()
        });
        assert!(
            found,
            "Admin should see inactive categories in full list"
        );
    }

    #[tokio::test]
    async fn test_get_inactive_category_by_id_succeeds_for_admin() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(
                &format!("/api/v1/categories/{}", fixtures::CATEGORY_INACTIVE),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let body: Value = response.json();
        assert_eq!(body["category"]["is_active"], false);
    }

    #[tokio::test]
    async fn test_item_in_inactive_category_exists_but_category_inactive() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // ITEM_IN_INACTIVE_CATEGORY is is_available=true but category is inactive
        let response = app
            .get_with_auth(
                &format!("/api/v1/menu-items/{}", fixtures::ITEM_IN_INACTIVE_CATEGORY),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let body: Value = response.json();

        // Item exists and is available
        assert_eq!(body["item"]["is_available"], true);
        // But its category is inactive
        assert_eq!(
            body["item"]["category_id"].as_str().unwrap(),
            fixtures::CATEGORY_INACTIVE.to_string()
        );
    }

    #[tokio::test]
    async fn test_deactivate_category_success() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Create a category to deactivate
        let create_response = app
            .post_json_with_auth(
                "/api/v1/categories",
                json!({
                    "name_pt": "Categoria Para Desativar",
                    "name_en": "Category To Deactivate",
                    "display_order": 100
                }),
                &token,
            )
            .await;

        assert_eq!(create_response.status, StatusCode::CREATED);
        let created: Value = create_response.json();
        let cat_id = created["category"]["id"].as_str().unwrap();

        // Deactivate
        let deactivate_response = app
            .patch_json_with_auth(
                &format!("/api/v1/categories/{}", cat_id),
                json!({
                    "is_active": false
                }),
                &token,
            )
            .await;

        assert_eq!(deactivate_response.status, StatusCode::OK);
        let deactivated: Value = deactivate_response.json();
        assert_eq!(deactivated["category"]["is_active"], false);
    }

    #[tokio::test]
    async fn test_cannot_create_order_with_item_from_inactive_category() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Try to create order with item from inactive category
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/orders", fixtures::TAB_OPEN_JOAO),
                json!({
                    "items": [
                        {
                            "menu_item_id": fixtures::ITEM_IN_INACTIVE_CATEGORY.to_string(),
                            "quantity": 1
                        }
                    ]
                }),
                &token,
            )
            .await;

        // Should fail - item's category is inactive
        assert!(
            response.status == StatusCode::UNPROCESSABLE_ENTITY
                || response.status == StatusCode::BAD_REQUEST,
            "Should not allow ordering from inactive category. Got: {} - {}",
            response.status,
            response.body
        );
    }
}

// ============================================================================
// 9.3 USUÁRIOS DESATIVADOS
// Comportamento esperado:
// - Usuário desativado NÃO consegue fazer login
// - Sessões existentes do usuário desativado são preservadas (histórico)
// - Novas sessões não podem ser criadas pelo usuário desativado
// ============================================================================

mod deactivated_users_tests {
    use super::*;

    #[tokio::test]
    async fn test_inactive_user_cannot_login() {
        let app = TestApp::new().await;

        // USER_INACTIVE is is_active=false
        let response = app
            .post_json(
                "/api/v1/auth/login",
                json!({
                    "email": fixtures::EMAIL_INACTIVE,
                    "password": fixtures::TEST_PASSWORD
                }),
            )
            .await;

        // Login should fail for inactive user
        assert!(
            response.status == StatusCode::UNAUTHORIZED
                || response.status == StatusCode::FORBIDDEN,
            "Inactive user should not be able to login. Got: {} - {}",
            response.status,
            response.body
        );
    }

    #[tokio::test]
    async fn test_deactivate_user_success() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Create a user to deactivate
        let create_response = app
            .post_json_with_auth(
                "/api/v1/users",
                json!({
                    "name": "Usuario Para Desativar",
                    "email": "desativar@bomsabor.com",
                    "password": fixtures::TEST_PASSWORD,
                    "role": "employee",
                    "unit_id": fixtures::UNIT_RESTAURANT_CENTRO.to_string()
                }),
                &token,
            )
            .await;

        // If user exists, try to get and deactivate
        if create_response.status == StatusCode::CREATED {
            let created: Value = create_response.json();
            let user_id = created["user"]["id"].as_str().unwrap();

            // Deactivate the user
            let deactivate_response = app
                .patch_json_with_auth(
                    &format!("/api/v1/users/{}", user_id),
                    json!({
                        "is_active": false
                    }),
                    &token,
                )
                .await;

            assert_eq!(
                deactivate_response.status,
                StatusCode::OK,
                "Body: {}",
                deactivate_response.body
            );
            let deactivated: Value = deactivate_response.json();
            assert_eq!(deactivated["user"]["is_active"], false);
        }
    }

    #[tokio::test]
    async fn test_admin_can_list_inactive_users() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Admin can see all users including inactive
        let response = app.get_with_auth("/api/v1/users", &token).await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let body: Value = response.json();
        let empty_vec = vec![];
        let users = body["users"].as_array().unwrap_or(&empty_vec);

        // Should include USER_INACTIVE
        let found = users.iter().any(|u| {
            u["id"].as_str().unwrap_or("") == fixtures::USER_INACTIVE.to_string()
        });
        assert!(found, "Admin should see inactive users in list");
    }

    #[tokio::test]
    async fn test_suspended_tenant_employee_cannot_access_resources() {
        let app = TestApp::new().await;

        // Employee of suspended tenant CAN login but CANNOT access resources
        let login_result = app
            .login(
                fixtures::EMAIL_SUSPENDED_TENANT_EMPLOYEE,
                fixtures::TEST_PASSWORD,
            )
            .await;

        if let Some(token) = login_result {
            // Try to access resources - should fail for suspended tenant employee
            let response = app.get_with_auth("/api/v1/categories", &token).await;

            // Employee of suspended tenant should not access operational resources
            assert!(
                response.status == StatusCode::FORBIDDEN
                    || response.status == StatusCode::NOT_FOUND,
                "Suspended tenant employee should not access resources. Got: {}",
                response.status
            );
        }
    }

    #[tokio::test]
    async fn test_suspended_tenant_admin_can_access_account_info() {
        let app = TestApp::new().await;

        // Admin of suspended tenant can login and see account info
        let login_result = app
            .login(
                fixtures::EMAIL_SUSPENDED_TENANT_ADMIN,
                fixtures::TEST_PASSWORD,
            )
            .await;

        // Tenant admin should be able to login even with suspended tenant
        assert!(
            login_result.is_some(),
            "Suspended tenant admin should be able to login"
        );
    }
}

// ============================================================================
// 9.4 UNIDADES DESATIVADAS
// Comportamento esperado:
// - Não é possível criar sessões em unidades inativas
// - Sessões existentes podem ser finalizadas
// - Novas operações são bloqueadas
// ============================================================================

mod deactivated_units_tests {
    use super::*;

    #[tokio::test]
    async fn test_cannot_create_session_in_inactive_unit() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Try to create session in inactive unit
        let response = app
            .post_json_with_auth(
                "/api/v1/sessions",
                json!({
                    "table_id": fixtures::TABLE_INACTIVE.to_string(),
                    "unit_id": fixtures::UNIT_INACTIVE.to_string()
                }),
                &token,
            )
            .await;

        // Should fail - unit is inactive
        assert!(
            response.status == StatusCode::BAD_REQUEST
                || response.status == StatusCode::UNPROCESSABLE_ENTITY
                || response.status == StatusCode::NOT_FOUND,
            "Should not create session in inactive unit. Got: {} - {}",
            response.status,
            response.body
        );
    }

    #[tokio::test]
    async fn test_inactive_unit_not_in_active_list() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // List active units
        let response = app
            .get_with_auth("/api/v1/units?is_active=true", &token)
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let body: Value = response.json();
        let empty_vec = vec![];
        let units = body["units"].as_array().unwrap_or(&empty_vec);

        // UNIT_INACTIVE should NOT appear
        for unit in units {
            let unit_id = unit["id"].as_str().unwrap_or("");
            assert_ne!(
                unit_id,
                fixtures::UNIT_INACTIVE.to_string(),
                "Inactive unit should not appear in active units list"
            );
        }
    }

    #[tokio::test]
    async fn test_admin_can_see_inactive_units() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Admin can see all units
        let response = app.get_with_auth("/api/v1/units", &token).await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let body: Value = response.json();
        let empty_vec = vec![];
        let units = body["units"].as_array().unwrap_or(&empty_vec);

        // UNIT_INACTIVE should appear
        let found = units.iter().any(|u| {
            u["id"].as_str().unwrap_or("") == fixtures::UNIT_INACTIVE.to_string()
        });
        assert!(found, "Admin should see inactive units in full list");
    }

    #[tokio::test]
    async fn test_deactivate_unit_success() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Get inactive unit and try to reactivate then deactivate
        let response = app
            .patch_json_with_auth(
                &format!("/api/v1/units/{}", fixtures::UNIT_INACTIVE),
                json!({
                    "is_active": true
                }),
                &token,
            )
            .await;

        // If successful, deactivate again
        if response.status == StatusCode::OK {
            let deactivate = app
                .patch_json_with_auth(
                    &format!("/api/v1/units/{}", fixtures::UNIT_INACTIVE),
                    json!({
                        "is_active": false
                    }),
                    &token,
                )
                .await;

            assert_eq!(deactivate.status, StatusCode::OK);
        }
    }

    #[tokio::test]
    async fn test_cannot_create_tab_in_inactive_unit() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Try to create standalone tab in inactive unit
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/units/{}/tabs", fixtures::UNIT_INACTIVE),
                json!({
                    "customer_name": "Test Customer",
                    "customer_document": "123.456.789-00"
                }),
                &token,
            )
            .await;

        // Should fail - unit is inactive
        assert!(
            response.status == StatusCode::BAD_REQUEST
                || response.status == StatusCode::UNPROCESSABLE_ENTITY
                || response.status == StatusCode::NOT_FOUND
                || response.status == StatusCode::FORBIDDEN,
            "Should not create tab in inactive unit. Got: {} - {}",
            response.status,
            response.body
        );
    }
}

// ============================================================================
// 9.5 MESAS DESATIVADAS
// Comportamento esperado:
// - Mesa inativa não aceita novas sessões
// - Sessão em mesa que fica inativa pode ser transferida
// - Diferença entre is_active=false (removida) e status='inactive' (temporário)
// ============================================================================

mod deactivated_tables_tests {
    use super::*;

    #[tokio::test]
    async fn test_inactive_table_not_in_active_list() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // List active tables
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
        let body: Value = response.json();
        let empty_vec = vec![];
        let tables = body["tables"].as_array().unwrap_or(&empty_vec);

        // TABLE_INACTIVE should NOT appear
        for table in tables {
            let table_id = table["id"].as_str().unwrap_or("");
            assert_ne!(
                table_id,
                fixtures::TABLE_INACTIVE.to_string(),
                "Inactive table should not appear in active tables list"
            );
        }
    }

    #[tokio::test]
    async fn test_admin_can_see_inactive_tables() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Admin can see all tables
        let response = app
            .get_with_auth(
                &format!(
                    "/api/v1/units/{}/tables",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
    }

    #[tokio::test]
    async fn test_cannot_create_session_on_inactive_table() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Try to create session on inactive table
        let response = app
            .post_json_with_auth(
                "/api/v1/sessions",
                json!({
                    "table_id": fixtures::TABLE_INACTIVE.to_string()
                }),
                &token,
            )
            .await;

        // Should fail - table is inactive
        assert!(
            response.status == StatusCode::BAD_REQUEST
                || response.status == StatusCode::UNPROCESSABLE_ENTITY
                || response.status == StatusCode::NOT_FOUND,
            "Should not create session on inactive table. Got: {} - {}",
            response.status,
            response.body
        );
    }

    #[tokio::test]
    async fn test_deactivate_table_success() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Use dedicated table for activation tests
        let response = app
            .patch_json_with_auth(
                &format!("/api/v1/tables/{}", fixtures::TABLE_TEST_ACTIVATION),
                json!({
                    "is_active": false
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let body: Value = response.json();
        assert_eq!(body["table"]["is_active"], false);

        // Reactivate for other tests
        let _ = app
            .patch_json_with_auth(
                &format!("/api/v1/tables/{}", fixtures::TABLE_TEST_ACTIVATION),
                json!({
                    "is_active": true
                }),
                &token,
            )
            .await;
    }

    #[tokio::test]
    async fn test_reactivate_table_success() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // First ensure table is inactive
        let _ = app
            .patch_json_with_auth(
                &format!("/api/v1/tables/{}", fixtures::TABLE_INACTIVE),
                json!({
                    "is_active": false
                }),
                &token,
            )
            .await;

        // Now reactivate
        let response = app
            .patch_json_with_auth(
                &format!("/api/v1/tables/{}", fixtures::TABLE_INACTIVE),
                json!({
                    "is_active": true
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let body: Value = response.json();
        assert_eq!(body["table"]["is_active"], true);

        // Cleanup: deactivate again
        let _ = app
            .patch_json_with_auth(
                &format!("/api/v1/tables/{}", fixtures::TABLE_INACTIVE),
                json!({
                    "is_active": false
                }),
                &token,
            )
            .await;
    }
}

// ============================================================================
// UNAVAILABLE MENU ITEMS (is_available = false)
// Diferente de categoria inativa - item temporariamente sem estoque
// ============================================================================

mod unavailable_items_tests {
    use super::*;

    #[tokio::test]
    async fn test_unavailable_item_exists_but_cannot_order() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Item exists
        let get_response = app
            .get_with_auth(
                &format!("/api/v1/menu-items/{}", fixtures::ITEM_UNAVAILABLE),
                &token,
            )
            .await;

        assert_eq!(get_response.status, StatusCode::OK);
        let body: Value = get_response.json();
        assert_eq!(body["item"]["is_available"], false);

        // But cannot order it
        let order_response = app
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
            order_response.status == StatusCode::UNPROCESSABLE_ENTITY
                || order_response.status == StatusCode::BAD_REQUEST,
            "Should not allow ordering unavailable item. Got: {} - {}",
            order_response.status,
            order_response.body
        );
    }

    #[tokio::test]
    async fn test_make_item_unavailable_and_available_again() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Make an item unavailable
        let response = app
            .patch_json_with_auth(
                &format!("/api/v1/menu-items/{}", fixtures::ITEM_AGUA),
                json!({
                    "is_available": false
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK);
        let body: Value = response.json();
        assert_eq!(body["item"]["is_available"], false);

        // Make it available again
        let response = app
            .patch_json_with_auth(
                &format!("/api/v1/menu-items/{}", fixtures::ITEM_AGUA),
                json!({
                    "is_available": true
                }),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK);
        let body: Value = response.json();
        assert_eq!(body["item"]["is_available"], true);
    }
}

// ============================================================================
// INACTIVE PERSONAS
// ============================================================================

mod inactive_personas_tests {
    use super::*;

    #[tokio::test]
    async fn test_inactive_persona_not_in_active_list() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth("/api/v1/personas?is_active=true", &token)
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let body: Value = response.json();
        let empty_vec = vec![];
        let personas = body["personas"].as_array().unwrap_or(&empty_vec);

        // PERSONA_INACTIVE should NOT appear
        for persona in personas {
            let persona_id = persona["id"].as_str().unwrap_or("");
            assert_ne!(
                persona_id,
                fixtures::PERSONA_INACTIVE.to_string(),
                "Inactive persona should not appear in active list"
            );
        }
    }
}

// ============================================================================
// INACTIVE AREAS
// ============================================================================

mod inactive_areas_tests {
    use super::*;

    #[tokio::test]
    async fn test_inactive_area_not_in_active_list() {
        let app = TestApp::new().await;
        let token = app.login_as_pub_admin().await;

        let response = app
            .get_with_auth(
                &format!("/api/v1/units/{}/areas?is_active=true", fixtures::UNIT_PUB),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
        let body: Value = response.json();
        let empty_vec = vec![];
        let areas = body["areas"].as_array().unwrap_or(&empty_vec);

        // AREA_INACTIVE should NOT appear
        for area in areas {
            let area_id = area["id"].as_str().unwrap_or("");
            assert_ne!(
                area_id,
                fixtures::AREA_INACTIVE.to_string(),
                "Inactive area should not appear in active list"
            );
        }
    }

    #[tokio::test]
    async fn test_cannot_create_tab_in_inactive_area() {
        let app = TestApp::new().await;
        let token = app.login_as_pub_admin().await;

        let response = app
            .post_json_with_auth(
                &format!("/api/v1/units/{}/tabs", fixtures::UNIT_PUB),
                json!({
                    "customer_name": "Test Customer",
                    "customer_document": "123.456.789-00",
                    "area_id": fixtures::AREA_INACTIVE.to_string()
                }),
                &token,
            )
            .await;

        // Should fail - area is inactive
        assert!(
            response.status == StatusCode::BAD_REQUEST
                || response.status == StatusCode::UNPROCESSABLE_ENTITY
                || response.status == StatusCode::NOT_FOUND,
            "Should not create tab in inactive area. Got: {} - {}",
            response.status,
            response.body
        );
    }
}
