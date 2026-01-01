//! Public Menu Page (SSR)
//!
//! Customer-facing menu with SSR for SEO.

use dioxus::prelude::*;

#[component]
pub fn PublicMenu(tenant_slug: String) -> Element {
    rsx! {
        div { class: "min-h-screen bg-secondary-50",
            // Header
            header { class: "bg-white shadow-sm",
                div { class: "max-w-4xl mx-auto px-4 py-6",
                    h1 { class: "text-2xl font-bold text-secondary-900",
                        "Cardapio - {tenant_slug}"
                    }
                }
            }

            // Content
            main { class: "max-w-4xl mx-auto px-4 py-8",
                p { class: "text-secondary-600",
                    "Cardapio publico sera implementado aqui com SSR."
                }
            }
        }
    }
}

#[component]
pub fn PublicMenuItem(tenant_slug: String, item_id: String) -> Element {
    rsx! {
        div { class: "min-h-screen bg-secondary-50",
            header { class: "bg-white shadow-sm",
                div { class: "max-w-4xl mx-auto px-4 py-6",
                    h1 { class: "text-2xl font-bold text-secondary-900",
                        "Item {item_id}"
                    }
                }
            }
            main { class: "max-w-4xl mx-auto px-4 py-8",
                p { class: "text-secondary-600",
                    "Detalhes do item sera implementado aqui."
                }
            }
        }
    }
}
