//! Auth Guard Hook
//!
//! Protects routes that require authentication and authorization.
//!
//! ## Available Guards
//!
//! - `use_auth_guard()` - Basic authentication check
//! - `use_auth_guard_with_role(role)` - Role-based authorization
//! - `use_auth_guard_with_persona(persona)` - Persona-based authorization (for employees)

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

/// Auth guard with role check - used by AuthGuard component.
/// Can also be used directly in components that need role-based protection.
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

/// Auth guard with persona check - for pages that require specific personas
///
/// Allows access if user is admin OR has the required persona.
///
/// Usage:
/// ```rust
/// #[component]
/// fn CashierPage() -> Element {
///     use_auth_guard_with_persona("cashier");
///     // ... rest of component
/// }
/// ```
pub fn use_auth_guard_with_persona(required_persona: &'static str) {
    let auth = use_auth();
    let navigator = use_navigator();

    use_effect(move || {
        let state = auth.state();

        match state.status {
            AuthStatus::Unauthenticated => {
                navigator.push(Route::Login {});
            }
            AuthStatus::Authenticated => {
                // Admins (tenant_admin, staff_admin, super_admin) always have access
                if state.is_admin() {
                    return;
                }

                // Managers also have access to operational pages
                if state.is_manager_or_above() {
                    return;
                }

                // Check if user has the required persona
                let has_persona = state
                    .user
                    .as_ref()
                    .map(|u| u.personas.iter().any(|p| p == required_persona))
                    .unwrap_or(false);

                if !has_persona {
                    // Redirect to dashboard with insufficient permissions
                    navigator.push(Route::Dashboard {});
                }
            }
            _ => {}
        }
    });
}

/// Auth guard with multiple personas check - for pages that accept any of the listed personas
///
/// Allows access if user is admin OR has ANY of the required personas.
///
/// Usage:
/// ```rust
/// #[component]
/// fn TablesPage() -> Element {
///     use_auth_guard_with_personas(&["waiter", "reception"]);
///     // ... rest of component
/// }
/// ```
pub fn use_auth_guard_with_personas(required_personas: &'static [&'static str]) {
    let auth = use_auth();
    let navigator = use_navigator();

    use_effect(move || {
        let state = auth.state();

        match state.status {
            AuthStatus::Unauthenticated => {
                navigator.push(Route::Login {});
            }
            AuthStatus::Authenticated => {
                // Admins (tenant_admin, staff_admin, super_admin) always have access
                if state.is_admin() {
                    return;
                }

                // Managers also have access to operational pages
                if state.is_manager_or_above() {
                    return;
                }

                // Check if user has ANY of the required personas
                let has_persona = state
                    .user
                    .as_ref()
                    .map(|u| {
                        u.personas.iter().any(|user_persona| {
                            required_personas
                                .iter()
                                .any(|required| *required == user_persona)
                        })
                    })
                    .unwrap_or(false);

                if !has_persona {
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
