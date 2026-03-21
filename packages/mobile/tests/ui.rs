//! Mobile UI Tests (T4.8)
//!
//! Tests for the mobile app state management and API client logic.
//! These tests validate pure-logic parts that don't require a renderer or
//! running server.

// ============================================================================
// Cart item subtotal tests
// ============================================================================

#[test]
fn test_cart_item_subtotal() {
    use rust_decimal_macros::dec;
    use mobile::state::CartItem;

    let item = CartItem {
        menu_item_id: "item-1".to_string(),
        name: "Frango Grelhado".to_string(),
        quantity: 3,
        unit_price: dec!(32.50),
        notes: None,
    };

    assert_eq!(item.subtotal(), dec!(97.50));
}

#[test]
fn test_cart_item_subtotal_single() {
    use rust_decimal_macros::dec;
    use mobile::state::CartItem;

    let item = CartItem {
        menu_item_id: "item-2".to_string(),
        name: "Suco de Laranja".to_string(),
        quantity: 1,
        unit_price: dec!(12.00),
        notes: None,
    };

    assert_eq!(item.subtotal(), dec!(12.00));
}

// ============================================================================
// API base URL tests
// ============================================================================

#[test]
fn test_api_base_default() {
    std::env::remove_var("API_BASE_URL");
    let base = mobile::client::api_base();
    assert_eq!(base, "http://localhost:8080");
}

#[test]
fn test_api_base_from_env() {
    std::env::set_var("API_BASE_URL", "https://api.example.com");
    let base = mobile::client::api_base();
    assert_eq!(base, "https://api.example.com");
    std::env::remove_var("API_BASE_URL");
}

// ============================================================================
// AuthStatus state tests
// ============================================================================

#[test]
fn test_auth_status_default_is_logged_out() {
    use mobile::state::AuthStatus;
    let status = AuthStatus::default();
    assert!(matches!(status, AuthStatus::LoggedOut));
}

#[test]
fn test_auth_session_unit_id_none() {
    use mobile::state::{AuthSession, AuthStatus};
    use api::functions::auth::AuthUser;

    let session = AuthSession {
        access_token: "tok".to_string(),
        refresh_token: "ref".to_string(),
        user: AuthUser {
            id: "u1".to_string(),
            tenant_id: Some("t1".to_string()),
            unit_id: None,
            name: "Test User".to_string(),
            email: "test@test.com".to_string(),
            role: "employee".to_string(),
            avatar_url: None,
            personas: vec![],
        },
    };

    assert!(session.unit_id().is_none());
    assert!(matches!(AuthStatus::LoggedIn(session), AuthStatus::LoggedIn(_)));
}

#[test]
fn test_auth_session_unit_id_some() {
    use mobile::state::{AuthSession, AuthStatus};
    use api::functions::auth::AuthUser;

    let session = AuthSession {
        access_token: "tok".to_string(),
        refresh_token: "ref".to_string(),
        user: AuthUser {
            id: "u1".to_string(),
            tenant_id: Some("t1".to_string()),
            unit_id: Some("unit-abc".to_string()),
            name: "Waiter".to_string(),
            email: "waiter@test.com".to_string(),
            role: "employee".to_string(),
            avatar_url: None,
            personas: vec!["waiter".to_string()],
        },
    };

    assert_eq!(session.unit_id(), Some("unit-abc"));
}
