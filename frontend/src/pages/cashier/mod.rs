//! Cashier Page

use dioxus::prelude::*;

#[component]
pub fn Cashier() -> Element {
    rsx! {
        div {
            h1 { class: "text-2xl font-bold text-secondary-900 mb-6", "Caixa" }
            div { class: "card",
                p { class: "text-secondary-500", "Painel do caixa sera implementado aqui." }
            }
        }
    }
}
