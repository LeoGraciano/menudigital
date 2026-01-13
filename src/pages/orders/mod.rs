//! Orders Pages
//!
//! Waiter panel for order management.
//!
//! Access Control:
//! - TenantAdmin, TenantStaff, Manager: Full access
//! - Employee with "waiter" persona: Full access
//! - Other employees: No access (redirected to dashboard)

use crate::components::ui::use_toast;
use crate::hooks::use_auth_guard_with_persona;
use crate::shared::models::order::OrderStatus;
use crate::stores::use_auth;
use dioxus::prelude::*;

use crate::components::orders::OrderCard;
use crate::components::ui::Skeleton;
use crate::server::functions::orders::{
    OrdersSummary, get_active_orders, get_orders_summary, update_order_status,
};

#[component]
pub fn Orders() -> Element {
    // Require waiter persona or admin/manager role
    use_auth_guard_with_persona("waiter");

    let auth = use_auth();
    let mut toast = use_toast();

    // State
    let mut status_filter = use_signal(|| None::<OrderStatus>);

    // Get unit_id and token from auth context
    let unit_id = auth.user().and_then(|u| u.unit_id.clone());
    let token = auth.token();

    let mut orders_future = use_resource(move || {
        let unit = unit_id.clone();
        let tkn = token.clone();
        async move {
            if let (Some(u), Some(t)) = (unit, tkn) {
                get_active_orders(t, u).await
            } else {
                Err(dioxus::prelude::ServerFnError::new("Não autenticado"))
            }
        }
    });

    let unit_id2 = auth.user().and_then(|u| u.unit_id.clone());
    let token2 = auth.token();

    let mut summary_future = use_resource(move || {
        let unit = unit_id2.clone();
        let tkn = token2.clone();
        async move {
            if let (Some(u), Some(t)) = (unit, tkn) {
                get_orders_summary(t, u).await
            } else {
                Err(dioxus::prelude::ServerFnError::new("Não autenticado"))
            }
        }
    });

    // Handle deliver order
    let handle_deliver = move |order_id: String| {
        let token = auth.token();
        spawn(async move {
            let Some(tkn) = token else {
                tracing::error!("Não autenticado");
                return;
            };
            let request = crate::shared::models::order::UpdateOrderStatusRequest {
                status: OrderStatus::Delivered,
            };
            match update_order_status(tkn, order_id, request).await {
                Ok(_) => {
                    // Refresh orders
                    // Note: In a real app, we'd use WebSocket for real-time updates
                }
                Err(e) => {
                    toast.error(format!("Erro ao atualizar pedido: {}", e));
                    tracing::error!("Failed to update order: {}", e);
                }
            }
        });
    };

    rsx! {
        div { class: "space-y-6",
            // Header
            div { class: "flex flex-col sm:flex-row sm:items-center sm:justify-between gap-4",
                div {
                    h1 { class: "text-2xl font-bold text-gray-900", "Pedidos" }
                    p { class: "text-gray-500", "Acompanhe os pedidos ativos" }
                }

                // Refresh button
                button {
                    class: "p-2 bg-gray-100 rounded-lg hover:bg-gray-200 transition-colors self-end sm:self-auto",
                    onclick: move |_| {
                        orders_future.restart();
                        summary_future.restart();
                    },
                    svg { class: "w-5 h-5 text-gray-600", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                        path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15" }
                    }
                }
            }

            // Summary cards
            match &*summary_future.read() {
                Some(Ok(summary)) => rsx! {
                    OrdersSummaryCards { summary: summary.clone() }
                },
                _ => rsx! {
                    OrdersSummaryLoading {}
                },
            }

            // Status filter tabs
            StatusFilterTabs {
                current: *status_filter.read(),
                on_change: move |status| status_filter.set(status),
            }

            // Orders list
            match &*orders_future.read() {
                Some(Ok(orders)) => {
                    let filtered_orders: Vec<_> = if let Some(status) = *status_filter.read() {
                        orders.iter().filter(|o| o.status == status).cloned().collect()
                    } else {
                        orders.clone()
                    };

                    if filtered_orders.is_empty() {
                        rsx! {
                            EmptyOrders { has_filter: status_filter.read().is_some() }
                        }
                    } else {
                        rsx! {
                            div { class: "grid grid-cols-1 lg:grid-cols-2 gap-4",
                                for order in filtered_orders {
                                    OrderCard {
                                        key: "{order.id}",
                                        order: order.clone(),
                                        on_deliver: handle_deliver,
                                    }
                                }
                            }
                        }
                    }
                },
                Some(Err(e)) => rsx! {
                    div { class: "bg-red-50 border border-red-200 rounded-xl p-6 text-center",
                        svg { class: "w-12 h-12 mx-auto text-red-400 mb-4", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                            path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M12 9v2m0 4h.01m-6.938 4h13.856c1.54 0 2.502-1.667 1.732-3L13.732 4c-.77-1.333-2.694-1.333-3.464 0L3.34 16c-.77 1.333.192 3 1.732 3z" }
                        }
                        p { class: "text-red-600 font-medium", "Erro ao carregar pedidos" }
                        p { class: "text-red-500 text-sm mt-1", "{e}" }
                        button {
                            class: "mt-4 px-4 py-2 bg-red-600 text-white rounded-lg hover:bg-red-700",
                            onclick: move |_| orders_future.restart(),
                            "Tentar novamente"
                        }
                    }
                },
                None => rsx! {
                    OrdersLoading {}
                },
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
struct OrdersSummaryCardsProps {
    summary: OrdersSummary,
}

#[component]
fn OrdersSummaryCards(props: OrdersSummaryCardsProps) -> Element {
    let summary = &props.summary;

    rsx! {
        div { class: "grid grid-cols-2 sm:grid-cols-4 gap-4",
            // Pending
            SummaryCard {
                label: "Pendentes".to_string(),
                value: summary.pending,
                icon: rsx! {
                    svg { class: "w-8 h-8", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                        path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M12 8v4l3 3m6-3a9 9 0 11-18 0 9 9 0 0118 0z" }
                    }
                },
                color: "gray".to_string(),
            }

            // Preparing
            SummaryCard {
                label: "Preparando".to_string(),
                value: summary.preparing,
                icon: rsx! {
                    svg { class: "w-8 h-8", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                        path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15" }
                    }
                },
                color: "orange".to_string(),
            }

            // Ready
            SummaryCard {
                label: "Prontos".to_string(),
                value: summary.ready,
                icon: rsx! {
                    svg { class: "w-8 h-8", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                        path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M9 12l2 2 4-4m6 2a9 9 0 11-18 0 9 9 0 0118 0z" }
                    }
                },
                color: "green".to_string(),
            }

            // Total active
            SummaryCard {
                label: "Total Ativos".to_string(),
                value: summary.total_active,
                icon: rsx! {
                    svg { class: "w-8 h-8", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                        path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M9 5H7a2 2 0 00-2 2v12a2 2 0 002 2h10a2 2 0 002-2V7a2 2 0 00-2-2h-2M9 5a2 2 0 002 2h2a2 2 0 002-2M9 5a2 2 0 012-2h2a2 2 0 012 2" }
                    }
                },
                color: "blue".to_string(),
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
struct SummaryCardProps {
    label: String,
    value: i32,
    icon: Element,
    color: String,
}

#[component]
fn SummaryCard(props: SummaryCardProps) -> Element {
    let (bg, text, icon_color) = match props.color.as_str() {
        "orange" => ("bg-orange-50", "text-orange-600", "text-orange-500"),
        "green" => ("bg-green-50", "text-green-600", "text-green-500"),
        "blue" => ("bg-blue-50", "text-blue-600", "text-blue-500"),
        _ => ("bg-gray-50", "text-gray-600", "text-gray-500"),
    };

    rsx! {
        div { class: "p-4 rounded-xl {bg}",
            div { class: "flex items-center justify-between",
                div {
                    p { class: "text-sm font-medium {text}", "{props.label}" }
                    p { class: "text-3xl font-bold {text} mt-1", "{props.value}" }
                }
                div { class: "{icon_color}",
                    {props.icon}
                }
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
struct StatusFilterTabsProps {
    current: Option<OrderStatus>,
    on_change: EventHandler<Option<OrderStatus>>,
}

#[component]
fn StatusFilterTabs(props: StatusFilterTabsProps) -> Element {
    let tabs = [
        (None, "Todos"),
        (Some(OrderStatus::Pending), "Pendentes"),
        (Some(OrderStatus::Preparing), "Preparando"),
        (Some(OrderStatus::Ready), "Prontos"),
    ];

    rsx! {
        div { class: "flex gap-2 overflow-x-auto pb-2",
            for (status, label) in tabs {
                button {
                    class: if props.current == status {
                        "px-4 py-2 rounded-lg text-sm font-medium bg-blue-600 text-white whitespace-nowrap"
                    } else {
                        "px-4 py-2 rounded-lg text-sm font-medium bg-white text-gray-700 hover:bg-gray-50 border border-gray-200 whitespace-nowrap"
                    },
                    onclick: {
                        let on_change = props.on_change;
                        move |_| on_change.call(status)
                    },
                    "{label}"
                }
            }
        }
    }
}

#[component]
fn OrdersSummaryLoading() -> Element {
    rsx! {
        div { class: "grid grid-cols-2 sm:grid-cols-4 gap-4",
            for _ in 0..4 {
                div { class: "p-4 rounded-xl bg-gray-50",
                    Skeleton { class: "h-4 w-20 mb-2".to_string() }
                    Skeleton { class: "h-10 w-16".to_string() }
                }
            }
        }
    }
}

#[component]
fn OrdersLoading() -> Element {
    rsx! {
        div { class: "grid grid-cols-1 lg:grid-cols-2 gap-4",
            for _ in 0..4 {
                div { class: "rounded-xl border border-gray-200 bg-white overflow-hidden",
                    div { class: "p-4 border-b border-gray-100",
                        Skeleton { class: "h-6 w-32 mb-2".to_string() }
                        Skeleton { class: "h-4 w-48".to_string() }
                    }
                    div { class: "p-4",
                        for _ in 0..3 {
                            div { class: "flex gap-3 py-2",
                                Skeleton { class: "w-8 h-8 rounded-lg".to_string() }
                                div { class: "flex-grow",
                                    Skeleton { class: "h-4 w-32 mb-1".to_string() }
                                    Skeleton { class: "h-3 w-24".to_string() }
                                }
                                Skeleton { class: "h-4 w-16".to_string() }
                            }
                        }
                    }
                    div { class: "p-4 bg-gray-50 border-t",
                        Skeleton { class: "h-8 w-24".to_string() }
                    }
                }
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
struct EmptyOrdersProps {
    has_filter: bool,
}

#[component]
fn EmptyOrders(props: EmptyOrdersProps) -> Element {
    rsx! {
        div { class: "text-center py-12",
            svg { class: "w-16 h-16 mx-auto text-gray-400 mb-4", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "1.5", d: "M9 5H7a2 2 0 00-2 2v12a2 2 0 002 2h10a2 2 0 002-2V7a2 2 0 00-2-2h-2M9 5a2 2 0 002 2h2a2 2 0 002-2M9 5a2 2 0 012-2h2a2 2 0 012 2" }
            }
            if props.has_filter {
                p { class: "text-gray-500 text-lg",
                    "Nenhum pedido com este status"
                }
            } else {
                p { class: "text-gray-500 text-lg",
                    "Nenhum pedido ativo no momento"
                }
                p { class: "text-gray-400 text-sm mt-1",
                    "Novos pedidos aparecerão aqui automaticamente"
                }
            }
        }
    }
}

/// New Order page - for creating orders from a tab
#[component]
pub fn NewOrder(tab_id: String) -> Element {
    // Require waiter persona or admin/manager role
    use_auth_guard_with_persona("waiter");

    let auth = use_auth();

    let tab_id_display = tab_id.clone();
    let tab_id_for_future = tab_id.clone();

    // Fetch menu items for ordering
    let menu_future = use_resource(move || {
        let tenant = "demo".to_string();
        async move {
            crate::server::functions::menu::get_public_menu_items(tenant, None, None, None).await
        }
    });

    // Fetch tab info
    let token = auth.token();
    let tab_future = use_resource(move || {
        let id = tab_id_for_future.clone();
        let tkn = token.clone();
        async move {
            if let Some(t) = tkn {
                crate::server::functions::orders::get_tab_orders(t, id).await
            } else {
                Err(dioxus::prelude::ServerFnError::new("Não autenticado"))
            }
        }
    });

    let navigator = use_navigator();

    rsx! {
        div { class: "space-y-6",
            // Header with back button
            div { class: "flex items-center gap-4",
                button {
                    class: "p-2 bg-gray-100 rounded-lg hover:bg-gray-200",
                    onclick: move |_| navigator.go_back(),
                    svg { class: "w-5 h-5 text-gray-600", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                        path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M15 19l-7-7 7-7" }
                    }
                }
                div {
                    h1 { class: "text-2xl font-bold text-gray-900", "Novo Pedido" }
                    p { class: "text-gray-500", "Comanda: {tab_id_display}" }
                }
            }

            // Current orders for this tab
            div { class: "bg-white rounded-xl shadow-sm p-4",
                h2 { class: "text-lg font-semibold text-gray-800 mb-4", "Pedidos Anteriores" }

                match &*tab_future.read() {
                    Some(Ok(orders)) if !orders.is_empty() => rsx! {
                        div { class: "space-y-3",
                            for order in orders {
                                div { class: "p-3 bg-gray-50 rounded-lg",
                                    div { class: "flex items-center justify-between",
                                        span { class: "font-medium", "Pedido #{order.order_number}" }
                                        crate::components::orders::OrderStatusBadge { status: order.status }
                                    }
                                    p { class: "text-sm text-gray-500 mt-1",
                                        "{order.items.len()} item(s) - R$ {order.subtotal}"
                                    }
                                }
                            }
                        }
                    },
                    Some(Ok(_)) => rsx! {
                        p { class: "text-gray-500", "Nenhum pedido ainda" }
                    },
                    Some(Err(_)) => rsx! {
                        p { class: "text-red-500", "Erro ao carregar pedidos" }
                    },
                    None => rsx! {
                        Skeleton { class: "h-20 w-full".to_string() }
                    },
                }
            }

            // Menu items for ordering
            div { class: "bg-white rounded-xl shadow-sm p-4",
                h2 { class: "text-lg font-semibold text-gray-800 mb-4", "Adicionar Itens" }

                match &*menu_future.read() {
                    Some(Ok(items)) => rsx! {
                        div { class: "grid grid-cols-1 sm:grid-cols-2 gap-3",
                            for item in items {
                                button {
                                    class: "p-4 border border-gray-200 rounded-lg text-left hover:border-blue-500 hover:bg-blue-50 transition-colors",
                                    div { class: "flex justify-between",
                                        span { class: "font-medium text-gray-800", "{item.name}" }
                                        span { class: "font-bold text-blue-600", "R$ {item.effective_price}" }
                                    }
                                    if let Some(ref desc) = item.description {
                                        p { class: "text-sm text-gray-500 mt-1 line-clamp-1", "{desc}" }
                                    }
                                }
                            }
                        }
                    },
                    Some(Err(_)) => rsx! {
                        p { class: "text-red-500", "Erro ao carregar cardápio" }
                    },
                    None => rsx! {
                        div { class: "grid grid-cols-1 sm:grid-cols-2 gap-3",
                            for _ in 0..6 {
                                Skeleton { class: "h-20 w-full rounded-lg".to_string() }
                            }
                        }
                    },
                }
            }

            // TODO: Add cart and send order functionality
            div { class: "bg-yellow-50 border border-yellow-200 rounded-xl p-4",
                p { class: "text-yellow-800 text-sm",
                    "Funcionalidade de carrinho e envio de pedido será implementada na próxima iteração."
                }
            }
        }
    }
}
