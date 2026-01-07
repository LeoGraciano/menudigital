//! View Toggle Component
//!
//! Toggle between compact and full table view.

use dioxus::prelude::*;

#[derive(Props, Clone, PartialEq)]
pub struct ViewToggleProps {
    /// Whether compact view is active
    pub compact: bool,
    /// On toggle handler
    pub on_toggle: EventHandler<bool>,
}

#[component]
pub fn ViewToggle(props: ViewToggleProps) -> Element {
    rsx! {
        div { class: "flex items-center gap-2 bg-gray-100 rounded-lg p-1",
            // Grid view
            button {
                class: if !props.compact {
                    "p-2 rounded-md bg-white shadow-sm text-gray-900"
                } else {
                    "p-2 rounded-md text-gray-500 hover:text-gray-700"
                },
                onclick: move |_| props.on_toggle.call(false),
                title: "Visualização em grade",
                svg {
                    class: "w-5 h-5",
                    fill: "none",
                    stroke: "currentColor",
                    view_box: "0 0 24 24",
                    path {
                        stroke_linecap: "round",
                        stroke_linejoin: "round",
                        stroke_width: "2",
                        d: "M4 6a2 2 0 012-2h2a2 2 0 012 2v2a2 2 0 01-2 2H6a2 2 0 01-2-2V6zM14 6a2 2 0 012-2h2a2 2 0 012 2v2a2 2 0 01-2 2h-2a2 2 0 01-2-2V6zM4 16a2 2 0 012-2h2a2 2 0 012 2v2a2 2 0 01-2 2H6a2 2 0 01-2-2v-2zM14 16a2 2 0 012-2h2a2 2 0 012 2v2a2 2 0 01-2 2h-2a2 2 0 01-2-2v-2z"
                    }
                }
            }

            // Compact/list view
            button {
                class: if props.compact {
                    "p-2 rounded-md bg-white shadow-sm text-gray-900"
                } else {
                    "p-2 rounded-md text-gray-500 hover:text-gray-700"
                },
                onclick: move |_| props.on_toggle.call(true),
                title: "Visualização compacta",
                svg {
                    class: "w-5 h-5",
                    fill: "none",
                    stroke: "currentColor",
                    view_box: "0 0 24 24",
                    path {
                        stroke_linecap: "round",
                        stroke_linejoin: "round",
                        stroke_width: "2",
                        d: "M4 6h16M4 10h16M4 14h16M4 18h16"
                    }
                }
            }
        }
    }
}
