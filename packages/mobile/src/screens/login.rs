//! Login Screen (T4.2)
//!
//! Authenticates the user via the REST `/api/auth/login` endpoint.
//! On success, stores tokens in the global `AuthStatus` signal.

use dioxus::prelude::*;

use crate::{client as api, state::{AuthSession, AuthStatus, use_auth}};

#[component]
pub fn LoginScreen() -> Element {
    let mut auth = use_auth();
    let mut email = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut error_msg: Signal<Option<String>> = use_signal(|| None);
    let mut loading = use_signal(|| false);

    let on_submit = move |_| {
        let email_val = email();
        let password_val = password();

        if email_val.is_empty() || password_val.is_empty() {
            error_msg.set(Some("Email e senha são obrigatórios".to_string()));
            return;
        }

        loading.set(true);
        error_msg.set(None);

        spawn(async move {
            match api::login(email_val, password_val).await {
                Ok(resp) => {
                    auth.set(AuthStatus::LoggedIn(AuthSession {
                        access_token: resp.access_token,
                        refresh_token: resp.refresh_token,
                        user: resp.user,
                    }));
                }
                Err(e) => {
                    error_msg.set(Some(format!("Erro ao entrar: {}", e)));
                    loading.set(false);
                }
            }
        });
    };

    rsx! {
        div {
            style: "display:flex;flex-direction:column;align-items:center;justify-content:center;height:100vh;padding:24px;",

            h1 { style: "font-size:24px;font-weight:bold;margin-bottom:32px;", "Menu Digital" }

            if let Some(err) = error_msg() {
                div {
                    style: "background:#fee;color:#c00;padding:12px;border-radius:8px;margin-bottom:16px;width:100%;max-width:360px;",
                    "{err}"
                }
            }

            input {
                style: "width:100%;max-width:360px;padding:12px;border:1px solid #ccc;border-radius:8px;margin-bottom:12px;font-size:16px;",
                r#type: "email",
                placeholder: "Email",
                value: "{email}",
                oninput: move |e| email.set(e.value()),
            }

            input {
                style: "width:100%;max-width:360px;padding:12px;border:1px solid #ccc;border-radius:8px;margin-bottom:24px;font-size:16px;",
                r#type: "password",
                placeholder: "Senha",
                value: "{password}",
                oninput: move |e| password.set(e.value()),
            }

            button {
                style: "width:100%;max-width:360px;padding:14px;background:#2563eb;color:white;border:none;border-radius:8px;font-size:16px;font-weight:bold;cursor:pointer;",
                disabled: loading(),
                onclick: on_submit,
                if loading() { "Entrando..." } else { "Entrar" }
            }
        }
    }
}
