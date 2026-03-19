//! Search Bar Component
//!
//! Search input for the public menu.

use dioxus::prelude::*;

#[derive(Props, Clone, PartialEq)]
pub struct SearchBarProps {
    /// Current search value
    pub value: String,
    /// Value change handler
    pub on_change: EventHandler<String>,
    /// Placeholder text
    #[props(default = "Buscar no cardápio...".to_string())]
    pub placeholder: String,
    /// Show cancel button
    #[props(default = false)]
    pub show_cancel: bool,
    /// Cancel button handler
    #[props(default)]
    pub on_cancel: Option<EventHandler<()>>,
    /// Auto focus
    #[props(default = false)]
    pub autofocus: bool,
}

#[component]
pub fn SearchBar(props: SearchBarProps) -> Element {
    let has_value = !props.value.is_empty();

    rsx! {
        div { class: "relative flex items-center gap-2",
            // Search input container
            div { class: "relative flex-1",
                // Search icon
                div { class: "absolute left-3 top-1/2 -translate-y-1/2 pointer-events-none",
                    svg {
                        class: "w-5 h-5 text-secondary-400",
                        fill: "none",
                        stroke: "currentColor",
                        stroke_width: "2",
                        view_box: "0 0 24 24",
                        path {
                            stroke_linecap: "round",
                            stroke_linejoin: "round",
                            d: "M21 21l-5.197-5.197m0 0A7.5 7.5 0 105.196 5.196a7.5 7.5 0 0010.607 10.607z"
                        }
                    }
                }

                // Input
                input {
                    class: "w-full pl-10 pr-10 py-3 bg-secondary-100 rounded-xl text-secondary-900 placeholder:text-secondary-400 focus:outline-none focus:ring-2 focus:ring-primary-500 focus:bg-white transition-all",
                    r#type: "search",
                    placeholder: "{props.placeholder}",
                    value: "{props.value}",
                    autofocus: props.autofocus,
                    oninput: move |e| props.on_change.call(e.value())
                }

                // Clear button
                if has_value {
                    button {
                        class: "absolute right-3 top-1/2 -translate-y-1/2 p-1 rounded-full hover:bg-secondary-200 transition-colors",
                        onclick: move |_| props.on_change.call(String::new()),
                        svg {
                            class: "w-4 h-4 text-secondary-500",
                            fill: "none",
                            stroke: "currentColor",
                            stroke_width: "2",
                            view_box: "0 0 24 24",
                            path {
                                stroke_linecap: "round",
                                stroke_linejoin: "round",
                                d: "M6 18L18 6M6 6l12 12"
                            }
                        }
                    }
                }
            }

            // Cancel button
            if props.show_cancel {
                button {
                    class: "px-3 py-2 text-primary-600 font-medium hover:text-primary-700 transition-colors",
                    onclick: move |_| {
                        if let Some(handler) = &props.on_cancel {
                            handler.call(());
                        }
                    },
                    "Cancelar"
                }
            }
        }
    }
}

/// Floating search overlay
#[component]
pub fn SearchOverlay(
    is_open: bool,
    value: String,
    on_change: EventHandler<String>,
    on_close: EventHandler<()>,
    children: Element,
) -> Element {
    if !is_open {
        return rsx! {};
    }

    rsx! {
        div { class: "fixed inset-0 z-50 bg-white safe-area-top",
            // Header with search
            div { class: "sticky top-0 bg-white border-b border-secondary-100 px-4 py-3",
                SearchBar {
                    value: value,
                    on_change: on_change,
                    placeholder: "Buscar no cardápio...",
                    show_cancel: true,
                    on_cancel: on_close,
                    autofocus: true
                }
            }

            // Results
            div { class: "overflow-y-auto",
                {children}
            }
        }
    }
}
