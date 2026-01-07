//! Search Overlay Component
//!
//! Full-screen search overlay for menu items.

use dioxus::prelude::*;

#[derive(Props, Clone, PartialEq)]
pub struct SearchOverlayProps {
    /// Whether overlay is open
    pub is_open: bool,
    /// Current search value
    pub value: String,
    /// On value change handler
    pub on_change: EventHandler<String>,
    /// On close handler
    pub on_close: EventHandler<()>,
    /// Search results content
    pub children: Element,
}

#[component]
pub fn SearchOverlay(props: SearchOverlayProps) -> Element {
    if !props.is_open {
        return rsx! {};
    }

    rsx! {
        // Full screen overlay
        div { class: "fixed inset-0 z-50 bg-white",
            // Header with search input
            div { class: "sticky top-0 bg-white border-b border-secondary-100 px-4 py-3 safe-area-top",
                div { class: "flex items-center gap-3",
                    // Close button
                    button {
                        class: "p-2 -ml-2 text-secondary-600 hover:text-secondary-900",
                        onclick: move |_| props.on_close.call(()),
                        svg {
                            class: "w-6 h-6",
                            fill: "none",
                            stroke: "currentColor",
                            view_box: "0 0 24 24",
                            path {
                                stroke_linecap: "round",
                                stroke_linejoin: "round",
                                stroke_width: "2",
                                d: "M6 18L18 6M6 6l12 12"
                            }
                        }
                    }

                    // Search input
                    div { class: "flex-1 relative",
                        svg {
                            class: "absolute left-3 top-1/2 -translate-y-1/2 w-5 h-5 text-secondary-400",
                            fill: "none",
                            stroke: "currentColor",
                            view_box: "0 0 24 24",
                            path {
                                stroke_linecap: "round",
                                stroke_linejoin: "round",
                                stroke_width: "2",
                                d: "M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z"
                            }
                        }
                        input {
                            class: "w-full pl-10 pr-4 py-3 bg-secondary-100 rounded-xl text-secondary-900 placeholder-secondary-400 focus:outline-none focus:ring-2 focus:ring-primary-500",
                            r#type: "search",
                            placeholder: "Buscar no cardápio...",
                            value: "{props.value}",
                            autofocus: true,
                            oninput: move |e| props.on_change.call(e.value()),
                        }
                    }
                }
            }

            // Results
            div { class: "overflow-y-auto",
                {props.children}
            }
        }
    }
}
