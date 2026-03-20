//! Reports Page
//!
//! Analytics and sales reports for tenant admins.
//! Access: tenant_admin, manager

use dioxus::prelude::*;

use api::functions::reports::{
    get_kds_metrics, get_sales_report, get_table_occupancy, get_top_items, get_waiter_report,
    KdsMetrics, TableOccupancyEntry, TopItemEntry, WaiterReportEntry,
};
use crate::hooks::use_auth_guard;
use crate::stores::{use_auth, use_unit_context};

// ============================================================================
// Reports Page
// ============================================================================

#[component]
pub fn Reports() -> Element {
    use_auth_guard();

    let auth = use_auth();
    let unit_ctx = use_unit_context();

    let user_unit_id = auth.user().and_then(|u| u.unit_id.clone());
    let unit_id = unit_ctx.effective_unit_id(user_unit_id).unwrap_or_default();

    let mut active_tab = use_signal(|| "sales".to_string());
    let period_days = use_signal(|| 30i32);

    let uid_sales = unit_id.clone();
    let period_val = *period_days.read();
    let mut sales_resource = use_resource(move || {
        let uid = uid_sales.clone();
        let p = period_val;
        async move { get_sales_report(uid, p).await }
    });

    let uid_items = unit_id.clone();
    let top_items_resource = use_resource(move || {
        let uid = uid_items.clone();
        async move { get_top_items(uid, 10).await }
    });

    let uid_kds = unit_id.clone();
    let kds_resource = use_resource(move || {
        let uid = uid_kds.clone();
        async move { get_kds_metrics(uid).await }
    });

    let uid_occ = unit_id.clone();
    let occupancy_resource = use_resource(move || {
        let uid = uid_occ.clone();
        async move { get_table_occupancy(uid).await }
    });

    let uid_waiter = unit_id.clone();
    let waiter_resource = use_resource(move || {
        let uid = uid_waiter.clone();
        async move { get_waiter_report(uid).await }
    });

    rsx! {
        div { class: "p-6 max-w-6xl mx-auto space-y-6",
            // Header
            div { class: "flex items-center justify-between",
                div {
                    h1 { class: "text-2xl font-bold text-secondary-900", "Relatórios" }
                    p { class: "text-secondary-500 text-sm", "Analytics do estabelecimento" }
                }
                // Refresh button
                button {
                    class: "p-2 bg-secondary-100 rounded-lg hover:bg-secondary-200",
                    onclick: move |_| {
                        sales_resource.restart();
                    },
                    svg { class: "w-5 h-5 text-secondary-600", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                        path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2",
                            d: "M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15"
                        }
                    }
                }
            }

            // Tab navigation
            div { class: "flex gap-1 bg-secondary-100 p-1 rounded-xl w-fit",
                ReportTab { label: "Vendas", id: "sales", active: active_tab.read().as_str() == "sales", onclick: move |_| active_tab.set("sales".to_string()) }
                ReportTab { label: "Itens", id: "items", active: active_tab.read().as_str() == "items", onclick: move |_| active_tab.set("items".to_string()) }
                ReportTab { label: "KDS", id: "kds", active: active_tab.read().as_str() == "kds", onclick: move |_| active_tab.set("kds".to_string()) }
                ReportTab { label: "Mesas", id: "occupancy", active: active_tab.read().as_str() == "occupancy", onclick: move |_| active_tab.set("occupancy".to_string()) }
                ReportTab { label: "Garçons", id: "waiter", active: active_tab.read().as_str() == "waiter", onclick: move |_| active_tab.set("waiter".to_string()) }
            }

            // Content area
            match active_tab.read().as_str() {
                "sales" => rsx! { SalesSection { resource: sales_resource, period_days: period_days } },
                "items" => rsx! { TopItemsSection { resource: top_items_resource } },
                "kds" => rsx! { KdsSection { resource: kds_resource } },
                "occupancy" => rsx! { OccupancySection { resource: occupancy_resource } },
                "waiter" => rsx! { WaiterSection { resource: waiter_resource } },
                _ => rsx! {}
            }
        }
    }
}

// ============================================================================
// Tab button
// ============================================================================

#[component]
fn ReportTab(label: &'static str, id: &'static str, active: bool, onclick: EventHandler<()>) -> Element {
    let class = if active {
        "px-4 py-2 text-sm font-medium bg-white text-primary-700 rounded-lg shadow-sm"
    } else {
        "px-4 py-2 text-sm font-medium text-secondary-600 hover:text-secondary-900 rounded-lg"
    };
    rsx! {
        button { class: "{class}", onclick: move |_| onclick.call(()), "{label}" }
    }
}

// ============================================================================
// Sales Section
// ============================================================================

#[component]
fn SalesSection(
    resource: Resource<Result<api::functions::reports::SalesReport, ServerFnError>>,
    period_days: Signal<i32>,
) -> Element {
    rsx! {
        div { class: "space-y-4",
            // Period selector
            div { class: "flex gap-2",
                for (label, days) in [("7 dias", 7), ("30 dias", 30), ("90 dias", 90)] {
                    {
                        let d = days;
                        let active = *period_days.read() == d;
                        rsx! {
                            button {
                                class: if active {
                                    "px-3 py-1.5 text-sm bg-primary-600 text-white rounded-lg"
                                } else {
                                    "px-3 py-1.5 text-sm bg-secondary-100 text-secondary-700 hover:bg-secondary-200 rounded-lg"
                                },
                                onclick: move |_| period_days.set(d),
                                "{label}"
                            }
                        }
                    }
                }
            }

            match resource.read().as_ref() {
                Some(Ok(report)) => rsx! {
                    // Summary cards
                    div { class: "grid grid-cols-2 gap-4",
                        div { class: "bg-white rounded-xl border border-secondary-100 p-5",
                            p { class: "text-sm text-secondary-500", "Receita Total" }
                            p { class: "text-2xl font-bold text-secondary-900 mt-1", "R$ {report.total_revenue}" }
                        }
                        div { class: "bg-white rounded-xl border border-secondary-100 p-5",
                            p { class: "text-sm text-secondary-500", "Comandas Pagas" }
                            p { class: "text-2xl font-bold text-secondary-900 mt-1", "{report.total_tabs}" }
                        }
                    }

                    // Daily table
                    div { class: "bg-white rounded-xl border border-secondary-100 overflow-hidden",
                        div { class: "px-4 py-3 border-b border-secondary-100",
                            h2 { class: "font-semibold text-secondary-900", "Vendas por dia" }
                        }
                        if report.daily.is_empty() {
                            div { class: "p-8 text-center text-secondary-400 text-sm",
                                "Nenhuma venda registrada neste período."
                            }
                        } else {
                            table { class: "w-full text-sm",
                                thead {
                                    tr { class: "border-b border-secondary-100 text-secondary-500 text-left",
                                        th { class: "px-4 py-3", "Data" }
                                        th { class: "px-4 py-3 text-right", "Comandas" }
                                        th { class: "px-4 py-3 text-right", "Receita" }
                                    }
                                }
                                tbody {
                                    for day in report.daily.iter() {
                                        tr { class: "border-b border-secondary-50 hover:bg-secondary-50",
                                            td { class: "px-4 py-3 font-mono text-secondary-600", "{day.date}" }
                                            td { class: "px-4 py-3 text-right", "{day.tabs_count}" }
                                            td { class: "px-4 py-3 text-right font-medium", "R$ {day.revenue}" }
                                        }
                                    }
                                }
                            }
                        }
                    }
                },
                Some(Err(e)) => rsx! {
                    div { class: "bg-red-50 border border-red-200 rounded-xl p-6 text-red-700 text-sm",
                        "Erro: {e}"
                    }
                },
                None => rsx! { ReportSkeleton {} }
            }
        }
    }
}

// ============================================================================
// Top Items Section
// ============================================================================

#[component]
fn TopItemsSection(
    resource: Resource<Result<Vec<TopItemEntry>, ServerFnError>>,
) -> Element {
    rsx! {
        div { class: "bg-white rounded-xl border border-secondary-100 overflow-hidden",
            div { class: "px-4 py-3 border-b border-secondary-100",
                h2 { class: "font-semibold text-secondary-900", "Itens mais vendidos (últimos 30 dias)" }
            }
            match resource.read().as_ref() {
                Some(Ok(items)) if !items.is_empty() => rsx! {
                    table { class: "w-full text-sm",
                        thead {
                            tr { class: "border-b border-secondary-100 text-secondary-500 text-left",
                                th { class: "px-4 py-3", "#" }
                                th { class: "px-4 py-3", "Item" }
                                th { class: "px-4 py-3 text-right", "Qtd vendida" }
                                th { class: "px-4 py-3 text-right", "Receita" }
                            }
                        }
                        tbody {
                            for (idx, item) in items.iter().enumerate() {
                                tr { class: "border-b border-secondary-50 hover:bg-secondary-50",
                                    td { class: "px-4 py-3 text-secondary-400 font-mono", "{idx + 1}" }
                                    td { class: "px-4 py-3 font-medium", "{item.menu_item_name}" }
                                    td { class: "px-4 py-3 text-right", "{item.total_quantity}" }
                                    td { class: "px-4 py-3 text-right font-medium", "R$ {item.total_revenue}" }
                                }
                            }
                        }
                    }
                },
                Some(Ok(_)) => rsx! {
                    div { class: "p-8 text-center text-secondary-400 text-sm",
                        "Nenhum item vendido nos últimos 30 dias."
                    }
                },
                Some(Err(e)) => rsx! {
                    div { class: "p-6 text-red-700 text-sm", "Erro: {e}" }
                },
                None => rsx! { ReportSkeleton {} }
            }
        }
    }
}

// ============================================================================
// KDS Section
// ============================================================================

#[component]
fn KdsSection(
    resource: Resource<Result<KdsMetrics, ServerFnError>>,
) -> Element {
    rsx! {
        match resource.read().as_ref() {
            Some(Ok(m)) => rsx! {
                div { class: "grid grid-cols-2 gap-4",
                    div { class: "bg-white rounded-xl border border-secondary-100 p-5",
                        p { class: "text-sm text-secondary-500", "Tempo médio de preparo" }
                        p { class: "text-2xl font-bold text-secondary-900 mt-1",
                            { format!("{:.1} min", m.avg_prep_minutes) }
                        }
                        p { class: "text-xs text-secondary-400 mt-1", "Últimos 7 dias" }
                    }
                    div { class: "bg-white rounded-xl border border-secondary-100 p-5",
                        p { class: "text-sm text-secondary-500", "Pedidos no prazo" }
                        p { class: "text-2xl font-bold text-green-600 mt-1",
                            { format!("{}/{}", m.orders_on_time, m.total_orders_last_7d) }
                        }
                        p { class: "text-xs text-secondary-400 mt-1", "SLA: {m.sla_minutes} min" }
                    }
                    div { class: "bg-white rounded-xl border border-secondary-100 p-5",
                        p { class: "text-sm text-secondary-500", "Total de pedidos" }
                        p { class: "text-2xl font-bold text-secondary-900 mt-1", "{m.total_orders_last_7d}" }
                        p { class: "text-xs text-secondary-400 mt-1", "Últimos 7 dias" }
                    }
                    div { class: "bg-white rounded-xl border border-secondary-100 p-5",
                        p { class: "text-sm text-secondary-500", "Taxa de cumprimento" }
                        {
                            let rate = if m.total_orders_last_7d > 0 {
                                (m.orders_on_time as f64 / m.total_orders_last_7d as f64 * 100.0) as i64
                            } else { 0 };
                            rsx! {
                                p { class: "text-2xl font-bold text-secondary-900 mt-1", "{rate}%" }
                            }
                        }
                        p { class: "text-xs text-secondary-400 mt-1", "Pedidos dentro do SLA" }
                    }
                }
            },
            Some(Err(e)) => rsx! {
                div { class: "bg-red-50 border border-red-200 rounded-xl p-6 text-red-700 text-sm", "Erro: {e}" }
            },
            None => rsx! { ReportSkeleton {} }
        }
    }
}

// ============================================================================
// Table Occupancy Section
// ============================================================================

#[component]
fn OccupancySection(
    resource: Resource<Result<Vec<TableOccupancyEntry>, ServerFnError>>,
) -> Element {
    rsx! {
        div { class: "bg-white rounded-xl border border-secondary-100 overflow-hidden",
            div { class: "px-4 py-3 border-b border-secondary-100",
                h2 { class: "font-semibold text-secondary-900", "Ocupação de mesas (últimos 7 dias)" }
            }
            match resource.read().as_ref() {
                Some(Ok(entries)) => rsx! {
                    table { class: "w-full text-sm",
                        thead {
                            tr { class: "border-b border-secondary-100 text-secondary-500 text-left",
                                th { class: "px-4 py-3", "Mesa" }
                                th { class: "px-4 py-3 text-right", "Sessões" }
                                th { class: "px-4 py-3 text-right", "Duração média" }
                            }
                        }
                        tbody {
                            for entry in entries.iter() {
                                tr { class: "border-b border-secondary-50 hover:bg-secondary-50",
                                    td { class: "px-4 py-3 font-medium",
                                        if let Some(ref name) = entry.table_name {
                                            "{name}"
                                        } else {
                                            "Mesa {entry.table_number}"
                                        }
                                    }
                                    td { class: "px-4 py-3 text-right", "{entry.session_count}" }
                                    td { class: "px-4 py-3 text-right",
                                        { format!("{:.0} min", entry.avg_duration_minutes) }
                                    }
                                }
                            }
                        }
                    }
                },
                Some(Err(e)) => rsx! {
                    div { class: "p-6 text-red-700 text-sm", "Erro: {e}" }
                },
                None => rsx! { ReportSkeleton {} }
            }
        }
    }
}

// ============================================================================
// Waiter Section
// ============================================================================

#[component]
fn WaiterSection(
    resource: Resource<Result<Vec<WaiterReportEntry>, ServerFnError>>,
) -> Element {
    rsx! {
        div { class: "bg-white rounded-xl border border-secondary-100 overflow-hidden",
            div { class: "px-4 py-3 border-b border-secondary-100",
                h2 { class: "font-semibold text-secondary-900", "Desempenho por garçom (últimos 30 dias)" }
            }
            match resource.read().as_ref() {
                Some(Ok(entries)) if !entries.is_empty() => rsx! {
                    table { class: "w-full text-sm",
                        thead {
                            tr { class: "border-b border-secondary-100 text-secondary-500 text-left",
                                th { class: "px-4 py-3", "Garçom" }
                                th { class: "px-4 py-3 text-right", "Pedidos" }
                                th { class: "px-4 py-3 text-right", "Receita" }
                            }
                        }
                        tbody {
                            for entry in entries.iter() {
                                tr { class: "border-b border-secondary-50 hover:bg-secondary-50",
                                    td { class: "px-4 py-3 font-medium", "{entry.waiter_name}" }
                                    td { class: "px-4 py-3 text-right", "{entry.orders_count}" }
                                    td { class: "px-4 py-3 text-right font-medium", "R$ {entry.total_revenue}" }
                                }
                            }
                        }
                    }
                },
                Some(Ok(_)) => rsx! {
                    div { class: "p-8 text-center text-secondary-400 text-sm",
                        "Nenhum atendimento registrado nos últimos 30 dias."
                    }
                },
                Some(Err(e)) => rsx! {
                    div { class: "p-6 text-red-700 text-sm", "Erro: {e}" }
                },
                None => rsx! { ReportSkeleton {} }
            }
        }
    }
}

// ============================================================================
// Loading Skeleton
// ============================================================================

#[component]
fn ReportSkeleton() -> Element {
    rsx! {
        div { class: "space-y-3 p-4",
            for _ in 0..4 {
                div { class: "h-12 bg-secondary-100 rounded-lg animate-pulse" }
            }
        }
    }
}
