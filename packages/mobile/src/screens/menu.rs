//! Menu Screen (T4.4)
//!
//! Displays menu categories and items. Tapping an item adds it to the cart.

use dioxus::prelude::*;

use ::api::shared::{CategoryResponse, MenuItemResponse};

use crate::{
    client as api,
    state::{AuthStatus, CartItem, use_auth, use_cart},
};

#[component]
pub fn MenuScreen() -> Element {
    let auth = use_auth();
    let mut selected_category: Signal<Option<String>> = use_signal(|| None);

    let categories = use_resource(move || {
        let status = auth();
        async move {
            let AuthStatus::LoggedIn(ref session) = status else {
                return Err("Not authenticated".to_string());
            };
            api::get_categories(&session.access_token).await.map_err(|e| e.to_string())
        }
    });

    let items = use_resource(move || {
        let status = auth();
        let cat_id = selected_category();
        async move {
            let AuthStatus::LoggedIn(ref session) = status else {
                return Err("Not authenticated".to_string());
            };
            api::get_menu_items(&session.access_token, cat_id.as_deref())
                .await
                .map_err(|e| e.to_string())
        }
    });

    rsx! {
        div { style: "display:flex;flex-direction:column;height:100%;",

            // Category tabs
            div { style: "display:flex;gap:8px;padding:12px;overflow-x:auto;border-bottom:1px solid #e5e7eb;",
                button {
                    style: category_tab_style(selected_category().is_none()),
                    onclick: move |_| selected_category.set(None),
                    "Todos"
                }
                match &*categories.read() {
                    Some(Ok(cats)) => rsx! {
                        for cat in cats.iter() {
                            CategoryTab { category: cat.clone(), selected: selected_category }
                        }
                    },
                    _ => rsx! { span { style: "color:#999;", "..." } },
                }
            }

            // Item grid
            div { style: "flex:1;overflow-y:auto;padding:16px;",
                match &*items.read() {
                    Some(Ok(list)) => rsx! {
                        div { style: "display:grid;grid-template-columns:1fr 1fr;gap:12px;",
                            for item in list.iter() {
                                MenuItemCard { item: item.clone() }
                            }
                        }
                    },
                    Some(Err(e)) => rsx! {
                        div { style: "color:#c00;padding:16px;", "Erro: {e}" }
                    },
                    None => rsx! {
                        div { style: "text-align:center;padding:32px;color:#666;", "Carregando..." }
                    },
                }
            }
        }
    }
}

fn category_tab_style(active: bool) -> &'static str {
    if active {
        "padding:8px 16px;background:#2563eb;color:white;border:none;border-radius:20px;white-space:nowrap;cursor:pointer;"
    } else {
        "padding:8px 16px;background:#f3f4f6;color:#374151;border:none;border-radius:20px;white-space:nowrap;cursor:pointer;"
    }
}

#[component]
fn CategoryTab(category: CategoryResponse, mut selected: Signal<Option<String>>) -> Element {
    let id = category.id.clone();
    let is_active = selected().as_deref() == Some(&category.id);

    rsx! {
        button {
            style: category_tab_style(is_active),
            onclick: move |_| selected.set(Some(id.clone())),
            "{category.name}"
        }
    }
}

#[component]
fn MenuItemCard(item: MenuItemResponse) -> Element {
    let mut cart = use_cart();
    let item_clone = item.clone();

    let add_to_cart = move |_| {
        let mut current = cart();
        if let Some(existing) = current.iter_mut().find(|c| c.menu_item_id == item_clone.id) {
            existing.quantity += 1;
        } else {
            current.push(CartItem {
                menu_item_id: item_clone.id.clone(),
                name: item_clone.name.clone(),
                quantity: 1,
                unit_price: item_clone.effective_price,
                notes: None,
            });
        }
        cart.set(current);
    };

    rsx! {
        div {
            style: "background:white;border:1px solid #e5e7eb;border-radius:10px;overflow:hidden;",

            if let Some(img) = &item.image_url {
                img {
                    src: "{img}",
                    style: "width:100%;height:120px;object-fit:cover;",
                }
            }

            div { style: "padding:12px;",
                div { style: "font-weight:bold;font-size:14px;margin-bottom:4px;", "{item.name}" }
                div { style: "color:#6b7280;font-size:12px;margin-bottom:8px;",
                    "R$ {item.effective_price}"
                }
                button {
                    style: "width:100%;padding:8px;background:#2563eb;color:white;border:none;border-radius:6px;cursor:pointer;font-size:13px;",
                    onclick: add_to_cart,
                    "+ Adicionar"
                }
            }
        }
    }
}
