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
use crate::server::functions::tables::{get_tables, get_tables_summary, open_table_session};
use crate::shared::models::table::{OpenSessionRequest, TableResponse, TableStatus};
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
    let token = auth.token();

    // State
    let mut filter = use_signal(|| None::<TableStatus>);
    let mut compact_view = use_signal(|| false);
    let mut selected_table = use_signal(|| None::<TableResponse>);
    let mut is_opening = use_signal(|| false);

    let unit_id_for_tables = unit_id.clone();
    let token_for_tables = token.clone();
    let mut tables_future = use_resource(move || {
        let unit = unit_id_for_tables.clone();
        let tkn = token_for_tables.clone();
        async move {
            if let (Some(uid), Some(t)) = (unit, tkn) {
                get_tables(t, uid).await
            } else {
                Err(dioxus::prelude::ServerFnError::new(
                    "Unidade não encontrada ou não autenticado",
                ))
            }
        }
    });

    let unit_id_for_summary = unit_id.clone();
    let token_for_summary = token.clone();
    let mut summary_future = use_resource(move || {
        let unit = unit_id_for_summary.clone();
        let tkn = token_for_summary.clone();
        async move {
            if let (Some(uid), Some(t)) = (unit, tkn) {
                get_tables_summary(t, uid).await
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
                // Navigate to table's tab/orders
                if let Some(ref session) = table.active_session {
                    navigator.push(Route::NewOrder {
                        tab_id: session.tab_id.clone(),
                    });
                }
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

            // Open Session Modal
            if let Some(table) = selected_table.read().clone() {
                OpenSessionModal {
                    table: table.clone(),
                    is_loading: *is_opening.read(),
                    on_close: move |_| selected_table.set(None),
                    on_confirm: move |(customer_name, customer_count): (String, i32)| {
                        let table_id = table.id.clone();
                        let tkn = auth.token();
                        spawn(async move {
                            is_opening.set(true);
                            if let Some(token) = tkn {
                                let request = OpenSessionRequest {
                                    customer_name: if customer_name.is_empty() { None } else { Some(customer_name) },
                                    customer_count,
                                };
                                match open_table_session(token, table_id, request).await {
                                    Ok(_) => {
                                        toast.success("Mesa aberta com sucesso!");
                                        selected_table.set(None);
                                        tables_future.restart();
                                    }
                                    Err(e) => {
                                        toast.error(format!("Erro ao abrir mesa: {}", e));
                                    }
                                }
                            }
                            is_opening.set(false);
                        });
                    },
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
