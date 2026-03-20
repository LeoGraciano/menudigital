//! Cashier Page
//!
//! Cash register panel for closing tabs and processing payments.
//! Supports two modes:
//! - Confirmation Mode: Just confirm external payment was made
//! - Full Mode: Process payments internally (future)
//!
//! Access Control:
//! - TenantAdmin, TenantStaff, Manager: Full access
//! - Employee with "cashier" persona: Full access
//! - Other employees: No access (redirected to dashboard)

use dioxus::prelude::*;

use rust_decimal::Decimal;

use crate::components::layout::UnitSwitcher;
use crate::components::ui::use_toast;
use crate::hooks::use_auth_guard_with_persona;
use api::functions::cashier::{
    confirm_external_payment, get_cashier_tab_details, get_cashier_tabs, get_tab_payments,
    merge_tabs, process_payment, reopen_tab, request_payment, split_tab, transfer_tab_items,
    update_tab_fees, MergeTabsInput, SplitTabInput, TabSummary, TransferItemInput,
    TransferItemsInput,
};
use api::shared::models::cashier::{
    CashierMode, CashierTabDetails, CashierTabResponse, CashierTabsResponse,
    ConfirmExternalPaymentRequest, CreatePaymentInput, PaymentMethod, PaymentMethodHint,
};
use api::shared::models::tab::TabStatus;
use crate::stores::{use_auth, use_unit_context};

// ============================================================================
// Cashier Page
// ============================================================================

#[component]
pub fn Cashier() -> Element {
    // Require cashier persona or admin/manager role
    use_auth_guard_with_persona("cashier");

    let auth = use_auth();
    let unit_ctx = use_unit_context();
    let mut selected_tab = use_signal(|| None::<String>);
    let mut show_confirmation_modal = use_signal(|| false);
    let mut active_filter = use_signal(|| "awaiting_payment".to_string());
    // Split / Merge / Transfer modal state
    let mut split_tab_id = use_signal(|| None::<String>);
    let mut merge_tab_id = use_signal(|| None::<String>);
    let mut transfer_tab_id = use_signal(|| None::<String>);

    // Get effective unit ID from context
    let user_unit_id = auth.user().and_then(|u| u.unit_id.clone());
    let effective_unit_id = unit_ctx.effective_unit_id(user_unit_id);
    let _show_unit_selector = unit_ctx.can_switch() && effective_unit_id.is_none();

    // Clone for use in resource closure
    let effective_unit_id_for_resource = effective_unit_id.clone();

    // Fetch tabs using cashier server function
    let mut tabs_resource = use_resource(move || {
        let unit = effective_unit_id_for_resource.clone();
        let filter = active_filter.read().clone();
        async move {
            if let Some(uid) = unit {
                let filter_opt = if filter == "all" { None } else { Some(filter) };
                get_cashier_tabs(uid, filter_opt).await
            } else {
                // Return empty response when no unit selected
                Ok(CashierTabsResponse {
                    tabs: vec![],
                    cashier_mode: CashierMode::Confirmation,
                    awaiting_payment_count: 0,
                    open_count: 0,
                    paid_today_count: 0,
                })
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
                        div { class: "flex items-center gap-3",
                            // Unit Switcher for admins
                            UnitSwitcher {}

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
                                    let mut resource = tabs_resource;
                                    move |_| {
                                        resource.restart();
                                    }
                                },
                                on_split: {
                                    let tid = tab.id.clone();
                                    move |_| split_tab_id.set(Some(tid.clone()))
                                },
                                on_merge: {
                                    let tid = tab.id.clone();
                                    move |_| merge_tab_id.set(Some(tid.clone()))
                                },
                                on_transfer: {
                                    let tid = tab.id.clone();
                                    move |_| transfer_tab_id.set(Some(tid.clone()))
                                },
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
                    Some(Err(_e)) => rsx! {
                        div { class: "bg-amber-50 border border-amber-200 rounded-xl p-8 text-center max-w-md mx-auto",
                            div { class: "w-16 h-16 bg-amber-100 rounded-full flex items-center justify-center mx-auto mb-4",
                                svg { class: "w-8 h-8 text-amber-600", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                    path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M12 9v2m0 4h.01m-6.938 4h13.856c1.54 0 2.502-1.667 1.732-3L13.732 4c-.77-1.333-2.694-1.333-3.464 0L3.34 16c-.77 1.333.192 3 1.732 3z" }
                                }
                            }
                            h3 { class: "text-lg font-semibold text-amber-800 mb-2",
                                "Não foi possível carregar as comandas"
                            }
                            p { class: "text-amber-700 text-sm mb-4",
                                if effective_unit_id.is_none() {
                                    "Selecione uma unidade para visualizar as comandas."
                                } else {
                                    "Ocorreu um problema ao buscar os dados. Tente novamente."
                                }
                            }
                            button {
                                class: "px-4 py-2 bg-amber-600 text-white rounded-lg hover:bg-amber-700 transition-colors",
                                onclick: move |_| tabs_resource.restart(),
                                "Tentar novamente"
                            }
                        }
                    },
                    _ => rsx! {}
                }
            }

            // Modal based on cashier mode
            if *show_confirmation_modal.read() {
                if let Some(tab_id) = selected_tab.read().clone() {
                    if cashier_mode == CashierMode::Confirmation {
                        // Confirmation Mode - Simple external payment confirmation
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
                    } else {
                        // Full Mode - Complete payment processing
                        PaymentModal {
                            tab_id: tab_id,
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

            // Split Tab modal
            if let Some(tab_id) = split_tab_id.read().clone() {
                SplitTabModal {
                    tab_id: tab_id,
                    on_close: move |_| split_tab_id.set(None),
                    on_success: move |_| {
                        split_tab_id.set(None);
                        tabs_resource.restart();
                    }
                }
            }

            // Merge Tabs modal
            if let Some(tab_id) = merge_tab_id.read().clone() {
                MergeTabsModal {
                    tab_id: tab_id,
                    unit_id: effective_unit_id.clone().unwrap_or_default(),
                    on_close: move |_| merge_tab_id.set(None),
                    on_success: move |_| {
                        merge_tab_id.set(None);
                        tabs_resource.restart();
                    }
                }
            }

            // Transfer Items modal
            if let Some(tab_id) = transfer_tab_id.read().clone() {
                TransferItemsModal {
                    tab_id: tab_id,
                    unit_id: effective_unit_id.clone().unwrap_or_default(),
                    on_close: move |_| transfer_tab_id.set(None),
                    on_success: move |_| {
                        transfer_tab_id.set(None);
                        tabs_resource.restart();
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
    on_split: EventHandler<()>,
    on_merge: EventHandler<()>,
    on_transfer: EventHandler<()>,
) -> Element {
    let _auth = use_auth();
    let mut toast = use_toast();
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
        format!(
            "{}h {}min",
            tab.duration_minutes / 60,
            tab.duration_minutes % 60
        )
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
        let on_reopen = on_reopen;
        spawn(async move {
            is_reopening.set(true);
            {
                match reopen_tab(tid).await {
                    Ok(_) => {
                        on_reopen.call(());
                    }
                    Err(e) => {
                        toast.error(format!("Erro ao reabrir comanda: {}", e));
                    }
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
        let on_reopen = on_reopen;
        spawn(async move {
            is_requesting_payment.set(true);
            {
                match request_payment(tid).await {
                    Ok(_) => {
                        on_reopen.call(());
                    }
                    Err(e) => {
                        toast.error(format!("Erro ao solicitar pagamento: {}", e));
                    }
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
                    div { class: "space-y-2",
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
                        div { class: "flex gap-1",
                            button {
                                class: "flex-1 py-1.5 text-xs bg-blue-50 hover:bg-blue-100 text-blue-700 font-medium rounded-lg transition-colors border border-blue-200",
                                onclick: move |_| on_split.call(()),
                                "Dividir"
                            }
                            button {
                                class: "flex-1 py-1.5 text-xs bg-purple-50 hover:bg-purple-100 text-purple-700 font-medium rounded-lg transition-colors border border-purple-200",
                                onclick: move |_| on_merge.call(()),
                                "Unir"
                            }
                            button {
                                class: "flex-1 py-1.5 text-xs bg-orange-50 hover:bg-orange-100 text-orange-700 font-medium rounded-lg transition-colors border border-orange-200",
                                onclick: move |_| on_transfer.call(()),
                                "Transferir"
                            }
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
    let _auth = use_auth();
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
        let on_success = on_success;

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

// ============================================================================
// Payment Modal (for Full Mode)
// ============================================================================

#[component]
fn PaymentModal(
    tab_id: String,
    on_close: EventHandler<()>,
    on_success: EventHandler<()>,
) -> Element {
    let _auth = use_auth();

    // State
    let selected_method = use_signal(|| PaymentMethod::Pix);
    let mut payment_amount = use_signal(String::new);
    let mut received_amount = use_signal(String::new); // For cash
    let mut installments = use_signal(|| 1_i32);
    let mut card_brand = use_signal(String::new);
    let mut is_processing = use_signal(|| false);
    let mut error_message = use_signal(|| None::<String>);
    let mut success_message = use_signal(|| None::<String>);

    // Fee adjustment state
    let mut show_fee_adjustment = use_signal(|| false);
    let mut service_fee_pct = use_signal(String::new);
    let mut discount_value = use_signal(String::new);
    let mut discount_reason = use_signal(String::new);
    let mut is_updating_fees = use_signal(|| false);

    // Clone tab_id for closures
    let tab_id_for_resource = tab_id.clone();
    let tab_id_for_payments = tab_id.clone();
    let tab_id_for_process = tab_id.clone();
    let tab_id_for_fees = tab_id.clone();

    // Fetch tab details
    let mut tab_resource = use_resource(move || {
        let tid = tab_id_for_resource.clone();
        async move { get_cashier_tab_details(tid).await }
    });

    // Fetch existing payments
    let mut payments_resource = use_resource(move || {
        let tid = tab_id_for_payments.clone();
        async move { get_tab_payments(tid).await }
    });

    // Calculate remaining amount
    let remaining_amount = use_memo(move || {
        let tab_total = match tab_resource.read().as_ref() {
            Some(Ok(details)) => details.tab.total,
            _ => Decimal::ZERO,
        };
        let paid_total = match payments_resource.read().as_ref() {
            Some(Ok(summary)) => summary.paid_amount,
            _ => Decimal::ZERO,
        };
        tab_total - paid_total
    });

    // Calculate change for cash payments
    let change_amount = use_memo(move || {
        if *selected_method.read() != PaymentMethod::Cash {
            return Decimal::ZERO;
        }
        let received: Decimal = received_amount
            .read()
            .replace(',', ".")
            .parse()
            .unwrap_or(Decimal::ZERO);
        let payment: Decimal = payment_amount
            .read()
            .replace(',', ".")
            .parse()
            .unwrap_or(Decimal::ZERO);
        if received > payment {
            received - payment
        } else {
            Decimal::ZERO
        }
    });

    // Handle fee update
    let handle_update_fees = move |_| {
        let tid = tab_id_for_fees.clone();
        let fee_pct: Option<Decimal> = service_fee_pct.read().replace(',', ".").parse().ok();
        let discount: Option<Decimal> = discount_value.read().replace(',', ".").parse().ok();
        let reason = if discount_reason.read().is_empty() {
            None
        } else {
            Some(discount_reason.read().clone())
        };

        spawn(async move {
            is_updating_fees.set(true);
            error_message.set(None);

            match update_tab_fees(tid, fee_pct, discount, reason).await {
                Ok(_result) => {
                    show_fee_adjustment.set(false);
                    tab_resource.restart();
                }
                Err(e) => {
                    error_message.set(Some(format!("Erro ao atualizar taxas: {}", e)));
                }
            }

            is_updating_fees.set(false);
        });
    };

    // Handle payment processing
    let handle_process_payment = move |_| {
        let tid = tab_id_for_process.clone();
        let method = *selected_method.read();
        let amount: Decimal = payment_amount
            .read()
            .replace(',', ".")
            .parse()
            .unwrap_or(Decimal::ZERO);
        let received: Option<Decimal> = if method == PaymentMethod::Cash {
            Some(
                received_amount
                    .read()
                    .replace(',', ".")
                    .parse()
                    .unwrap_or(Decimal::ZERO),
            )
        } else {
            None
        };
        let inst = if method == PaymentMethod::Credit && *installments.read() > 1 {
            Some(*installments.read())
        } else {
            None
        };
        let brand = if method == PaymentMethod::Credit || method == PaymentMethod::Debit {
            let b = card_brand.read().clone();
            if b.is_empty() { None } else { Some(b) }
        } else {
            None
        };

        let on_success = on_success;

        spawn(async move {
            is_processing.set(true);
            error_message.set(None);

            if amount <= Decimal::ZERO {
                error_message.set(Some("Valor deve ser maior que zero".to_string()));
                is_processing.set(false);
                return;
            }

            let input = CreatePaymentInput {
                tab_id: tid,
                amount,
                method,
                received_amount: received,
                installments: inst,
                card_brand: brand,
                notes: None,
            };

            match process_payment(input).await {
                Ok(result) => {
                    if result.success {
                        if result.tab_fully_paid {
                            // Tab is fully paid - close modal
                            on_success.call(());
                        } else {
                            // Partial payment - refresh and allow more payments
                            success_message.set(Some(format!(
                                "Pagamento de R$ {:.2} registrado. Falta: R$ {:.2}",
                                amount,
                                result.change_amount // This is actually remaining amount
                            )));
                            payment_amount.set(String::new());
                            received_amount.set(String::new());
                            payments_resource.restart();
                            tab_resource.restart();
                        }
                    } else {
                        error_message.set(Some(result.message));
                    }
                }
                Err(e) => {
                    error_message.set(Some(format!("Erro: {}", e)));
                }
            }

            is_processing.set(false);
        });
    };

    // Auto-fill remaining amount
    let fill_remaining = move |_| {
        let remaining = *remaining_amount.read();
        payment_amount.set(format!("{:.2}", remaining).replace('.', ","));
    };

    rsx! {
        // Backdrop
        div {
            class: "fixed inset-0 z-50 flex items-center justify-center p-4 bg-black/50",
            onclick: move |_| on_close.call(()),

            // Modal
            div {
                class: "bg-white rounded-2xl shadow-2xl w-full max-w-2xl max-h-[90vh] overflow-hidden",
                onclick: move |e| e.stop_propagation(),

                // Header
                div { class: "flex items-center justify-between px-6 py-4 border-b border-secondary-100 bg-purple-600",
                    h2 { class: "text-xl font-bold text-white", "Receber Pagamento" }
                    button {
                        class: "p-2 text-white/80 hover:text-white rounded-lg hover:bg-white/10",
                        onclick: move |_| on_close.call(()),
                        svg { class: "w-5 h-5", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                            path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M6 18L18 6M6 6l12 12" }
                        }
                    }
                }

                // Content
                div { class: "p-6 overflow-y-auto max-h-[60vh]",
                    match tab_resource.read().as_ref() {
                        Some(Ok(details)) => {
                            let tab = &details.tab;
                            let remaining = *remaining_amount.read();
                            let has_remaining = remaining > Decimal::ZERO;

                            rsx! {
                                // Tab summary
                                div { class: "grid grid-cols-2 gap-4 mb-6",
                                    // Left: Tab info
                                    div { class: "bg-secondary-50 rounded-xl p-4",
                                        h3 { class: "text-sm font-medium text-secondary-500 mb-3", "Comanda" }
                                        div { class: "space-y-1",
                                            div { class: "flex justify-between",
                                                span { class: "text-secondary-600", "Número" }
                                                span { class: "font-medium", "{tab.tab_number}" }
                                            }
                                            if let Some(ref name) = tab.customer_name {
                                                div { class: "flex justify-between",
                                                    span { class: "text-secondary-600", "Cliente" }
                                                    span { class: "font-medium", "{name}" }
                                                }
                                            }
                                            if let Some(ref table) = tab.table_name {
                                                div { class: "flex justify-between",
                                                    span { class: "text-secondary-600", "Mesa" }
                                                    span { class: "font-medium", "{table}" }
                                                }
                                            }
                                        }
                                    }

                                    // Right: Totals
                                    div { class: "bg-secondary-50 rounded-xl p-4",
                                        h3 { class: "text-sm font-medium text-secondary-500 mb-3", "Valores" }
                                        div { class: "space-y-1",
                                            div { class: "flex justify-between",
                                                span { class: "text-secondary-600", "Subtotal" }
                                                span { class: "font-medium", "R$ {tab.subtotal:.2}" }
                                            }
                                            if tab.service_fee > Decimal::ZERO {
                                                div { class: "flex justify-between",
                                                    span { class: "text-secondary-600", "Taxa ({tab.service_fee_pct}%)" }
                                                    span { class: "font-medium", "R$ {tab.service_fee:.2}" }
                                                }
                                            }
                                            if tab.discount > Decimal::ZERO {
                                                div { class: "flex justify-between text-green-600",
                                                    span { "Desconto" }
                                                    span { class: "font-medium", "-R$ {tab.discount:.2}" }
                                                }
                                            }
                                            div { class: "flex justify-between pt-2 border-t border-secondary-200",
                                                span { class: "font-semibold", "Total" }
                                                span { class: "font-bold text-lg", "R$ {tab.total:.2}" }
                                            }
                                        }
                                    }
                                }

                                // Fee adjustment toggle
                                div { class: "mb-6",
                                    button {
                                        class: "text-sm text-purple-600 hover:text-purple-700 font-medium flex items-center gap-1",
                                        onclick: move |_| {
                                            let current = *show_fee_adjustment.read();
                                            show_fee_adjustment.set(!current);
                                        },
                                        svg { class: "w-4 h-4", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                            if *show_fee_adjustment.read() {
                                                path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M5 15l7-7 7 7" }
                                            } else {
                                                path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M19 9l-7 7-7-7" }
                                            }
                                        }
                                        "Ajustar taxas e descontos"
                                    }

                                    if *show_fee_adjustment.read() {
                                        div { class: "mt-3 p-4 bg-secondary-50 rounded-xl space-y-3",
                                            div { class: "grid grid-cols-2 gap-3",
                                                div {
                                                    label { class: "block text-xs font-medium text-secondary-600 mb-1", "Taxa de serviço (%)" }
                                                    input {
                                                        r#type: "text",
                                                        class: "w-full px-3 py-2 border border-secondary-300 rounded-lg focus:ring-2 focus:ring-purple-500 focus:border-transparent",
                                                        placeholder: "{tab.service_fee_pct}",
                                                        value: "{service_fee_pct}",
                                                        oninput: move |e| service_fee_pct.set(e.value())
                                                    }
                                                }
                                                div {
                                                    label { class: "block text-xs font-medium text-secondary-600 mb-1", "Desconto (R$)" }
                                                    input {
                                                        r#type: "text",
                                                        class: "w-full px-3 py-2 border border-secondary-300 rounded-lg focus:ring-2 focus:ring-purple-500 focus:border-transparent",
                                                        placeholder: "0,00",
                                                        value: "{discount_value}",
                                                        oninput: move |e| discount_value.set(e.value())
                                                    }
                                                }
                                            }
                                            div {
                                                label { class: "block text-xs font-medium text-secondary-600 mb-1", "Motivo do desconto (opcional)" }
                                                input {
                                                    r#type: "text",
                                                    class: "w-full px-3 py-2 border border-secondary-300 rounded-lg focus:ring-2 focus:ring-purple-500 focus:border-transparent",
                                                    placeholder: "Ex: Cliente frequente, promoção...",
                                                    value: "{discount_reason}",
                                                    oninput: move |e| discount_reason.set(e.value())
                                                }
                                            }
                                            button {
                                                class: "w-full py-2 bg-purple-600 text-white font-medium rounded-lg hover:bg-purple-700 disabled:opacity-50",
                                                disabled: *is_updating_fees.read(),
                                                onclick: handle_update_fees,
                                                if *is_updating_fees.read() { "Atualizando..." } else { "Aplicar Ajustes" }
                                            }
                                        }
                                    }
                                }

                                // Existing payments
                                if let Some(Ok(payment_summary)) = payments_resource.read().as_ref() {
                                    if !payment_summary.payments.is_empty() {
                                        div { class: "mb-6",
                                            h3 { class: "text-sm font-medium text-secondary-500 mb-3", "Pagamentos Realizados" }
                                            div { class: "space-y-2",
                                                for payment in &payment_summary.payments {
                                                    div { class: "flex justify-between items-center py-2 px-3 bg-green-50 rounded-lg",
                                                        div { class: "flex items-center gap-2",
                                                            span { class: "text-green-600", "✓" }
                                                            span { class: "font-medium text-green-800", "{payment.method}" }
                                                            if let Some(ref brand) = payment.card_brand {
                                                                span { class: "text-xs text-green-600", "({brand})" }
                                                            }
                                                        }
                                                        span { class: "font-semibold text-green-800", "R$ {payment.amount:.2}" }
                                                    }
                                                }
                                            }
                                            div { class: "flex justify-between items-center mt-3 pt-3 border-t border-secondary-200",
                                                span { class: "font-medium text-secondary-600", "Total pago" }
                                                span { class: "font-bold text-green-600", "R$ {payment_summary.paid_amount:.2}" }
                                            }
                                        }
                                    }
                                }

                                // Remaining amount badge
                                if has_remaining {
                                    div { class: "flex justify-between items-center p-4 bg-yellow-50 border border-yellow-200 rounded-xl mb-6",
                                        span { class: "font-medium text-yellow-800", "Valor restante" }
                                        span { class: "text-2xl font-bold text-yellow-700", "R$ {remaining:.2}" }
                                    }

                                    // Payment method selection
                                    div { class: "mb-6",
                                        h3 { class: "text-sm font-medium text-secondary-500 mb-3", "Forma de Pagamento" }
                                        div { class: "grid grid-cols-3 sm:grid-cols-6 gap-2",
                                            PaymentMethodButton {
                                                method: PaymentMethod::Pix,
                                                label: "PIX",
                                                icon: "💠",
                                                selected: selected_method
                                            }
                                            PaymentMethodButton {
                                                method: PaymentMethod::Credit,
                                                label: "Crédito",
                                                icon: "💳",
                                                selected: selected_method
                                            }
                                            PaymentMethodButton {
                                                method: PaymentMethod::Debit,
                                                label: "Débito",
                                                icon: "💳",
                                                selected: selected_method
                                            }
                                            PaymentMethodButton {
                                                method: PaymentMethod::Cash,
                                                label: "Dinheiro",
                                                icon: "💵",
                                                selected: selected_method
                                            }
                                            PaymentMethodButton {
                                                method: PaymentMethod::Voucher,
                                                label: "Voucher",
                                                icon: "🎫",
                                                selected: selected_method
                                            }
                                            PaymentMethodButton {
                                                method: PaymentMethod::Courtesy,
                                                label: "Cortesia",
                                                icon: "🎁",
                                                selected: selected_method
                                            }
                                        }
                                    }

                                    // Payment amount
                                    div { class: "mb-4",
                                        div { class: "flex items-center justify-between mb-2",
                                            label { class: "text-sm font-medium text-secondary-600", "Valor do Pagamento" }
                                            button {
                                                class: "text-xs text-purple-600 hover:text-purple-700 font-medium",
                                                onclick: fill_remaining,
                                                "Preencher valor restante"
                                            }
                                        }
                                        div { class: "relative",
                                            span { class: "absolute left-3 top-1/2 -translate-y-1/2 text-secondary-400 font-medium", "R$" }
                                            input {
                                                r#type: "text",
                                                class: "w-full pl-10 pr-4 py-3 border border-secondary-300 rounded-xl text-lg font-semibold focus:ring-2 focus:ring-purple-500 focus:border-transparent",
                                                placeholder: "0,00",
                                                value: "{payment_amount}",
                                                oninput: move |e| payment_amount.set(e.value())
                                            }
                                        }
                                    }

                                    // Cash: received amount and change
                                    if *selected_method.read() == PaymentMethod::Cash {
                                        div { class: "grid grid-cols-2 gap-4 mb-4 p-4 bg-green-50 rounded-xl",
                                            div {
                                                label { class: "block text-sm font-medium text-green-700 mb-2", "Valor Recebido" }
                                                div { class: "relative",
                                                    span { class: "absolute left-3 top-1/2 -translate-y-1/2 text-green-500 font-medium", "R$" }
                                                    input {
                                                        r#type: "text",
                                                        class: "w-full pl-10 pr-4 py-2 border border-green-300 rounded-lg font-semibold focus:ring-2 focus:ring-green-500 focus:border-transparent",
                                                        placeholder: "0,00",
                                                        value: "{received_amount}",
                                                        oninput: move |e| received_amount.set(e.value())
                                                    }
                                                }
                                            }
                                            div {
                                                label { class: "block text-sm font-medium text-green-700 mb-2", "Troco" }
                                                div { class: "py-2 px-4 bg-white border border-green-300 rounded-lg font-bold text-lg text-green-700",
                                                    "R$ {change_amount:.2}"
                                                }
                                            }
                                        }
                                    }

                                    // Credit: installments and card brand
                                    if *selected_method.read() == PaymentMethod::Credit {
                                        div { class: "grid grid-cols-2 gap-4 mb-4 p-4 bg-blue-50 rounded-xl",
                                            div {
                                                label { class: "block text-sm font-medium text-blue-700 mb-2", "Parcelas" }
                                                select {
                                                    class: "w-full px-3 py-2 border border-blue-300 rounded-lg focus:ring-2 focus:ring-blue-500 focus:border-transparent",
                                                    value: "{installments}",
                                                    onchange: move |e| {
                                                        if let Ok(val) = e.value().parse::<i32>() {
                                                            installments.set(val);
                                                        }
                                                    },
                                                    option { value: "1", "1x (à vista)" }
                                                    option { value: "2", "2x" }
                                                    option { value: "3", "3x" }
                                                    option { value: "4", "4x" }
                                                    option { value: "5", "5x" }
                                                    option { value: "6", "6x" }
                                                    option { value: "10", "10x" }
                                                    option { value: "12", "12x" }
                                                }
                                            }
                                            div {
                                                label { class: "block text-sm font-medium text-blue-700 mb-2", "Bandeira" }
                                                select {
                                                    class: "w-full px-3 py-2 border border-blue-300 rounded-lg focus:ring-2 focus:ring-blue-500 focus:border-transparent",
                                                    value: "{card_brand}",
                                                    onchange: move |e| card_brand.set(e.value()),
                                                    option { value: "", "Selecione..." }
                                                    option { value: "Visa", "Visa" }
                                                    option { value: "Mastercard", "Mastercard" }
                                                    option { value: "Elo", "Elo" }
                                                    option { value: "Amex", "American Express" }
                                                    option { value: "Hipercard", "Hipercard" }
                                                    option { value: "Outro", "Outro" }
                                                }
                                            }
                                        }
                                    }

                                    // Debit: card brand only
                                    if *selected_method.read() == PaymentMethod::Debit {
                                        div { class: "mb-4 p-4 bg-blue-50 rounded-xl",
                                            label { class: "block text-sm font-medium text-blue-700 mb-2", "Bandeira" }
                                            select {
                                                class: "w-full px-3 py-2 border border-blue-300 rounded-lg focus:ring-2 focus:ring-blue-500 focus:border-transparent",
                                                value: "{card_brand}",
                                                onchange: move |e| card_brand.set(e.value()),
                                                option { value: "", "Selecione..." }
                                                option { value: "Visa", "Visa" }
                                                option { value: "Mastercard", "Mastercard" }
                                                option { value: "Elo", "Elo" }
                                                option { value: "Outro", "Outro" }
                                            }
                                        }
                                    }
                                } else {
                                    // Fully paid
                                    div { class: "text-center py-8",
                                        div { class: "w-16 h-16 bg-green-100 rounded-full flex items-center justify-center mx-auto mb-4",
                                            svg { class: "w-8 h-8 text-green-600", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                                path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M5 13l4 4L19 7" }
                                            }
                                        }
                                        h3 { class: "text-xl font-bold text-green-600", "Pagamento Completo!" }
                                        p { class: "text-secondary-500 mt-2", "Todos os valores foram recebidos." }
                                    }
                                }

                                // Messages
                                if let Some(ref err) = *error_message.read() {
                                    div { class: "mt-4 p-3 bg-red-50 border border-red-200 rounded-lg text-red-600 text-sm",
                                        "{err}"
                                    }
                                }

                                if let Some(ref msg) = *success_message.read() {
                                    div { class: "mt-4 p-3 bg-green-50 border border-green-200 rounded-lg text-green-600 text-sm",
                                        "{msg}"
                                    }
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
                                div { class: "h-20 bg-secondary-100 rounded-xl animate-pulse" }
                                div { class: "h-20 bg-secondary-100 rounded-xl animate-pulse" }
                                div { class: "h-40 bg-secondary-100 rounded-xl animate-pulse" }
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
                        if *remaining_amount.read() > Decimal::ZERO {
                            button {
                                class: "flex-1 py-3 bg-purple-600 text-white font-medium rounded-xl hover:bg-purple-700 transition-colors disabled:opacity-50 disabled:cursor-not-allowed",
                                disabled: *is_processing.read() || payment_amount.read().is_empty(),
                                onclick: handle_process_payment,
                                if *is_processing.read() {
                                    "Processando..."
                                } else {
                                    "Registrar Pagamento"
                                }
                            }
                        } else {
                            button {
                                class: "flex-1 py-3 bg-green-600 text-white font-medium rounded-xl hover:bg-green-700 transition-colors",
                                onclick: move |_| on_success.call(()),
                                "Concluir"
                            }
                        }
                    }
                }
            }
        }
    }
}

// ============================================================================
// Payment Method Button Component (for Full Mode)
// ============================================================================

#[component]
fn PaymentMethodButton(
    method: PaymentMethod,
    label: &'static str,
    icon: &'static str,
    selected: Signal<PaymentMethod>,
) -> Element {
    let is_selected = *selected.read() == method;
    let border_class = if is_selected {
        "border-purple-500 bg-purple-50 ring-2 ring-purple-500"
    } else {
        "border-secondary-200 bg-white hover:border-purple-300 hover:bg-purple-50"
    };

    rsx! {
        button {
            class: "flex flex-col items-center gap-1 p-3 border-2 rounded-xl transition-all {border_class}",
            onclick: move |_| selected.set(method),
            span { class: "text-xl", "{icon}" }
            span { class: "text-xs font-medium text-secondary-700", "{label}" }
        }
    }
}

// ============================================================================
// Split Tab Modal
// ============================================================================

#[component]
fn SplitTabModal(
    tab_id: String,
    on_close: EventHandler<()>,
    on_success: EventHandler<TabSummary>,
) -> Element {
    let mut customer_name = use_signal(String::new);
    let mut is_saving = use_signal(|| false);
    let mut error_msg = use_signal(|| None::<String>);
    let mut toast = use_toast();

    let handle_split = move |_| {
        let name = customer_name.read().trim().to_string();
        if name.is_empty() {
            error_msg.set(Some("Informe o nome do novo cliente".to_string()));
            return;
        }
        let input = SplitTabInput {
            tab_id: tab_id.clone(),
            customer_name: name,
            customer_document: None,
        };
        is_saving.set(true);
        error_msg.set(None);
        spawn(async move {
            match split_tab(input).await {
                Ok(summary) => {
                    toast.success(format!("Comanda dividida! Nova comanda: {}", summary.tab_number));
                    on_success.call(summary);
                }
                Err(e) => error_msg.set(Some(e.to_string())),
            }
            is_saving.set(false);
        });
    };

    rsx! {
        div { class: "fixed inset-0 bg-black/50 flex items-center justify-center z-50",
            div { class: "bg-white rounded-xl shadow-xl w-full max-w-sm mx-4",
                div { class: "px-6 py-4 border-b border-secondary-100",
                    h2 { class: "text-lg font-semibold", "Dividir Comanda" }
                    p { class: "text-sm text-secondary-500 mt-1",
                        "Cria uma nova comanda separada na mesma mesa para outro cliente."
                    }
                }
                div { class: "px-6 py-4 space-y-4",
                    if let Some(ref err) = *error_msg.read() {
                        div { class: "p-3 bg-red-50 border border-red-200 rounded-lg text-red-700 text-sm",
                            "{err}"
                        }
                    }
                    div {
                        label { class: "block text-sm font-medium text-secondary-700 mb-1",
                            "Nome do novo cliente"
                        }
                        input {
                            class: "w-full border border-secondary-200 rounded-lg px-3 py-2 text-sm",
                            placeholder: "ex: Maria Silva",
                            value: "{customer_name}",
                            oninput: move |e| customer_name.set(e.value()),
                        }
                    }
                }
                div { class: "flex gap-3 px-6 py-4 border-t border-secondary-100",
                    button {
                        class: "flex-1 py-2 text-secondary-700 bg-secondary-100 rounded-lg hover:bg-secondary-200",
                        onclick: move |_| on_close.call(()),
                        "Cancelar"
                    }
                    button {
                        class: "flex-1 py-2 bg-blue-600 text-white rounded-lg hover:bg-blue-700 disabled:opacity-50",
                        disabled: *is_saving.read(),
                        onclick: handle_split,
                        if *is_saving.read() { "Dividindo..." } else { "Dividir" }
                    }
                }
            }
        }
    }
}

// ============================================================================
// Merge Tabs Modal
// ============================================================================

#[component]
fn MergeTabsModal(
    tab_id: String,
    unit_id: String,
    on_close: EventHandler<()>,
    on_success: EventHandler<TabSummary>,
) -> Element {
    let mut selected_sources = use_signal(Vec::<String>::new);
    let mut reason = use_signal(String::new);
    let mut is_saving = use_signal(|| false);
    let mut error_msg = use_signal(|| None::<String>);
    let mut toast = use_toast();

    let target_tab_id = tab_id.clone();

    // Fetch all open tabs for this unit to let user pick which to merge
    let unit_for_resource = unit_id.clone();
    let tabs_resource = use_resource(move || {
        let uid = unit_for_resource.clone();
        async move { get_cashier_tabs(uid, Some("open".to_string())).await }
    });

    let other_tabs: Vec<CashierTabResponse> = match tabs_resource.read().as_ref() {
        Some(Ok(r)) => r.tabs.iter().filter(|t| t.id != tab_id).cloned().collect(),
        _ => vec![],
    };

    let handle_merge = move |_| {
        let sources = selected_sources.read().clone();
        if sources.is_empty() {
            error_msg.set(Some("Selecione ao menos uma comanda para unir".to_string()));
            return;
        }
        let input = MergeTabsInput {
            target_tab_id: target_tab_id.clone(),
            source_tab_ids: sources,
            reason: {
                let r = reason.read().trim().to_string();
                if r.is_empty() { None } else { Some(r) }
            },
        };
        is_saving.set(true);
        error_msg.set(None);
        spawn(async move {
            match merge_tabs(input).await {
                Ok(summary) => {
                    toast.success("Comandas unidas com sucesso!");
                    on_success.call(summary);
                }
                Err(e) => error_msg.set(Some(e.to_string())),
            }
            is_saving.set(false);
        });
    };

    rsx! {
        div { class: "fixed inset-0 bg-black/50 flex items-center justify-center z-50",
            div { class: "bg-white rounded-xl shadow-xl w-full max-w-md mx-4",
                div { class: "px-6 py-4 border-b border-secondary-100",
                    h2 { class: "text-lg font-semibold", "Unir Comandas" }
                    p { class: "text-sm text-secondary-500 mt-1",
                        "As comandas selecionadas serão unidas a esta comanda."
                    }
                }
                div { class: "px-6 py-4 space-y-4 max-h-80 overflow-y-auto",
                    if let Some(ref err) = *error_msg.read() {
                        div { class: "p-3 bg-red-50 border border-red-200 rounded-lg text-red-700 text-sm",
                            "{err}"
                        }
                    }
                    if other_tabs.is_empty() {
                        p { class: "text-secondary-400 text-sm text-center py-4",
                            "Nenhuma outra comanda aberta encontrada."
                        }
                    }
                    for t in other_tabs.iter() {
                        {
                            let tid = t.id.clone();
                            let tid2 = t.id.clone();
                            let label = t.table_name.clone()
                                .or_else(|| t.table_number.clone().map(|n| format!("Mesa {}", n)))
                                .unwrap_or_else(|| format!("Comanda {}", t.tab_number));
                            let is_checked = selected_sources.read().contains(&tid);
                            rsx! {
                                label { class: "flex items-center gap-3 p-3 border border-secondary-200 rounded-lg cursor-pointer hover:bg-secondary-50",
                                    input {
                                        r#type: "checkbox",
                                        class: "w-4 h-4 accent-purple-600",
                                        checked: is_checked,
                                        onchange: move |e| {
                                            let mut list = selected_sources.write();
                                            if e.checked() {
                                                list.push(tid.clone());
                                            } else {
                                                list.retain(|x| x != &tid);
                                            }
                                        },
                                    }
                                    div {
                                        p { class: "text-sm font-medium text-secondary-900", "{label}" }
                                        p { class: "text-xs text-secondary-500",
                                            if let Some(ref name) = t.customer_name {
                                                "{name} · "
                                            }
                                            "R$ {t.total:.2}"
                                        }
                                    }
                                    span { class: "ml-auto text-xs text-secondary-400", "#{tid2}" }
                                }
                            }
                        }
                    }
                    div {
                        label { class: "block text-sm font-medium text-secondary-700 mb-1", "Motivo (opcional)" }
                        input {
                            class: "w-full border border-secondary-200 rounded-lg px-3 py-2 text-sm",
                            placeholder: "ex: clientes pediram para unir",
                            value: "{reason}",
                            oninput: move |e| reason.set(e.value()),
                        }
                    }
                }
                div { class: "flex gap-3 px-6 py-4 border-t border-secondary-100",
                    button {
                        class: "flex-1 py-2 text-secondary-700 bg-secondary-100 rounded-lg hover:bg-secondary-200",
                        onclick: move |_| on_close.call(()),
                        "Cancelar"
                    }
                    button {
                        class: "flex-1 py-2 bg-purple-600 text-white rounded-lg hover:bg-purple-700 disabled:opacity-50",
                        disabled: *is_saving.read() || selected_sources.read().is_empty(),
                        onclick: handle_merge,
                        if *is_saving.read() { "Unindo..." } else { "Unir Comandas" }
                    }
                }
            }
        }
    }
}

// ============================================================================
// Transfer Items Modal
// ============================================================================

#[component]
fn TransferItemsModal(
    tab_id: String,
    unit_id: String,
    on_close: EventHandler<()>,
    on_success: EventHandler<()>,
) -> Element {
    let mut target_tab_id = use_signal(String::new);
    let mut selected_items = use_signal(Vec::<(String, i32)>::new); // (order_item_id, qty)
    let mut reason = use_signal(String::new);
    let mut is_saving = use_signal(|| false);
    let mut error_msg = use_signal(|| None::<String>);
    let mut toast = use_toast();

    let source_tab_id = tab_id.clone();
    let source_tab_id2 = tab_id.clone();

    // Fetch source tab details (items)
    let details_resource = use_resource(move || {
        let tid = source_tab_id.clone();
        async move { get_cashier_tab_details(tid).await }
    });

    // Fetch other open tabs for target selection
    let unit_for_resource = unit_id.clone();
    let tabs_resource = use_resource(move || {
        let uid = unit_for_resource.clone();
        async move { get_cashier_tabs(uid, Some("open".to_string())).await }
    });

    let source_items = match details_resource.read().as_ref() {
        Some(Ok(CashierTabDetails { items, .. })) => items.clone(),
        _ => vec![],
    };

    let other_tabs: Vec<CashierTabResponse> = match tabs_resource.read().as_ref() {
        Some(Ok(r)) => r.tabs.iter().filter(|t| t.id != source_tab_id2).cloned().collect(),
        _ => vec![],
    };

    let handle_transfer = move |_| {
        let target = target_tab_id.read().clone();
        if target.is_empty() {
            error_msg.set(Some("Selecione a comanda de destino".to_string()));
            return;
        }
        let items_selected = selected_items.read().clone();
        if items_selected.is_empty() {
            error_msg.set(Some("Selecione ao menos um item para transferir".to_string()));
            return;
        }
        let input = TransferItemsInput {
            source_tab_id: tab_id.clone(),
            target_tab_id: target,
            items: items_selected.into_iter().map(|(id, qty)| TransferItemInput {
                order_item_id: id,
                quantity: qty,
            }).collect(),
            reason: {
                let r = reason.read().trim().to_string();
                if r.is_empty() { None } else { Some(r) }
            },
        };
        is_saving.set(true);
        error_msg.set(None);
        spawn(async move {
            match transfer_tab_items(input).await {
                Ok(()) => {
                    toast.success("Itens transferidos com sucesso!");
                    on_success.call(());
                }
                Err(e) => error_msg.set(Some(e.to_string())),
            }
            is_saving.set(false);
        });
    };

    rsx! {
        div { class: "fixed inset-0 bg-black/50 flex items-center justify-center z-50",
            div { class: "bg-white rounded-xl shadow-xl w-full max-w-lg mx-4",
                div { class: "px-6 py-4 border-b border-secondary-100",
                    h2 { class: "text-lg font-semibold", "Transferir Itens" }
                    p { class: "text-sm text-secondary-500 mt-1",
                        "Selecione os itens e a comanda de destino."
                    }
                }
                div { class: "px-6 py-4 space-y-4 max-h-96 overflow-y-auto",
                    if let Some(ref err) = *error_msg.read() {
                        div { class: "p-3 bg-red-50 border border-red-200 rounded-lg text-red-700 text-sm",
                            "{err}"
                        }
                    }

                    // Target tab selector
                    div {
                        label { class: "block text-sm font-medium text-secondary-700 mb-1", "Comanda de destino" }
                        select {
                            class: "w-full border border-secondary-200 rounded-lg px-3 py-2 text-sm",
                            onchange: move |e| target_tab_id.set(e.value()),
                            option { value: "", "Selecione a comanda destino" }
                            for t in other_tabs.iter() {
                                {
                                    let label = t.table_name.clone()
                                        .or_else(|| t.table_number.clone().map(|n| format!("Mesa {}", n)))
                                        .unwrap_or_else(|| format!("Comanda {}", t.tab_number));
                                    let tid = t.id.clone();
                                    rsx! {
                                        option { value: "{tid}", "{label} — R$ {t.total:.2}" }
                                    }
                                }
                            }
                        }
                    }

                    // Items list
                    div {
                        p { class: "text-sm font-medium text-secondary-700 mb-2", "Itens para transferir" }
                        if source_items.is_empty() {
                            p { class: "text-secondary-400 text-sm text-center py-2", "Carregando itens..." }
                        }
                        for item in source_items.iter() {
                            {
                                let iid = item.id.clone();
                                let iid2 = item.id.clone();
                                let max_qty = item.quantity;
                                let is_selected = selected_items.read().iter().any(|(id, _)| id == &iid);
                                let sel_qty = selected_items.read().iter()
                                    .find(|(id, _)| id == &iid)
                                    .map(|(_, q)| *q)
                                    .unwrap_or(max_qty);
                                rsx! {
                                    div { class: "flex items-center gap-3 p-3 border border-secondary-100 rounded-lg",
                                        input {
                                            r#type: "checkbox",
                                            class: "w-4 h-4 accent-orange-600",
                                            checked: is_selected,
                                            onchange: move |e| {
                                                let mut list = selected_items.write();
                                                if e.checked() {
                                                    list.push((iid.clone(), max_qty));
                                                } else {
                                                    list.retain(|(id, _)| id != &iid);
                                                }
                                            },
                                        }
                                        div { class: "flex-1",
                                            p { class: "text-sm font-medium text-secondary-900", "{item.menu_item_name}" }
                                            p { class: "text-xs text-secondary-500", "Qtd: {item.quantity} · R$ {item.unit_price:.2}/un" }
                                        }
                                        if is_selected && max_qty > 1 {
                                            div { class: "flex items-center gap-1",
                                                p { class: "text-xs text-secondary-500", "Qtd:" }
                                                input {
                                                    r#type: "number",
                                                    class: "w-14 border border-secondary-200 rounded px-2 py-1 text-xs text-center",
                                                    min: "1",
                                                    max: "{max_qty}",
                                                    value: "{sel_qty}",
                                                    oninput: move |e| {
                                                        if let Ok(q) = e.value().parse::<i32>() {
                                                            let q = q.max(1).min(max_qty);
                                                            let mut list = selected_items.write();
                                                            if let Some(entry) = list.iter_mut().find(|(id, _)| id == &iid2) {
                                                                entry.1 = q;
                                                            }
                                                        }
                                                    },
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    // Reason
                    div {
                        label { class: "block text-sm font-medium text-secondary-700 mb-1", "Motivo (opcional)" }
                        input {
                            class: "w-full border border-secondary-200 rounded-lg px-3 py-2 text-sm",
                            placeholder: "ex: cliente mudou de mesa",
                            value: "{reason}",
                            oninput: move |e| reason.set(e.value()),
                        }
                    }
                }
                div { class: "flex gap-3 px-6 py-4 border-t border-secondary-100",
                    button {
                        class: "flex-1 py-2 text-secondary-700 bg-secondary-100 rounded-lg hover:bg-secondary-200",
                        onclick: move |_| on_close.call(()),
                        "Cancelar"
                    }
                    button {
                        class: "flex-1 py-2 bg-orange-600 text-white rounded-lg hover:bg-orange-700 disabled:opacity-50",
                        disabled: *is_saving.read(),
                        onclick: handle_transfer,
                        if *is_saving.read() { "Transferindo..." } else { "Transferir Itens" }
                    }
                }
            }
        }
    }
}
