//! Cashier Page
//!
//! Cash register panel for closing tabs and processing payments.

use dioxus::prelude::*;
use rust_decimal::Decimal;

use crate::server::functions::tables::get_tables;
use crate::shared::models::tab::TabStatus;
use crate::stores::{OrdersProvider, use_auth};

// ============================================================================
// Cashier Page
// ============================================================================

#[component]
pub fn Cashier() -> Element {
    rsx! {
        OrdersProvider {
            CashierInner {}
        }
    }
}

#[component]
fn CashierInner() -> Element {
    let auth = use_auth();
    let mut selected_tab = use_signal(|| None::<String>);
    let mut show_payment_modal = use_signal(|| false);

    let unit_id = auth.user().and_then(|u| u.unit_id.clone());

    // Fetch tables with open tabs
    let mut tables_resource = use_resource(move || {
        let unit = unit_id.clone();
        async move {
            if let Some(uid) = unit {
                get_tables(uid).await
            } else {
                Err(dioxus::prelude::ServerFnError::new(
                    "Unidade nao encontrada",
                ))
            }
        }
    });

    // Filter tables with active sessions (open tabs)
    let open_tabs: Vec<_> = match tables_resource.read().as_ref() {
        Some(Ok(tables)) => tables
            .iter()
            .filter(|t| t.active_session.is_some())
            .cloned()
            .collect(),
        _ => vec![],
    };

    // Separate by status
    let awaiting_payment: Vec<_> = open_tabs
        .iter()
        .filter(|t| {
            t.active_session
                .as_ref()
                .map(|s| s.tab_status == TabStatus::AwaitingPayment)
                .unwrap_or(false)
        })
        .collect();

    let open_consuming: Vec<_> = open_tabs
        .iter()
        .filter(|t| {
            t.active_session
                .as_ref()
                .map(|s| s.tab_status == TabStatus::Open)
                .unwrap_or(false)
        })
        .collect();

    rsx! {
        div { class: "min-h-screen bg-secondary-50",
            // Header
            header { class: "bg-white border-b border-secondary-200 sticky top-0 z-10",
                div { class: "container mx-auto px-4 py-4",
                    div { class: "flex items-center justify-between",
                        div {
                            h1 { class: "text-2xl font-bold text-secondary-900", "Caixa" }
                            p { class: "text-sm text-secondary-500", "Fechamento de comandas e pagamentos" }
                        }
                        div { class: "flex items-center gap-4",
                            // Summary badges
                            div { class: "flex gap-3",
                                div { class: "px-4 py-2 bg-yellow-100 text-yellow-800 rounded-lg",
                                    span { class: "font-bold", "{awaiting_payment.len()}" }
                                    span { class: "text-sm ml-1", "aguardando" }
                                }
                                div { class: "px-4 py-2 bg-green-100 text-green-800 rounded-lg",
                                    span { class: "font-bold", "{open_consuming.len()}" }
                                    span { class: "text-sm ml-1", "consumindo" }
                                }
                            }
                            button {
                                class: "p-2 text-secondary-600 hover:text-secondary-900 hover:bg-secondary-100 rounded-lg",
                                onclick: move |_| tables_resource.restart(),
                                svg { class: "w-5 h-5", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                    path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15" }
                                }
                            }
                        }
                    }
                }
            }

            div { class: "container mx-auto px-4 py-6",
                // Awaiting Payment Section
                if !awaiting_payment.is_empty() {
                    section { class: "mb-8",
                        h2 { class: "text-lg font-semibold text-secondary-900 mb-4 flex items-center gap-2",
                            div { class: "w-3 h-3 bg-yellow-500 rounded-full animate-pulse" }
                            "Aguardando Pagamento"
                        }
                        div { class: "grid sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4 gap-4",
                            for table in awaiting_payment {
                                if let Some(session) = table.active_session.clone() {
                                    TabCard {
                                        key: "{table.id}",
                                        table_name: table.name.clone().unwrap_or_else(|| format!("Mesa {}", table.number)),
                                        table_number: table.number,
                                        session: session,
                                        is_priority: true,
                                        on_select: move |tab_id: String| {
                                            selected_tab.set(Some(tab_id));
                                            show_payment_modal.set(true);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                // Open Tabs Section
                if !open_consuming.is_empty() {
                    section {
                        h2 { class: "text-lg font-semibold text-secondary-900 mb-4 flex items-center gap-2",
                            div { class: "w-3 h-3 bg-green-500 rounded-full" }
                            "Comandas Abertas"
                        }
                        div { class: "grid sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4 gap-4",
                            for table in open_consuming {
                                if let Some(session) = table.active_session.clone() {
                                    TabCard {
                                        key: "{table.id}",
                                        table_name: table.name.clone().unwrap_or_else(|| format!("Mesa {}", table.number)),
                                        table_number: table.number,
                                        session: session,
                                        is_priority: false,
                                        on_select: move |tab_id: String| {
                                            selected_tab.set(Some(tab_id));
                                            show_payment_modal.set(true);
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                // Empty state
                if open_tabs.is_empty() {
                    div { class: "flex flex-col items-center justify-center py-20",
                        div { class: "w-20 h-20 bg-secondary-100 rounded-full flex items-center justify-center mb-6",
                            svg { class: "w-10 h-10 text-secondary-400", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M17 9V7a2 2 0 00-2-2H5a2 2 0 00-2 2v6a2 2 0 002 2h2m2 4h10a2 2 0 002-2v-6a2 2 0 00-2-2H9a2 2 0 00-2 2v6a2 2 0 002 2zm7-5a2 2 0 11-4 0 2 2 0 014 0z" }
                            }
                        }
                        h3 { class: "text-xl font-semibold text-secondary-900 mb-2", "Nenhuma comanda aberta" }
                        p { class: "text-secondary-500", "Comandas abertas aparecerão aqui para fechamento" }
                    }
                }

                // Loading state
                match tables_resource.read().as_ref() {
                    None => rsx! {
                        div { class: "grid sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4 gap-4",
                            for _ in 0..4 {
                                div { class: "h-40 bg-white rounded-xl animate-pulse" }
                            }
                        }
                    },
                    Some(Err(e)) => rsx! {
                        div { class: "bg-red-50 border border-red-200 rounded-xl p-6 text-center",
                            p { class: "text-red-600", "Erro ao carregar comandas: {e}" }
                            button {
                                class: "mt-4 px-4 py-2 bg-red-600 text-white rounded-lg hover:bg-red-700",
                                onclick: move |_| tables_resource.restart(),
                                "Tentar novamente"
                            }
                        }
                    },
                    _ => rsx! {}
                }
            }

            // Payment Modal
            if *show_payment_modal.read() {
                if let Some(tab_id) = selected_tab.read().clone() {
                    PaymentModal {
                        tab_id: tab_id,
                        on_close: move |_| {
                            show_payment_modal.set(false);
                            selected_tab.set(None);
                        },
                        on_success: move |_| {
                            show_payment_modal.set(false);
                            selected_tab.set(None);
                            tables_resource.restart();
                        }
                    }
                }
            }
        }
    }
}

// ============================================================================
// Tab Card Component
// ============================================================================

#[component]
fn TabCard(
    table_name: String,
    table_number: i32,
    session: crate::shared::models::table::TableSessionSummary,
    is_priority: bool,
    on_select: EventHandler<String>,
) -> Element {
    let border_color = if is_priority {
        "border-yellow-400 bg-yellow-50"
    } else {
        "border-secondary-200 bg-white"
    };

    let status_badge = if is_priority {
        rsx! {
            span { class: "px-2 py-1 bg-yellow-100 text-yellow-800 text-xs font-medium rounded-full",
                "Aguardando pagamento"
            }
        }
    } else {
        rsx! {
            span { class: "px-2 py-1 bg-green-100 text-green-800 text-xs font-medium rounded-full",
                "Consumindo"
            }
        }
    };

    // Calculate elapsed time
    let elapsed = calculate_elapsed(&session.started_at);

    // Clone tab_id for use in multiple closures
    let tab_id_for_card = session.tab_id.clone();
    let tab_id_for_button = session.tab_id.clone();

    rsx! {
        div {
            class: "rounded-xl border-2 {border_color} overflow-hidden hover:shadow-lg transition-shadow cursor-pointer",
            onclick: move |_| on_select.call(tab_id_for_card.clone()),

            // Header
            div { class: "px-4 py-3 border-b border-secondary-100",
                div { class: "flex items-center justify-between",
                    div { class: "flex items-center gap-2",
                        span { class: "text-lg font-bold text-secondary-900", "{table_name}" }
                    }
                    {status_badge}
                }
            }

            // Content
            div { class: "p-4",
                // Customer info
                if let Some(ref name) = session.customer_name {
                    div { class: "flex items-center gap-2 text-sm text-secondary-600 mb-3",
                        svg { class: "w-4 h-4", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                            path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M16 7a4 4 0 11-8 0 4 4 0 018 0zM12 14a7 7 0 00-7 7h14a7 7 0 00-7-7z" }
                        }
                        span { "{name}" }
                        span { class: "text-secondary-400", "({session.customer_count} pessoas)" }
                    }
                }

                // Time
                div { class: "flex items-center gap-2 text-sm text-secondary-500 mb-4",
                    svg { class: "w-4 h-4", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                        path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M12 8v4l3 3m6-3a9 9 0 11-18 0 9 9 0 0118 0z" }
                    }
                    span { "{elapsed}" }
                }

                // Orders info
                if session.pending_orders > 0 {
                    div { class: "flex items-center gap-2 text-sm text-orange-600 mb-4",
                        svg { class: "w-4 h-4", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                            path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M12 8v4m0 4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z" }
                        }
                        span { "{session.pending_orders} pedidos pendentes" }
                    }
                }

                // Total
                div { class: "flex items-center justify-between pt-3 border-t border-secondary-100",
                    span { class: "text-sm text-secondary-500", "Total" }
                    span { class: "text-xl font-bold text-secondary-900", "R$ {session.total_amount:.2}" }
                }
            }

            // Action button
            div { class: "px-4 py-3 bg-secondary-50",
                button {
                    class: if is_priority { "w-full py-2 bg-yellow-500 hover:bg-yellow-600 text-white font-medium rounded-lg transition-colors" } else { "w-full py-2 bg-primary-600 hover:bg-primary-700 text-white font-medium rounded-lg transition-colors" },
                    onclick: move |e| {
                        e.stop_propagation();
                        on_select.call(tab_id_for_button.clone());
                    },
                    if is_priority { "Receber Pagamento" } else { "Ver Detalhes" }
                }
            }
        }
    }
}

// ============================================================================
// Payment Modal
// ============================================================================

#[component]
fn PaymentModal(
    tab_id: String,
    on_close: EventHandler<()>,
    on_success: EventHandler<()>,
) -> Element {
    let payment_method = use_signal(|| "pix".to_string());
    let mut is_processing = use_signal(|| false);

    // Fetch tab details
    let tab_resource = use_resource(move || {
        let tid = tab_id.clone();
        async move {
            // For now, we'll use a placeholder. In production, fetch tab details.
            Ok::<_, dioxus::prelude::ServerFnError>(TabDetails {
                id: tid,
                table_name: "Mesa".to_string(),
                subtotal: Decimal::new(15000, 2),   // R$ 150.00
                service_fee: Decimal::new(1500, 2), // R$ 15.00
                total: Decimal::new(16500, 2),      // R$ 165.00
                items: vec![
                    TabItem {
                        name: "Picanha 400g".to_string(),
                        quantity: 2,
                        total: Decimal::new(11800, 2),
                    },
                    TabItem {
                        name: "Refrigerante".to_string(),
                        quantity: 4,
                        total: Decimal::new(3200, 2),
                    },
                ],
            })
        }
    });

    let handle_payment = move |_| {
        let _method = payment_method.read().clone();
        let success = on_success.clone();

        spawn(async move {
            is_processing.set(true);

            // Simulate payment processing
            #[cfg(target_arch = "wasm32")]
            {
                gloo_timers::future::TimeoutFuture::new(1500).await;
            }

            // In production: call close_tab server function

            is_processing.set(false);
            success.call(());
        });
    };

    rsx! {
        // Backdrop
        div {
            class: "fixed inset-0 z-50 flex items-center justify-center p-4 bg-black/50",
            onclick: move |_| on_close.call(()),

            // Modal
            div {
                class: "bg-white rounded-2xl shadow-2xl w-full max-w-lg max-h-[90vh] overflow-hidden",
                onclick: move |e| e.stop_propagation(),

                // Header
                div { class: "flex items-center justify-between px-6 py-4 border-b border-secondary-100",
                    h2 { class: "text-xl font-bold text-secondary-900", "Fechar Comanda" }
                    button {
                        class: "p-2 text-secondary-400 hover:text-secondary-600 rounded-lg hover:bg-secondary-100",
                        onclick: move |_| on_close.call(()),
                        svg { class: "w-5 h-5", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                            path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M6 18L18 6M6 6l12 12" }
                        }
                    }
                }

                // Content
                div { class: "p-6 overflow-y-auto max-h-96",
                    match tab_resource.read().as_ref() {
                        Some(Ok(tab)) => rsx! {
                            // Items list
                            div { class: "mb-6",
                                h3 { class: "text-sm font-medium text-secondary-500 mb-3", "Itens consumidos" }
                                div { class: "space-y-2",
                                    for item in &tab.items {
                                        div { class: "flex justify-between text-sm",
                                            span { class: "text-secondary-700", "{item.quantity}x {item.name}" }
                                            span { class: "text-secondary-900 font-medium", "R$ {item.total:.2}" }
                                        }
                                    }
                                }
                            }

                            // Totals
                            div { class: "border-t border-secondary-100 pt-4 space-y-2",
                                div { class: "flex justify-between text-sm",
                                    span { class: "text-secondary-500", "Subtotal" }
                                    span { class: "text-secondary-700", "R$ {tab.subtotal:.2}" }
                                }
                                div { class: "flex justify-between text-sm",
                                    span { class: "text-secondary-500", "Taxa de serviço (10%)" }
                                    span { class: "text-secondary-700", "R$ {tab.service_fee:.2}" }
                                }
                                div { class: "flex justify-between text-lg font-bold pt-2 border-t border-secondary-100",
                                    span { class: "text-secondary-900", "Total" }
                                    span { class: "text-primary-600", "R$ {tab.total:.2}" }
                                }
                            }

                            // Payment method
                            div { class: "mt-6",
                                h3 { class: "text-sm font-medium text-secondary-500 mb-3", "Forma de pagamento" }
                                div { class: "grid grid-cols-2 gap-3",
                                    PaymentMethodButton { method: "pix", label: "PIX", icon: "💠", selected: payment_method }
                                    PaymentMethodButton { method: "credit", label: "Crédito", icon: "💳", selected: payment_method }
                                    PaymentMethodButton { method: "debit", label: "Débito", icon: "💳", selected: payment_method }
                                    PaymentMethodButton { method: "cash", label: "Dinheiro", icon: "💵", selected: payment_method }
                                }
                            }
                        },
                        Some(Err(e)) => rsx! {
                            div { class: "text-center py-8 text-red-600",
                                "Erro ao carregar comanda: {e}"
                            }
                        },
                        None => rsx! {
                            div { class: "space-y-4",
                                div { class: "h-4 bg-secondary-100 rounded animate-pulse" }
                                div { class: "h-4 bg-secondary-100 rounded animate-pulse w-3/4" }
                                div { class: "h-4 bg-secondary-100 rounded animate-pulse w-1/2" }
                            }
                        }
                    }
                }

                // Footer
                div { class: "px-6 py-4 border-t border-secondary-100 bg-secondary-50",
                    div { class: "flex gap-3",
                        button {
                            class: "flex-1 py-3 border border-secondary-300 text-secondary-700 font-medium rounded-xl hover:bg-secondary-100 transition-colors",
                            onclick: move |_| on_close.call(()),
                            "Cancelar"
                        }
                        button {
                            class: "flex-1 py-3 bg-green-600 text-white font-medium rounded-xl hover:bg-green-700 transition-colors disabled:opacity-50 disabled:cursor-not-allowed",
                            disabled: *is_processing.read(),
                            onclick: handle_payment,
                            if *is_processing.read() {
                                "Processando..."
                            } else {
                                "Confirmar Pagamento"
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn PaymentMethodButton(
    method: &'static str,
    label: &'static str,
    icon: &'static str,
    selected: Signal<String>,
) -> Element {
    let is_selected = *selected.read() == method;
    let border_class = if is_selected {
        "border-primary-500 bg-primary-50"
    } else {
        "border-secondary-200 bg-white hover:border-secondary-300"
    };

    rsx! {
        button {
            class: "flex items-center gap-2 p-3 border-2 rounded-xl transition-colors {border_class}",
            onclick: move |_| selected.set(method.to_string()),
            span { class: "text-lg", "{icon}" }
            span { class: "font-medium text-secondary-900", "{label}" }
        }
    }
}

// ============================================================================
// Helper Types
// ============================================================================

#[derive(Debug, Clone)]
struct TabDetails {
    id: String,
    table_name: String,
    subtotal: Decimal,
    service_fee: Decimal,
    total: Decimal,
    items: Vec<TabItem>,
}

#[derive(Debug, Clone)]
struct TabItem {
    name: String,
    quantity: i32,
    total: Decimal,
}

fn calculate_elapsed(started_at: &str) -> String {
    use chrono::{DateTime, Utc};

    if let Ok(started) = DateTime::parse_from_rfc3339(started_at) {
        let now = Utc::now();
        let duration = now.signed_duration_since(started.with_timezone(&Utc));
        let hours = duration.num_hours();
        let minutes = duration.num_minutes() % 60;

        if hours > 0 {
            format!("{}h {}min", hours, minutes)
        } else {
            format!("{}min", minutes)
        }
    } else {
        "—".to_string()
    }
}
