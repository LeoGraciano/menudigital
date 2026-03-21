//! Global application state for the mobile app.
//!
//! Uses Dioxus Signals for reactive state management. The `AuthState` signal
//! holds the current authentication status and tokens.
//!
//! Token security note: In production, access and refresh tokens should be
//! stored in platform-specific secure storage (iOS Keychain, Android Keystore).
//! This implementation keeps them in memory for the initial release.

use dioxus::prelude::*;

use ::api::functions::auth::AuthUser;

// ============================================================================
// Auth state
// ============================================================================

/// Authentication status
#[derive(Clone, Debug, Default, PartialEq)]
pub enum AuthStatus {
    #[default]
    LoggedOut,
    LoggedIn(AuthSession),
}

/// Active session — tokens plus user info
#[derive(Clone, Debug, PartialEq)]
pub struct AuthSession {
    pub access_token: String,
    pub refresh_token: String,
    pub user: AuthUser,
}

impl AuthSession {
    pub fn unit_id(&self) -> Option<&str> {
        self.user.unit_id.as_deref()
    }
}

// ============================================================================
// Cart item
// ============================================================================

/// An item in the cart (pending order)
#[derive(Clone, Debug, PartialEq)]
pub struct CartItem {
    pub menu_item_id: String,
    pub name: String,
    pub quantity: i32,
    pub unit_price: rust_decimal::Decimal,
    pub notes: Option<String>,
}

impl CartItem {
    pub fn subtotal(&self) -> rust_decimal::Decimal {
        self.unit_price * rust_decimal::Decimal::from(self.quantity)
    }
}

// ============================================================================
// App context providers
// ============================================================================

/// Provides auth state to the component tree
#[component]
pub fn AuthProvider(children: Element) -> Element {
    use_context_provider(|| Signal::new(AuthStatus::default()));
    rsx! { {children} }
}

/// Provides cart state to the component tree
#[component]
pub fn CartProvider(children: Element) -> Element {
    use_context_provider(|| Signal::new(Vec::<CartItem>::new()));
    rsx! { {children} }
}

// ============================================================================
// Context accessors (call inside components)
// ============================================================================

pub fn use_auth() -> Signal<AuthStatus> {
    use_context::<Signal<AuthStatus>>()
}

pub fn use_cart() -> Signal<Vec<CartItem>> {
    use_context::<Signal<Vec<CartItem>>>()
}
