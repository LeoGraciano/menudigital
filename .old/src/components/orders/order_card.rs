//! Order Card Component
//!
//! Displays an order with its items and actions.

use crate::shared::models::order::{OrderDestination, OrderResponse, OrderStatus};
use chrono::{DateTime, Utc};
use dioxus::prelude::*;

use super::{OrderItemRow, OrderStatusBadge};

/// Format elapsed time from an ISO timestamp to a human-readable string
fn format_elapsed_time(created_at: &str) -> String {
    let Ok(start_time) = DateTime::parse_from_rfc3339(created_at) else {
        return "—".to_string();
    };

    let now = Utc::now();
    let elapsed = now.signed_duration_since(start_time.with_timezone(&Utc));

    let minutes = elapsed.num_minutes();
    if minutes < 0 {
        return "—".to_string();
    }

    if minutes < 1 {
        "agora".to_string()
    } else if minutes < 60 {
        format!("há {}min", minutes)
    } else {
        let hours = minutes / 60;
        let mins = minutes % 60;
        if mins == 0 {
            format!("há {}h", hours)
        } else {
            format!("há {}h {}min", hours, mins)
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct OrderCardProps {
    pub order: OrderResponse,
    #[props(default)]
    pub on_click: Option<EventHandler<OrderResponse>>,
    #[props(default)]
    pub on_deliver: Option<EventHandler<String>>,
    #[props(default = false)]
    pub compact: bool,
}

#[component]
pub fn OrderCard(props: OrderCardProps) -> Element {
    let order = &props.order;

    let border_color = match order.status {
        OrderStatus::Pending => "border-gray-300",
        OrderStatus::Confirmed => "border-blue-300",
        OrderStatus::Preparing => "border-orange-300",
        OrderStatus::Ready => "border-green-400 border-2",
        OrderStatus::Delivered => "border-emerald-300",
        OrderStatus::Cancelled | OrderStatus::Rejected => "border-red-300",
    };

    let destination_icon = match order.destination {
        OrderDestination::Kitchen => rsx! {
            svg { class: "w-4 h-4 text-orange-600", fill: "currentColor", view_box: "0 0 20 20",
                path { fill_rule: "evenodd", d: "M3.172 5.172a4 4 0 015.656 0L10 6.343l1.172-1.171a4 4 0 115.656 5.656L10 17.657l-6.828-6.829a4 4 0 010-5.656z", clip_rule: "evenodd" }
            }
        },
        OrderDestination::Bar => rsx! {
            svg { class: "w-4 h-4 text-purple-600", fill: "currentColor", view_box: "0 0 20 20",
                path { d: "M5 3a2 2 0 00-2 2v2a2 2 0 002 2h2a2 2 0 002-2V5a2 2 0 00-2-2H5zM5 11a2 2 0 00-2 2v2a2 2 0 002 2h2a2 2 0 002-2v-2a2 2 0 00-2-2H5zM11 5a2 2 0 012-2h2a2 2 0 012 2v2a2 2 0 01-2 2h-2a2 2 0 01-2-2V5zM14 11a1 1 0 011 1v1h1a1 1 0 110 2h-1v1a1 1 0 11-2 0v-1h-1a1 1 0 110-2h1v-1a1 1 0 011-1z" }
            }
        },
        OrderDestination::Both => rsx! {
            svg { class: "w-4 h-4 text-gray-600", fill: "currentColor", view_box: "0 0 20 20",
                path { d: "M5 3a2 2 0 00-2 2v2a2 2 0 002 2h2a2 2 0 002-2V5a2 2 0 00-2-2H5zM5 11a2 2 0 00-2 2v2a2 2 0 002 2h2a2 2 0 002-2v-2a2 2 0 00-2-2H5zM11 5a2 2 0 012-2h2a2 2 0 012 2v2a2 2 0 01-2 2h-2a2 2 0 01-2-2V5zM11 13a2 2 0 012-2h2a2 2 0 012 2v2a2 2 0 01-2 2h-2a2 2 0 01-2-2v-2z" }
            }
        },
    };

    let order_clone = order.clone();
    let on_click = props.on_click;

    let handle_click = move |_| {
        if let Some(handler) = &on_click {
            handler.call(order_clone.clone());
        }
    };

    // Table info
    let table_info = if let Some(num) = order.table_number {
        if let Some(ref name) = order.table_name {
            format!("Mesa {} - {}", num, name)
        } else {
            format!("Mesa {}", num)
        }
    } else {
        "Balcão".to_string()
    };

    if props.compact {
        // Compact view for quick overview
        rsx! {
            div {
                class: "p-3 rounded-lg border {border_color} bg-white cursor-pointer hover:shadow-md transition-shadow",
                onclick: handle_click,

                div { class: "flex items-center justify-between mb-2",
                    div { class: "flex items-center gap-2",
                        span { class: "font-bold text-gray-800", "#{order.order_number}" }
                        {destination_icon}
                    }
                    OrderStatusBadge { status: order.status }
                }

                div { class: "text-sm text-gray-600 mb-1",
                    "{table_info}"
                }

                div { class: "flex items-center justify-between",
                    span { class: "text-sm text-gray-500",
                        "{order.items.len()} item(s)"
                    }
                    span { class: "font-medium text-gray-800",
                        "R$ {order.subtotal}"
                    }
                }
            }
        }
    } else {
        // Full card view
        let order_id = order.id.clone();
        let on_deliver = props.on_deliver;

        rsx! {
            div {
                class: "rounded-xl border {border_color} bg-white shadow-sm overflow-hidden",

                // Header
                div { class: "p-4 border-b border-gray-100",
                    div { class: "flex items-center justify-between",
                        div { class: "flex items-center gap-3",
                            span { class: "text-xl font-bold text-gray-800", "#{order.order_number}" }
                            {destination_icon}
                            OrderStatusBadge { status: order.status, large: true }
                        }

                        // Time since creation
                        span { class: "text-sm text-gray-500",
                            "{format_elapsed_time(&order.created_at)}"
                        }
                    }

                    div { class: "flex items-center justify-between mt-2",
                        div { class: "text-sm text-gray-600",
                            span { class: "font-medium", "{table_info}" }
                            if let Some(ref name) = order.customer_name {
                                span { class: "text-gray-400 mx-2", "|" }
                                span { "{name}" }
                            }
                        }
                    }
                }

                // Items
                div { class: "p-4",
                    div { class: "divide-y divide-gray-100",
                        for item in &order.items {
                            OrderItemRow {
                                key: "{item.id}",
                                item: item.clone(),
                                show_status: false,
                            }
                        }
                    }

                    // Notes
                    if let Some(ref notes) = order.notes {
                        div { class: "mt-3 p-3 bg-yellow-50 rounded-lg",
                            p { class: "text-sm text-yellow-800",
                                span { class: "font-medium", "Obs: " }
                                "{notes}"
                            }
                        }
                    }
                }

                // Footer with total and actions
                div { class: "p-4 bg-gray-50 border-t border-gray-100",
                    div { class: "flex items-center justify-between",
                        div {
                            span { class: "text-sm text-gray-500", "Total" }
                            p { class: "text-xl font-bold text-gray-800",
                                "R$ {order.subtotal}"
                            }
                        }

                        // Action button (for Ready orders - mark as delivered)
                        if order.status == OrderStatus::Ready {
                            if let Some(handler) = on_deliver {
                                button {
                                    class: "px-4 py-2 bg-green-600 text-white rounded-lg font-medium hover:bg-green-700 transition-colors flex items-center gap-2",
                                    onclick: move |_| handler.call(order_id.clone()),

                                    svg { class: "w-5 h-5", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                        path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M5 13l4 4L19 7" }
                                    }
                                    "Entregar"
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}
