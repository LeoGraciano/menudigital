//! Auth Guard Hook
//!
//! Protects routes that require authentication.

use crate::router::Route;
use crate::stores::auth::{AuthStatus, use_auth};
use dioxus::prelude::*;

/// Auth guard hook - redirects to login if not authenticated
///
/// Usage:
/// ```rust
/// #[component]
/// fn ProtectedPage() -> Element {
///     use_auth_guard();
///     // ... rest of component
/// }
/// ```
pub fn use_auth_guard() {
    let auth = use_auth();
    let navigator = use_navigator();

    use_effect(move || {
        let status = auth.state().status;

        // Only redirect if we know for sure the user is not authenticated
        if matches!(status, AuthStatus::Unauthenticated) {
            navigator.push(Route::Login {});
        }
    });
}

/// Auth guard with role check
///
/// Usage:
/// ```rust
/// #[component]
/// fn AdminPage() -> Element {
///     use_auth_guard_with_role("tenant_admin");
///     // ... rest of component
/// }
/// ```
pub fn use_auth_guard_with_role(required_role: &'static str) {
    let auth = use_auth();
    let navigator = use_navigator();

    use_effect(move || {
        let state = auth.state();

        match state.status {
            AuthStatus::Unauthenticated => {
                navigator.push(Route::Login {});
            }
            AuthStatus::Authenticated => {
                // Check role
                let has_access = match required_role {
                    "super_admin" => state.has_role("super_admin"),
                    "staff_admin" => {
                        matches!(state.role(), Some("super_admin") | Some("staff_admin"))
                    }
                    "tenant_admin" => state.is_admin(),
                    "manager" => state.is_manager_or_above(),
                    _ => state.has_role(required_role) || state.is_admin(),
                };

                if !has_access {
                    // Redirect to dashboard with insufficient permissions
                    navigator.push(Route::Dashboard {});
                }
            }
            _ => {}
        }
    });
}

/// Auth guard component wrapper
#[component]
pub fn AuthGuard(
    children: Element,
    #[props(default)] required_role: Option<&'static str>,
) -> Element {
    let auth = use_auth();

    if let Some(role) = required_role {
        use_auth_guard_with_role(role);
    } else {
        use_auth_guard();
    }

    // Show loading while checking auth
    if auth.is_loading() {
        return rsx! {
            div { class: "min-h-screen flex items-center justify-center bg-secondary-50",
                div { class: "text-center",
                    div { class: "w-8 h-8 border-4 border-primary-500 border-t-transparent rounded-full animate-spin mx-auto" }
                    p { class: "mt-4 text-secondary-500", "Carregando..." }
                }
            }
        };
    }

    // Show content if authenticated
    if auth.is_authenticated() {
        rsx! { {children} }
    } else {
        // Will be redirected by the effect
        rsx! {
            div { class: "min-h-screen flex items-center justify-center bg-secondary-50",
                div { class: "text-center",
                    p { class: "text-secondary-500", "Redirecionando..." }
                }
            }
        }
    }
}
