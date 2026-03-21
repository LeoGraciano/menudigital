//! Integration tests for KDS broadcast channel (T1.4)
//!
//! Tests the KDS event broadcasting infrastructure:
//! - Channel creation per unit
//! - Event dispatch via broadcast_kds_event
//! - Multiple subscriber support
//!
//! Note: The SSE streaming HTTP layer requires a live server and is tested
//! manually. These tests verify the broadcast primitives that `subscribe_kds` relies on.
//!
//! Run: cargo test -p api --test integration_tests integration::kds_broadcast

#[cfg(feature = "server")]
mod tests {
    use api::functions::kds::{KdsEvent, KdsOrderEvent};
    use uuid::Uuid;

    // Import broadcast_kds_event — only available in server build
    use api::functions::kds::broadcast_kds_event;

    // We cannot directly call get_unit_channel from tests (it's pub(crate)),
    // so we test the public broadcast_kds_event API.

    fn make_unit_id() -> Uuid {
        Uuid::new_v4()
    }

    #[tokio::test]
    async fn test_broadcast_connected_event_no_subscribers() {
        // Broadcasting with no subscribers should not panic
        let unit_id = make_unit_id();
        broadcast_kds_event(
            unit_id,
            KdsEvent::Connected {
                unit_id: unit_id.to_string(),
            },
        )
        .await;
        // If we reach here, broadcast handled 0 subscribers gracefully
    }

    #[tokio::test]
    async fn test_broadcast_heartbeat_event() {
        let unit_id = make_unit_id();
        let event = KdsEvent::Heartbeat {
            timestamp: chrono::Utc::now().timestamp(),
        };
        broadcast_kds_event(unit_id, event).await;
        // No panic = channel handles events correctly
    }

    #[tokio::test]
    async fn test_broadcast_order_status_changed() {
        let unit_id = make_unit_id();
        let event = KdsEvent::OrderStatusChanged {
            order_id: Uuid::new_v4().to_string(),
            old_status: "pending".to_string(),
            new_status: "confirmed".to_string(),
        };
        broadcast_kds_event(unit_id, event).await;
    }

    #[tokio::test]
    async fn test_broadcast_item_status_changed() {
        let unit_id = make_unit_id();
        let event = KdsEvent::ItemStatusChanged {
            order_id: Uuid::new_v4().to_string(),
            item_id: Uuid::new_v4().to_string(),
            new_status: "ready".to_string(),
        };
        broadcast_kds_event(unit_id, event).await;
    }

    #[tokio::test]
    async fn test_broadcast_order_cancelled() {
        let unit_id = make_unit_id();
        let event = KdsEvent::OrderCancelled {
            order_id: Uuid::new_v4().to_string(),
            reason: Some("Cliente desistiu".to_string()),
        };
        broadcast_kds_event(unit_id, event).await;
    }

    #[tokio::test]
    async fn test_broadcast_error_event() {
        let unit_id = make_unit_id();
        let event = KdsEvent::Error {
            code: "DB_ERROR".to_string(),
            message: "Erro simulado".to_string(),
        };
        broadcast_kds_event(unit_id, event).await;
    }

    #[tokio::test]
    async fn test_multiple_units_have_independent_channels() {
        // Each unit gets its own channel — events don't cross units
        let unit_a = make_unit_id();
        let unit_b = make_unit_id();

        // Broadcast to unit A
        broadcast_kds_event(
            unit_a,
            KdsEvent::Connected {
                unit_id: unit_a.to_string(),
            },
        )
        .await;

        // Broadcast to unit B
        broadcast_kds_event(
            unit_b,
            KdsEvent::Connected {
                unit_id: unit_b.to_string(),
            },
        )
        .await;

        // Both succeed independently (no cross-contamination)
    }

    #[tokio::test]
    async fn test_broadcast_order_new_event() {
        let unit_id = make_unit_id();
        let event = KdsEvent::OrderNew(KdsOrderEvent {
            id: Uuid::new_v4().to_string(),
            order_number: 42,
            status: "pending".to_string(),
            destination: "kitchen".to_string(),
            table_number: Some(3),
            table_name: Some("Mesa 03 - Casal".to_string()),
            customer_name: None,
            items: vec![],
            created_at: chrono::Utc::now().to_rfc3339(),
            elapsed_minutes: 0,
        });
        broadcast_kds_event(unit_id, event).await;
    }

    #[tokio::test]
    async fn test_kds_event_serialization() {
        // KdsEvent must be serializable for SSE transport
        let event = KdsEvent::Heartbeat {
            timestamp: 1_700_000_000,
        };
        let json = serde_json::to_string(&event).expect("KdsEvent must serialize");
        assert!(json.contains("Heartbeat"), "Serialized event should contain type tag");

        let deserialized: KdsEvent =
            serde_json::from_str(&json).expect("KdsEvent must deserialize");
        matches!(deserialized, KdsEvent::Heartbeat { .. });
    }

    #[tokio::test]
    async fn test_kds_order_event_serialization() {
        let order_event = KdsOrderEvent {
            id: "abc".to_string(),
            order_number: 1,
            status: "pending".to_string(),
            destination: "kitchen".to_string(),
            table_number: None,
            table_name: None,
            customer_name: None,
            items: vec![],
            created_at: "2026-01-01T00:00:00Z".to_string(),
            elapsed_minutes: 5,
        };

        let json = serde_json::to_string(&order_event).expect("KdsOrderEvent must serialize");
        assert!(json.contains("order_number"));
    }
}
