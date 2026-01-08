//! Table Map Component
//!
//! Displays tables in a grid/map layout for quick overview.

use crate::shared::models::table::{TableResponse, TableStatus};
use dioxus::prelude::*;

use super::TableCard;
use crate::server::functions::tables::TablesSummary;

#[derive(Props, Clone, PartialEq)]
pub struct TableMapProps {
    pub tables: Vec<TableResponse>,
    #[props(default)]
    pub summary: Option<TablesSummary>,
    #[props(default)]
    pub on_table_click: Option<EventHandler<TableResponse>>,
    #[props(default)]
    pub filter: Option<TableStatus>,
    #[props(default = false)]
    pub compact_view: bool,
}

#[component]
pub fn TableMap(props: TableMapProps) -> Element {
    // Filter tables based on status filter
    let filtered_tables: Vec<_> = if let Some(filter) = props.filter {
        props
            .tables
            .iter()
            .filter(|t| t.status == filter)
            .cloned()
            .collect()
    } else {
        props.tables.clone()
    };

    // Sort tables by number
    let mut sorted_tables = filtered_tables;
    sorted_tables.sort_by_key(|t| t.number);

    rsx! {
        div { class: "space-y-4",
            // Summary bar (if provided)
            if let Some(ref summary) = props.summary {
                TablesSummaryBar { summary: summary.clone() }
            }

            // Tables grid
            div {
                class: if props.compact_view {
                    "grid grid-cols-4 sm:grid-cols-6 md:grid-cols-8 gap-2"
                } else {
                    "grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4 gap-4"
                },

                for table in sorted_tables {
                    TableCard {
                        key: "{table.id}",
                        table: table.clone(),
                        compact: props.compact_view,
                        on_click: props.on_table_click.clone(),
                    }
                }
            }

            // Empty state
            if props.tables.is_empty() {
                div { class: "text-center py-12",
                    svg {
                        class: "w-16 h-16 mx-auto text-gray-400 mb-4",
                        fill: "none",
                        stroke: "currentColor",
                        view_box: "0 0 24 24",
                        path {
                            stroke_linecap: "round",
                            stroke_linejoin: "round",
                            stroke_width: "1.5",
                            d: "M4 6h16M4 10h16M4 14h16M4 18h16"
                        }
                    }
                    p { class: "text-gray-500 text-lg",
                        "Nenhuma mesa cadastrada"
                    }
                }
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
struct TablesSummaryBarProps {
    summary: TablesSummary,
}

#[component]
fn TablesSummaryBar(props: TablesSummaryBarProps) -> Element {
    let summary = &props.summary;

    rsx! {
        div { class: "bg-white rounded-xl shadow-sm p-4 mb-4",
            div { class: "grid grid-cols-2 sm:grid-cols-4 lg:grid-cols-7 gap-4",
                // Total
                SummaryItem {
                    label: "Total".to_string(),
                    value: summary.total,
                    color: "text-gray-800".to_string(),
                }

                // Available
                SummaryItem {
                    label: "Disponíveis".to_string(),
                    value: summary.available,
                    color: "text-green-600".to_string(),
                }

                // Occupied
                SummaryItem {
                    label: "Ocupadas".to_string(),
                    value: summary.occupied,
                    color: "text-blue-600".to_string(),
                }

                // Reserved
                SummaryItem {
                    label: "Reservadas".to_string(),
                    value: summary.reserved,
                    color: "text-yellow-600".to_string(),
                }

                // Awaiting payment
                SummaryItem {
                    label: "Aguard. Pagto".to_string(),
                    value: summary.awaiting_payment,
                    color: "text-purple-600".to_string(),
                }

                // With pending orders
                SummaryItem {
                    label: "Pedidos Pend.".to_string(),
                    value: summary.with_pending_orders,
                    color: "text-orange-600".to_string(),
                }

                // Total revenue
                div { class: "text-center",
                    p { class: "text-xs text-gray-500 uppercase tracking-wide",
                        "Faturamento"
                    }
                    p { class: "text-lg font-bold text-green-600",
                        "R$ {summary.total_revenue}"
                    }
                }
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
struct SummaryItemProps {
    label: String,
    value: i32,
    color: String,
}

#[component]
fn SummaryItem(props: SummaryItemProps) -> Element {
    rsx! {
        div { class: "text-center",
            p { class: "text-xs text-gray-500 uppercase tracking-wide",
                "{props.label}"
            }
            p { class: "text-2xl font-bold {props.color}",
                "{props.value}"
            }
        }
    }
}

/// Filter buttons for table status
#[derive(Props, Clone, PartialEq)]
pub struct TableFilterProps {
    #[props(default)]
    pub current_filter: Option<TableStatus>,
    pub on_filter_change: EventHandler<Option<TableStatus>>,
}

#[component]
pub fn TableFilter(props: TableFilterProps) -> Element {
    let filters = [
        (None, "Todas"),
        (Some(TableStatus::Available), "Disponíveis"),
        (Some(TableStatus::Occupied), "Ocupadas"),
        (Some(TableStatus::Reserved), "Reservadas"),
    ];

    rsx! {
        div { class: "flex flex-wrap gap-2",
            for (status, label) in filters {
                button {
                    class: if props.current_filter == status {
                        "px-4 py-2 rounded-lg text-sm font-medium bg-blue-600 text-white"
                    } else {
                        "px-4 py-2 rounded-lg text-sm font-medium bg-gray-100 text-gray-700 hover:bg-gray-200"
                    },
                    onclick: {
                        let on_change = props.on_filter_change.clone();
                        move |_| on_change.call(status)
                    },
                    "{label}"
                }
            }
        }
    }
}

/// View toggle (compact/full)
#[derive(Props, Clone, PartialEq)]
pub struct ViewToggleProps {
    pub compact: bool,
    pub on_toggle: EventHandler<bool>,
}

#[component]
pub fn ViewToggle(props: ViewToggleProps) -> Element {
    rsx! {
        div { class: "flex items-center gap-2 bg-gray-100 rounded-lg p-1",
            // Grid view (compact)
            button {
                class: if props.compact {
                    "p-2 rounded-md bg-white shadow-sm"
                } else {
                    "p-2 rounded-md text-gray-500 hover:text-gray-700"
                },
                onclick: {
                    let on_toggle = props.on_toggle.clone();
                    move |_| on_toggle.call(true)
                },
                svg {
                    class: "w-5 h-5",
                    fill: "none",
                    stroke: "currentColor",
                    view_box: "0 0 24 24",
                    path {
                        stroke_linecap: "round",
                        stroke_linejoin: "round",
                        stroke_width: "2",
                        d: "M4 6a2 2 0 012-2h2a2 2 0 012 2v2a2 2 0 01-2 2H6a2 2 0 01-2-2V6zM14 6a2 2 0 012-2h2a2 2 0 012 2v2a2 2 0 01-2 2h-2a2 2 0 01-2-2V6zM4 16a2 2 0 012-2h2a2 2 0 012 2v2a2 2 0 01-2 2H6a2 2 0 01-2-2v-2zM14 16a2 2 0 012-2h2a2 2 0 012 2v2a2 2 0 01-2 2h-2a2 2 0 01-2-2v-2z"
                    }
                }
            }

            // List view (full)
            button {
                class: if !props.compact {
                    "p-2 rounded-md bg-white shadow-sm"
                } else {
                    "p-2 rounded-md text-gray-500 hover:text-gray-700"
                },
                onclick: {
                    let on_toggle = props.on_toggle.clone();
                    move |_| on_toggle.call(false)
                },
                svg {
                    class: "w-5 h-5",
                    fill: "none",
                    stroke: "currentColor",
                    view_box: "0 0 24 24",
                    path {
                        stroke_linecap: "round",
                        stroke_linejoin: "round",
                        stroke_width: "2",
                        d: "M4 6h16M4 10h16M4 14h16M4 18h16"
                    }
                }
            }
        }
    }
}
