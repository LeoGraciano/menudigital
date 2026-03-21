//! Order History Screen (T4.6)
//!
//! Lists active orders for the authenticated user's unit.

use dioxus::prelude::*;

use ::api::shared::models::order::{OrderResponse, OrderStatus};

use crate::{client as api, state::{AuthStatus, use_auth}};

#[component]
pub fn OrderHistoryScreen() -> Element {
    let auth = use_auth();

    let mut orders = use_resource(move || {
        let status = auth();
        async move {
            let AuthStatus::LoggedIn(ref session) = status else {
                return Err("Not authenticated".to_string());
            };
            let unit_id = session.unit_id().ok_or("No unit assigned")?;
            api::get_orders(&session.access_token, unit_id).await.map_err(|e| e.to_string())
        }
    });

    rsx! {
        div { style: "padding:16px;",
            div { style: "display:flex;justify-content:space-between;align-items:center;margin-bottom:16px;",
                h2 { style: "font-size:20px;font-weight:bold;", "Pedidos Ativos" }
                button {
                    style: "padding:8px 16px;background:#2563eb;color:white;border:none;border-radius:6px;cursor:pointer;",
                    onclick: move |_| orders.restart(),
                    "Atualizar"
                }
            }

            match &*orders.read() {
                Some(Ok(list)) if list.is_empty() => rsx! {
                    div { style: "text-align:center;padding:32px;color:#6b7280;",
                        "Nenhum pedido ativo"
                    }
                },
                Some(Ok(list)) => rsx! {
                    div { style: "display:flex;flex-direction:column;gap:12px;",
                        for order in list.iter() {
                            OrderCard { order: order.clone() }
                        }
                    }
                },
                Some(Err(e)) => rsx! {
                    div { style: "color:#c00;padding:16px;", "Erro: {e}" }
                },
                None => rsx! {
                    div { style: "text-align:center;padding:32px;color:#6b7280;", "Carregando..." }
                },
            }
        }
    }
}

#[component]
fn OrderCard(order: OrderResponse) -> Element {
    let (bg_color, status_label) = match order.status {
        OrderStatus::Pending => ("#fef9c3", "Pendente"),
        OrderStatus::Confirmed => ("#dbeafe", "Confirmado"),
        OrderStatus::Preparing => ("#fce7f3", "Preparando"),
        OrderStatus::Ready => ("#d1fae5", "Pronto"),
        OrderStatus::Delivered => ("#f3f4f6", "Entregue"),
        OrderStatus::Cancelled => ("#fee2e2", "Cancelado"),
        OrderStatus::Rejected => ("#fee2e2", "Rejeitado"),
    };

    rsx! {
        div {
            style: "background:{bg_color};border-radius:10px;padding:16px;",

            div { style: "display:flex;justify-content:space-between;margin-bottom:8px;",
                div { style: "font-weight:bold;", "Pedido #{order.order_number}" }
                div {
                    style: "font-size:12px;padding:4px 8px;background:rgba(0,0,0,0.1);border-radius:12px;",
                    "{status_label}"
                }
            }

            if let Some(ref name) = order.table_name {
                div { style: "font-size:13px;color:#374151;margin-bottom:8px;", "Mesa: {name}" }
            }

            div { style: "font-size:13px;",
                for item in order.items.iter() {
                    div { style: "display:flex;justify-content:space-between;",
                        span { "{item.quantity}× {item.menu_item_name}" }
                        span { "R$ {item.total_price}" }
                    }
                }
            }

            div { style: "display:flex;justify-content:space-between;margin-top:8px;padding-top:8px;border-top:1px solid rgba(0,0,0,0.1);font-weight:bold;",
                span { "Total" }
                span { "R$ {order.subtotal}" }
            }
        }
    }
}
