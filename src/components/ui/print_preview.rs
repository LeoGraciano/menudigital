//! Print Preview Component
//!
//! Modal component for previewing and printing receipts.

use dioxus::prelude::*;

/// Print preview modal props
#[derive(Props, Clone, PartialEq)]
pub struct PrintPreviewProps {
    /// Whether the modal is open
    pub is_open: bool,
    /// HTML content to preview/print
    pub html_content: String,
    /// Title for the modal
    #[props(default = "Recibo".to_string())]
    pub title: String,
    /// Handler for close event
    pub on_close: EventHandler<()>,
}

/// Print preview modal component
#[component]
pub fn PrintPreview(props: PrintPreviewProps) -> Element {
    if !props.is_open {
        return rsx! {};
    }

    // Handle print button click - opens browser print dialog for the iframe
    let handle_print = move |_| {
        #[cfg(target_arch = "wasm32")]
        {
            // Use JavaScript to trigger print on the iframe
            if let Some(window) = web_sys::window() {
                // Simple approach: use window.print() which prints the current page
                // For production, consider using a dedicated print service
                let _ = window.print();
            }
        }
    };

    rsx! {
        // Modal backdrop
        div {
            class: "fixed inset-0 z-50 flex items-center justify-center bg-black/50",
            onclick: move |_| props.on_close.call(()),

            // Modal content
            div {
                class: "bg-white rounded-xl shadow-2xl w-full max-w-md mx-4 max-h-[90vh] flex flex-col",
                onclick: move |e| e.stop_propagation(),

                // Header
                div { class: "flex items-center justify-between p-4 border-b",
                    h2 { class: "text-lg font-semibold text-gray-800", "{props.title}" }
                    button {
                        class: "p-2 hover:bg-gray-100 rounded-lg transition-colors",
                        onclick: move |_| props.on_close.call(()),
                        svg { class: "w-5 h-5 text-gray-500", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                            path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M6 18L18 6M6 6l12 12" }
                        }
                    }
                }

                // Content - Receipt preview
                div { class: "flex-1 overflow-auto p-4 bg-gray-100",
                    div {
                        class: "bg-white shadow-lg mx-auto print:shadow-none",
                        style: "width: 80mm; min-height: 200px;",
                        id: "print-content",
                        // Render HTML content in an iframe for preview
                        iframe {
                            class: "w-full",
                            style: "height: 500px; border: none;",
                            srcdoc: "{props.html_content}",
                        }
                    }
                }

                // Footer with actions
                div { class: "flex gap-3 p-4 border-t bg-gray-50 print:hidden",
                    button {
                        class: "flex-1 py-3 px-4 bg-gray-200 text-gray-700 font-medium rounded-xl hover:bg-gray-300 transition-colors",
                        onclick: move |_| props.on_close.call(()),
                        "Cancelar"
                    }
                    button {
                        class: "flex-1 py-3 px-4 bg-primary-600 text-white font-medium rounded-xl hover:bg-primary-700 transition-colors flex items-center justify-center gap-2",
                        onclick: handle_print,
                        svg { class: "w-5 h-5", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                            path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M17 17h2a2 2 0 002-2v-4a2 2 0 00-2-2H5a2 2 0 00-2 2v4a2 2 0 002 2h2m2 4h6a2 2 0 002-2v-4a2 2 0 00-2-2H9a2 2 0 00-2 2v4a2 2 0 002 2zm8-12V5a2 2 0 00-2-2H9a2 2 0 00-2 2v4h10z" }
                        }
                        "Imprimir"
                    }
                }
            }
        }
    }
}
