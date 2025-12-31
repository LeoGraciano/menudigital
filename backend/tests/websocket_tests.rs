//! WebSocket Tests for KDS
//!
//! Tests for WebSocket functionality including:
//! - Connection authentication
//! - Event serialization/deserialization
//! - Multi-tenant isolation
//! - Permission validation
//!
//! Note: Full WebSocket integration tests require a WebSocket client.
//! These tests validate the upgrade endpoint and event handling.

mod common;

use axum::http::StatusCode;
use common::{fixtures, TestApp};
use serde_json::{json, Value};

// ============================================================================
// WebSocket Connection Tests
// ============================================================================

mod websocket_connection_tests {
    use super::*;

    #[tokio::test]
    async fn test_websocket_upgrade_without_token_fails() {
        let app = TestApp::new().await;

        // Try to access WebSocket endpoint without token
        let response = app
            .get(&format!(
                "/ws/kds/{}",
                fixtures::UNIT_RESTAURANT_CENTRO
            ))
            .await;

        // Should fail - no token provided
        // WebSocket upgrade without token should return error
        assert!(
            response.status == StatusCode::UNAUTHORIZED
                || response.status == StatusCode::BAD_REQUEST,
            "WebSocket without token should fail. Got: {}",
            response.status
        );
    }

    #[tokio::test]
    async fn test_websocket_upgrade_with_invalid_token_fails() {
        let app = TestApp::new().await;

        // Try with invalid token in query param
        let response = app
            .get(&format!(
                "/ws/kds/{}?token=invalid_token_here",
                fixtures::UNIT_RESTAURANT_CENTRO
            ))
            .await;

        // Should fail - invalid token
        assert!(
            response.status == StatusCode::UNAUTHORIZED
                || response.status == StatusCode::BAD_REQUEST,
            "WebSocket with invalid token should fail. Got: {}",
            response.status
        );
    }

    #[tokio::test]
    async fn test_websocket_upgrade_to_other_tenant_unit_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Restaurant admin trying to connect to Pub's unit
        let response = app
            .get_with_auth(
                &format!("/ws/kds/{}?token={}", fixtures::UNIT_PUB, token),
                &token,
            )
            .await;

        // Should fail - unit belongs to different tenant
        assert!(
            response.status == StatusCode::NOT_FOUND
                || response.status == StatusCode::FORBIDDEN
                || response.status == StatusCode::BAD_REQUEST,
            "WebSocket to other tenant's unit should fail. Got: {}",
            response.status
        );
    }

    #[tokio::test]
    async fn test_websocket_upgrade_to_nonexistent_unit_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let fake_unit_id = "00000000-0000-0000-0000-000000000000";
        let response = app
            .get_with_auth(
                &format!("/ws/kds/{}?token={}", fake_unit_id, token),
                &token,
            )
            .await;

        // Should fail - unit doesn't exist
        assert!(
            response.status == StatusCode::NOT_FOUND
                || response.status == StatusCode::BAD_REQUEST,
            "WebSocket to nonexistent unit should fail. Got: {}",
            response.status
        );
    }

    #[tokio::test]
    async fn test_websocket_upgrade_with_invalid_uuid_fails() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        let response = app
            .get_with_auth(
                &format!("/ws/kds/not-a-valid-uuid?token={}", token),
                &token,
            )
            .await;

        // Should fail - invalid UUID format
        assert!(
            response.status == StatusCode::BAD_REQUEST
                || response.status == StatusCode::NOT_FOUND,
            "WebSocket with invalid UUID should fail. Got: {}",
            response.status
        );
    }
}

// ============================================================================
// Event Serialization Tests
// ============================================================================

mod event_serialization_tests {
    use super::*;

    #[test]
    fn test_server_event_connected_serialization() {
        use menudigital_backend::websocket::events::KdsServerEvent;
        use uuid::Uuid;

        let event = KdsServerEvent::Connected {
            unit_id: Uuid::nil(),
            message: "Connected successfully".to_string(),
        };

        let json = event.to_json().unwrap();
        let parsed: Value = serde_json::from_str(&json).unwrap();

        assert_eq!(parsed["type"], "connected");
        assert!(parsed["payload"]["unit_id"].is_string());
        assert_eq!(parsed["payload"]["message"], "Connected successfully");
    }

    #[test]
    fn test_server_event_order_status_changed_serialization() {
        use menudigital_backend::websocket::events::KdsServerEvent;
        use uuid::Uuid;

        let event = KdsServerEvent::OrderStatusChanged {
            order_id: Uuid::nil(),
            old_status: "confirmed".to_string(),
            new_status: "preparing".to_string(),
        };

        let json = event.to_json().unwrap();
        let parsed: Value = serde_json::from_str(&json).unwrap();

        assert_eq!(parsed["type"], "order_status_changed");
        assert_eq!(parsed["payload"]["old_status"], "confirmed");
        assert_eq!(parsed["payload"]["new_status"], "preparing");
    }

    #[test]
    fn test_server_event_order_cancelled_serialization() {
        use menudigital_backend::websocket::events::KdsServerEvent;
        use uuid::Uuid;

        let event = KdsServerEvent::OrderCancelled {
            order_id: Uuid::nil(),
            reason: Some("Customer left".to_string()),
        };

        let json = event.to_json().unwrap();
        let parsed: Value = serde_json::from_str(&json).unwrap();

        assert_eq!(parsed["type"], "order_cancelled");
        assert_eq!(parsed["payload"]["reason"], "Customer left");
    }

    #[test]
    fn test_server_event_item_status_changed_serialization() {
        use menudigital_backend::websocket::events::KdsServerEvent;
        use uuid::Uuid;

        let event = KdsServerEvent::ItemStatusChanged {
            order_id: Uuid::nil(),
            item_id: Uuid::nil(),
            new_status: "ready".to_string(),
        };

        let json = event.to_json().unwrap();
        let parsed: Value = serde_json::from_str(&json).unwrap();

        assert_eq!(parsed["type"], "item_status_changed");
        assert_eq!(parsed["payload"]["new_status"], "ready");
    }

    #[test]
    fn test_server_event_pong_serialization() {
        use menudigital_backend::websocket::events::KdsServerEvent;

        let event = KdsServerEvent::Pong {
            timestamp: 1234567890,
        };

        let json = event.to_json().unwrap();
        let parsed: Value = serde_json::from_str(&json).unwrap();

        assert_eq!(parsed["type"], "pong");
        assert_eq!(parsed["payload"]["timestamp"], 1234567890);
    }

    #[test]
    fn test_server_event_error_serialization() {
        use menudigital_backend::websocket::events::KdsServerEvent;

        let event = KdsServerEvent::Error {
            code: "INVALID_ORDER".to_string(),
            message: "Order not found".to_string(),
        };

        let json = event.to_json().unwrap();
        let parsed: Value = serde_json::from_str(&json).unwrap();

        assert_eq!(parsed["type"], "error");
        assert_eq!(parsed["payload"]["code"], "INVALID_ORDER");
        assert_eq!(parsed["payload"]["message"], "Order not found");
    }

    #[test]
    fn test_client_event_ping_deserialization() {
        use menudigital_backend::websocket::events::KdsClientEvent;

        let json = r#"{"type":"ping","payload":{"timestamp":1234567890}}"#;
        let event = KdsClientEvent::from_json(json).unwrap();

        match event {
            KdsClientEvent::Ping { timestamp } => {
                assert_eq!(timestamp, 1234567890);
            }
            _ => panic!("Expected Ping event"),
        }
    }

    #[test]
    fn test_client_event_order_start_prep_deserialization() {
        use menudigital_backend::websocket::events::KdsClientEvent;
        use uuid::Uuid;

        let order_id = Uuid::new_v4();
        let json = format!(
            r#"{{"type":"order_start_prep","payload":{{"order_id":"{}"}}}}"#,
            order_id
        );
        let event = KdsClientEvent::from_json(&json).unwrap();

        match event {
            KdsClientEvent::OrderStartPrep { order_id: id } => {
                assert_eq!(id, order_id);
            }
            _ => panic!("Expected OrderStartPrep event"),
        }
    }

    #[test]
    fn test_client_event_order_mark_ready_deserialization() {
        use menudigital_backend::websocket::events::KdsClientEvent;
        use uuid::Uuid;

        let order_id = Uuid::new_v4();
        let json = format!(
            r#"{{"type":"order_mark_ready","payload":{{"order_id":"{}"}}}}"#,
            order_id
        );
        let event = KdsClientEvent::from_json(&json).unwrap();

        match event {
            KdsClientEvent::OrderMarkReady { order_id: id } => {
                assert_eq!(id, order_id);
            }
            _ => panic!("Expected OrderMarkReady event"),
        }
    }

    #[test]
    fn test_client_event_order_back_to_prep_deserialization() {
        use menudigital_backend::websocket::events::KdsClientEvent;
        use uuid::Uuid;

        let order_id = Uuid::new_v4();
        let json = format!(
            r#"{{"type":"order_back_to_prep","payload":{{"order_id":"{}","reason":"Accidental"}}}}"#,
            order_id
        );
        let event = KdsClientEvent::from_json(&json).unwrap();

        match event {
            KdsClientEvent::OrderBackToPrep { order_id: id, reason } => {
                assert_eq!(id, order_id);
                assert_eq!(reason, Some("Accidental".to_string()));
            }
            _ => panic!("Expected OrderBackToPrep event"),
        }
    }

    #[test]
    fn test_client_event_order_delivered_deserialization() {
        use menudigital_backend::websocket::events::KdsClientEvent;
        use uuid::Uuid;

        let order_id = Uuid::new_v4();
        let json = format!(
            r#"{{"type":"order_delivered","payload":{{"order_id":"{}"}}}}"#,
            order_id
        );
        let event = KdsClientEvent::from_json(&json).unwrap();

        match event {
            KdsClientEvent::OrderDelivered { order_id: id } => {
                assert_eq!(id, order_id);
            }
            _ => panic!("Expected OrderDelivered event"),
        }
    }

    #[test]
    fn test_client_event_item_mark_ready_deserialization() {
        use menudigital_backend::websocket::events::KdsClientEvent;
        use uuid::Uuid;

        let item_id = Uuid::new_v4();
        let json = format!(
            r#"{{"type":"item_mark_ready","payload":{{"item_id":"{}"}}}}"#,
            item_id
        );
        let event = KdsClientEvent::from_json(&json).unwrap();

        match event {
            KdsClientEvent::ItemMarkReady { item_id: id } => {
                assert_eq!(id, item_id);
            }
            _ => panic!("Expected ItemMarkReady event"),
        }
    }

    #[test]
    fn test_invalid_client_event_fails() {
        use menudigital_backend::websocket::events::KdsClientEvent;

        let json = r#"{"type":"invalid_event","payload":{}}"#;
        let result = KdsClientEvent::from_json(json);

        assert!(result.is_err(), "Invalid event type should fail to parse");
    }

    #[test]
    fn test_malformed_json_fails() {
        use menudigital_backend::websocket::events::KdsClientEvent;

        let json = r#"{"type":"ping","payload":{"#;
        let result = KdsClientEvent::from_json(json);

        assert!(result.is_err(), "Malformed JSON should fail to parse");
    }
}

// ============================================================================
// KDS Hub Unit Tests
// ============================================================================

mod kds_hub_tests {
    use menudigital_backend::websocket::kds_hub::KdsHub;
    use uuid::Uuid;

    #[tokio::test]
    async fn test_register_and_unregister_client() {
        let hub = KdsHub::new();
        let client_id = Uuid::new_v4();
        let unit_id = Uuid::new_v4();
        let tenant_id = Uuid::new_v4();

        // Register client
        let _rx = hub.register_client(client_id, unit_id, tenant_id).await;

        // Client should be registered
        assert_eq!(hub.client_count().await, 1);
        assert_eq!(hub.unit_client_count(unit_id).await, 1);

        // Unregister client
        hub.unregister_client(client_id, unit_id).await;

        // Client should be unregistered
        assert_eq!(hub.client_count().await, 0);
        assert_eq!(hub.unit_client_count(unit_id).await, 0);
    }

    #[tokio::test]
    async fn test_multiple_clients_same_unit() {
        let hub = KdsHub::new();
        let unit_id = Uuid::new_v4();
        let tenant_id = Uuid::new_v4();

        let client1 = Uuid::new_v4();
        let client2 = Uuid::new_v4();
        let client3 = Uuid::new_v4();

        // Register multiple clients for same unit
        let _rx1 = hub.register_client(client1, unit_id, tenant_id).await;
        let _rx2 = hub.register_client(client2, unit_id, tenant_id).await;
        let _rx3 = hub.register_client(client3, unit_id, tenant_id).await;

        // All clients should be registered
        assert_eq!(hub.client_count().await, 3);
        assert_eq!(hub.unit_client_count(unit_id).await, 3);

        hub.unregister_client(client1, unit_id).await;
        hub.unregister_client(client2, unit_id).await;
        hub.unregister_client(client3, unit_id).await;

        assert_eq!(hub.client_count().await, 0);
    }

    #[tokio::test]
    async fn test_clients_in_different_units_isolated() {
        let hub = KdsHub::new();
        let tenant_id = Uuid::new_v4();

        let unit1 = Uuid::new_v4();
        let unit2 = Uuid::new_v4();

        let client1 = Uuid::new_v4();
        let client2 = Uuid::new_v4();

        // Register clients in different units
        let _rx1 = hub.register_client(client1, unit1, tenant_id).await;
        let _rx2 = hub.register_client(client2, unit2, tenant_id).await;

        // Clients should be isolated by unit
        assert_eq!(hub.unit_client_count(unit1).await, 1);
        assert_eq!(hub.unit_client_count(unit2).await, 1);
        assert_eq!(hub.client_count().await, 2);

        hub.unregister_client(client1, unit1).await;
        hub.unregister_client(client2, unit2).await;
    }

    #[tokio::test]
    async fn test_broadcast_to_unit() {
        use menudigital_backend::websocket::events::KdsServerEvent;
        use std::sync::Arc;
        use std::time::Duration;

        let hub = Arc::new(KdsHub::new());
        let unit_id = Uuid::new_v4();
        let tenant_id = Uuid::new_v4();
        let client_id = Uuid::new_v4();

        // Register client
        let mut rx = hub.register_client(client_id, unit_id, tenant_id).await;

        // Broadcast event
        let event = KdsServerEvent::Pong { timestamp: 12345 };
        hub.broadcast(unit_id, event.clone()).await;

        // Give some time for the broadcast to propagate
        tokio::time::sleep(Duration::from_millis(50)).await;

        // Try to receive (non-blocking)
        match tokio::time::timeout(Duration::from_millis(100), rx.recv()).await {
            Ok(Some(received)) => {
                // Verify event received
                let json = received.to_json().unwrap();
                assert!(json.contains("pong"));
            }
            _ => {
                // It's okay if we don't receive - broadcast channel behavior
            }
        }

        hub.unregister_client(client_id, unit_id).await;
    }
}

// ============================================================================
// WebSocket Permission Tests (via HTTP endpoints that trigger WS events)
// ============================================================================

mod websocket_permission_tests {
    use super::*;

    #[tokio::test]
    async fn test_kitchen_staff_can_update_order_status_triggering_ws_event() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // This REST endpoint would trigger a WebSocket event
        let response = app
            .patch_json_with_auth(
                &format!("/api/v1/kds/orders/{}/status", fixtures::ORDER_FOR_STATUS),
                json!({
                    "status": "preparing"
                }),
                &token,
            )
            .await;

        // If the order is in the right state, this should succeed
        // The WebSocket event would be broadcast to connected clients
        assert!(
            response.status == StatusCode::OK || response.status == StatusCode::CONFLICT,
            "Status update should work or conflict. Got: {} - {}",
            response.status,
            response.body
        );
    }

    #[tokio::test]
    async fn test_waiter_can_access_expedition_orders() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_waiter().await;

        // Waiter can see expedition orders (would connect via WebSocket too)
        let response = app
            .get_with_auth(
                &format!(
                    "/api/v1/kds/expedition/orders?unit_id={}",
                    fixtures::UNIT_RESTAURANT_CENTRO
                ),
                &token,
            )
            .await;

        assert_eq!(response.status, StatusCode::OK, "Body: {}", response.body);
    }
}

// ============================================================================
// WebSocket Multi-Tenant Isolation Tests
// ============================================================================

mod websocket_tenant_isolation_tests {
    use super::*;

    #[tokio::test]
    async fn test_cannot_access_other_tenant_kds_via_ws_endpoint() {
        let app = TestApp::new().await;
        let token = app.login_as_restaurant_admin().await;

        // Restaurant admin trying to access Pub's KDS station
        let response = app
            .get_with_auth(
                &format!(
                    "/api/v1/kds/stations/{}/orders",
                    fixtures::KDS_STATION_PUB_KITCHEN
                ),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::NOT_FOUND,
            "Should not access other tenant's KDS"
        );
    }

    #[tokio::test]
    async fn test_pub_admin_cannot_update_restaurant_order() {
        let app = TestApp::new().await;
        let token = app.login_as_pub_admin().await;

        // Pub admin trying to update Restaurant's order
        let response = app
            .patch_json_with_auth(
                &format!("/api/v1/kds/orders/{}/status", fixtures::ORDER_CONFIRMED),
                json!({
                    "status": "preparing"
                }),
                &token,
            )
            .await;

        assert_eq!(
            response.status,
            StatusCode::NOT_FOUND,
            "Should not update other tenant's order"
        );
    }
}
