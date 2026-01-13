//! Dashboard Page

use dioxus::prelude::*;

#[component]
pub fn Dashboard() -> Element {
    rsx! {
        div {
            h1 { class: "text-2xl font-bold text-secondary-900 mb-6", "Dashboard" }

            // Stats grid
            div { class: "grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-4 mb-8",
                StatCard { title: "Mesas Ocupadas", value: "8/12", icon: "table" }
                StatCard { title: "Pedidos Ativos", value: "15", icon: "order" }
                StatCard { title: "Faturamento Hoje", value: "R$ 2.450", icon: "money" }
                StatCard { title: "Comandas Abertas", value: "23", icon: "tab" }
            }

            // Recent activity
            div { class: "card",
                h2 { class: "text-lg font-semibold text-secondary-900 mb-4", "Atividade Recente" }
                p { class: "text-secondary-500", "Nenhuma atividade recente." }
            }
        }
    }
}

#[component]
fn StatCard(title: &'static str, value: &'static str, icon: &'static str) -> Element {
    rsx! {
        div { class: "card",
            div { class: "flex items-center justify-between",
                div {
                    p { class: "text-sm text-secondary-500", "{title}" }
                    p { class: "text-2xl font-bold text-secondary-900 mt-1", "{value}" }
                }
                div { class: "w-12 h-12 bg-primary-100 rounded-full flex items-center justify-center",
                    span { class: "text-primary-600 text-xl", "📊" }
                }
            }
        }
    }
}
