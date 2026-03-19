//! Unit Context Store
//!
//! Manages the currently selected unit for tenant admins who can switch between units.
//! Regular employees always use their assigned unit_id.

use dioxus::prelude::*;

use crate::server::functions::cashier::{UnitOption, get_tenant_units};

/// Context for unit selection
#[derive(Clone)]
pub struct UnitContext {
    /// Currently selected unit ID (None = not selected yet)
    selected_unit_id: Signal<Option<String>>,
    /// Available units for selection (only for admins)
    available_units: Signal<Vec<UnitOption>>,
    /// Whether the user can switch units
    can_switch: Signal<bool>,
    /// Loading state
    is_loading: Signal<bool>,
}

impl UnitContext {
    /// Get the effective unit ID to use for API calls
    /// Returns user's unit_id if they have one, otherwise the selected unit
    pub fn effective_unit_id(&self, user_unit_id: Option<String>) -> Option<String> {
        // If user has a fixed unit, always use that (unless they're admin who selected another)
        if *self.can_switch.read() {
            self.selected_unit_id.read().clone().or(user_unit_id)
        } else {
            user_unit_id
        }
    }

    /// Get selected unit ID
    pub fn selected_unit_id(&self) -> Option<String> {
        self.selected_unit_id.read().clone()
    }

    /// Get available units
    pub fn available_units(&self) -> Vec<UnitOption> {
        self.available_units.read().clone()
    }

    /// Check if user can switch units
    pub fn can_switch(&self) -> bool {
        *self.can_switch.read()
    }

    /// Check if loading
    pub fn is_loading(&self) -> bool {
        *self.is_loading.read()
    }

    /// Select a unit
    pub fn select_unit(&mut self, unit_id: String) {
        self.selected_unit_id.set(Some(unit_id));
    }

    /// Get currently selected unit name
    pub fn selected_unit_name(&self) -> Option<String> {
        let selected_id = self.selected_unit_id.read().clone()?;
        self.available_units
            .read()
            .iter()
            .find(|u| u.id == selected_id)
            .map(|u| u.name.clone())
    }
}

/// Check if role string indicates an admin role that can switch units
fn is_admin_role(role: &str) -> bool {
    matches!(role, "SuperAdmin" | "TenantAdmin" | "TenantStaff")
}

/// Provider component that initializes the unit context
#[component]
pub fn UnitContextProvider(children: Element) -> Element {
    let selected_unit_id = use_signal(|| None::<String>);
    let available_units = use_signal(Vec::new);
    let can_switch = use_signal(|| false);
    let is_loading = use_signal(|| true);

    // Get auth context to check user role
    let auth = crate::stores::use_auth();

    // Initialize on mount
    use_effect(move || {
        let mut available_units = available_units;
        let mut can_switch = can_switch;
        let mut is_loading = is_loading;
        let mut selected_unit_id = selected_unit_id;

        spawn(async move {
            if let Some(user) = auth.user() {
                // Check if user is admin (can switch units)
                // user.role is a String, so we compare with string values
                let is_admin = is_admin_role(&user.role);

                if is_admin && user.unit_id.is_none() {
                    // Fetch available units for admins without fixed unit
                    can_switch.set(true);

                    if let Some(token) = auth.token() {
                        match get_tenant_units(token).await {
                            Ok(units) => {
                                // Auto-select first unit if available
                                if let Some(first) = units.first() {
                                    selected_unit_id.set(Some(first.id.clone()));
                                }
                                available_units.set(units);
                            }
                            Err(e) => {
                                tracing::error!("Failed to fetch units: {}", e);
                            }
                        }
                    }
                } else if is_admin && user.unit_id.is_some() {
                    // Admin with a fixed unit can still switch
                    can_switch.set(true);
                    selected_unit_id.set(user.unit_id.clone());

                    if let Some(token) = auth.token() {
                        match get_tenant_units(token).await {
                            Ok(units) => {
                                available_units.set(units);
                            }
                            Err(e) => {
                                tracing::error!("Failed to fetch units: {}", e);
                            }
                        }
                    }
                } else {
                    // Regular employee - use their fixed unit
                    can_switch.set(false);
                    selected_unit_id.set(user.unit_id.clone());
                }
            }

            is_loading.set(false);
        });
    });

    // Provide context
    use_context_provider(|| UnitContext {
        selected_unit_id,
        available_units,
        can_switch,
        is_loading,
    });

    rsx! { {children} }
}

/// Hook to access the unit context
pub fn use_unit_context() -> UnitContext {
    use_context::<UnitContext>()
}
