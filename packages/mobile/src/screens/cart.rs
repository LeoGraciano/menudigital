//! Cart Screen (T4.5)
//!
//! Shows cart items, allows quantity adjustment, and confirms the order.
//! Orders are submitted via POST to the server (not yet wired — placeholder
//! shows the cart summary for the initial release).

use dioxus::prelude::*;
use rust_decimal::Decimal;

use crate::state::{CartItem, use_cart};

#[component]
pub fn CartScreen() -> Element {
    let mut cart = use_cart();

    let items = cart();
    let total: Decimal = items.iter().map(|i| i.subtotal()).sum();

    rsx! {
        div { style: "display:flex;flex-direction:column;height:100%;",

            div { style: "padding:16px;border-bottom:1px solid #e5e7eb;",
                h2 { style: "font-size:20px;font-weight:bold;", "Carrinho" }
            }

            if items.is_empty() {
                div { style: "flex:1;display:flex;align-items:center;justify-content:center;",
                    div { style: "text-align:center;color:#6b7280;",
                        div { style: "font-size:48px;margin-bottom:16px;", "🛒" }
                        div { "Carrinho vazio" }
                        div { style: "font-size:13px;margin-top:8px;",
                            "Adicione itens pelo menu"
                        }
                    }
                }
            } else {
                div { style: "flex:1;overflow-y:auto;padding:16px;",
                    for (idx, item) in items.iter().enumerate() {
                        CartItemRow {
                            item: item.clone(),
                            idx,
                            on_increase: move |i: usize| {
                                let mut current = cart();
                                if let Some(item) = current.get_mut(i) {
                                    item.quantity += 1;
                                }
                                cart.set(current);
                            },
                            on_decrease: move |i: usize| {
                                let mut current = cart();
                                if let Some(item) = current.get_mut(i) {
                                    if item.quantity > 1 {
                                        item.quantity -= 1;
                                    } else {
                                        current.remove(i);
                                    }
                                }
                                cart.set(current);
                            },
                        }
                    }
                }

                div { style: "padding:16px;border-top:1px solid #e5e7eb;",
                    div { style: "display:flex;justify-content:space-between;margin-bottom:16px;font-size:18px;font-weight:bold;",
                        span { "Total" }
                        span { "R$ {total:.2}" }
                    }
                    button {
                        style: "width:100%;padding:14px;background:#16a34a;color:white;border:none;border-radius:8px;font-size:16px;font-weight:bold;cursor:pointer;",
                        onclick: move |_| {
                            // TODO: submit order via REST API (T4.5 next iteration)
                            tracing::info!("Order confirmed with {} items", cart().len());
                            cart.set(Vec::new());
                        },
                        "Confirmar Pedido"
                    }
                }
            }
        }
    }
}

#[component]
fn CartItemRow(
    item: CartItem,
    idx: usize,
    on_increase: EventHandler<usize>,
    on_decrease: EventHandler<usize>,
) -> Element {
    rsx! {
        div {
            style: "display:flex;align-items:center;padding:12px 0;border-bottom:1px solid #f3f4f6;",

            div { style: "flex:1;",
                div { style: "font-weight:500;", "{item.name}" }
                div { style: "color:#6b7280;font-size:13px;", "R$ {item.unit_price} × {item.quantity} = R$ {item.subtotal():.2}" }
            }

            div { style: "display:flex;align-items:center;gap:8px;",
                button {
                    style: "width:32px;height:32px;background:#f3f4f6;border:none;border-radius:6px;cursor:pointer;font-size:18px;",
                    onclick: move |_| on_decrease.call(idx),
                    "-"
                }
                span { style: "min-width:24px;text-align:center;font-weight:bold;", "{item.quantity}" }
                button {
                    style: "width:32px;height:32px;background:#2563eb;color:white;border:none;border-radius:6px;cursor:pointer;font-size:18px;",
                    onclick: move |_| on_increase.call(idx),
                    "+"
                }
            }
        }
    }
}
