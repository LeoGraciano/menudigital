//! Admin Pages

use dioxus::prelude::*;

#[component]
pub fn AdminMenu() -> Element {
    rsx! {
        div {
            h1 { class: "text-2xl font-bold text-secondary-900 mb-6", "Cardapio" }
            div { class: "card",
                p { class: "text-secondary-500", "Gestao do cardapio sera implementada aqui." }
            }
        }
    }
}

#[component]
pub fn AdminCategories() -> Element {
    rsx! {
        div {
            h1 { class: "text-2xl font-bold text-secondary-900 mb-6", "Categorias" }
            div { class: "card",
                p { class: "text-secondary-500", "Gestao de categorias sera implementada aqui." }
            }
        }
    }
}

#[component]
pub fn AdminUsers() -> Element {
    rsx! {
        div {
            h1 { class: "text-2xl font-bold text-secondary-900 mb-6", "Usuarios" }
            div { class: "card",
                p { class: "text-secondary-500", "Gestao de usuarios sera implementada aqui." }
            }
        }
    }
}

#[component]
pub fn AdminSettings() -> Element {
    rsx! {
        div {
            h1 { class: "text-2xl font-bold text-secondary-900 mb-6", "Configuracoes" }
            div { class: "card",
                p { class: "text-secondary-500", "Configuracoes serao implementadas aqui." }
            }
        }
    }
}
