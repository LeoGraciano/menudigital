//! Modal Component
//!
//! Dialog/modal overlays.

use dioxus::prelude::*;

#[derive(Props, Clone, PartialEq)]
pub struct ModalProps {
    /// Modal content
    children: Element,
    /// Whether modal is open
    open: bool,
    /// Close handler
    on_close: EventHandler<()>,
    /// Modal title
    #[props(default)]
    title: Option<&'static str>,
    /// Close on backdrop click
    #[props(default = true)]
    close_on_backdrop: bool,
    /// Modal size
    #[props(default = "md")]
    size: &'static str,
}

#[component]
pub fn Modal(props: ModalProps) -> Element {
    if !props.open {
        return rsx! {};
    }

    let size_class = match props.size {
        "sm" => "max-w-sm",
        "md" => "max-w-md",
        "lg" => "max-w-lg",
        "xl" => "max-w-xl",
        "2xl" => "max-w-2xl",
        "full" => "max-w-full mx-4",
        _ => "max-w-md",
    };

    rsx! {
        // Backdrop
        div { class: "fixed inset-0 z-50 overflow-y-auto",
            // Dark overlay
            div {
                class: "fixed inset-0 bg-secondary-900/75 transition-opacity animate-fade-in",
                onclick: move |_| {
                    if props.close_on_backdrop {
                        props.on_close.call(());
                    }
                }
            }

            // Modal container
            div { class: "flex min-h-full items-center justify-center p-4",
                // Modal panel
                div {
                    class: "relative transform overflow-hidden rounded-xl bg-white shadow-xl transition-all w-full {size_class} animate-slide-in",
                    onclick: move |e| e.stop_propagation(),

                    // Header
                    if props.title.is_some() {
                        div { class: "flex items-center justify-between px-6 py-4 border-b border-secondary-200",
                            h3 { class: "text-lg font-semibold text-secondary-900",
                                "{props.title.unwrap()}"
                            }
                            button {
                                class: "p-2 -mr-2 text-secondary-400 hover:text-secondary-600 hover:bg-secondary-100 rounded-lg",
                                onclick: move |_| props.on_close.call(()),
                                svg {
                                    class: "w-5 h-5",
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
                        }
                    }

                    // Content
                    div { class: "px-6 py-4",
                        {props.children}
                    }
                }
            }
        }
    }
}

/// Confirmation dialog
#[derive(Props, Clone, PartialEq)]
pub struct ConfirmDialogProps {
    /// Whether dialog is open
    open: bool,
    /// Close handler
    on_close: EventHandler<()>,
    /// Confirm handler
    on_confirm: EventHandler<()>,
    /// Dialog title
    title: &'static str,
    /// Dialog message
    message: String,
    /// Confirm button text
    #[props(default = "Confirmar")]
    confirm_text: &'static str,
    /// Cancel button text
    #[props(default = "Cancelar")]
    cancel_text: &'static str,
    /// Danger mode (red confirm button)
    #[props(default = false)]
    danger: bool,
}

#[component]
pub fn ConfirmDialog(props: ConfirmDialogProps) -> Element {
    use super::button::{Button, ButtonVariant};

    rsx! {
        Modal {
            open: props.open,
            on_close: props.on_close,
            title: props.title,
            size: "sm",

            p { class: "text-secondary-600 mb-6",
                "{props.message}"
            }

            div { class: "flex gap-3 justify-end",
                Button {
                    variant: ButtonVariant::Secondary,
                    onclick: move |_| props.on_close.call(()),
                    "{props.cancel_text}"
                }
                Button {
                    variant: if props.danger { ButtonVariant::Danger } else { ButtonVariant::Primary },
                    onclick: move |_| props.on_confirm.call(()),
                    "{props.confirm_text}"
                }
            }
        }
    }
}
