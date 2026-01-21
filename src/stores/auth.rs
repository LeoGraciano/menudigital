//! Auth Store
//!
//! Global authentication state management with localStorage support.
//!
//! Authentication flow:
//! 1. User calls login(email, password) from login page
//! 2. Server validates credentials and returns tokens in response
//! 3. Client stores tokens in localStorage
//! 4. AuthProvider checks authentication on mount via get_current_user()
//! 5. Server validates token and returns user info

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
    /// Access token stored client-side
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
        self.state()
            .token
            .clone()
            .ok_or_else(|| "Não autenticado".to_string())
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

    /// Set authenticated state from login response
    pub fn set_authenticated(&mut self, response: LoginResponse) {
        let mut state = self.state.write();
        state.status = AuthStatus::Authenticated;
        state.user = Some(response.user.clone());
        state.token = Some(response.access_token.clone());
        state.error = None;

        // Store tokens in localStorage for persistence
        #[cfg(target_arch = "wasm32")]
        if let Some(window) = web_sys::window() {
            if let Ok(Some(storage)) = window.local_storage() {
                let _ = storage.set_item("access_token", &response.access_token);
                let _ = storage.set_item("refresh_token", &response.refresh_token);
            }
        }
    }

    /// Set authenticated state from user info (for session restore)
    pub fn set_authenticated_user(&mut self, user: AuthUser, token: String) {
        let mut state = self.state.write();
        state.status = AuthStatus::Authenticated;
        state.user = Some(user);
        state.token = Some(token);
        state.error = None;
    }

    /// Set unauthenticated state
    pub fn set_unauthenticated(&mut self) {
        let mut state = self.state.write();
        state.status = AuthStatus::Unauthenticated;
        state.user = None;
        state.token = None;
        state.error = None;

        // Clear stored tokens
        #[cfg(target_arch = "wasm32")]
        if let Some(window) = web_sys::window() {
            if let Ok(Some(storage)) = window.local_storage() {
                let _ = storage.remove_item("access_token");
                let _ = storage.remove_item("refresh_token");
            }
        }
    }

    /// Set error state
    pub fn set_error(&mut self, error: String) {
        let mut state = self.state.write();
        state.status = AuthStatus::Unauthenticated;
        state.error = Some(error);
    }

    /// Logout - clears local state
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
///
/// On mount, this component:
/// 1. Checks for stored token in localStorage
/// 2. Validates the token with the server
/// 3. Sets authenticated state if valid
#[component]
pub fn AuthProvider(children: Element) -> Element {
    // Create local auth state signal
    let mut auth_state = use_signal(AuthState::default);

    // Provide to children
    use_context_provider(|| auth_state);

    // Check for existing session on mount
    use_effect(move || {
        spawn(async move {
            auth_state.write().status = AuthStatus::Loading;

            // Try to restore session from localStorage
            #[cfg(target_arch = "wasm32")]
            {
                use crate::server::functions::auth::{get_current_user, refresh_token};

                if let Some(window) = web_sys::window() {
                    if let Ok(Some(storage)) = window.local_storage() {
                        // First try access_token
                        if let Ok(Some(token)) = storage.get_item("access_token") {
                            if !token.is_empty() {
                                // Validate token with server
                                match get_current_user(token.clone()).await {
                                    Ok(Some(user)) => {
                                        auth_state.write().status = AuthStatus::Authenticated;
                                        auth_state.write().user = Some(user);
                                        auth_state.write().token = Some(token);
                                        return;
                                    }
                                    _ => {
                                        // Token invalid, try refresh
                                        if let Ok(Some(refresh_tok)) =
                                            storage.get_item("refresh_token")
                                        {
                                            if !refresh_tok.is_empty() {
                                                match refresh_token(refresh_tok).await {
                                                    Ok(response) => {
                                                        // Refresh successful
                                                        auth_state.write().status =
                                                            AuthStatus::Authenticated;
                                                        auth_state.write().user =
                                                            Some(response.user);
                                                        auth_state.write().token =
                                                            Some(response.access_token.clone());
                                                        // Update stored tokens
                                                        let _ = storage.set_item(
                                                            "access_token",
                                                            &response.access_token,
                                                        );
                                                        let _ = storage.set_item(
                                                            "refresh_token",
                                                            &response.refresh_token,
                                                        );
                                                        return;
                                                    }
                                                    Err(_) => {
                                                        // Refresh failed - clear tokens
                                                        let _ = storage.remove_item("access_token");
                                                        let _ =
                                                            storage.remove_item("refresh_token");
                                                    }
                                                }
                                            }
                                        }
                                        // Clear invalid token
                                        let _ = storage.remove_item("access_token");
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
