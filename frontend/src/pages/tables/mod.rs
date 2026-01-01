//! Tables Page

use dioxus::prelude::*;

#[component]
pub fn Tables() -> Element {
    rsx! {
        div {
            h1 { class: "text-2xl font-bold text-secondary-900 mb-6", "Mesas" }
            div { class: "card",
                p { class: "text-secondary-500", "Mapa de mesas sera implementado aqui." }
            }
        }
    }
}
