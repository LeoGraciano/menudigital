//! Auth Store
//!
//! Global authentication state management.

use dioxus::prelude::*;
use crate::server::functions::auth::{AuthUser, LoginResponse};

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
    let navigator = use_navigator();

    UseAuth { state, navigator }
}

/// Auth hook return type
#[derive(Clone, Copy)]
pub struct UseAuth {
    state: Signal<AuthState>,
    navigator: Navigator,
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
        state.user = Some(response.user);
        state.token = Some(response.token);
        state.error = None;
    }

    /// Set unauthenticated state
    pub fn set_unauthenticated(&mut self) {
        let mut state = self.state.write();
        state.status = AuthStatus::Unauthenticated;
        state.user = None;
        state.token = None;
        state.error = None;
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
        self.navigator.push(crate::router::Route::Login {});
    }

    /// Redirect to dashboard if authenticated
    pub fn redirect_if_authenticated(&self) {
        if self.is_authenticated() {
            self.navigator.push(crate::router::Route::Dashboard {});
        }
    }

    /// Redirect to login if not authenticated
    pub fn redirect_if_unauthenticated(&self) {
        if !self.is_authenticated() && !self.is_loading() {
            self.navigator.push(crate::router::Route::Login {});
        }
    }
}

// ============================================================================
// Provider Component
// ============================================================================

/// Auth provider component - wraps the app to provide auth context
#[component]
pub fn AuthProvider(children: Element) -> Element {
    // Create local auth state signal
    let auth_state = use_signal(AuthState::default);

    // Provide to children
    use_context_provider(|| auth_state);

    // Check for existing session on mount
    use_effect(move || {
        spawn(async move {
            // TODO: Check for existing session/token
            // For now, just set as unauthenticated
            // let user = get_current_user().await;
        });
    });

    rsx! {
        {children}
    }
}
