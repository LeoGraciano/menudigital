//! Auth Store
//!
//! Global authentication state management using cookie-based sessions.
//! No localStorage - the browser handles cookie transmission automatically.
//!
//! Authentication flow:
//! 1. User calls login(email, password) from login page
//! 2. Server validates credentials and sets a session cookie
//! 3. Browser automatically sends cookie with all subsequent requests
//! 4. AuthProvider checks authentication on mount via get_current_user()
//!    (server reads cookie from request headers - no token needed)

use api::functions::auth::{AuthUser, LoginResponse};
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

/// Authentication state (no token - cookie is handled by browser)
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AuthState {
    pub status: AuthStatus,
    pub user: Option<AuthUser>,
    pub error: Option<String>,
}

impl AuthState {
    pub fn is_authenticated(&self) -> bool {
        matches!(self.status, AuthStatus::Authenticated)
    }

    pub fn is_loading(&self) -> bool {
        matches!(self.status, AuthStatus::Loading)
    }

    pub fn role(&self) -> Option<&str> {
        self.user.as_ref().map(|u| u.role.as_str())
    }

    pub fn has_role(&self, role: &str) -> bool {
        self.role() == Some(role)
    }

    pub fn is_admin(&self) -> bool {
        matches!(
            self.role(),
            Some("platform_admin") | Some("tenant_admin")
        )
    }

    pub fn is_manager_or_above(&self) -> bool {
        matches!(
            self.role(),
            Some("platform_admin") | Some("tenant_admin") | Some("manager")
        )
    }
}

// ============================================================================
// Hook
// ============================================================================

pub fn use_auth() -> UseAuth {
    let state = use_context::<Signal<AuthState>>();
    UseAuth { state }
}

#[derive(Clone, Copy)]
pub struct UseAuth {
    state: Signal<AuthState>,
}

impl UseAuth {
    pub fn state(&self) -> AuthState {
        (self.state)()
    }

    pub fn is_authenticated(&self) -> bool {
        self.state().is_authenticated()
    }

    pub fn is_loading(&self) -> bool {
        self.state().is_loading()
    }

    pub fn user(&self) -> Option<AuthUser> {
        self.state().user.clone()
    }

    pub fn error(&self) -> Option<String> {
        self.state().error.clone()
    }

    pub fn set_loading(&mut self) {
        self.state.write().status = AuthStatus::Loading;
        self.state.write().error = None;
    }

    /// Set authenticated state from login response
    pub fn set_authenticated(&mut self, response: LoginResponse) {
        let mut state = self.state.write();
        state.status = AuthStatus::Authenticated;
        state.user = Some(response.user);
        state.error = None;
        // No localStorage - cookie is handled by browser automatically
    }

    /// Set authenticated state from user info (session restore)
    pub fn set_authenticated_user(&mut self, user: AuthUser) {
        let mut state = self.state.write();
        state.status = AuthStatus::Authenticated;
        state.user = Some(user);
        state.error = None;
    }

    pub fn set_unauthenticated(&mut self) {
        let mut state = self.state.write();
        state.status = AuthStatus::Unauthenticated;
        state.user = None;
        state.error = None;
        // Cookie is cleared by the server when logout() is called
    }

    pub fn set_error(&mut self, error: String) {
        let mut state = self.state.write();
        state.status = AuthStatus::Unauthenticated;
        state.error = Some(error);
    }

    pub fn logout(&mut self) {
        self.set_unauthenticated();
    }

    pub fn should_redirect_to_dashboard(&self) -> bool {
        self.is_authenticated()
    }

    pub fn should_redirect_to_login(&self) -> bool {
        !self.is_authenticated() && !self.is_loading()
    }
}

// ============================================================================
// Provider Component
// ============================================================================

/// Auth provider component - wraps the app to provide auth context.
///
/// On mount, calls get_current_user() which reads the session cookie
/// server-side to validate the session (no localStorage involved).
#[component]
pub fn AuthProvider(children: Element) -> Element {
    let mut auth_state = use_signal(AuthState::default);

    use_context_provider(|| auth_state);

    use_effect(move || {
        spawn(async move {
            auth_state.write().status = AuthStatus::Loading;

            // Check for existing session via cookie (server reads cookie automatically)
            match api::functions::auth::get_current_user().await {
                Ok(Some(user)) => {
                    auth_state.write().status = AuthStatus::Authenticated;
                    auth_state.write().user = Some(user);
                }
                Ok(None) => {
                    auth_state.write().status = AuthStatus::Unauthenticated;
                }
                Err(e) => {
                    tracing::warn!("Failed to check session: {}", e);
                    auth_state.write().status = AuthStatus::Unauthenticated;
                }
            }
        });
    });

    rsx! {
        {children}
    }
}
