//! Tab Operations HTTP Tests
//!
//! Tests for tab operations: merge, transfer-items, split-item
//!
//! Following TESTING_GUIDELINES.md:
//! - CRUD tests (success scenarios)
//! - Multi-tenant isolation
//! - Permission tests (role-based)
//! - Authentication tests
//! - Validation tests (edge cases, invalid data)

mod common;

use common::{TestApp, fixtures::*};
use serde_json::json;

// ============================================================================
// MERGE TABS TESTS
// ============================================================================

mod merge_tabs_tests {
    use super::*;

    #[tokio::test]
    async fn test_merge_tabs_success() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // POST /api/v1/tabs/:id/merge
        // Merge TAB_FOR_MERGE_SOURCE into TAB_FOR_MERGE_TARGET
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/merge", TAB_FOR_MERGE_TARGET),
                json!({
                    "source_tab_ids": [TAB_FOR_MERGE_SOURCE],
                    "reason": "Cliente pediu para juntar as comandas"
                }),
                &token,
            )
            .await;

        response.assert_ok();
        let body = response.json_value();

        assert!(body["message"].as_str().unwrap().contains("merged"));
        assert!(body["target_tab"].is_object());
        assert!(body["merged_tabs"].is_array());
        assert!(body["merge_history"].is_array());

        // Verify source tab is now merged status
        let merged_tabs = body["merged_tabs"].as_array().unwrap();
        assert!(!merged_tabs.is_empty());
        assert_eq!(merged_tabs[0]["status"].as_str().unwrap(), "merged");
    }

    #[tokio::test]
    async fn test_merge_tabs_by_manager_success() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_manager().await;

        // Manager can merge tabs (require_staff)
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/merge", TAB_MERGE_TARGET),
                json!({
                    "source_tab_ids": [TAB_MERGE_SOURCE]
                }),
                &token,
            )
            .await;

        // Should succeed - manager has staff permissions
        response.assert_ok();
    }

    #[tokio::test]
    async fn test_merge_tabs_by_waiter_success() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        // Waiter (employee) can merge tabs (require_staff)
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/merge", TAB_OPEN_JOAO),
                json!({
                    "source_tab_ids": [TAB_OPEN_MARIA]
                }),
                &token,
            )
            .await;

        // Should succeed - waiter has staff permissions
        response.assert_ok();
    }

    #[tokio::test]
    async fn test_merge_cannot_merge_self() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Try to merge a tab into itself
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/merge", TAB_OPEN_JOAO),
                json!({
                    "source_tab_ids": [TAB_OPEN_JOAO]
                }),
                &token,
            )
            .await;

        // Should return 422 Unprocessable Entity
        assert_eq!(response.status.as_u16(), 422);
    }

    #[tokio::test]
    async fn test_merge_closed_tab_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Try to merge a paid (closed) tab
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/merge", TAB_OPEN_JOAO),
                json!({
                    "source_tab_ids": [TAB_PAID]
                }),
                &token,
            )
            .await;

        // Should fail - cannot merge closed tabs
        assert_eq!(response.status.as_u16(), 409); // Conflict - SourceTabNotOpen
    }

    #[tokio::test]
    async fn test_merge_tabs_empty_source_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Try to merge with empty source list
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/merge", TAB_OPEN_JOAO),
                json!({
                    "source_tab_ids": []
                }),
                &token,
            )
            .await;

        // Should fail with bad request or unprocessable entity
        assert!(response.status.as_u16() >= 400);
    }
}

// ============================================================================
// MERGE TABS - MULTI-TENANT ISOLATION
// ============================================================================

mod merge_tabs_tenant_isolation_tests {
    use super::*;

    #[tokio::test]
    async fn test_merge_tabs_cross_tenant_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Try to merge tabs from different tenants
        // Restaurant admin trying to merge Pub tab
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/merge", TAB_OPEN_JOAO),
                json!({
                    "source_tab_ids": [TAB_PUB_PATRICK]
                }),
                &token,
            )
            .await;

        // Should return 404 - cannot see other tenant's tabs
        response.assert_not_found();
    }

    #[tokio::test]
    async fn test_merge_target_not_in_tenant_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Restaurant admin trying to merge into Pub's tab
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/merge", TAB_PUB_PATRICK),
                json!({
                    "source_tab_ids": [TAB_OPEN_JOAO]
                }),
                &token,
            )
            .await;

        // Should return 404 - target tab not found in tenant
        response.assert_not_found();
    }

    #[tokio::test]
    async fn test_pub_admin_cannot_merge_restaurant_tabs() {
        let app = TestApp::new().await;
        let token = app.login_as_pub_admin().await;

        // Pub admin trying to access restaurant tabs
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/merge", TAB_OPEN_JOAO),
                json!({
                    "source_tab_ids": [TAB_OPEN_MARIA]
                }),
                &token,
            )
            .await;

        // Should return 404 - tabs not visible to pub tenant
        response.assert_not_found();
    }
}

// ============================================================================
// MERGE TABS - AUTHENTICATION TESTS
// ============================================================================

mod merge_tabs_auth_tests {
    use super::*;

    #[tokio::test]
    async fn test_merge_tabs_without_auth_fails() {
        let app = TestApp::new().await;

        // No auth token
        let request = axum::http::Request::builder()
            .method(axum::http::Method::POST)
            .uri(&format!("/api/v1/tabs/{}/merge", TAB_OPEN_JOAO))
            .header(axum::http::header::CONTENT_TYPE, "application/json")
            .body(axum::body::Body::from(
                json!({
                    "source_tab_ids": [TAB_OPEN_MARIA]
                })
                .to_string(),
            ))
            .unwrap();

        let response = app.request(request).await;
        response.assert_unauthorized();
    }

    #[tokio::test]
    async fn test_merge_tabs_with_invalid_token_fails() {
        let app = TestApp::new().await;

        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/merge", TAB_OPEN_JOAO),
                json!({
                    "source_tab_ids": [TAB_OPEN_MARIA]
                }),
                "invalid_token_here",
            )
            .await;

        response.assert_unauthorized();
    }
}

// ============================================================================
// TRANSFER ITEMS TESTS
// ============================================================================

mod transfer_items_tests {
    use super::*;

    #[tokio::test]
    async fn test_transfer_items_success() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // POST /api/v1/tabs/:id/transfer-items
        // Transfer item from TAB_FOR_TRANSFER_SOURCE to TAB_FOR_TRANSFER_TARGET
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/transfer-items", TAB_FOR_TRANSFER_SOURCE),
                json!({
                    "target_tab_id": TAB_FOR_TRANSFER_TARGET,
                    "items": [
                        {
                            "order_item_id": ORDER_ITEM_FOR_TRANSFER,
                            "quantity": 1
                        }
                    ],
                    "reason": "Cliente mudou de mesa"
                }),
                &token,
            )
            .await;

        response.assert_ok();
        let body = response.json_value();

        assert!(body["message"].as_str().unwrap().contains("transferred"));
        assert!(body["source_tab"].is_object());
        assert!(body["target_tab"].is_object());
        assert!(body["transfers"].is_array());
    }

    #[tokio::test]
    async fn test_transfer_items_by_waiter_success() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        // Waiter can transfer items (require_staff)
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/transfer-items", TAB_OPEN_JOAO),
                json!({
                    "target_tab_id": TAB_OPEN_MARIA,
                    "items": [
                        {
                            "order_item_id": ORDER_ITEM_BOLINHO,
                            "quantity": 1
                        }
                    ]
                }),
                &token,
            )
            .await;

        // Should succeed or fail based on item status
        // The important thing is it doesn't fail on permission
        assert!(response.status.as_u16() < 403);
    }

    #[tokio::test]
    async fn test_transfer_items_to_self_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Try to transfer items to the same tab
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/transfer-items", TAB_OPEN_JOAO),
                json!({
                    "target_tab_id": TAB_OPEN_JOAO,
                    "items": [
                        {
                            "order_item_id": ORDER_ITEM_BOLINHO,
                            "quantity": 1
                        }
                    ]
                }),
                &token,
            )
            .await;

        // Should fail - cannot transfer to self
        assert!(response.status.as_u16() >= 400);
    }

    #[tokio::test]
    async fn test_transfer_items_invalid_quantity_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Try to transfer with invalid quantity
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/transfer-items", TAB_FOR_TRANSFER_SOURCE),
                json!({
                    "target_tab_id": TAB_FOR_TRANSFER_TARGET,
                    "items": [
                        {
                            "order_item_id": ORDER_ITEM_FOR_TRANSFER,
                            "quantity": 0
                        }
                    ]
                }),
                &token,
            )
            .await;

        // Should fail - invalid quantity
        assert!(response.status.as_u16() >= 400);
    }

    #[tokio::test]
    async fn test_transfer_items_empty_items_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Try to transfer with empty items list
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/transfer-items", TAB_FOR_TRANSFER_SOURCE),
                json!({
                    "target_tab_id": TAB_FOR_TRANSFER_TARGET,
                    "items": []
                }),
                &token,
            )
            .await;

        // Should fail - no items to transfer
        assert!(response.status.as_u16() >= 400);
    }
}

// ============================================================================
// TRANSFER ITEMS - MULTI-TENANT ISOLATION
// ============================================================================

mod transfer_items_tenant_isolation_tests {
    use super::*;

    #[tokio::test]
    async fn test_transfer_items_cross_tenant_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Try to transfer items to a tab from another tenant
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/transfer-items", TAB_OPEN_JOAO),
                json!({
                    "target_tab_id": TAB_PUB_PATRICK,
                    "items": [
                        {
                            "order_item_id": ORDER_ITEM_BOLINHO,
                            "quantity": 1
                        }
                    ]
                }),
                &token,
            )
            .await;

        // Should return 404 - target tab not found in tenant
        response.assert_not_found();
    }

    #[tokio::test]
    async fn test_transfer_from_other_tenant_tab_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Try to transfer from a tab that belongs to another tenant
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/transfer-items", TAB_PUB_PATRICK),
                json!({
                    "target_tab_id": TAB_OPEN_JOAO,
                    "items": [
                        {
                            "order_item_id": ORDER_ITEM_PUB_FISH,
                            "quantity": 1
                        }
                    ]
                }),
                &token,
            )
            .await;

        // Should return 404 - source tab not found in tenant
        response.assert_not_found();
    }
}

// ============================================================================
// TRANSFER ITEMS - AUTHENTICATION TESTS
// ============================================================================

mod transfer_items_auth_tests {
    use super::*;

    #[tokio::test]
    async fn test_transfer_items_without_auth_fails() {
        let app = TestApp::new().await;

        let request = axum::http::Request::builder()
            .method(axum::http::Method::POST)
            .uri(&format!("/api/v1/tabs/{}/transfer-items", TAB_OPEN_JOAO))
            .header(axum::http::header::CONTENT_TYPE, "application/json")
            .body(axum::body::Body::from(
                json!({
                    "target_tab_id": TAB_OPEN_MARIA,
                    "items": []
                })
                .to_string(),
            ))
            .unwrap();

        let response = app.request(request).await;
        response.assert_unauthorized();
    }

    #[tokio::test]
    async fn test_transfer_items_with_invalid_token_fails() {
        let app = TestApp::new().await;

        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/transfer-items", TAB_OPEN_JOAO),
                json!({
                    "target_tab_id": TAB_OPEN_MARIA,
                    "items": []
                }),
                "invalid_token",
            )
            .await;

        response.assert_unauthorized();
    }
}

// ============================================================================
// SPLIT ITEM TESTS
// ============================================================================

mod split_item_tests {
    use super::*;

    #[tokio::test]
    async fn test_split_item_success() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // POST /api/v1/tabs/:id/split-item
        // Split item from TAB_FOR_SPLIT_ITEM to multiple tabs
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/split-item", TAB_FOR_SPLIT_ITEM),
                json!({
                    "order_item_id": ORDER_ITEM_FOR_SPLIT,
                    "splits": [
                        {
                            "tab_id": TAB_FOR_TRANSFER_SOURCE,
                            "quantity": 1
                        },
                        {
                            "tab_id": TAB_FOR_TRANSFER_TARGET,
                            "quantity": 1
                        }
                    ]
                }),
                &token,
            )
            .await;

        response.assert_ok();
        let body = response.json_value();

        assert!(body["message"].as_str().unwrap().contains("split"));
        assert!(body["source_tab"].is_object());
        assert!(body["splits"].is_array());
    }

    #[tokio::test]
    async fn test_split_item_by_waiter_success() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        // Waiter can split items (require_staff)
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/split-item", TAB_OPEN_JOAO),
                json!({
                    "order_item_id": ORDER_ITEM_FILE_MIGNON,
                    "splits": [
                        {
                            "tab_id": TAB_OPEN_MARIA,
                            "quantity": 1
                        }
                    ]
                }),
                &token,
            )
            .await;

        // Should not fail on permission (may fail on business logic)
        assert!(response.status.as_u16() < 403);
    }

    #[tokio::test]
    async fn test_split_item_quantity_exceeds_available_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Try to split more than available (item has qty=2)
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/split-item", TAB_FOR_SPLIT_ITEM),
                json!({
                    "order_item_id": ORDER_ITEM_FOR_SPLIT,
                    "splits": [
                        {
                            "tab_id": TAB_FOR_TRANSFER_SOURCE,
                            "quantity": 5
                        },
                        {
                            "tab_id": TAB_FOR_TRANSFER_TARGET,
                            "quantity": 5
                        }
                    ]
                }),
                &token,
            )
            .await;

        // Should fail - quantity exceeds available
        assert!(response.status.as_u16() >= 400);
    }

    #[tokio::test]
    async fn test_split_item_empty_splits_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Try to split with no splits defined
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/split-item", TAB_FOR_SPLIT_ITEM),
                json!({
                    "order_item_id": ORDER_ITEM_FOR_SPLIT,
                    "splits": []
                }),
                &token,
            )
            .await;

        // Should fail - no splits defined
        assert!(response.status.as_u16() >= 400);
    }

    #[tokio::test]
    async fn test_split_item_invalid_quantity_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Try to split with zero quantity
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/split-item", TAB_FOR_SPLIT_ITEM),
                json!({
                    "order_item_id": ORDER_ITEM_FOR_SPLIT,
                    "splits": [
                        {
                            "tab_id": TAB_FOR_TRANSFER_SOURCE,
                            "quantity": 0
                        }
                    ]
                }),
                &token,
            )
            .await;

        // Should fail - invalid quantity
        assert!(response.status.as_u16() >= 400);
    }

    #[tokio::test]
    async fn test_split_item_nonexistent_item_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Try to split a nonexistent item
        let fake_item_id = uuid::Uuid::new_v4();
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/split-item", TAB_FOR_SPLIT_ITEM),
                json!({
                    "order_item_id": fake_item_id,
                    "splits": [
                        {
                            "tab_id": TAB_FOR_TRANSFER_SOURCE,
                            "quantity": 1
                        }
                    ]
                }),
                &token,
            )
            .await;

        // Should fail - item not found
        response.assert_not_found();
    }
}

// ============================================================================
// SPLIT ITEM - MULTI-TENANT ISOLATION
// ============================================================================

mod split_item_tenant_isolation_tests {
    use super::*;

    #[tokio::test]
    async fn test_split_item_to_other_tenant_tab_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Try to split item to a tab from another tenant
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/split-item", TAB_OPEN_JOAO),
                json!({
                    "order_item_id": ORDER_ITEM_FILE_MIGNON,
                    "splits": [
                        {
                            "tab_id": TAB_PUB_PATRICK,
                            "quantity": 1
                        }
                    ]
                }),
                &token,
            )
            .await;

        // Should return 404 - target tab not found in tenant
        response.assert_not_found();
    }

    #[tokio::test]
    async fn test_split_item_from_other_tenant_tab_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Try to split from a tab that belongs to another tenant
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/split-item", TAB_PUB_PATRICK),
                json!({
                    "order_item_id": ORDER_ITEM_PUB_FISH,
                    "splits": [
                        {
                            "tab_id": TAB_OPEN_JOAO,
                            "quantity": 1
                        }
                    ]
                }),
                &token,
            )
            .await;

        // Should return 404 - source tab not found in tenant
        response.assert_not_found();
    }

    #[tokio::test]
    async fn test_pub_admin_cannot_split_restaurant_items() {
        let app = TestApp::new().await;
        let token = app.login_as_pub_admin().await;

        // Pub admin trying to split restaurant items
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/split-item", TAB_OPEN_JOAO),
                json!({
                    "order_item_id": ORDER_ITEM_FILE_MIGNON,
                    "splits": [
                        {
                            "tab_id": TAB_OPEN_MARIA,
                            "quantity": 1
                        }
                    ]
                }),
                &token,
            )
            .await;

        // Should return 404 - tabs not visible to pub tenant
        response.assert_not_found();
    }
}

// ============================================================================
// SPLIT ITEM - AUTHENTICATION TESTS
// ============================================================================

mod split_item_auth_tests {
    use super::*;

    #[tokio::test]
    async fn test_split_item_without_auth_fails() {
        let app = TestApp::new().await;

        let request = axum::http::Request::builder()
            .method(axum::http::Method::POST)
            .uri(&format!("/api/v1/tabs/{}/split-item", TAB_OPEN_JOAO))
            .header(axum::http::header::CONTENT_TYPE, "application/json")
            .body(axum::body::Body::from(
                json!({
                    "order_item_id": ORDER_ITEM_FILE_MIGNON,
                    "splits": []
                })
                .to_string(),
            ))
            .unwrap();

        let response = app.request(request).await;
        response.assert_unauthorized();
    }

    #[tokio::test]
    async fn test_split_item_with_invalid_token_fails() {
        let app = TestApp::new().await;

        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/split-item", TAB_OPEN_JOAO),
                json!({
                    "order_item_id": ORDER_ITEM_FILE_MIGNON,
                    "splits": []
                }),
                "invalid_token",
            )
            .await;

        response.assert_unauthorized();
    }
}

// ============================================================================
// SUSPENDED TENANT TESTS
// ============================================================================

mod suspended_tenant_tests {
    use super::*;

    #[tokio::test]
    async fn test_merge_tabs_suspended_tenant_employee_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_suspended_tenant_employee().await;

        // Employee of suspended tenant cannot perform operations
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/merge", TAB_OPEN_JOAO),
                json!({
                    "source_tab_ids": [TAB_OPEN_MARIA]
                }),
                &token,
            )
            .await;

        // Should return 404 - tenant suspended for employees
        response.assert_not_found();
    }

    #[tokio::test]
    async fn test_transfer_items_suspended_tenant_employee_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_suspended_tenant_employee().await;

        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/transfer-items", TAB_OPEN_JOAO),
                json!({
                    "target_tab_id": TAB_OPEN_MARIA,
                    "items": []
                }),
                &token,
            )
            .await;

        response.assert_not_found();
    }

    #[tokio::test]
    async fn test_split_item_suspended_tenant_employee_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_suspended_tenant_employee().await;

        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/split-item", TAB_OPEN_JOAO),
                json!({
                    "order_item_id": ORDER_ITEM_FILE_MIGNON,
                    "splits": []
                }),
                &token,
            )
            .await;

        response.assert_not_found();
    }
}

// ============================================================================
// VALIDATION TESTS - NONEXISTENT RESOURCES
// ============================================================================

mod validation_tests {
    use super::*;

    #[tokio::test]
    async fn test_merge_nonexistent_target_tab_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let fake_tab_id = uuid::Uuid::new_v4();
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/merge", fake_tab_id),
                json!({
                    "source_tab_ids": [TAB_OPEN_JOAO]
                }),
                &token,
            )
            .await;

        response.assert_not_found();
    }

    #[tokio::test]
    async fn test_merge_nonexistent_source_tab_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let fake_tab_id = uuid::Uuid::new_v4();
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/merge", TAB_OPEN_JOAO),
                json!({
                    "source_tab_ids": [fake_tab_id]
                }),
                &token,
            )
            .await;

        response.assert_not_found();
    }

    #[tokio::test]
    async fn test_transfer_items_nonexistent_source_tab_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let fake_tab_id = uuid::Uuid::new_v4();
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/transfer-items", fake_tab_id),
                json!({
                    "target_tab_id": TAB_OPEN_MARIA,
                    "items": [
                        {
                            "order_item_id": ORDER_ITEM_BOLINHO,
                            "quantity": 1
                        }
                    ]
                }),
                &token,
            )
            .await;

        response.assert_not_found();
    }

    #[tokio::test]
    async fn test_transfer_items_nonexistent_target_tab_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let fake_tab_id = uuid::Uuid::new_v4();
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/transfer-items", TAB_OPEN_JOAO),
                json!({
                    "target_tab_id": fake_tab_id,
                    "items": [
                        {
                            "order_item_id": ORDER_ITEM_BOLINHO,
                            "quantity": 1
                        }
                    ]
                }),
                &token,
            )
            .await;

        response.assert_not_found();
    }

    #[tokio::test]
    async fn test_transfer_items_nonexistent_order_item_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let fake_item_id = uuid::Uuid::new_v4();
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/transfer-items", TAB_OPEN_JOAO),
                json!({
                    "target_tab_id": TAB_OPEN_MARIA,
                    "items": [
                        {
                            "order_item_id": fake_item_id,
                            "quantity": 1
                        }
                    ]
                }),
                &token,
            )
            .await;

        response.assert_not_found();
    }

    #[tokio::test]
    async fn test_split_item_nonexistent_source_tab_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let fake_tab_id = uuid::Uuid::new_v4();
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/split-item", fake_tab_id),
                json!({
                    "order_item_id": ORDER_ITEM_FOR_SPLIT,
                    "splits": [
                        {
                            "tab_id": TAB_OPEN_JOAO,
                            "quantity": 1
                        }
                    ]
                }),
                &token,
            )
            .await;

        response.assert_not_found();
    }

    #[tokio::test]
    async fn test_split_item_nonexistent_target_tab_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let fake_tab_id = uuid::Uuid::new_v4();
        let response = app
            .post_json_with_auth(
                &format!("/api/v1/tabs/{}/split-item", TAB_FOR_SPLIT_ITEM),
                json!({
                    "order_item_id": ORDER_ITEM_FOR_SPLIT,
                    "splits": [
                        {
                            "tab_id": fake_tab_id,
                            "quantity": 1
                        }
                    ]
                }),
                &token,
            )
            .await;

        response.assert_not_found();
    }
}
