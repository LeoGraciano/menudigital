//! Tables Page
//!
//! Waiter panel for table management.
//!
//! Access Control:
//! - TenantAdmin, TenantStaff, Manager: Full access
//! - Employee with "waiter" or "reception" persona: Full access
//! - Other employees: No access (redirected to dashboard)

use crate::components::tables::{TableFilter, TableMap, ViewToggle};
use crate::components::ui::{Skeleton, use_toast};
use crate::hooks::use_auth_guard_with_personas;
use crate::router::Route;
use api::functions::tables::{get_tables, get_tables_summary, open_table_session, transfer_table_session};
use api::shared::models::table::{OpenSessionRequest, TableResponse, TableStatus};
use crate::stores::use_auth;
use dioxus::prelude::*;

#[component]
pub fn Tables() -> Element {
    // Require waiter or reception persona, or admin/manager role
    use_auth_guard_with_personas(&["waiter", "reception"]);

    // Get auth context
    let auth = use_auth();
    let mut toast = use_toast();
    let unit_id = auth.user().and_then(|u| u.unit_id.clone());

    // State
    let mut filter = use_signal(|| None::<TableStatus>);
    let mut compact_view = use_signal(|| false);
    let mut selected_table = use_signal(|| None::<TableResponse>);
    let mut is_opening = use_signal(|| false);
    // Transfer state
    let mut transfer_source = use_signal(|| None::<TableResponse>);
    let mut transfer_target_id = use_signal(String::new);
    let mut is_transferring = use_signal(|| false);

    let unit_id_for_tables = unit_id.clone();
    let mut tables_future = use_resource(move || {
        let unit = unit_id_for_tables.clone();
        async move {
            if let Some(uid) = unit {
                get_tables(uid).await
            } else {
                Err(dioxus::prelude::ServerFnError::new(
                    "Unidade não encontrada ou não autenticado",
                ))
            }
        }
    });

    let unit_id_for_summary = unit_id.clone();
    let mut summary_future = use_resource(move || {
        let unit = unit_id_for_summary.clone();
        async move {
            if let Some(uid) = unit {
                get_tables_summary(uid).await
            } else {
                Err(dioxus::prelude::ServerFnError::new(
                    "Unidade não encontrada ou não autenticado",
                ))
            }
        }
    });

    let navigator = use_navigator();

    // Handle table click
    let handle_table_click = move |table: TableResponse| {
        match table.status {
            TableStatus::Available => {
                // Open session modal
                selected_table.set(Some(table));
            }
            TableStatus::Occupied => {
                // Show action modal (go to orders OR transfer)
                selected_table.set(Some(table));
            }
            TableStatus::Reserved => {
                // Show reservation info or convert to session
                selected_table.set(Some(table));
            }
            TableStatus::Inactive => {
                // Do nothing
            }
        }
    };

    rsx! {
        div { class: "space-y-6",
            // Header
            div { class: "flex flex-col sm:flex-row sm:items-center sm:justify-between gap-4",
                div {
                    h1 { class: "text-2xl font-bold text-gray-900", "Mesas" }
                    p { class: "text-gray-500", "Gerencie as mesas do estabelecimento" }
                }

                // View controls
                div { class: "flex items-center gap-4",
                    ViewToggle {
                        compact: *compact_view.read(),
                        on_toggle: move |val| compact_view.set(val),
                    }

                    // Refresh button
                    button {
                        class: "p-2 bg-gray-100 rounded-lg hover:bg-gray-200 transition-colors",
                        onclick: move |_| {
                            tables_future.restart();
                            summary_future.restart();
                        },
                        svg { class: "w-5 h-5 text-gray-600", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                            path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15" }
                        }
                    }
                }
            }

            // Filters
            div { class: "bg-white rounded-xl shadow-sm p-4",
                TableFilter {
                    current_filter: *filter.read(),
                    on_filter_change: move |val| filter.set(val),
                }
            }

            // Content
            match (&*tables_future.read(), &*summary_future.read()) {
                (Some(Ok(tables)), Some(Ok(summary))) => rsx! {
                    TableMap {
                        tables: tables.clone(),
                        summary: Some(summary.clone()),
                        filter: *filter.read(),
                        compact_view: *compact_view.read(),
                        on_table_click: handle_table_click,
                    }
                },
                (Some(Err(e)), _) | (_, Some(Err(e))) => rsx! {
                    div { class: "bg-red-50 border border-red-200 rounded-xl p-6 text-center",
                        svg { class: "w-12 h-12 mx-auto text-red-400 mb-4", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                            path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M12 9v2m0 4h.01m-6.938 4h13.856c1.54 0 2.502-1.667 1.732-3L13.732 4c-.77-1.333-2.694-1.333-3.464 0L3.34 16c-.77 1.333.192 3 1.732 3z" }
                        }
                        p { class: "text-red-600 font-medium", "Erro ao carregar mesas" }
                        p { class: "text-red-500 text-sm mt-1", "{e}" }
                        button {
                            class: "mt-4 px-4 py-2 bg-red-600 text-white rounded-lg hover:bg-red-700",
                            onclick: move |_| {
                                tables_future.restart();
                                summary_future.restart();
                            },
                            "Tentar novamente"
                        }
                    }
                },
                _ => rsx! {
                    TablesLoading {}
                },
            }

            // Occupied table action modal
            if selected_table.read().as_ref().map(|t| t.status == TableStatus::Occupied).unwrap_or(false) {
                if let Some(table) = selected_table.read().clone() {
                    {
                        let tab_id = table.active_session.as_ref().map(|s| s.tab_id.clone()).unwrap_or_default();
                        let table_num = table.number;
                        rsx! {
                            div { class: "fixed inset-0 bg-black/50 flex items-center justify-center z-50",
                                div { class: "bg-white rounded-xl shadow-xl w-full max-w-sm mx-4 p-6",
                                    h2 { class: "text-lg font-semibold text-secondary-900 mb-4",
                                        "Mesa {table_num} — Ocupada"
                                    }
                                    div { class: "space-y-3",
                                        button {
                                            class: "w-full py-3 px-4 bg-primary-600 text-white rounded-lg hover:bg-primary-700 text-left flex items-center gap-3",
                                            onclick: move |_| {
                                                selected_table.set(None);
                                                navigator.push(Route::NewOrder { tab_id: tab_id.clone() });
                                            },
                                            span { "Ver Pedidos / Adicionar Item" }
                                        }
                                        button {
                                            class: "w-full py-3 px-4 bg-secondary-100 text-secondary-700 rounded-lg hover:bg-secondary-200 text-left",
                                            onclick: move |_| {
                                                transfer_source.set(Some(table.clone()));
                                                selected_table.set(None);
                                            },
                                            "Transferir para outra mesa"
                                        }
                                    }
                                    button {
                                        class: "w-full mt-4 py-2 text-secondary-500 hover:text-secondary-700 text-sm",
                                        onclick: move |_| selected_table.set(None),
                                        "Cancelar"
                                    }
                                }
                            }
                        }
                    }
                }
            }

            // Open session modal for Available/Reserved tables
            if selected_table.read().as_ref().map(|t| t.status != TableStatus::Occupied).unwrap_or(false) {
                if let Some(table) = selected_table.read().clone() {
                    OpenSessionModal {
                        table: table.clone(),
                        is_loading: *is_opening.read(),
                        on_close: move |_| selected_table.set(None),
                        on_confirm: move |(customer_name, customer_count): (String, i32)| {
                            let table_id = table.id.clone();
                            spawn(async move {
                                is_opening.set(true);
                                let request = OpenSessionRequest {
                                    customer_name: if customer_name.is_empty() { None } else { Some(customer_name) },
                                    customer_count,
                                };
                                match open_table_session(table_id, request).await {
                                    Ok(_) => {
                                        toast.success("Mesa aberta com sucesso!");
                                        selected_table.set(None);
                                        tables_future.restart();
                                    }
                                    Err(e) => {
                                        toast.error(format!("Erro ao abrir mesa: {}", e));
                                    }
                                }
                                is_opening.set(false);
                            });
                        },
                    }
                }
            }

            // Transfer modal
            if let Some(src_table) = transfer_source.read().clone() {
                {
                    let session_id = src_table.active_session.as_ref().map(|s| s.session_id.clone()).unwrap_or_default();
                    let src_num = src_table.number;
                    // Get available tables for transfer (those different from source)
                    let available_tables: Vec<String> = match tables_future.read().as_ref() {
                        Some(Ok(tables)) => tables.iter()
                            .filter(|t| t.id != src_table.id && t.status == TableStatus::Available)
                            .map(|t| format!("{}|{}", t.id, t.number))
                            .collect(),
                        _ => vec![],
                    };
                    rsx! {
                        div { class: "fixed inset-0 bg-black/50 flex items-center justify-center z-50",
                            div { class: "bg-white rounded-xl shadow-xl w-full max-w-sm mx-4 p-6",
                                h2 { class: "text-lg font-semibold text-secondary-900 mb-1",
                                    "Transferir Mesa {src_num}"
                                }
                                p { class: "text-sm text-secondary-500 mb-4", "Escolha a mesa de destino (apenas mesas livres)" }
                                if available_tables.is_empty() {
                                    p { class: "text-secondary-400 text-sm text-center py-4", "Nenhuma mesa disponível para transferência." }
                                } else {
                                    select {
                                        class: "w-full border border-secondary-200 rounded-lg px-3 py-2 text-sm mb-4",
                                        onchange: move |e| transfer_target_id.set(e.value()),
                                        option { value: "", "Selecione a mesa destino" }
                                        for entry in available_tables.iter() {
                                            {
                                                let parts: Vec<&str> = entry.split('|').collect();
                                                let id = parts[0].to_string();
                                                let num = parts[1].to_string();
                                                rsx! {
                                                    option { value: "{id}", "Mesa {num}" }
                                                }
                                            }
                                        }
                                    }
                                }
                                div { class: "flex gap-3",
                                    button {
                                        class: "flex-1 py-2 text-secondary-700 bg-secondary-100 rounded-lg hover:bg-secondary-200",
                                        onclick: move |_| {
                                            transfer_source.set(None);
                                            transfer_target_id.set(String::new());
                                        },
                                        "Cancelar"
                                    }
                                    button {
                                        class: "flex-1 py-2 bg-primary-600 text-white rounded-lg hover:bg-primary-700 disabled:opacity-50",
                                        disabled: transfer_target_id.read().is_empty() || *is_transferring.read(),
                                        onclick: move |_| {
                                            let sid = session_id.clone();
                                            let tid = transfer_target_id.read().clone();
                                            if tid.is_empty() { return; }
                                            is_transferring.set(true);
                                            spawn(async move {
                                                match transfer_table_session(sid, tid, None).await {
                                                    Ok(_) => {
                                                        toast.success("Mesa transferida com sucesso!");
                                                        transfer_source.set(None);
                                                        transfer_target_id.set(String::new());
                                                        tables_future.restart();
                                                    }
                                                    Err(e) => {
                                                        toast.error(format!("Erro ao transferir: {}", e));
                                                    }
                                                }
                                                is_transferring.set(false);
                                            });
                                        },
                                        if *is_transferring.read() { "Transferindo..." } else { "Transferir" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn TablesLoading() -> Element {
    rsx! {
        div { class: "space-y-4",
            // Summary skeleton
            div { class: "bg-white rounded-xl shadow-sm p-4",
                div { class: "grid grid-cols-2 sm:grid-cols-4 lg:grid-cols-7 gap-4",
                    for _ in 0..7 {
                        div { class: "text-center",
                            Skeleton { class: "h-4 w-16 mx-auto mb-2".to_string() }
                            Skeleton { class: "h-8 w-12 mx-auto".to_string() }
                        }
                    }
                }
            }

            // Tables grid skeleton
            div { class: "grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4 gap-4",
                for _ in 0..8 {
                    div { class: "p-4 rounded-xl border-2 border-gray-200 bg-white",
                        Skeleton { class: "h-6 w-24 mb-3".to_string() }
                        Skeleton { class: "h-4 w-32 mb-2".to_string() }
                        Skeleton { class: "h-20 w-full".to_string() }
                    }
                }
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
struct OpenSessionModalProps {
    table: TableResponse,
    #[props(default = false)]
    is_loading: bool,
    on_close: EventHandler<()>,
    on_confirm: EventHandler<(String, i32)>, // (customer_name, customer_count)
}

#[component]
fn OpenSessionModal(props: OpenSessionModalProps) -> Element {
    let mut customer_name = use_signal(String::new);
    let mut customer_count = use_signal(|| 1i32);

    let table_display = if let Some(ref name) = props.table.name {
        format!("{} (Mesa {})", name, props.table.number)
    } else {
        format!("Mesa {}", props.table.number)
    };

    rsx! {
        // Backdrop
        div {
            class: "fixed inset-0 bg-black/50 z-40",
            onclick: move |_| props.on_close.call(()),
        }

        // Modal
        div { class: "fixed inset-0 z-50 flex items-center justify-center p-4",
            div {
                class: "bg-white rounded-2xl shadow-xl max-w-md w-full",
                onclick: move |e| e.stop_propagation(),

                // Header
                div { class: "p-6 border-b border-gray-100",
                    div { class: "flex items-center justify-between",
                        h2 { class: "text-xl font-bold text-gray-900",
                            "Abrir Mesa"
                        }
                        button {
                            class: "p-2 text-gray-400 hover:text-gray-600 rounded-lg hover:bg-gray-100",
                            onclick: move |_| props.on_close.call(()),
                            svg { class: "w-5 h-5", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M6 18L18 6M6 6l12 12" }
                            }
                        }
                    }
                    p { class: "text-gray-500 mt-1", "{table_display}" }
                }

                // Form
                div { class: "p-6 space-y-4",
                    // Customer name (optional)
                    div {
                        label { class: "block text-sm font-medium text-gray-700 mb-1",
                            "Nome do cliente (opcional)"
                        }
                        input {
                            class: "w-full px-4 py-3 border border-gray-300 rounded-lg focus:ring-2 focus:ring-blue-500 focus:border-blue-500",
                            r#type: "text",
                            placeholder: "Ex: João Silva",
                            value: "{customer_name}",
                            oninput: move |e| customer_name.set(e.value()),
                        }
                    }

                    // Customer count
                    div {
                        label { class: "block text-sm font-medium text-gray-700 mb-1",
                            "Número de pessoas"
                        }
                        div { class: "flex items-center gap-4",
                            button {
                                class: "w-12 h-12 bg-gray-100 rounded-lg text-xl font-bold text-gray-700 hover:bg-gray-200 disabled:opacity-50",
                                disabled: *customer_count.read() <= 1,
                                onclick: move |_| {
                                    let current = *customer_count.read();
                                    if current > 1 {
                                        customer_count.set(current - 1);
                                    }
                                },
                                "-"
                            }
                            span { class: "text-2xl font-bold text-gray-800 w-12 text-center",
                                "{customer_count}"
                            }
                            button {
                                class: "w-12 h-12 bg-gray-100 rounded-lg text-xl font-bold text-gray-700 hover:bg-gray-200 disabled:opacity-50",
                                disabled: *customer_count.read() >= props.table.capacity,
                                onclick: move |_| {
                                    let current = *customer_count.read();
                                    if current < props.table.capacity {
                                        customer_count.set(current + 1);
                                    }
                                },
                                "+"
                            }
                        }
                        p { class: "text-sm text-gray-500 mt-1",
                            "Capacidade máxima: {props.table.capacity}"
                        }
                    }
                }

                // Actions
                div { class: "p-6 border-t border-gray-100 flex gap-3",
                    button {
                        class: "flex-1 px-4 py-3 bg-gray-100 text-gray-700 rounded-lg font-medium hover:bg-gray-200 disabled:opacity-50",
                        disabled: props.is_loading,
                        onclick: move |_| props.on_close.call(()),
                        "Cancelar"
                    }
                    button {
                        class: "flex-1 px-4 py-3 bg-blue-600 text-white rounded-lg font-medium hover:bg-blue-700 disabled:opacity-50",
                        disabled: props.is_loading,
                        onclick: move |_| {
                            let name = customer_name.read().clone();
                            let count = *customer_count.read();
                            props.on_confirm.call((name, count));
                        },
                        if props.is_loading {
                            "Abrindo..."
                        } else {
                            "Abrir Mesa"
                        }
                    }
                }
            }
        }
    }
}
