//! Table Card Component
//!
//! Displays a table with its status and session information.

use crate::shared::models::table::{TableResponse, TableStatus};
use chrono::{DateTime, Utc};
use dioxus::prelude::*;

use super::TableStatusBadge;

/// Format elapsed time from an ISO timestamp to a human-readable string
fn format_elapsed_time(started_at: &str) -> String {
    let Ok(start_time) = DateTime::parse_from_rfc3339(started_at) else {
        return "—".to_string();
    };

    let now = Utc::now();
    let elapsed = now.signed_duration_since(start_time.with_timezone(&Utc));

    let minutes = elapsed.num_minutes();
    if minutes < 0 {
        return "—".to_string();
    }

    if minutes < 60 {
        format!("{}min", minutes)
    } else {
        let hours = minutes / 60;
        let mins = minutes % 60;
        if mins == 0 {
            format!("{}h", hours)
        } else {
            format!("{}h {}min", hours, mins)
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct TableCardProps {
    pub table: TableResponse,
    #[props(default)]
    pub on_click: Option<EventHandler<TableResponse>>,
    #[props(default = false)]
    pub compact: bool,
}

#[component]
pub fn TableCard(props: TableCardProps) -> Element {
    let table = &props.table;

    let border_color = match table.status {
        TableStatus::Available => "border-green-300 hover:border-green-500",
        TableStatus::Occupied => "border-blue-300 hover:border-blue-500",
        TableStatus::Reserved => "border-yellow-300 hover:border-yellow-500",
        TableStatus::Inactive => "border-gray-300",
    };

    let bg_color = match table.status {
        TableStatus::Available => "bg-green-50",
        TableStatus::Occupied => "bg-blue-50",
        TableStatus::Reserved => "border-yellow-50",
        TableStatus::Inactive => "bg-gray-50 opacity-60",
    };

    let is_clickable = table.status != TableStatus::Inactive;
    let cursor = if is_clickable {
        "cursor-pointer"
    } else {
        "cursor-not-allowed"
    };

    let table_clone = table.clone();
    let on_click = props.on_click;

    let handle_click = move |_| {
        if is_clickable
            && let Some(handler) = &on_click {
                handler.call(table_clone.clone());
            }
    };

    // Format table name/number
    let table_display = if let Some(ref name) = table.name {
        format!("{} ({})", name, table.number)
    } else {
        format!("Mesa {}", table.number)
    };

    if props.compact {
        // Compact view for map grid
        rsx! {
            div {
                class: "relative p-3 rounded-lg border-2 {border_color} {bg_color} {cursor} transition-all",
                onclick: handle_click,

                // Table number
                div { class: "text-center",
                    span { class: "text-lg font-bold text-gray-800",
                        "{table.number}"
                    }
                }

                // Status indicator
                div { class: "absolute top-1 right-1",
                    TableStatusBadge { status: table.status }
                }

                // Pending orders indicator
                if let Some(ref session) = table.active_session {
                    if session.pending_orders > 0 {
                        div { class: "absolute -top-1 -left-1 w-5 h-5 bg-red-500 rounded-full flex items-center justify-center",
                            span { class: "text-xs text-white font-bold",
                                "{session.pending_orders}"
                            }
                        }
                    }
                }
            }
        }
    } else {
        // Full card view
        rsx! {
            div {
                class: "p-4 rounded-xl border-2 {border_color} {bg_color} {cursor} transition-all shadow-sm hover:shadow-md",
                onclick: handle_click,

                // Header
                div { class: "flex items-center justify-between mb-3",
                    h3 { class: "text-lg font-semibold text-gray-800",
                        "{table_display}"
                    }
                    TableStatusBadge { status: table.status, show_text: true }
                }

                // Capacity
                div { class: "flex items-center gap-1 text-sm text-gray-600 mb-2",
                    // People icon
                    svg {
                        class: "w-4 h-4",
                        fill: "none",
                        stroke: "currentColor",
                        view_box: "0 0 24 24",
                        path {
                            stroke_linecap: "round",
                            stroke_linejoin: "round",
                            stroke_width: "2",
                            d: "M17 20h5v-2a3 3 0 00-5.356-1.857M17 20H7m10 0v-2c0-.656-.126-1.283-.356-1.857M7 20H2v-2a3 3 0 015.356-1.857M7 20v-2c0-.656.126-1.283.356-1.857m0 0a5.002 5.002 0 019.288 0M15 7a3 3 0 11-6 0 3 3 0 016 0zm6 3a2 2 0 11-4 0 2 2 0 014 0zM7 10a2 2 0 11-4 0 2 2 0 014 0z"
                        }
                    }
                    span { "Capacidade: {table.capacity}" }
                }

                // Session info (if occupied)
                if let Some(ref session) = table.active_session {
                    div { class: "mt-3 pt-3 border-t border-gray-200",
                        // Customer name
                        if let Some(ref name) = session.customer_name {
                            div { class: "text-sm text-gray-700 font-medium mb-1",
                                "{name}"
                            }
                        }

                        // Customer count and time
                        div { class: "flex items-center justify-between text-sm text-gray-600",
                            span { "{session.customer_count} pessoa(s)" }
                            span { class: "text-gray-500",
                                "{format_elapsed_time(&session.started_at)}"
                            }
                        }

                        // Total and pending orders
                        div { class: "flex items-center justify-between mt-2",
                            span { class: "text-lg font-bold text-gray-800",
                                "R$ {session.total_amount}"
                            }
                            if session.pending_orders > 0 {
                                span { class: "inline-flex items-center px-2 py-1 rounded-full text-xs font-medium bg-orange-100 text-orange-800",
                                    "{session.pending_orders} pedido(s) pendente(s)"
                                }
                            }
                        }

                        // Awaiting payment indicator
                        if session.tab_status == crate::shared::models::tab::TabStatus::AwaitingPayment {
                            div { class: "mt-2 p-2 bg-yellow-100 rounded-lg text-center",
                                span { class: "text-sm font-medium text-yellow-800",
                                    "Aguardando pagamento"
                                }
                            }
                        }
                    }
                } else if table.status == TableStatus::Reserved {
                    div { class: "mt-3 pt-3 border-t border-gray-200",
                        div { class: "text-sm text-yellow-700",
                            "Mesa reservada"
                        }
                    }
                }
            }
        }
    }
}
