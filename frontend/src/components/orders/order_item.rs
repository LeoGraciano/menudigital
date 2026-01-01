//! Order Item Row Component
//!
//! Displays a single item within an order.

use dioxus::prelude::*;
use menudigital_shared::models::order::{OrderDestination, OrderItemResponse};

use super::OrderStatusBadge;

#[derive(Props, Clone, PartialEq)]
pub struct OrderItemRowProps {
    pub item: OrderItemResponse,
    #[props(default = false)]
    pub show_status: bool,
}

#[component]
pub fn OrderItemRow(props: OrderItemRowProps) -> Element {
    let item = &props.item;

    let destination_badge = match item.destination {
        OrderDestination::Kitchen => Some(("bg-orange-100", "text-orange-700", "Cozinha")),
        OrderDestination::Bar => Some(("bg-purple-100", "text-purple-700", "Bar")),
        OrderDestination::Both => None,
    };

    rsx! {
        div { class: "flex items-start gap-3 py-2",
            // Quantity badge
            div { class: "flex-shrink-0 w-8 h-8 bg-gray-100 rounded-lg flex items-center justify-center",
                span { class: "text-sm font-bold text-gray-700",
                    "{item.quantity}x"
                }
            }

            // Item details
            div { class: "flex-grow min-w-0",
                div { class: "flex items-center gap-2",
                    span { class: "font-medium text-gray-800 truncate",
                        "{item.menu_item_name}"
                    }

                    // Destination badge
                    if let Some((bg, text, label)) = destination_badge {
                        span { class: "flex-shrink-0 px-1.5 py-0.5 text-xs rounded {bg} {text}",
                            "{label}"
                        }
                    }
                }

                // Notes
                if let Some(ref notes) = item.notes {
                    p { class: "text-sm text-gray-500 mt-0.5",
                        "Obs: {notes}"
                    }
                }

                // Status (if showing)
                if props.show_status {
                    div { class: "mt-1",
                        OrderStatusBadge { status: item.status }
                    }
                }
            }

            // Price
            div { class: "flex-shrink-0 text-right",
                span { class: "font-medium text-gray-800",
                    "R$ {item.total_price}"
                }
            }
        }
    }
}
