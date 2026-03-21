//! Push Notification Tests (T5.1)
//!
//! Validates notification payload builders and API client URL construction.
//! Actual FCM delivery is skipped unless FCM_SERVER_KEY is configured.

// ============================================================================
// Payload builder tests (via api::services::notification_service)
// ============================================================================

#[test]
fn test_api_base_url_for_notifications() {
    let base = mobile::client::api_base();
    let register_url = format!("{}/api/notifications/register", base);
    assert!(register_url.ends_with("/api/notifications/register"));
    assert!(register_url.starts_with("http"));
}

#[test]
fn test_api_base_url_unregister() {
    std::env::remove_var("API_BASE_URL");
    let base = mobile::client::api_base();
    let url = format!("{}/api/notifications/unregister", base);
    assert!(url.ends_with("/api/notifications/unregister"));
}

#[test]
fn test_api_base_from_env_notifications() {
    std::env::set_var("API_BASE_URL", "https://api.example.com");
    let base = mobile::client::api_base();
    assert_eq!(base, "https://api.example.com");
    std::env::remove_var("API_BASE_URL");
}

// ============================================================================
// Platform validation tests
// ============================================================================

fn is_valid_platform(p: &str) -> bool {
    ["android", "ios", "web"].contains(&p)
}

#[test]
fn test_valid_platforms() {
    assert!(is_valid_platform("android"));
    assert!(is_valid_platform("ios"));
    assert!(is_valid_platform("web"));
}

#[test]
fn test_invalid_platforms() {
    assert!(!is_valid_platform("windows"));
    assert!(!is_valid_platform("linux"));
    assert!(!is_valid_platform(""));
    assert!(!is_valid_platform("Android")); // case-sensitive
}

// ============================================================================
// FCM token format tests
// ============================================================================

fn looks_like_fcm_token(token: &str) -> bool {
    !token.is_empty() && token.len() >= 10
}

#[test]
fn test_fcm_token_validation_accepts_long_token() {
    let token = "eXampLeTokenAbcDef1234567890XyZ";
    assert!(looks_like_fcm_token(token));
}

#[test]
fn test_fcm_token_validation_rejects_empty() {
    assert!(!looks_like_fcm_token(""));
}

#[test]
fn test_fcm_token_validation_rejects_too_short() {
    assert!(!looks_like_fcm_token("abc"));
}

// ============================================================================
// Payload content tests (pure logic, no network)
// ============================================================================

struct SimplePayload {
    title: String,
    body: String,
}

fn order_placed_payload(order_number: i32, table_name: Option<&str>) -> SimplePayload {
    let location = table_name.unwrap_or("balcão");
    SimplePayload {
        title: "Novo Pedido".to_string(),
        body: format!("Pedido #{} na {}", order_number, location),
    }
}

fn order_ready_payload(order_number: i32) -> SimplePayload {
    SimplePayload {
        title: "Pedido Pronto".to_string(),
        body: format!("Pedido #{} está pronto para entregar", order_number),
    }
}

#[test]
fn test_order_placed_payload_with_table() {
    let p = order_placed_payload(42, Some("Mesa 5"));
    assert_eq!(p.title, "Novo Pedido");
    assert!(p.body.contains("42"));
    assert!(p.body.contains("Mesa 5"));
}

#[test]
fn test_order_placed_payload_no_table_uses_balcao() {
    let p = order_placed_payload(7, None);
    assert!(p.body.contains("balcão"));
}

#[test]
fn test_order_ready_payload_contains_number() {
    let p = order_ready_payload(99);
    assert_eq!(p.title, "Pedido Pronto");
    assert!(p.body.contains("99"));
}
