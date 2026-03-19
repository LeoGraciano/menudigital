//! Unit Switcher Component
//!
//! Dropdown component that allows tenant admins to switch between units.
//! Only visible for users with TenantAdmin or TenantStaff roles.

use dioxus::prelude::*;

use crate::stores::unit_context::use_unit_context;

/// Unit Switcher dropdown for admins
#[component]
pub fn UnitSwitcher() -> Element {
    let unit_ctx = use_unit_context();
    let mut is_open = use_signal(|| false);

    // Don't render if user can't switch units
    if !unit_ctx.can_switch() {
        return rsx! {};
    }

    let units = unit_ctx.available_units();
    let selected_name = unit_ctx
        .selected_unit_name()
        .unwrap_or_else(|| "Selecionar unidade".to_string());
    let is_open_val = *is_open.read();

    rsx! {
        div { class: "relative",
            // Trigger button
            button {
                class: "flex items-center gap-2 px-3 py-2 text-sm font-medium text-secondary-700 bg-white border border-secondary-300 rounded-lg hover:bg-secondary-50 focus:outline-none focus:ring-2 focus:ring-primary-500",
                onclick: move |_| is_open.set(!is_open_val),

                // Building icon
                svg {
                    class: "w-4 h-4 text-secondary-500",
                    fill: "none",
                    stroke: "currentColor",
                    view_box: "0 0 24 24",
                    path {
                        stroke_linecap: "round",
                        stroke_linejoin: "round",
                        stroke_width: "2",
                        d: "M19 21V5a2 2 0 00-2-2H7a2 2 0 00-2 2v16m14 0h2m-2 0h-5m-9 0H3m2 0h5M9 7h1m-1 4h1m4-4h1m-1 4h1m-5 10v-5a1 1 0 011-1h2a1 1 0 011 1v5m-4 0h4"
                    }
                }

                span { class: "max-w-32 truncate", "{selected_name}" }

                // Chevron
                svg {
                    class: format!("w-4 h-4 text-secondary-400 transition-transform {}", if is_open_val { "rotate-180" } else { "" }),
                    fill: "none",
                    stroke: "currentColor",
                    view_box: "0 0 24 24",
                    path {
                        stroke_linecap: "round",
                        stroke_linejoin: "round",
                        stroke_width: "2",
                        d: "M19 9l-7 7-7-7"
                    }
                }
            }

            // Dropdown menu
            if is_open_val {
                // Backdrop to close on click outside
                div {
                    class: "fixed inset-0 z-10",
                    onclick: move |_| is_open.set(false)
                }

                div {
                    class: "absolute right-0 z-20 mt-2 w-56 bg-white rounded-lg shadow-lg border border-secondary-200 py-1",

                    div { class: "px-3 py-2 border-b border-secondary-100",
                        p { class: "text-xs font-medium text-secondary-500 uppercase tracking-wider",
                            "Selecionar Unidade"
                        }
                    }

                    div { class: "max-h-64 overflow-y-auto",
                        for unit in units.iter() {
                            {
                                let unit_id = unit.id.clone();
                                let unit_id_for_click = unit.id.clone();
                                let unit_name = unit.name.clone();
                                let is_selected = unit_ctx.selected_unit_id() == Some(unit_id.clone());
                                let mut unit_ctx_clone = unit_ctx.clone();

                                rsx! {
                                    button {
                                        key: "{unit_id}",
                                        class: format!(
                                            "w-full px-3 py-2 text-left text-sm hover:bg-secondary-50 flex items-center justify-between {}",
                                            if is_selected { "bg-primary-50 text-primary-700" } else { "text-secondary-700" }
                                        ),
                                        onclick: move |_| {
                                            unit_ctx_clone.select_unit(unit_id_for_click.clone());
                                            is_open.set(false);
                                        },

                                        span { "{unit_name}" }

                                        if is_selected {
                                            svg {
                                                class: "w-4 h-4 text-primary-600",
                                                fill: "none",
                                                stroke: "currentColor",
                                                view_box: "0 0 24 24",
                                                path {
                                                    stroke_linecap: "round",
                                                    stroke_linejoin: "round",
                                                    stroke_width: "2",
                                                    d: "M5 13l4 4L19 7"
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    if units.is_empty() {
                        div { class: "px-3 py-4 text-center text-sm text-secondary-500",
                            "Nenhuma unidade disponível"
                        }
                    }
                }
            }
        }
    }
}

/// Compact version for mobile/smaller spaces
#[component]
pub fn UnitSwitcherCompact() -> Element {
    let unit_ctx = use_unit_context();
    let mut is_open = use_signal(|| false);

    if !unit_ctx.can_switch() {
        return rsx! {};
    }

    let units = unit_ctx.available_units();
    let selected_name = unit_ctx
        .selected_unit_name()
        .unwrap_or_else(|| "Unidade".to_string());
    let is_open_val = *is_open.read();

    rsx! {
        div { class: "relative",
            button {
                class: "flex items-center gap-1 px-2 py-1 text-xs font-medium text-secondary-600 bg-secondary-100 rounded hover:bg-secondary-200",
                onclick: move |_| is_open.set(!is_open_val),

                span { class: "max-w-20 truncate", "{selected_name}" }

                svg {
                    class: "w-3 h-3",
                    fill: "none",
                    stroke: "currentColor",
                    view_box: "0 0 24 24",
                    path {
                        stroke_linecap: "round",
                        stroke_linejoin: "round",
                        stroke_width: "2",
                        d: "M19 9l-7 7-7-7"
                    }
                }
            }

            if is_open_val {
                div {
                    class: "fixed inset-0 z-10",
                    onclick: move |_| is_open.set(false)
                }

                div {
                    class: "absolute right-0 z-20 mt-1 w-48 bg-white rounded-lg shadow-lg border border-secondary-200 py-1",

                    for unit in units.iter() {
                        {
                            let unit_id = unit.id.clone();
                            let unit_id_for_click = unit.id.clone();
                            let unit_name = unit.name.clone();
                            let is_selected = unit_ctx.selected_unit_id() == Some(unit_id.clone());
                            let mut unit_ctx_clone = unit_ctx.clone();

                            rsx! {
                                button {
                                    key: "{unit_id}",
                                    class: format!(
                                        "w-full px-3 py-1.5 text-left text-xs hover:bg-secondary-50 {}",
                                        if is_selected { "bg-primary-50 text-primary-700 font-medium" } else { "text-secondary-700" }
                                    ),
                                    onclick: move |_| {
                                        unit_ctx_clone.select_unit(unit_id_for_click.clone());
                                        is_open.set(false);
                                    },
                                    "{unit_name}"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
