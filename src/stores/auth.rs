//! Auth Store
//!
//! Global authentication state management.

use crate::server::functions::auth::{AuthUser, LoginResponse};
use dioxus::prelude::*;

// ============================================================================
// Types
// ============================================================================

/// Authentication status
#[derive(Debug, Clone, PartialEq, Default)]
pub enum AuthStatus {
    #[default]
    Unknown,
    Loading,
    Authenticated,
    Unauthenticated,
}

/// Authentication state
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AuthState {
    pub status: AuthStatus,
    pub user: Option<AuthUser>,
    pub token: Option<String>,
    pub error: Option<String>,
}

impl AuthState {
    /// Check if user is authenticated
    pub fn is_authenticated(&self) -> bool {
        matches!(self.status, AuthStatus::Authenticated)
    }

    /// Check if auth is loading
    pub fn is_loading(&self) -> bool {
        matches!(self.status, AuthStatus::Loading)
    }

    /// Get user role
    pub fn role(&self) -> Option<&str> {
        self.user.as_ref().map(|u| u.role.as_str())
    }

    /// Check if user has a specific role
    pub fn has_role(&self, role: &str) -> bool {
        self.role() == Some(role)
    }

    /// Check if user is admin (tenant_admin or higher)
    pub fn is_admin(&self) -> bool {
        matches!(
            self.role(),
            Some("super_admin") | Some("staff_admin") | Some("tenant_admin")
        )
    }

    /// Check if user is manager or higher
    pub fn is_manager_or_above(&self) -> bool {
        matches!(
            self.role(),
            Some("super_admin") | Some("staff_admin") | Some("tenant_admin") | Some("manager")
        )
    }
}

// ============================================================================
// Global Signal
// ============================================================================

/// Global auth state signal
static AUTH_STATE: GlobalSignal<AuthState> = Signal::global(AuthState::default);

// ============================================================================
// Hook
// ============================================================================

/// Auth hook for accessing and managing authentication state
pub fn use_auth() -> UseAuth {
    let state = use_context::<Signal<AuthState>>();

    UseAuth { state }
}

/// Auth hook return type
#[derive(Clone, Copy)]
pub struct UseAuth {
    state: Signal<AuthState>,
}

impl UseAuth {
    /// Get current auth state
    pub fn state(&self) -> AuthState {
        (self.state)()
    }

    /// Check if authenticated
    pub fn is_authenticated(&self) -> bool {
        self.state().is_authenticated()
    }

    /// Check if loading
    pub fn is_loading(&self) -> bool {
        self.state().is_loading()
    }

    /// Get current user
    pub fn user(&self) -> Option<AuthUser> {
        self.state().user.clone()
    }

    /// Get access token
    pub fn token(&self) -> Option<String> {
        self.state().token.clone()
    }

    /// Get access token or return error message for server functions
    pub fn token_or_err(&self) -> Result<String, String> {
        self.state().token.clone().ok_or_else(|| "Não autenticado".to_string())
    }

    /// Get error message
    pub fn error(&self) -> Option<String> {
        self.state().error.clone()
    }

    /// Set loading state
    pub fn set_loading(&mut self) {
        self.state.write().status = AuthStatus::Loading;
        self.state.write().error = None;
    }

    /// Set authenticated state
    pub fn set_authenticated(&mut self, response: LoginResponse) {
        let mut state = self.state.write();
        state.status = AuthStatus::Authenticated;
        state.user = Some(response.user.clone());
        state.token = Some(response.access_token.clone());
        state.error = None;

        // Store refresh token for automatic token refresh
        // NOTE: This is a temporary solution until Dioxus supports HttpOnly cookies
        // in Server Functions. The refresh_token is stored in sessionStorage (not localStorage)
        // which is cleared when the tab closes, providing better security than localStorage.
        #[cfg(target_arch = "wasm32")]
        {
            if let Some(window) = web_sys::window() {
                if let Ok(Some(storage)) = window.session_storage() {
                    let _ = storage.set_item("refresh_token", &response.refresh_token);
                }
            }
        }
    }

    /// Set unauthenticated state
    pub fn set_unauthenticated(&mut self) {
        let mut state = self.state.write();
        state.status = AuthStatus::Unauthenticated;
        state.user = None;
        state.token = None;
        state.error = None;

        // Clear refresh token from sessionStorage (WASM only)
        #[cfg(target_arch = "wasm32")]
        {
            if let Some(window) = web_sys::window() {
                if let Ok(Some(storage)) = window.session_storage() {
                    let _ = storage.remove_item("refresh_token");
                }
            }
        }
    }

    /// Set error state
    pub fn set_error(&mut self, error: String) {
        let mut state = self.state.write();
        state.status = AuthStatus::Unauthenticated;
        state.error = Some(error);
    }

    /// Logout and redirect to login
    pub fn logout(&mut self) {
        self.set_unauthenticated();
        // Navigation should be handled by the caller using use_navigator()
    }

    /// Check if should redirect to dashboard (authenticated)
    pub fn should_redirect_to_dashboard(&self) -> bool {
        self.is_authenticated()
    }

    /// Check if should redirect to login (not authenticated)
    pub fn should_redirect_to_login(&self) -> bool {
        !self.is_authenticated() && !self.is_loading()
    }
}

// ============================================================================
// Provider Component
// ============================================================================

/// Auth provider component - wraps the app to provide auth context
#[component]
pub fn AuthProvider(children: Element) -> Element {
    // Create local auth state signal
    let mut auth_state = use_signal(AuthState::default);

    // Provide to children
    use_context_provider(|| auth_state);

    // Check for existing session on mount and attempt refresh
    use_effect(move || {
        spawn(async move {
            #[cfg(target_arch = "wasm32")]
            {
                use crate::server::functions::auth::{get_current_user, refresh_token};

                // Try to get refresh_token from sessionStorage
                if let Some(window) = web_sys::window() {
                    if let Ok(Some(storage)) = window.session_storage() {
                        if let Ok(Some(refresh_tok)) = storage.get_item("refresh_token") {
                            if !refresh_tok.is_empty() {
                                // Attempt to refresh the access token
                                match refresh_token(refresh_tok.clone()).await {
                                    Ok(response) => {
                                        // Refresh successful - restore session
                                        auth_state.write().status = AuthStatus::Authenticated;
                                        auth_state.write().user = Some(response.user);
                                        auth_state.write().token = Some(response.access_token.clone());
                                        // Update refresh token in sessionStorage
                                        let _ = storage.set_item("refresh_token", &response.refresh_token);
                                        return;
                                    }
                                    Err(_) => {
                                        // Refresh failed - clear invalid token
                                        let _ = storage.remove_item("refresh_token");
                                    }
                                }
                            }
                        }
                    }
                }
            }

            // No valid session found
            auth_state.write().status = AuthStatus::Unauthenticated;
        });
    });

    rsx! {
        {children}
    }
}
