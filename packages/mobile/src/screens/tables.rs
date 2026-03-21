//! Tables Screen (T4.3)
//!
//! Displays the list of tables for the authenticated user's unit.
//! Refreshes on focus and supports pull-to-refresh (via a button).

use dioxus::prelude::*;

use ::api::shared::models::table::{TableResponse, TableStatus};

use crate::{client as api, state::{AuthStatus, use_auth}};

#[component]
pub fn TablesScreen() -> Element {
    let auth = use_auth();

    let mut tables = use_resource(move || {
        let status = auth();
        async move {
            let AuthStatus::LoggedIn(ref session) = status else {
                return Err("Not authenticated".to_string());
            };
            let unit_id = session.unit_id().ok_or("No unit assigned")?;
            api::get_tables(&session.access_token, unit_id)
                .await
                .map_err(|e| e.to_string())
        }
    });

    rsx! {
        div { style: "padding:16px;",
            div { style: "display:flex;justify-content:space-between;align-items:center;margin-bottom:16px;",
                h2 { style: "font-size:20px;font-weight:bold;", "Mesas" }
                button {
                    style: "padding:8px 16px;background:#2563eb;color:white;border:none;border-radius:6px;cursor:pointer;",
                    onclick: move |_| tables.restart(),
                    "Atualizar"
                }
            }

            match &*tables.read() {
                Some(Ok(list)) => rsx! {
                    div { style: "display:grid;grid-template-columns:repeat(auto-fill,minmax(140px,1fr));gap:12px;",
                        for table in list.iter() {
                            TableCard { table: table.clone() }
                        }
                    }
                },
                Some(Err(e)) => rsx! {
                    div { style: "color:#c00;padding:16px;", "Erro: {e}" }
                },
                None => rsx! {
                    div { style: "text-align:center;padding:32px;color:#666;", "Carregando mesas..." }
                },
            }
        }
    }
}

#[component]
fn TableCard(table: TableResponse) -> Element {
    let (bg_color, status_label) = match table.status {
        TableStatus::Available => ("#d1fae5", "Disponível"),
        TableStatus::Occupied => ("#fee2e2", "Ocupada"),
        TableStatus::Reserved => ("#fef3c7", "Reservada"),
        TableStatus::Inactive => ("#f3f4f6", "Inativa"),
    };

    let display = table.name.as_deref().unwrap_or("Mesa");

    rsx! {
        div {
            style: "background:{bg_color};border-radius:10px;padding:16px;text-align:center;",

            div { style: "font-size:18px;font-weight:bold;margin-bottom:4px;", "{display}" }
            div { style: "font-size:12px;color:#555;", "{status_label}" }

            if let Some(session) = &table.active_session {
                div { style: "margin-top:8px;font-size:12px;",
                    div { "Pedidos: {session.pending_orders}" }
                    div { "Total: R$ {session.total_amount}" }
                }
            }
        }
    }
}
