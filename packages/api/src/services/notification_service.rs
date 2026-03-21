//! Push Notification Service (T5.1)
//!
//! Delivers push notifications via the FCM Legacy HTTP API.
//! Set `FCM_SERVER_KEY` env var to enable real delivery; if absent the send is
//! silently skipped (useful for development / CI).

use sqlx::PgPool;
use uuid::Uuid;

use crate::error::AppResult;
use crate::repositories::device_token_repository;

// ============================================================================
// Payload
// ============================================================================

/// Notification content sent to the device.
#[derive(Debug, Clone)]
pub struct NotificationPayload {
    pub title: String,
    pub body: String,
}

impl NotificationPayload {
    pub fn new(title: impl Into<String>, body: impl Into<String>) -> Self {
        Self { title: title.into(), body: body.into() }
    }
}

// ============================================================================
// FCM wire types (Legacy HTTP API)
// ============================================================================

#[derive(serde::Serialize)]
struct FcmNotification<'a> {
    title: &'a str,
    body: &'a str,
}

#[derive(serde::Serialize)]
struct FcmMessage<'a> {
    to: &'a str,
    notification: FcmNotification<'a>,
}

// ============================================================================
// Low-level send
// ============================================================================

/// Sends a push notification to a single FCM token.
///
/// Returns `Ok(true)` when the notification was dispatched, `Ok(false)` when
/// `FCM_SERVER_KEY` is not configured (skipped silently).
pub async fn send_to_token(token: &str, payload: &NotificationPayload) -> AppResult<bool> {
    let server_key = match std::env::var("FCM_SERVER_KEY") {
        Ok(k) if !k.is_empty() => k,
        _ => {
            tracing::debug!("FCM_SERVER_KEY not set — skipping push notification");
            return Ok(false);
        }
    };

    let message = FcmMessage {
        to: token,
        notification: FcmNotification { title: &payload.title, body: &payload.body },
    };

    let res = reqwest::Client::new()
        .post("https://fcm.googleapis.com/fcm/send")
        .header("Authorization", format!("key={}", server_key))
        .json(&message)
        .send()
        .await
        .map_err(|e| crate::error::AppError::Internal(e.to_string()))?;

    if !res.status().is_success() {
        tracing::warn!(status = %res.status(), "FCM send returned non-2xx");
    }

    Ok(true)
}

// ============================================================================
// High-level helpers
// ============================================================================

/// Sends a notification to all registered devices for a user.
pub async fn notify_user(
    pool: &PgPool,
    user_id: Uuid,
    payload: &NotificationPayload,
) -> AppResult<()> {
    let tokens = device_token_repository::find_by_user(pool, user_id).await?;
    for device in &tokens {
        if let Err(e) = send_to_token(&device.token, payload).await {
            tracing::error!(token = %device.token, error = %e, "Failed to send push notification");
        }
    }
    Ok(())
}

/// Sends a notification to all devices registered under a tenant.
pub async fn notify_tenant(
    pool: &PgPool,
    tenant_id: Uuid,
    payload: &NotificationPayload,
) -> AppResult<()> {
    let tokens = device_token_repository::find_by_tenant(pool, tenant_id).await?;
    for device in &tokens {
        if let Err(e) = send_to_token(&device.token, payload).await {
            tracing::error!(token = %device.token, error = %e, "Failed to send push notification");
        }
    }
    Ok(())
}

// ============================================================================
// Pre-built payload constructors
// ============================================================================

/// New order placed — sent to kitchen/bar staff.
pub fn order_placed_payload(order_number: i32, table_name: Option<&str>) -> NotificationPayload {
    let location = table_name.unwrap_or("balcão");
    NotificationPayload::new(
        "Novo Pedido",
        format!("Pedido #{} na {}", order_number, location),
    )
}

/// Order ready for delivery — sent to the waiter.
pub fn order_ready_payload(order_number: i32) -> NotificationPayload {
    NotificationPayload::new(
        "Pedido Pronto",
        format!("Pedido #{} está pronto para entregar", order_number),
    )
}

/// Table session closed — informational.
pub fn session_closed_payload(table_name: &str) -> NotificationPayload {
    NotificationPayload::new(
        "Mesa Fechada",
        format!("Comanda da {} foi encerrada", table_name),
    )
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_order_placed_payload_with_table() {
        let p = order_placed_payload(42, Some("Mesa 5"));
        assert_eq!(p.title, "Novo Pedido");
        assert!(p.body.contains("42"));
        assert!(p.body.contains("Mesa 5"));
    }

    #[test]
    fn test_order_placed_payload_no_table() {
        let p = order_placed_payload(7, None);
        assert!(p.body.contains("balcão"));
    }

    #[test]
    fn test_order_ready_payload() {
        let p = order_ready_payload(99);
        assert_eq!(p.title, "Pedido Pronto");
        assert!(p.body.contains("99"));
    }

    #[test]
    fn test_session_closed_payload() {
        let p = session_closed_payload("Mesa 3");
        assert_eq!(p.title, "Mesa Fechada");
        assert!(p.body.contains("Mesa 3"));
    }
}
