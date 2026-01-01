//! KDS Pages

use dioxus::prelude::*;

#[component]
pub fn KdsPanel() -> Element {
    rsx! {
        div {
            h1 { class: "text-2xl font-bold text-secondary-900 mb-6", "KDS - Cozinha" }
            div { class: "card",
                p { class: "text-secondary-500", "Painel KDS sera implementado aqui." }
            }
        }
    }
}

#[component]
pub fn KdsExpedition() -> Element {
    rsx! {
        div {
            h1 { class: "text-2xl font-bold text-secondary-900 mb-6", "KDS - Expedicao" }
            div { class: "card",
                p { class: "text-secondary-500", "Painel de expedicao sera implementado aqui." }
            }
        }
    }
}
