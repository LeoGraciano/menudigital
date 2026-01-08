//! Cashier Page
//!
//! Cash register panel for closing tabs and processing payments.
//! Supports two modes:
//! - Confirmation Mode: Just confirm external payment was made
//! - Full Mode: Process payments internally (future)

use dioxus::prelude::*;

use crate::server::functions::cashier::{
    confirm_external_payment, get_cashier_tab_details, get_cashier_tabs, reopen_tab,
    request_payment,
};
use crate::shared::models::cashier::{
    CashierMode, CashierTabResponse, ConfirmExternalPaymentRequest, PaymentMethodHint,
};
use crate::shared::models::tab::TabStatus;
use crate::stores::use_auth;

// ============================================================================
// Cashier Page
// ============================================================================

#[component]
pub fn Cashier() -> Element {
    let auth = use_auth();
    let mut selected_tab = use_signal(|| None::<String>);
    let mut show_confirmation_modal = use_signal(|| false);
    let mut active_filter = use_signal(|| "awaiting_payment".to_string());

    let unit_id = auth.user().and_then(|u| u.unit_id.clone());

    // Fetch tabs using new cashier server function
    let mut tabs_resource = use_resource(move || {
        let unit = unit_id.clone();
        let filter = active_filter.read().clone();
        async move {
            if let Some(uid) = unit {
                let filter_opt = if filter == "all" {
                    None
                } else {
                    Some(filter)
                };
                get_cashier_tabs(uid, filter_opt).await
            } else {
                Err(dioxus::prelude::ServerFnError::new(
                    "Unidade não encontrada",
                ))
            }
        }
    });

    // Get data from resource
    let (tabs, cashier_mode, awaiting_count, open_count, paid_count) =
        match tabs_resource.read().as_ref() {
            Some(Ok(response)) => (
                response.tabs.clone(),
                response.cashier_mode,
                response.awaiting_payment_count,
                response.open_count,
                response.paid_today_count,
            ),
            _ => (vec![], CashierMode::Confirmation, 0, 0, 0),
        };

    // Filter tabs based on active filter
    let filtered_tabs: Vec<CashierTabResponse> = tabs
        .iter()
        .filter(|t| match active_filter.read().as_str() {
            "awaiting_payment" => t.status == TabStatus::AwaitingPayment,
            "open" => t.status == TabStatus::Open,
            "paid" => t.status == TabStatus::Paid,
            _ => true,
        })
        .cloned()
        .collect();

    let has_tabs = !filtered_tabs.is_empty();
    let is_loaded = tabs_resource.read().is_some();

    rsx! {
        div { class: "min-h-screen bg-secondary-50",
            // Header
            header { class: "bg-white border-b border-secondary-200 sticky top-0 z-10",
                div { class: "container mx-auto px-4 py-4",
                    div { class: "flex items-center justify-between",
                        div {
                            h1 { class: "text-2xl font-bold text-secondary-900", "Caixa" }
                            p { class: "text-sm text-secondary-500",
                                if cashier_mode == CashierMode::Confirmation {
                                    "Modo Conferência - Confirme pagamentos realizados externamente"
                                } else {
                                    "Modo Completo - Processe pagamentos diretamente"
                                }
                            }
                        }
                        div { class: "flex items-center gap-4",
                            // Mode badge
                            div { class: if cashier_mode == CashierMode::Confirmation {
                                    "px-3 py-1 bg-blue-100 text-blue-800 text-xs font-medium rounded-full"
                                } else {
                                    "px-3 py-1 bg-purple-100 text-purple-800 text-xs font-medium rounded-full"
                                },
                                if cashier_mode == CashierMode::Confirmation {
                                    "CONFERÊNCIA"
                                } else {
                                    "COMPLETO"
                                }
                            }
                            // Refresh button
                            button {
                                class: "p-2 text-secondary-600 hover:text-secondary-900 hover:bg-secondary-100 rounded-lg",
                                onclick: move |_| tabs_resource.restart(),
                                svg { class: "w-5 h-5", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                    path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15" }
                                }
                            }
                        }
                    }
                }
            }

            div { class: "container mx-auto px-4 py-6",
                // Filter tabs
                div { class: "flex gap-2 mb-6 overflow-x-auto pb-2",
                    FilterTab {
                        label: "Aguardando Pagamento",
                        count: awaiting_count,
                        is_active: *active_filter.read() == "awaiting_payment",
                        color: "yellow",
                        on_click: move |_| active_filter.set("awaiting_payment".to_string())
                    }
                    FilterTab {
                        label: "Consumindo",
                        count: open_count,
                        is_active: *active_filter.read() == "open",
                        color: "green",
                        on_click: move |_| active_filter.set("open".to_string())
                    }
                    FilterTab {
                        label: "Pagas Hoje",
                        count: paid_count,
                        is_active: *active_filter.read() == "paid",
                        color: "blue",
                        on_click: move |_| active_filter.set("paid".to_string())
                    }
                }

                // Tabs grid
                if has_tabs {
                    div { class: "grid sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4 gap-4",
                        for tab in filtered_tabs {
                            CashierTabCard {
                                key: "{tab.id}",
                                tab: tab.clone(),
                                cashier_mode: cashier_mode,
                                on_select: {
                                    let tab_id = tab.id.clone();
                                    move |_| {
                                        selected_tab.set(Some(tab_id.clone()));
                                        show_confirmation_modal.set(true);
                                    }
                                },
                                on_reopen: {
                                    let mut resource = tabs_resource.clone();
                                    move |_| {
                                        resource.restart();
                                    }
                                }
                            }
                        }
                    }
                }

                // Empty state
                if !has_tabs && is_loaded {
                    div { class: "flex flex-col items-center justify-center py-20",
                        div { class: "w-20 h-20 bg-secondary-100 rounded-full flex items-center justify-center mb-6",
                            svg { class: "w-10 h-10 text-secondary-400", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M17 9V7a2 2 0 00-2-2H5a2 2 0 00-2 2v6a2 2 0 002 2h2m2 4h10a2 2 0 002-2v-6a2 2 0 00-2-2H9a2 2 0 00-2 2v6a2 2 0 002 2zm7-5a2 2 0 11-4 0 2 2 0 014 0z" }
                            }
                        }
                        h3 { class: "text-xl font-semibold text-secondary-900 mb-2",
                            match active_filter.read().as_str() {
                                "awaiting_payment" => "Nenhuma comanda aguardando pagamento",
                                "open" => "Nenhuma comanda aberta",
                                "paid" => "Nenhuma comanda paga hoje",
                                _ => "Nenhuma comanda encontrada"
                            }
                        }
                        p { class: "text-secondary-500", "As comandas aparecerão aqui conforme forem criadas" }
                    }
                }

                // Loading state
                match tabs_resource.read().as_ref() {
                    None => rsx! {
                        div { class: "grid sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4 gap-4",
                            for _ in 0..4 {
                                div { class: "h-48 bg-white rounded-xl animate-pulse" }
                            }
                        }
                    },
                    Some(Err(e)) => rsx! {
                        div { class: "bg-red-50 border border-red-200 rounded-xl p-6 text-center",
                            p { class: "text-red-600", "Erro ao carregar comandas: {e}" }
                            button {
                                class: "mt-4 px-4 py-2 bg-red-600 text-white rounded-lg hover:bg-red-700",
                                onclick: move |_| tabs_resource.restart(),
                                "Tentar novamente"
                            }
                        }
                    },
                    _ => rsx! {}
                }
            }

            // Confirmation Modal (for Confirmation Mode)
            if *show_confirmation_modal.read() {
                if let Some(tab_id) = selected_tab.read().clone() {
                    ConfirmationModal {
                        tab_id: tab_id,
                        cashier_mode: cashier_mode,
                        on_close: move |_| {
                            show_confirmation_modal.set(false);
                            selected_tab.set(None);
                        },
                        on_success: move |_| {
                            show_confirmation_modal.set(false);
                            selected_tab.set(None);
                            tabs_resource.restart();
                        }
                    }
                }
            }
        }
    }
}

// ============================================================================
// Filter Tab Component
// ============================================================================

#[component]
fn FilterTab(
    label: &'static str,
    count: i32,
    is_active: bool,
    color: &'static str,
    on_click: EventHandler<()>,
) -> Element {
    let (bg_active, bg_inactive, text_active, text_inactive, badge_bg) = match color {
        "yellow" => (
            "bg-yellow-500",
            "bg-white hover:bg-yellow-50",
            "text-white",
            "text-secondary-700",
            "bg-yellow-400",
        ),
        "green" => (
            "bg-green-500",
            "bg-white hover:bg-green-50",
            "text-white",
            "text-secondary-700",
            "bg-green-400",
        ),
        "blue" => (
            "bg-blue-500",
            "bg-white hover:bg-blue-50",
            "text-white",
            "text-secondary-700",
            "bg-blue-400",
        ),
        _ => (
            "bg-secondary-500",
            "bg-white hover:bg-secondary-50",
            "text-white",
            "text-secondary-700",
            "bg-secondary-400",
        ),
    };

    let (bg, text) = if is_active {
        (bg_active, text_active)
    } else {
        (bg_inactive, text_inactive)
    };

    rsx! {
        button {
            class: "flex items-center gap-2 px-4 py-2 rounded-lg font-medium transition-colors whitespace-nowrap border {bg} {text}",
            class: if is_active { "border-transparent shadow-md" } else { "border-secondary-200" },
            onclick: move |_| on_click.call(()),
            span { "{label}" }
            span {
                class: if is_active { "px-2 py-0.5 rounded-full text-xs font-bold {badge_bg} text-white" } else { "px-2 py-0.5 rounded-full text-xs font-bold bg-secondary-100 text-secondary-600" },
                "{count}"
            }
        }
    }
}

// ============================================================================
// Cashier Tab Card Component
// ============================================================================

#[component]
fn CashierTabCard(
    tab: CashierTabResponse,
    cashier_mode: CashierMode,
    on_select: EventHandler<()>,
    on_reopen: EventHandler<()>,
) -> Element {
    let mut is_reopening = use_signal(|| false);
    let mut is_requesting_payment = use_signal(|| false);

    let is_awaiting = tab.status == TabStatus::AwaitingPayment;
    let is_open = tab.status == TabStatus::Open;
    let is_paid = tab.status == TabStatus::Paid;

    let border_color = if is_awaiting {
        "border-yellow-400 bg-yellow-50"
    } else if is_open {
        "border-green-400 bg-white"
    } else {
        "border-secondary-200 bg-secondary-50"
    };

    let status_badge = if is_awaiting {
        rsx! {
            span { class: "px-2 py-1 bg-yellow-100 text-yellow-800 text-xs font-medium rounded-full",
                "Aguardando pagamento"
            }
        }
    } else if is_open {
        rsx! {
            span { class: "px-2 py-1 bg-green-100 text-green-800 text-xs font-medium rounded-full",
                "Consumindo"
            }
        }
    } else if is_paid {
        rsx! {
            span { class: "px-2 py-1 bg-blue-100 text-blue-800 text-xs font-medium rounded-full",
                if tab.payment_confirmed_externally { "Pago (externo)" } else { "Pago" }
            }
        }
    } else {
        rsx! {}
    };

    // Format duration
    let duration_text = if tab.duration_minutes >= 60 {
        format!("{}h {}min", tab.duration_minutes / 60, tab.duration_minutes % 60)
    } else {
        format!("{}min", tab.duration_minutes)
    };

    // Table display
    let table_display = tab
        .table_name
        .clone()
        .or_else(|| tab.table_number.clone().map(|n| format!("Mesa {}", n)))
        .unwrap_or_else(|| format!("Comanda {}", tab.tab_number));

    // Handle reopen
    let tab_id_for_reopen = tab.id.clone();
    let handle_reopen = move |_| {
        let tid = tab_id_for_reopen.clone();
        let on_reopen = on_reopen.clone();
        spawn(async move {
            is_reopening.set(true);
            match reopen_tab(tid).await {
                Ok(_) => {
                    on_reopen.call(());
                }
                Err(_e) => {
                    // TODO: Show error toast
                }
            }
            is_reopening.set(false);
        });
    };

    // Handle request payment
    let tab_id_for_request = tab.id.clone();
    let handle_request_payment = move |e: Event<MouseData>| {
        e.stop_propagation();
        let tid = tab_id_for_request.clone();
        let on_reopen = on_reopen.clone();
        spawn(async move {
            is_requesting_payment.set(true);
            match request_payment(tid).await {
                Ok(_) => {
                    on_reopen.call(());
                }
                Err(_e) => {
                    // TODO: Show error toast
                }
            }
            is_requesting_payment.set(false);
        });
    };

    rsx! {
        div {
            class: "rounded-xl border-2 {border_color} overflow-hidden hover:shadow-lg transition-shadow",

            // Header
            div { class: "px-4 py-3 border-b border-secondary-100",
                div { class: "flex items-center justify-between",
                    div { class: "flex items-center gap-2",
                        span { class: "text-lg font-bold text-secondary-900", "{table_display}" }
                    }
                    {status_badge}
                }
            }

            // Content
            div { class: "p-4",
                // Customer info
                if let Some(ref name) = tab.customer_name {
                    div { class: "flex items-center gap-2 text-sm text-secondary-600 mb-3",
                        svg { class: "w-4 h-4", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                            path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M16 7a4 4 0 11-8 0 4 4 0 018 0zM12 14a7 7 0 00-7 7h14a7 7 0 00-7-7z" }
                        }
                        span { "{name}" }
                        span { class: "text-secondary-400", "({tab.customer_count} pessoas)" }
                    }
                }

                // Time
                div { class: "flex items-center gap-2 text-sm text-secondary-500 mb-3",
                    svg { class: "w-4 h-4", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                        path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M12 8v4l3 3m6-3a9 9 0 11-18 0 9 9 0 0118 0z" }
                    }
                    span { "{duration_text}" }
                }

                // Orders info
                if tab.pending_orders_count > 0 {
                    div { class: "flex items-center gap-2 text-sm text-orange-600 mb-3",
                        svg { class: "w-4 h-4", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                            path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M12 8v4m0 4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z" }
                        }
                        span { "{tab.pending_orders_count} pedidos pendentes" }
                    }
                }

                // Payment method hint (for paid tabs)
                if is_paid {
                    if let Some(ref method) = tab.payment_method_hint {
                        div { class: "flex items-center gap-2 text-sm text-secondary-500 mb-3",
                            span { class: "text-secondary-400", "Forma:" }
                            span { "{method.display_name()}" }
                        }
                    }
                }

                // Total
                div { class: "flex items-center justify-between pt-3 border-t border-secondary-100",
                    span { class: "text-sm text-secondary-500", "Total" }
                    span { class: "text-xl font-bold text-secondary-900", "R$ {tab.total:.2}" }
                }
            }

            // Action buttons
            div { class: "px-4 py-3 bg-secondary-50",
                if is_awaiting {
                    button {
                        class: "w-full py-2 bg-yellow-500 hover:bg-yellow-600 text-white font-medium rounded-lg transition-colors",
                        onclick: move |_| on_select.call(()),
                        if cashier_mode == CashierMode::Confirmation {
                            "Confirmar Pagamento"
                        } else {
                            "Receber Pagamento"
                        }
                    }
                } else if is_open {
                    div { class: "flex gap-2",
                        button {
                            class: "flex-1 py-2 bg-secondary-200 hover:bg-secondary-300 text-secondary-700 font-medium rounded-lg transition-colors",
                            onclick: move |_| on_select.call(()),
                            "Ver Detalhes"
                        }
                        button {
                            class: "flex-1 py-2 bg-yellow-500 hover:bg-yellow-600 text-white font-medium rounded-lg transition-colors disabled:opacity-50",
                            disabled: *is_requesting_payment.read(),
                            onclick: handle_request_payment,
                            if *is_requesting_payment.read() { "..." } else { "Pedir Conta" }
                        }
                    }
                } else if is_paid && tab.can_reopen {
                    div { class: "flex gap-2",
                        button {
                            class: "flex-1 py-2 bg-secondary-200 hover:bg-secondary-300 text-secondary-700 font-medium rounded-lg transition-colors",
                            onclick: move |_| on_select.call(()),
                            "Ver Detalhes"
                        }
                        button {
                            class: "flex-1 py-2 bg-orange-500 hover:bg-orange-600 text-white font-medium rounded-lg transition-colors disabled:opacity-50",
                            disabled: *is_reopening.read(),
                            onclick: handle_reopen,
                            if *is_reopening.read() { "Reabrindo..." } else { "Reabrir" }
                        }
                    }
                } else {
                    button {
                        class: "w-full py-2 bg-secondary-200 hover:bg-secondary-300 text-secondary-700 font-medium rounded-lg transition-colors",
                        onclick: move |_| on_select.call(()),
                        "Ver Detalhes"
                    }
                }
            }
        }
    }
}

// ============================================================================
// Confirmation Modal (for Confirmation Mode)
// ============================================================================

#[component]
fn ConfirmationModal(
    tab_id: String,
    cashier_mode: CashierMode,
    on_close: EventHandler<()>,
    on_success: EventHandler<()>,
) -> Element {
    let selected_method = use_signal(|| None::<PaymentMethodHint>);
    let mut is_processing = use_signal(|| false);
    let mut error_message = use_signal(|| None::<String>);

    // Clone tab_id for use in multiple closures
    let tab_id_for_resource = tab_id.clone();
    let tab_id_for_confirm = tab_id.clone();

    // Fetch tab details
    let tab_resource = use_resource(move || {
        let tid = tab_id_for_resource.clone();
        async move { get_cashier_tab_details(tid).await }
    });

    let handle_confirm = move |_| {
        let tid = tab_id_for_confirm.clone();
        let method = *selected_method.read();
        let on_success = on_success.clone();

        spawn(async move {
            is_processing.set(true);
            error_message.set(None);

            let request = ConfirmExternalPaymentRequest {
                tab_id: tid,
                payment_method_hint: method,
            };

            match confirm_external_payment(request).await {
                Ok(response) => {
                    if response.success {
                        on_success.call(());
                    } else {
                        error_message.set(Some(response.message));
                    }
                }
                Err(e) => {
                    error_message.set(Some(format!("Erro: {}", e)));
                }
            }

            is_processing.set(false);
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
                    h2 { class: "text-xl font-bold text-secondary-900",
                        if cashier_mode == CashierMode::Confirmation {
                            "Confirmar Pagamento Externo"
                        } else {
                            "Fechar Comanda"
                        }
                    }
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
                        Some(Ok(details)) => rsx! {
                            // Tab info
                            div { class: "mb-4 pb-4 border-b border-secondary-100",
                                div { class: "flex justify-between items-center",
                                    span { class: "text-secondary-500", "Comanda" }
                                    span { class: "font-medium", "{details.tab.tab_number}" }
                                }
                                if let Some(ref name) = details.tab.customer_name {
                                    div { class: "flex justify-between items-center mt-1",
                                        span { class: "text-secondary-500", "Cliente" }
                                        span { class: "font-medium", "{name}" }
                                    }
                                }
                                if let Some(ref table_name) = details.tab.table_name {
                                    div { class: "flex justify-between items-center mt-1",
                                        span { class: "text-secondary-500", "Mesa" }
                                        span { class: "font-medium", "{table_name}" }
                                    }
                                }
                            }

                            // Items list
                            div { class: "mb-4",
                                h3 { class: "text-sm font-medium text-secondary-500 mb-3", "Itens consumidos" }
                                div { class: "space-y-2 max-h-40 overflow-y-auto",
                                    for item in &details.items {
                                        div { class: "flex justify-between text-sm",
                                            span { class: "text-secondary-700", "{item.quantity}x {item.menu_item_name}" }
                                            span { class: "text-secondary-900 font-medium", "R$ {item.total_price:.2}" }
                                        }
                                    }
                                }
                            }

                            // Totals
                            div { class: "border-t border-secondary-100 pt-4 space-y-2",
                                div { class: "flex justify-between text-sm",
                                    span { class: "text-secondary-500", "Subtotal" }
                                    span { class: "text-secondary-700", "R$ {details.tab.subtotal:.2}" }
                                }
                                if details.tab.service_fee > rust_decimal::Decimal::ZERO {
                                    div { class: "flex justify-between text-sm",
                                        span { class: "text-secondary-500",
                                            "Taxa de serviço ({details.tab.service_fee_pct}%)"
                                        }
                                        span { class: "text-secondary-700", "R$ {details.tab.service_fee:.2}" }
                                    }
                                }
                                if details.tab.discount > rust_decimal::Decimal::ZERO {
                                    div { class: "flex justify-between text-sm text-green-600",
                                        span { "Desconto" }
                                        span { "-R$ {details.tab.discount:.2}" }
                                    }
                                }
                                div { class: "flex justify-between text-lg font-bold pt-2 border-t border-secondary-100",
                                    span { class: "text-secondary-900", "Total" }
                                    span { class: "text-primary-600", "R$ {details.tab.total:.2}" }
                                }
                            }

                            // Confirmation mode notice
                            if cashier_mode == CashierMode::Confirmation {
                                div { class: "mt-6 p-4 bg-blue-50 border border-blue-200 rounded-lg",
                                    div { class: "flex items-start gap-3",
                                        svg { class: "w-5 h-5 text-blue-600 mt-0.5 flex-shrink-0", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                            path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M13 16h-1v-4h-1m1-4h.01M21 12a9 9 0 11-18 0 9 9 0 0118 0z" }
                                        }
                                        div {
                                            p { class: "text-sm text-blue-800 font-medium", "Modo Conferência" }
                                            p { class: "text-xs text-blue-600 mt-1",
                                                "O pagamento deve ser realizado no sistema de caixa externo. "
                                                "Clique abaixo apenas para confirmar que o cliente já pagou."
                                            }
                                        }
                                    }
                                }

                                // Payment method hint (optional)
                                div { class: "mt-4",
                                    h3 { class: "text-sm font-medium text-secondary-500 mb-3",
                                        "Forma de pagamento utilizada (opcional)"
                                    }
                                    div { class: "grid grid-cols-3 gap-2",
                                        PaymentHintButton {
                                            method: PaymentMethodHint::Pix,
                                            label: "PIX",
                                            icon: "💠",
                                            selected: selected_method
                                        }
                                        PaymentHintButton {
                                            method: PaymentMethodHint::Credit,
                                            label: "Crédito",
                                            icon: "💳",
                                            selected: selected_method
                                        }
                                        PaymentHintButton {
                                            method: PaymentMethodHint::Debit,
                                            label: "Débito",
                                            icon: "💳",
                                            selected: selected_method
                                        }
                                        PaymentHintButton {
                                            method: PaymentMethodHint::Cash,
                                            label: "Dinheiro",
                                            icon: "💵",
                                            selected: selected_method
                                        }
                                        PaymentHintButton {
                                            method: PaymentMethodHint::Voucher,
                                            label: "Voucher",
                                            icon: "🎫",
                                            selected: selected_method
                                        }
                                        PaymentHintButton {
                                            method: PaymentMethodHint::Other,
                                            label: "Outro",
                                            icon: "📝",
                                            selected: selected_method
                                        }
                                    }
                                }
                            }

                            // Error message
                            if let Some(ref err) = *error_message.read() {
                                div { class: "mt-4 p-3 bg-red-50 border border-red-200 rounded-lg text-red-600 text-sm",
                                    "{err}"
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
                                div { class: "h-20 bg-secondary-100 rounded animate-pulse mt-4" }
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
                            onclick: handle_confirm,
                            if *is_processing.read() {
                                "Processando..."
                            } else if cashier_mode == CashierMode::Confirmation {
                                "✓ Confirmar Pagamento Externo"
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

// ============================================================================
// Payment Hint Button Component
// ============================================================================

#[component]
fn PaymentHintButton(
    method: PaymentMethodHint,
    label: &'static str,
    icon: &'static str,
    selected: Signal<Option<PaymentMethodHint>>,
) -> Element {
    let is_selected = *selected.read() == Some(method);
    let border_class = if is_selected {
        "border-primary-500 bg-primary-50"
    } else {
        "border-secondary-200 bg-white hover:border-secondary-300"
    };

    rsx! {
        button {
            class: "flex flex-col items-center gap-1 p-2 border-2 rounded-lg transition-colors {border_class}",
            onclick: move |_| {
                if is_selected {
                    selected.set(None);
                } else {
                    selected.set(Some(method));
                }
            },
            span { class: "text-lg", "{icon}" }
            span { class: "text-xs font-medium text-secondary-700", "{label}" }
        }
    }
}
