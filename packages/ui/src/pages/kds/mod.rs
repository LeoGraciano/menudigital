//! KDS Pages
//!
//! Kitchen Display System panels for kitchen and expedition.
//!
//! Access Control:
//! - TenantAdmin, TenantStaff, Manager: Full access
//! - Employee with "kitchen" or "bar" persona: Full access
//! - Other employees: No access (redirected to dashboard)

use dioxus::prelude::*;

use crate::hooks::use_auth_guard_with_personas;
use api::functions::kds::subscribe_kds;
use api::functions::orders::{get_active_orders, update_order_status};
use api::functions::kds::KdsEvent;
use api::shared::models::order::{OrderItemResponse, OrderResponse, OrderStatus};
use crate::stores::{OrdersProvider, use_auth, use_orders};

// ============================================================================
// KDS Kitchen Panel
// ============================================================================

/// KDS Kitchen Panel - Shows orders for kitchen staff
#[component]
pub fn KdsPanel() -> Element {
    // Require kitchen or bar persona, or admin/manager role
    use_auth_guard_with_personas(&["kitchen", "bar"]);

    rsx! {
        OrdersProvider {
            KdsPanelInner {}
        }
    }
}

#[component]
fn KdsPanelInner() -> Element {
    let auth = use_auth();
    let mut orders_store = use_orders();

    // Get unit_id from auth context
    let unit_id = auth.user().and_then(|u| u.unit_id.clone());

    // Initial fetch on mount
    let unit_id_for_fetch = unit_id.clone();
    let mut orders_resource = use_resource(move || {
        let unit = unit_id_for_fetch.clone();
        async move {
            if let Some(uid) = unit {
                get_active_orders(uid).await
            } else {
                Err(dioxus::prelude::ServerFnError::new(
                    "Unidade nao encontrada ou nao autenticado",
                ))
            }
        }
    });

    // Update store when orders are initially fetched
    use_effect(move || {
        if let Some(Ok(orders)) = orders_resource.read().as_ref() {
            orders_store.set_orders(orders.clone());
        }
    });

    // Subscribe to KDS SSE stream for real-time updates
    let unit_id_for_sse = unit_id.clone();
    use_effect(move || {
        let unit = unit_id_for_sse.clone();
        spawn(async move {
            let Some(uid) = unit else { return };
            if let Ok(mut stream) = subscribe_kds(uid).await {
                while let Some(Ok(event)) = stream.next().await {
                    match event {
                        // On new order or status change, trigger a full refresh
                        KdsEvent::OrderNew(_)
                        | KdsEvent::OrderStatusChanged { .. }
                        | KdsEvent::ItemStatusChanged { .. }
                        | KdsEvent::OrderCancelled { .. } => {
                            orders_resource.restart();
                        }
                        // Ignore heartbeat and connection events
                        _ => {}
                    }
                }
            }
        });
    });

    let kitchen_orders = orders_store.kitchen_orders();
    let pending_count = orders_store.pending_count();
    let preparing_count = orders_store.preparing_count();
    let ready_count = orders_store.ready_count();

    rsx! {
        div { class: "min-h-screen bg-secondary-900 text-white p-4",
            // Header
            header { class: "flex items-center justify-between mb-6",
                div { class: "flex items-center gap-4",
                    h1 { class: "text-2xl font-bold", "KDS - Cozinha" }
                    div { class: "flex gap-2",
                        StatusBadge { count: pending_count as i32, label: "Pendentes", color: "yellow" }
                        StatusBadge { count: preparing_count as i32, label: "Preparando", color: "blue" }
                        StatusBadge { count: ready_count as i32, label: "Prontos", color: "green" }
                    }
                }
                div { class: "flex items-center gap-4",
                    // Refresh button
                    button {
                        class: "px-4 py-2 bg-secondary-700 hover:bg-secondary-600 rounded-lg flex items-center gap-2",
                        onclick: move |_| orders_resource.restart(),
                        span { class: "text-sm", "Atualizar" }
                    }
                    // Connection status indicator
                    div { class: "flex items-center gap-2",
                        div { class: "w-2 h-2 rounded-full bg-green-500" }
                        span { class: "text-sm text-secondary-400", "Online" }
                    }
                }
            }

            // Orders grid
            if kitchen_orders.is_empty() {
                div { class: "flex flex-col items-center justify-center h-96 text-secondary-500",
                    svg {
                        class: "w-16 h-16 mb-4",
                        fill: "none",
                        stroke: "currentColor",
                        view_box: "0 0 24 24",
                        path {
                            stroke_linecap: "round",
                            stroke_linejoin: "round",
                            stroke_width: "2",
                            d: "M9 5H7a2 2 0 00-2 2v12a2 2 0 002 2h10a2 2 0 002-2V7a2 2 0 00-2-2h-2M9 5a2 2 0 002 2h2a2 2 0 002-2M9 5a2 2 0 012-2h2a2 2 0 012 2"
                        }
                    }
                    p { class: "text-lg", "Nenhum pedido na fila" }
                    p { class: "text-sm", "Novos pedidos aparecerao aqui automaticamente" }
                }
            } else {
                div { class: "grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4 gap-4",
                    for order in kitchen_orders {
                        KdsOrderCard {
                            key: "{order.id}",
                            order: order.clone(),
                            on_refresh: move |_| orders_resource.restart()
                        }
                    }
                }
            }
        }
    }
}

// ============================================================================
// KDS Order Card
// ============================================================================

#[component]
fn KdsOrderCard(order: OrderResponse, on_refresh: EventHandler<()>) -> Element {
    let _auth = use_auth();
    let mut is_updating = use_signal(|| false);
    let order_id = order.id.clone();
    let current_status = order.status;

    // Calculate elapsed time
    let elapsed = calculate_elapsed_minutes(&order.created_at);
    let time_status = get_time_status(elapsed);

    // Handle status update
    let handle_action = move |new_status: OrderStatus| {
        let oid = order_id.clone();
        let refresh = on_refresh;
        spawn(async move {
            is_updating.set(true);
            let request =
                api::shared::models::order::UpdateOrderStatusRequest { status: new_status };
            match update_order_status(oid, request).await {
                Ok(_) => {
                    refresh.call(());
                }
                Err(e) => {
                    tracing::error!("Erro ao atualizar pedido: {}", e);
                }
            }
            is_updating.set(false);
        });
    };

    let border_color = match time_status {
        TimeStatus::Ok => "border-green-500",
        TimeStatus::Warning => "border-yellow-500",
        TimeStatus::Critical => "border-red-500",
    };

    let status_bg = match current_status {
        OrderStatus::Pending | OrderStatus::Confirmed => "bg-yellow-600",
        OrderStatus::Preparing => "bg-blue-600",
        OrderStatus::Ready => "bg-green-600",
        _ => "bg-secondary-600",
    };

    rsx! {
        div {
            class: "bg-secondary-800 rounded-xl border-l-4 {border_color} overflow-hidden",
            // Header
            div { class: "flex items-center justify-between px-4 py-3 bg-secondary-700",
                div { class: "flex items-center gap-3",
                    span { class: "text-2xl font-bold", "#{order.order_number}" }
                    span { class: "px-2 py-1 text-xs rounded {status_bg}",
                        "{current_status.as_str()}"
                    }
                }
                div { class: "flex items-center gap-2",
                    // Timer
                    div {
                        class: match time_status {
                            TimeStatus::Ok => "text-green-400 text-sm font-mono",
                            TimeStatus::Warning => "text-yellow-400 text-sm font-mono",
                            TimeStatus::Critical => "text-red-400 text-sm font-mono animate-pulse",
                        },
                        "{elapsed}min"
                    }
                }
            }

            // Customer/Table info
            if let Some(table_name) = &order.table_name {
                div { class: "px-4 py-2 bg-secondary-750 text-sm text-secondary-300",
                    "{table_name}"
                    if let Some(customer) = &order.customer_name {
                        span { class: "ml-2", "- {customer}" }
                    }
                }
            }

            // Items
            div { class: "p-4",
                for item in &order.items {
                    KdsOrderItem { item: item.clone() }
                }
            }

            // Notes
            if let Some(notes) = &order.notes {
                div { class: "px-4 py-2 bg-secondary-750 text-sm text-yellow-400",
                    span { class: "font-medium", "Obs: " }
                    "{notes}"
                }
            }

            // Actions
            div { class: "px-4 py-3 bg-secondary-700 flex gap-2",
                match current_status {
                    OrderStatus::Pending | OrderStatus::Confirmed => rsx! {
                        button {
                            class: "flex-1 py-3 bg-blue-600 hover:bg-blue-500 rounded-lg font-medium text-sm disabled:opacity-50",
                            disabled: *is_updating.read(),
                            onclick: move |_| handle_action(OrderStatus::Preparing),
                            if *is_updating.read() { "Atualizando..." } else { "Iniciar Preparo" }
                        }
                    },
                    OrderStatus::Preparing => rsx! {
                        button {
                            class: "flex-1 py-3 bg-green-600 hover:bg-green-500 rounded-lg font-medium text-sm disabled:opacity-50",
                            disabled: *is_updating.read(),
                            onclick: move |_| handle_action(OrderStatus::Ready),
                            if *is_updating.read() { "Atualizando..." } else { "Marcar Pronto" }
                        }
                    },
                    OrderStatus::Ready => rsx! {
                        button {
                            class: "flex-1 py-3 bg-secondary-600 hover:bg-secondary-500 rounded-lg font-medium text-sm disabled:opacity-50",
                            disabled: *is_updating.read(),
                            onclick: move |_| handle_action(OrderStatus::Preparing),
                            if *is_updating.read() { "Atualizando..." } else { "Voltar Preparo" }
                        }
                    },
                    _ => rsx! {}
                }
            }
        }
    }
}

#[component]
fn KdsOrderItem(item: OrderItemResponse) -> Element {
    let status_indicator = match item.status {
        OrderStatus::Ready => "bg-green-500",
        OrderStatus::Preparing => "bg-blue-500",
        _ => "bg-secondary-500",
    };

    rsx! {
        div { class: "flex items-start gap-3 py-2 border-b border-secondary-700 last:border-0",
            // Quantity badge
            div { class: "flex-shrink-0 w-8 h-8 rounded-lg bg-primary-600 flex items-center justify-center font-bold",
                "{item.quantity}"
            }
            // Item details
            div { class: "flex-1 min-w-0",
                div { class: "flex items-center gap-2",
                    span { class: "w-2 h-2 rounded-full {status_indicator}" }
                    span { class: "font-medium truncate", "{item.menu_item_name}" }
                }
                if let Some(notes) = &item.notes {
                    p { class: "text-sm text-yellow-400 mt-1", "{notes}" }
                }
            }
        }
    }
}

// ============================================================================
// KDS Expedition Panel
// ============================================================================

/// KDS Expedition Panel - Shows ready orders for delivery
#[component]
pub fn KdsExpedition() -> Element {
    // Require expeditor, kitchen, or bar persona, or admin/manager role
    use_auth_guard_with_personas(&["expeditor", "kitchen", "bar"]);

    rsx! {
        OrdersProvider {
            KdsExpeditionInner {}
        }
    }
}

#[component]
fn KdsExpeditionInner() -> Element {
    let auth = use_auth();
    let mut orders_store = use_orders();

    let unit_id = auth.user().and_then(|u| u.unit_id.clone());

    let mut orders_resource = use_resource(move || {
        let unit = unit_id.clone();
        async move {
            if let Some(uid) = unit {
                get_active_orders(uid).await
            } else {
                Err(dioxus::prelude::ServerFnError::new(
                    "Unidade nao encontrada ou nao autenticado",
                ))
            }
        }
    });

    use_effect(move || {
        if let Some(Ok(orders)) = orders_resource.read().as_ref() {
            orders_store.set_orders(orders.clone());
        }
    });

    let ready_orders = orders_store.expedition_orders();
    let ready_count = orders_store.ready_count();

    rsx! {
        div { class: "min-h-screen bg-secondary-900 text-white p-4",
            // Header
            header { class: "flex items-center justify-between mb-6",
                div { class: "flex items-center gap-4",
                    h1 { class: "text-2xl font-bold", "Expedicao" }
                    StatusBadge { count: ready_count as i32, label: "Prontos para entrega", color: "green" }
                }
                button {
                    class: "px-4 py-2 bg-secondary-700 hover:bg-secondary-600 rounded-lg",
                    onclick: move |_| orders_resource.restart(),
                    "Atualizar"
                }
            }

            // Ready orders
            if ready_orders.is_empty() {
                div { class: "flex flex-col items-center justify-center h-96 text-secondary-500",
                    svg {
                        class: "w-16 h-16 mb-4",
                        fill: "none",
                        stroke: "currentColor",
                        view_box: "0 0 24 24",
                        path {
                            stroke_linecap: "round",
                            stroke_linejoin: "round",
                            stroke_width: "2",
                            d: "M5 13l4 4L19 7"
                        }
                    }
                    p { class: "text-lg", "Nenhum pedido pronto" }
                    p { class: "text-sm", "Pedidos prontos para entrega aparecerao aqui" }
                }
            } else {
                div { class: "grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4",
                    for order in ready_orders {
                        ExpeditionCard {
                            key: "{order.id}",
                            order: order.clone(),
                            on_refresh: move |_| orders_resource.restart()
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn ExpeditionCard(order: OrderResponse, on_refresh: EventHandler<()>) -> Element {
    let _auth = use_auth();
    let mut is_updating = use_signal(|| false);
    let order_id = order.id.clone();

    let handle_delivered = move |_| {
        let oid = order_id.clone();
        let refresh = on_refresh;
        spawn(async move {
            is_updating.set(true);
            let request = api::shared::models::order::UpdateOrderStatusRequest {
                status: OrderStatus::Delivered,
            };
            match update_order_status(oid, request).await {
                Ok(_) => refresh.call(()),
                Err(e) => tracing::error!("Erro ao marcar entregue: {}", e),
            }
            is_updating.set(false);
        });
    };

    rsx! {
        div { class: "bg-secondary-800 rounded-xl border-2 border-green-500 overflow-hidden",
            // Header
            div { class: "flex items-center justify-between px-4 py-3 bg-green-600",
                span { class: "text-2xl font-bold", "#{order.order_number}" }
                span { class: "text-sm", "PRONTO" }
            }

            // Destination
            div { class: "px-4 py-3 bg-secondary-700",
                if let Some(table_name) = &order.table_name {
                    div { class: "text-lg font-bold", "{table_name}" }
                }
                if let Some(customer) = &order.customer_name {
                    div { class: "text-sm text-secondary-300", "{customer}" }
                }
            }

            // Items summary
            div { class: "p-4",
                for item in &order.items {
                    div { class: "flex justify-between py-1",
                        span { "{item.quantity}x {item.menu_item_name}" }
                    }
                }
            }

            // Action
            div { class: "p-4",
                button {
                    class: "w-full py-4 bg-primary-600 hover:bg-primary-500 rounded-lg font-bold text-lg disabled:opacity-50",
                    disabled: *is_updating.read(),
                    onclick: handle_delivered,
                    if *is_updating.read() { "Atualizando..." } else { "ENTREGUE" }
                }
            }
        }
    }
}

// ============================================================================
// Shared Components
// ============================================================================

#[component]
fn StatusBadge(count: i32, label: String, color: String) -> Element {
    let bg_color = match color.as_str() {
        "yellow" => "bg-yellow-600",
        "blue" => "bg-blue-600",
        "green" => "bg-green-600",
        "red" => "bg-red-600",
        _ => "bg-secondary-600",
    };

    rsx! {
        div { class: "flex items-center gap-2 px-3 py-1 rounded-full {bg_color}",
            span { class: "font-bold", "{count}" }
            span { class: "text-sm opacity-80", "{label}" }
        }
    }
}

// ============================================================================
// Helpers
// ============================================================================

#[derive(Debug, Clone, Copy, PartialEq)]
enum TimeStatus {
    Ok,
    Warning,
    Critical,
}

fn calculate_elapsed_minutes(created_at: &str) -> i64 {
    use chrono::{DateTime, Utc};

    if let Ok(created) = DateTime::parse_from_rfc3339(created_at) {
        let now = Utc::now();
        let duration = now.signed_duration_since(created.with_timezone(&Utc));
        duration.num_minutes()
    } else {
        0
    }
}

fn get_time_status(elapsed_minutes: i64) -> TimeStatus {
    // Default thresholds: 15 min warning, 25 min critical
    if elapsed_minutes >= 25 {
        TimeStatus::Critical
    } else if elapsed_minutes >= 15 {
        TimeStatus::Warning
    } else {
        TimeStatus::Ok
    }
}
