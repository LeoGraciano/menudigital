//! QR Code Scanner Screen (T5.3)
//!
//! Allows staff to look up a QR code hash (scanned from a physical QR or
//! entered manually) and see the associated table/tab information.
//!
//! Camera integration requires a native Dioxus plugin and is provided as a
//! placeholder — the manual entry field covers all production use cases today.

use dioxus::prelude::*;

use ::api::shared::models::qr_code::QrLookupResponse;

use crate::{
    client as api,
    state::{AuthStatus, use_auth},
};

#[component]
pub fn ScanScreen() -> Element {
    let auth = use_auth();
    let mut code_input: Signal<String> = use_signal(String::new);
    let mut result: Signal<Option<Result<QrLookupResponse, String>>> = use_signal(|| None);
    let mut loading = use_signal(|| false);

    let on_lookup = move |_| {
        let hash = code_input().trim().to_string();
        if hash.is_empty() {
            return;
        }
        let token = match auth() {
            AuthStatus::LoggedIn(ref s) => s.access_token.clone(),
            _ => return,
        };

        loading.set(true);
        result.set(None);

        spawn(async move {
            let res = api::lookup_qr(&token, &hash).await;
            result.set(Some(res.map_err(|e| e.to_string())));
            loading.set(false);
        });
    };

    rsx! {
        div { style: "padding:16px;",

            h2 { style: "font-size:20px;font-weight:bold;margin-bottom:16px;", "Escanear QR Code" }

            // Camera placeholder (native camera needs a platform plugin)
            div {
                style: "background:#f3f4f6;border-radius:12px;height:180px;display:flex;align-items:center;justify-content:center;margin-bottom:20px;border:2px dashed #d1d5db;",
                div { style: "text-align:center;color:#6b7280;",
                    div { style: "font-size:48px;margin-bottom:8px;", "📷" }
                    div { style: "font-size:13px;font-weight:500;", "Câmera Nativa" }
                    div { style: "font-size:11px;margin-top:4px;", "Integração via plugin nativo em breve" }
                }
            }

            // Manual / paste input
            div { style: "margin-bottom:12px;",
                label {
                    style: "display:block;font-size:13px;font-weight:600;color:#374151;margin-bottom:6px;",
                    "Hash do QR Code"
                }
                input {
                    style: "width:100%;padding:10px 12px;border:1px solid #d1d5db;border-radius:8px;font-size:14px;box-sizing:border-box;font-family:monospace;",
                    r#type: "text",
                    placeholder: "Cole o hash ou code do QR aqui",
                    value: "{code_input}",
                    oninput: move |e| code_input.set(e.value()),
                }
            }

            button {
                style: "width:100%;padding:12px;background:#2563eb;color:white;border:none;border-radius:8px;font-size:15px;font-weight:bold;cursor:pointer;margin-bottom:16px;",
                onclick: on_lookup,
                disabled: loading(),
                if loading() { "Buscando..." } else { "Buscar QR Code" }
            }

            // Result card
            match result() {
                Some(Ok(ref info)) => rsx! { QrResultCard { info: info.clone() } },
                Some(Err(ref e)) => rsx! {
                    div {
                        style: "padding:12px 16px;background:#fee2e2;border-radius:8px;color:#991b1b;font-size:14px;",
                        "QR Code não encontrado: {e}"
                    }
                },
                None => rsx! { span {} },
            }
        }
    }
}

// ============================================================================
// Result card component
// ============================================================================

#[component]
fn QrResultCard(info: QrLookupResponse) -> Element {
    let bg = match info.status.as_str() {
        "ready"    => "#d1fae5",
        "in_use"   => "#dbeafe",
        "inactive" => "#f3f4f6",
        _          => "#fee2e2",
    };

    let status_label = match info.status.as_str() {
        "ready"    => "Pronto",
        "in_use"   => "Em uso",
        "inactive" => "Inativo",
        "lost"     => "Perdido",
        "damaged"  => "Danificado",
        "retired"  => "Desativado",
        s          => s,
    };

    rsx! {
        div { style: "background:{bg};border-radius:10px;padding:16px;",
            div { style: "display:flex;justify-content:space-between;align-items:center;margin-bottom:10px;",
                div { style: "font-weight:bold;font-size:16px;", "Código: {info.code}" }
                div {
                    style: "font-size:12px;padding:4px 8px;background:rgba(0,0,0,0.1);border-radius:12px;",
                    "{status_label}"
                }
            }
            div { style: "font-size:13px;color:#374151;margin-bottom:4px;",
                "Tipo: {info.qr_type}"
            }
            if let Some(ref tab_id) = info.current_tab_id {
                div { style: "font-size:13px;color:#374151;margin-bottom:4px;",
                    "Comanda: {tab_id}"
                }
            }
            div { style: "font-size:12px;font-style:italic;color:#6b7280;margin-top:8px;",
                "{info.message}"
            }
        }
    }
}
