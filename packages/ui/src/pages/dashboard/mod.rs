//! Dashboard Page

use dioxus::prelude::*;

use api::functions::dashboard::{DashboardStats, get_dashboard_stats};

#[component]
pub fn Dashboard() -> Element {
    let stats_resource = use_resource(|| async { get_dashboard_stats().await.ok() });

    let stats: Option<DashboardStats> = match stats_resource.read().as_ref() {
        Some(Some(s)) => Some(s.clone()),
        _ => None,
    };

    rsx! {
        div { class: "p-6 max-w-6xl mx-auto",
            h1 { class: "text-2xl font-bold text-secondary-900 mb-6", "Dashboard" }

            // Stats grid
            div { class: "grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-4 mb-8",
                if let Some(ref s) = stats {
                    StatCard {
                        title: "Mesas",
                        value: format!("{}/{}", s.occupied_tables, s.total_tables),
                        label: "ocupadas"
                    }
                    StatCard {
                        title: "Comandas Abertas",
                        value: s.open_tabs.to_string(),
                        label: "ativas agora"
                    }
                    StatCard {
                        title: "Pedidos Ativos",
                        value: s.active_orders.to_string(),
                        label: "pendentes/preparando"
                    }
                    StatCard {
                        title: "Faturamento Hoje",
                        value: s.revenue_today.clone(),
                        label: "em comandas pagas"
                    }
                    StatCard {
                        title: "Comandas Fechadas Hoje",
                        value: s.tabs_closed_today.to_string(),
                        label: "encerradas"
                    }
                } else {
                    div { class: "col-span-3 text-center py-8 text-secondary-400",
                        "Carregando..."
                    }
                }
            }

            // Summary section
            div { class: "bg-white rounded-xl border border-secondary-100 p-6",
                h2 { class: "text-lg font-semibold text-secondary-900 mb-3", "Resumo do Dia" }
                if let Some(ref s) = stats {
                    div { class: "grid grid-cols-2 gap-4 text-sm",
                        div {
                            span { class: "text-secondary-500", "Ocupação: " }
                            {
                                let pct = if s.total_tables > 0 { s.occupied_tables * 100 / s.total_tables } else { 0 };
                                rsx! {
                                    span { class: "font-medium", "{pct}% das mesas" }
                                }
                            }
                        }
                        div {
                            span { class: "text-secondary-500", "Faturamento: " }
                            span { class: "font-medium text-green-700", "{s.revenue_today}" }
                        }
                    }
                } else {
                    p { class: "text-secondary-400", "Aguardando dados..." }
                }
            }
        }
    }
}

#[component]
fn StatCard(title: String, value: String, label: String) -> Element {
    rsx! {
        div { class: "bg-white rounded-xl border border-secondary-100 p-5",
            p { class: "text-sm font-medium text-secondary-500", "{title}" }
            p { class: "text-2xl font-bold text-secondary-900 mt-1", "{value}" }
            p { class: "text-xs text-secondary-400 mt-1", "{label}" }
        }
    }
}
