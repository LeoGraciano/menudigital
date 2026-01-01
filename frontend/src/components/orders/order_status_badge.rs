//! Order Status Badge Component
//!
//! Displays the status of an order with appropriate styling.

use dioxus::prelude::*;
use menudigital_shared::models::order::OrderStatus;

#[derive(Props, Clone, PartialEq)]
pub struct OrderStatusBadgeProps {
    pub status: OrderStatus,
    #[props(default = false)]
    pub large: bool,
}

#[component]
pub fn OrderStatusBadge(props: OrderStatusBadgeProps) -> Element {
    let (bg_color, text_color, text) = match props.status {
        OrderStatus::Pending => ("bg-gray-100", "text-gray-800", "Pendente"),
        OrderStatus::Confirmed => ("bg-blue-100", "text-blue-800", "Confirmado"),
        OrderStatus::Preparing => ("bg-orange-100", "text-orange-800", "Preparando"),
        OrderStatus::Ready => ("bg-green-100", "text-green-800", "Pronto"),
        OrderStatus::Delivered => ("bg-emerald-100", "text-emerald-800", "Entregue"),
        OrderStatus::Cancelled => ("bg-red-100", "text-red-800", "Cancelado"),
        OrderStatus::Rejected => ("bg-red-100", "text-red-800", "Rejeitado"),
    };

    let size_class = if props.large {
        "px-3 py-1.5 text-sm"
    } else {
        "px-2 py-0.5 text-xs"
    };

    rsx! {
        span {
            class: "inline-flex items-center rounded-full font-medium {bg_color} {text_color} {size_class}",
            // Status icon
            {match props.status {
                OrderStatus::Pending => rsx! {
                    svg { class: "w-3 h-3 mr-1", fill: "currentColor", view_box: "0 0 20 20",
                        path { fill_rule: "evenodd", d: "M10 18a8 8 0 100-16 8 8 0 000 16zm1-12a1 1 0 10-2 0v4a1 1 0 00.293.707l2.828 2.829a1 1 0 101.415-1.415L11 9.586V6z", clip_rule: "evenodd" }
                    }
                },
                OrderStatus::Confirmed => rsx! {
                    svg { class: "w-3 h-3 mr-1", fill: "currentColor", view_box: "0 0 20 20",
                        path { fill_rule: "evenodd", d: "M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z", clip_rule: "evenodd" }
                    }
                },
                OrderStatus::Preparing => rsx! {
                    svg { class: "w-3 h-3 mr-1 animate-spin", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                        path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M4 4v5h.582m15.356 2A8.001 8.001 0 004.582 9m0 0H9m11 11v-5h-.581m0 0a8.003 8.003 0 01-15.357-2m15.357 2H15" }
                    }
                },
                OrderStatus::Ready => rsx! {
                    svg { class: "w-3 h-3 mr-1", fill: "currentColor", view_box: "0 0 20 20",
                        path { d: "M9.049 2.927c.3-.921 1.603-.921 1.902 0l1.07 3.292a1 1 0 00.95.69h3.462c.969 0 1.371 1.24.588 1.81l-2.8 2.034a1 1 0 00-.364 1.118l1.07 3.292c.3.921-.755 1.688-1.54 1.118l-2.8-2.034a1 1 0 00-1.175 0l-2.8 2.034c-.784.57-1.838-.197-1.539-1.118l1.07-3.292a1 1 0 00-.364-1.118L2.98 8.72c-.783-.57-.38-1.81.588-1.81h3.461a1 1 0 00.951-.69l1.07-3.292z" }
                    }
                },
                OrderStatus::Delivered => rsx! {
                    svg { class: "w-3 h-3 mr-1", fill: "currentColor", view_box: "0 0 20 20",
                        path { fill_rule: "evenodd", d: "M10 18a8 8 0 100-16 8 8 0 000 16zm3.707-9.293a1 1 0 00-1.414-1.414L9 10.586 7.707 9.293a1 1 0 00-1.414 1.414l2 2a1 1 0 001.414 0l4-4z", clip_rule: "evenodd" }
                    }
                },
                OrderStatus::Cancelled | OrderStatus::Rejected => rsx! {
                    svg { class: "w-3 h-3 mr-1", fill: "currentColor", view_box: "0 0 20 20",
                        path { fill_rule: "evenodd", d: "M10 18a8 8 0 100-16 8 8 0 000 16zM8.707 7.293a1 1 0 00-1.414 1.414L8.586 10l-1.293 1.293a1 1 0 101.414 1.414L10 11.414l1.293 1.293a1 1 0 001.414-1.414L11.414 10l1.293-1.293a1 1 0 00-1.414-1.414L10 8.586 8.707 7.293z", clip_rule: "evenodd" }
                    }
                },
            }}
            "{text}"
        }
    }
}
