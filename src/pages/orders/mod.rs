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
                    // Note: Dioxus Fullstack uses Server Functions and SSE for real-time updates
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
    use crate::server::functions::orders::create_order;
    use crate::shared::models::order::{CreateOrderItemRequest, CreateOrderRequest};
    use crate::stores::cart::use_cart;
    // use rust_decimal::Decimal; // TODO: Usar quando necessário

    // Require waiter persona or admin/manager role
    use_auth_guard_with_persona("waiter");

    let auth = use_auth();
    let toast = use_toast();
    let mut cart = use_cart();
    let navigator = use_navigator();

    // Set tab_id in cart when component mounts
    let tab_id_for_cart = tab_id.clone();
    use_effect(move || {
        cart.set_tab_id(Some(tab_id_for_cart.clone()));
    });

    let tab_id_display = tab_id.clone();
    let tab_id_for_future = tab_id.clone();

    // State for sending order
    let mut is_sending = use_signal(|| false);
    let mut search_query = use_signal(String::new);
    let mut selected_category = use_signal(|| None::<String>);

    // Fetch menu items for ordering
    let menu_future = use_resource(move || {
        let tenant = "demo".to_string();
        async move {
            crate::server::functions::menu::get_public_menu_items(tenant, None, None, None).await
        }
    });

    // Fetch categories
    let categories_future = use_resource(move || {
        let tenant = "demo".to_string();
        async move { crate::server::functions::menu::get_public_categories(tenant, None).await }
    });

    // Fetch tab info
    let token = auth.token();
    let mut tab_future = use_resource(move || {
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

    // Handle send order
    let handle_send_order = {
        let token = auth.token();
        let tab_id = tab_id.clone();
        let mut cart = cart;
        let mut toast = toast;
        move |_| {
            let token = token.clone();
            let tab_id = tab_id.clone();
            let items = cart.items();

            if items.is_empty() {
                toast.error("Adicione itens ao carrinho antes de enviar");
                return;
            }

            is_sending.set(true);

            spawn(async move {
                let Some(tkn) = token else {
                    toast.error("Não autenticado");
                    is_sending.set(false);
                    return;
                };

                let request = CreateOrderRequest {
                    tab_id: tab_id.clone(),
                    items: items
                        .iter()
                        .map(|item| CreateOrderItemRequest {
                            menu_item_id: item.menu_item_id.clone(),
                            quantity: item.quantity,
                            notes: item.notes.clone(),
                        })
                        .collect(),
                    notes: None,
                };

                match create_order(tkn, request).await {
                    Ok(_order) => {
                        toast.success("Pedido enviado com sucesso!");
                        cart.clear();
                        tab_future.restart();
                    }
                    Err(e) => {
                        toast.error(format!("Erro ao enviar pedido: {}", e));
                    }
                }

                is_sending.set(false);
            });
        }
    };

    // Filter items by search and category
    use crate::shared::MenuItemResponse;
    let filter_items = |items: &[MenuItemResponse]| -> Vec<MenuItemResponse> {
        let query = search_query.read().to_lowercase();
        let cat = selected_category.read().clone();

        items
            .iter()
            .filter(|item| {
                // Filter by search
                let matches_search = query.is_empty()
                    || item.name.to_lowercase().contains(&query)
                    || item
                        .description
                        .as_ref()
                        .map_or(false, |d| d.to_lowercase().contains(&query));

                // Filter by category
                let matches_category = cat.is_none() || cat.as_ref() == Some(&item.category_id);

                matches_search && matches_category
            })
            .cloned()
            .collect()
    };

    rsx! {
        div { class: "flex flex-col lg:flex-row gap-6 min-h-[calc(100vh-200px)]",
            // Left side - Menu items
            div { class: "flex-1 space-y-4",
                // Header with back button
                div { class: "flex items-center gap-4",
                    button {
                        class: "p-2 bg-gray-100 rounded-lg hover:bg-gray-200",
                        onclick: move |_| {
                            cart.clear();
                            navigator.go_back();
                        },
                        svg { class: "w-5 h-5 text-gray-600", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                            path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M15 19l-7-7 7-7" }
                        }
                    }
                    div {
                        h1 { class: "text-2xl font-bold text-gray-900", "Novo Pedido" }
                        p { class: "text-gray-500", "Comanda: {tab_id_display}" }
                    }
                }

                // Search bar
                div { class: "relative",
                    svg { class: "absolute left-3 top-1/2 -translate-y-1/2 w-5 h-5 text-gray-400", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                        path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z" }
                    }
                    input {
                        r#type: "text",
                        class: "w-full pl-10 pr-4 py-3 border border-gray-200 rounded-xl focus:outline-none focus:ring-2 focus:ring-blue-500 focus:border-transparent",
                        placeholder: "Buscar item...",
                        value: "{search_query}",
                        oninput: move |e| search_query.set(e.value()),
                    }
                }

                // Category tabs
                match &*categories_future.read() {
                    Some(Ok(categories)) => rsx! {
                        div { class: "flex gap-2 overflow-x-auto pb-2",
                            button {
                                class: if selected_category.read().is_none() {
                                    "px-4 py-2 rounded-lg text-sm font-medium bg-blue-600 text-white whitespace-nowrap"
                                } else {
                                    "px-4 py-2 rounded-lg text-sm font-medium bg-white text-gray-700 hover:bg-gray-50 border border-gray-200 whitespace-nowrap"
                                },
                                onclick: move |_| selected_category.set(None),
                                "Todos"
                            }
                            for cat in categories {
                                button {
                                    key: "{cat.id}",
                                    class: if selected_category.read().as_ref() == Some(&cat.id) {
                                        "px-4 py-2 rounded-lg text-sm font-medium bg-blue-600 text-white whitespace-nowrap"
                                    } else {
                                        "px-4 py-2 rounded-lg text-sm font-medium bg-white text-gray-700 hover:bg-gray-50 border border-gray-200 whitespace-nowrap"
                                    },
                                    onclick: {
                                        let cat_id = cat.id.clone();
                                        move |_| selected_category.set(Some(cat_id.clone()))
                                    },
                                    "{cat.name}"
                                }
                            }
                        }
                    },
                    _ => rsx! {},
                }

                // Menu items grid
                div { class: "bg-white rounded-xl shadow-sm p-4",
                    match &*menu_future.read() {
                        Some(Ok(items)) => {
                            let filtered = filter_items(items);
                            if filtered.is_empty() {
                                rsx! {
                                    div { class: "text-center py-8",
                                        svg { class: "w-12 h-12 mx-auto text-gray-400 mb-4", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                            path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z" }
                                        }
                                        p { class: "text-gray-500", "Nenhum item encontrado" }
                                    }
                                }
                            } else {
                                rsx! {
                                    div { class: "grid grid-cols-1 sm:grid-cols-2 gap-3",
                                        for item in filtered {
                                            MenuItemCard {
                                                key: "{item.id}",
                                                item: item.clone(),
                                                quantity: cart.get_quantity(&item.id),
                                                on_add: {
                                                    let id = item.id.clone();
                                                    let name = item.name.clone();
                                                    let price = item.effective_price;
                                                    let image = item.image_url.clone();
                                                    let mut cart = cart;
                                                    let mut toast = toast;
                                                    move |_| {
                                                        cart.add_item(id.clone(), name.clone(), price, image.clone());
                                                        toast.success("Item adicionado ao carrinho");
                                                    }
                                                },
                                        on_remove: {
                                            let id = item.id.clone();
                                            let mut cart = cart;
                                            move |_| cart.remove_item(&id)
                                        },
                                            }
                                        }
                                    }
                                }
                            }
                        },
                        Some(Err(e)) => rsx! {
                            div { class: "text-center py-8",
                                p { class: "text-red-500", "Erro ao carregar cardápio: {e}" }
                            }
                        },
                        None => rsx! {
                            div { class: "grid grid-cols-1 sm:grid-cols-2 gap-3",
                                for _ in 0..6 {
                                    Skeleton { class: "h-24 w-full rounded-lg".to_string() }
                                }
                            }
                        },
                    }
                }
            }

            // Right side - Cart
            div { class: "lg:w-96 lg:sticky lg:top-4 lg:self-start",
                div { class: "bg-white rounded-xl shadow-sm overflow-hidden",
                    // Cart header
                    div { class: "p-4 bg-gray-50 border-b",
                        h2 { class: "text-lg font-semibold text-gray-800 flex items-center gap-2",
                            svg { class: "w-5 h-5", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M3 3h2l.4 2M7 13h10l4-8H5.4M7 13L5.4 5M7 13l-2.293 2.293c-.63.63-.184 1.707.707 1.707H17m0 0a2 2 0 100 4 2 2 0 000-4zm-8 2a2 2 0 11-4 0 2 2 0 014 0z" }
                            }
                            "Carrinho"
                            if !cart.is_empty() {
                                span { class: "ml-auto bg-blue-600 text-white text-xs px-2 py-1 rounded-full",
                                    "{cart.item_count()} itens"
                                }
                            }
                        }
                    }

                    // Cart items
                    div { class: "p-4 max-h-[400px] overflow-y-auto",
                        if cart.is_empty() {
                            div { class: "text-center py-8",
                                svg { class: "w-12 h-12 mx-auto text-gray-300 mb-4", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                    path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "1.5", d: "M3 3h2l.4 2M7 13h10l4-8H5.4M7 13L5.4 5M7 13l-2.293 2.293c-.63.63-.184 1.707.707 1.707H17m0 0a2 2 0 100 4 2 2 0 000-4zm-8 2a2 2 0 11-4 0 2 2 0 014 0z" }
                                }
                                p { class: "text-gray-400", "Carrinho vazio" }
                                p { class: "text-gray-400 text-sm", "Adicione itens do cardápio" }
                            }
                        } else {
                            div { class: "space-y-3",
                                for item in cart.items() {
                                    CartItemRow {
                                        key: "{item.menu_item_id}",
                                        item: item.clone(),
                                        on_increment: {
                                            let id = item.menu_item_id.clone();
                                            let name = item.name.clone();
                                            let price = item.price;
                                            let mut cart = cart;
                                            let mut toast = toast;
                                            move |_| {
                                                cart.add_item(id.clone(), name.clone(), price, None);
                                                toast.success("Item adicionado ao carrinho");
                                            }
                                        },
                                        on_decrement: {
                                            let id = item.menu_item_id.clone();
                                            let mut cart = cart;
                                            move |_| cart.remove_item(&id)
                                        },
                                        on_delete: {
                                            let id = item.menu_item_id.clone();
                                            move |_| cart.delete_item(&id)
                                        },
                                    }
                                }
                            }
                        }
                    }

                    // Cart footer with total and send button
                    if !cart.is_empty() {
                        div { class: "p-4 bg-gray-50 border-t space-y-4",
                            // Subtotal
                            div { class: "flex justify-between items-center",
                                span { class: "text-gray-600", "Subtotal" }
                                span { class: "text-xl font-bold text-gray-900", "R$ {cart.subtotal():.2}" }
                            }

                            // Send order button
                            button {
                                class: "w-full py-3 bg-green-600 text-white font-semibold rounded-xl hover:bg-green-700 disabled:bg-gray-400 disabled:cursor-not-allowed transition-colors flex items-center justify-center gap-2",
                                disabled: *is_sending.read(),
                                onclick: handle_send_order,
                                if *is_sending.read() {
                                    svg { class: "w-5 h-5 animate-spin", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                        circle { cx: "12", cy: "12", r: "10", stroke_width: "4", class: "opacity-25" }
                                        path { class: "opacity-75", fill: "currentColor", d: "M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z" }
                                    }
                                    "Enviando..."
                                } else {
                                    svg { class: "w-5 h-5", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                        path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M12 19l9 2-9-18-9 18 9-2zm0 0v-8" }
                                    }
                                    "Enviar Pedido"
                                }
                            }

                            // Clear cart button
                            button {
                                class: "w-full py-2 text-red-600 font-medium hover:bg-red-50 rounded-lg transition-colors",
                                onclick: move |_| cart.clear(),
                                "Limpar Carrinho"
                            }
                        }
                    }
                }

                // Previous orders (collapsible on mobile)
                div { class: "mt-4 bg-white rounded-xl shadow-sm overflow-hidden",
                    details { class: "group",
                        summary { class: "p-4 cursor-pointer flex items-center justify-between hover:bg-gray-50",
                            h3 { class: "font-semibold text-gray-800", "Pedidos Anteriores" }
                            svg { class: "w-5 h-5 text-gray-400 group-open:rotate-180 transition-transform", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M19 9l-7 7-7-7" }
                            }
                        }
                        div { class: "p-4 pt-0",
                            match &*tab_future.read() {
                                Some(Ok(orders)) if !orders.is_empty() => rsx! {
                                    div { class: "space-y-2",
                                        for order in orders {
                                            div { class: "p-3 bg-gray-50 rounded-lg",
                                                div { class: "flex items-center justify-between",
                                                    span { class: "font-medium text-sm", "Pedido #{order.order_number}" }
                                                    crate::components::orders::OrderStatusBadge { status: order.status }
                                                }
                                                p { class: "text-xs text-gray-500 mt-1",
                                                    "{order.items.len()} item(s) - R$ {order.subtotal}"
                                                }
                                            }
                                        }
                                    }
                                },
                                Some(Ok(_)) => rsx! {
                                    p { class: "text-gray-500 text-sm", "Nenhum pedido ainda" }
                                },
                                Some(Err(_)) => rsx! {
                                    p { class: "text-red-500 text-sm", "Erro ao carregar" }
                                },
                                None => rsx! {
                                    Skeleton { class: "h-16 w-full".to_string() }
                                },
                            }
                        }
                    }
                }
            }
        }
    }
}

// ============================================================================
// Cart Components
// ============================================================================

#[derive(Props, Clone, PartialEq)]
struct MenuItemCardProps {
    item: crate::shared::MenuItemResponse,
    quantity: i32,
    on_add: EventHandler<()>,
    on_remove: EventHandler<()>,
}

#[component]
fn MenuItemCard(props: MenuItemCardProps) -> Element {
    let item = &props.item;
    let has_in_cart = props.quantity > 0;

    let card_class = if has_in_cart {
        "p-4 border border-gray-200 rounded-xl hover:border-blue-300 transition-colors ring-2 ring-blue-500 bg-blue-50/50"
    } else {
        "p-4 border border-gray-200 rounded-xl hover:border-blue-300 transition-colors bg-white"
    };

    rsx! {
        div { class: "{card_class}",
            div { class: "flex justify-between items-start gap-2",
                div { class: "flex-1 min-w-0",
                    p { class: "font-medium text-gray-800 truncate", "{item.name}" }
                    if let Some(ref desc) = item.description {
                        p { class: "text-xs text-gray-500 mt-1 line-clamp-2", "{desc}" }
                    }
                    p { class: "font-bold text-blue-600 mt-2", "R$ {item.effective_price}" }
                }

                // Quantity controls or add button
                if has_in_cart {
                    div { class: "flex items-center gap-2 bg-white rounded-lg border border-gray-200",
                        button {
                            class: "p-2 hover:bg-gray-100 rounded-l-lg transition-colors",
                            onclick: move |_| props.on_remove.call(()),
                            svg { class: "w-4 h-4 text-gray-600", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M20 12H4" }
                            }
                        }
                        span { class: "px-3 font-semibold text-gray-800 min-w-[2rem] text-center",
                            "{props.quantity}"
                        }
                        button {
                            class: "p-2 hover:bg-gray-100 rounded-r-lg transition-colors",
                            onclick: move |_| props.on_add.call(()),
                            svg { class: "w-4 h-4 text-gray-600", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M12 4v16m8-8H4" }
                            }
                        }
                    }
                } else {
                    button {
                        class: "p-2 bg-blue-600 text-white rounded-lg hover:bg-blue-700 transition-colors flex-shrink-0",
                        onclick: move |_| props.on_add.call(()),
                        svg { class: "w-5 h-5", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                            path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M12 4v16m8-8H4" }
                        }
                    }
                }
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
struct CartItemRowProps {
    item: crate::stores::cart::CartItem,
    on_increment: EventHandler<()>,
    on_decrement: EventHandler<()>,
    on_delete: EventHandler<()>,
}

#[component]
fn CartItemRow(props: CartItemRowProps) -> Element {
    let item = &props.item;

    rsx! {
        div { class: "flex items-center gap-3 p-2 bg-gray-50 rounded-lg",
            // Item info
            div { class: "flex-1 min-w-0",
                p { class: "font-medium text-gray-800 text-sm truncate", "{item.name}" }
                p { class: "text-xs text-gray-500", "R$ {item.price} cada" }
            }

            // Quantity controls
            div { class: "flex items-center gap-1",
                button {
                    class: "p-1 hover:bg-gray-200 rounded transition-colors",
                    onclick: move |_| props.on_decrement.call(()),
                    svg { class: "w-4 h-4 text-gray-600", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                        path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M20 12H4" }
                    }
                }
                span { class: "px-2 font-semibold text-sm min-w-[1.5rem] text-center",
                    "{item.quantity}"
                }
                button {
                    class: "p-1 hover:bg-gray-200 rounded transition-colors",
                    onclick: move |_| props.on_increment.call(()),
                    svg { class: "w-4 h-4 text-gray-600", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                        path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M12 4v16m8-8H4" }
                    }
                }
            }

            // Total and delete
            div { class: "flex items-center gap-2",
                span { class: "font-semibold text-sm text-gray-800", "R$ {item.total():.2}" }
                button {
                    class: "p-1 text-red-500 hover:bg-red-50 rounded transition-colors",
                    onclick: move |_| props.on_delete.call(()),
                    svg { class: "w-4 h-4", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                        path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16" }
                    }
                }
            }
        }
    }
}
