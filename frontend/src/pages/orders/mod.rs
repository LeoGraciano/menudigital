//! Orders Pages

use dioxus::prelude::*;

#[component]
pub fn Orders() -> Element {
    rsx! {
        div {
            h1 { class: "text-2xl font-bold text-secondary-900 mb-6", "Pedidos" }
            div { class: "card",
                p { class: "text-secondary-500", "Lista de pedidos sera implementada aqui." }
            }
        }
    }
}

#[component]
pub fn NewOrder(tab_id: String) -> Element {
    rsx! {
        div {
            h1 { class: "text-2xl font-bold text-secondary-900 mb-6", "Novo Pedido" }
            p { class: "text-secondary-500", "Comanda: {tab_id}" }
            div { class: "card mt-4",
                p { class: "text-secondary-500", "Formulario de pedido sera implementado aqui." }
            }
        }
    }
}
