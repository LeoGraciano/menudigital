//! Table Status Badge Component
//!
//! Displays the status of a table with appropriate styling.

use dioxus::prelude::*;
use menudigital_shared::models::table::TableStatus;

#[derive(Props, Clone, PartialEq)]
pub struct TableStatusBadgeProps {
    pub status: TableStatus,
    #[props(default = false)]
    pub show_text: bool,
}

#[component]
pub fn TableStatusBadge(props: TableStatusBadgeProps) -> Element {
    let (bg_color, text_color, text) = match props.status {
        TableStatus::Available => ("bg-green-100", "text-green-800", "Disponível"),
        TableStatus::Occupied => ("bg-blue-100", "text-blue-800", "Ocupada"),
        TableStatus::Reserved => ("bg-yellow-100", "text-yellow-800", "Reservada"),
        TableStatus::Inactive => ("bg-gray-100", "text-gray-800", "Inativa"),
    };

    if props.show_text {
        rsx! {
            span {
                class: "inline-flex items-center px-2.5 py-0.5 rounded-full text-xs font-medium {bg_color} {text_color}",
                "{text}"
            }
        }
    } else {
        // Just a colored dot
        let dot_color = match props.status {
            TableStatus::Available => "bg-green-500",
            TableStatus::Occupied => "bg-blue-500",
            TableStatus::Reserved => "bg-yellow-500",
            TableStatus::Inactive => "bg-gray-400",
        };

        rsx! {
            span {
                class: "inline-block w-3 h-3 rounded-full {dot_color}",
                title: "{text}",
            }
        }
    }
}
