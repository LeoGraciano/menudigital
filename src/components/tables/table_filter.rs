//! Table Filter Component
//!
//! Filter tabs for table status.

use crate::shared::models::table::TableStatus;
use dioxus::prelude::*;

#[derive(Props, Clone, PartialEq)]
pub struct TableFilterProps {
    /// Current filter
    pub current_filter: Option<TableStatus>,
    /// On filter change handler
    pub on_filter_change: EventHandler<Option<TableStatus>>,
}

#[component]
pub fn TableFilter(props: TableFilterProps) -> Element {
    let filters = [
        (None, "Todas", "bg-gray-100 text-gray-700"),
        (
            Some(TableStatus::Available),
            "Disponíveis",
            "bg-green-100 text-green-700",
        ),
        (
            Some(TableStatus::Occupied),
            "Ocupadas",
            "bg-blue-100 text-blue-700",
        ),
        (
            Some(TableStatus::Reserved),
            "Reservadas",
            "bg-yellow-100 text-yellow-700",
        ),
        (
            Some(TableStatus::Inactive),
            "Inativas",
            "bg-gray-100 text-gray-500",
        ),
    ];

    rsx! {
        div { class: "flex flex-wrap gap-2",
            for (status, label, color) in filters {
                button {
                    class: if props.current_filter == status {
                        format!("px-4 py-2 rounded-lg text-sm font-medium ring-2 ring-offset-2 ring-blue-500 {}", color)
                    } else {
                        format!("px-4 py-2 rounded-lg text-sm font-medium hover:opacity-80 {}", color)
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
