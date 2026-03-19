//! Login Page
//!
//! Simple token-based authentication - tokens stored in localStorage.

use crate::components::ui::{Button, ButtonVariant, Input};
use crate::router::Route;
use crate::server::functions::auth::login;
use crate::stores::auth::use_auth;
use dioxus::prelude::*;

#[component]
pub fn Login() -> Element {
    let mut auth = use_auth();
    let navigator = use_navigator();

    // Form state
    let mut email = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut is_submitting = use_signal(|| false);
    let mut error_message = use_signal(|| Option::<String>::None);

    // Redirect if already authenticated
    use_effect(move || {
        if auth.is_authenticated() {
            navigator.push(Route::Dashboard {});
        }
    });

    // Handle form submission
    let handle_submit = move |e: FormEvent| {
        e.prevent_default();

        let email_val = email();
        let password_val = password();

        spawn(async move {
            is_submitting.set(true);
            error_message.set(None);

            match login(email_val, password_val).await {
                Ok(response) => {
                    auth.set_authenticated(response);
                    navigator.push(Route::Dashboard {});
                }
                Err(e) => {
                    error_message.set(Some(e.to_string()));
                    is_submitting.set(false);
                }
            }
        });
    };

    rsx! {
        div { class: "min-h-screen flex items-center justify-center bg-secondary-50 px-4 safe-area-top safe-area-bottom",
            div { class: "w-full max-w-sm",
                // Logo
                div { class: "text-center mb-8",
                    div { class: "w-16 h-16 bg-primary-100 rounded-2xl flex items-center justify-center mx-auto mb-4",
                        span { class: "text-3xl", "🍽️" }
                    }
                    h1 { class: "text-3xl font-bold text-primary-600", "Menu Digital" }
                    p { class: "text-secondary-500 mt-2", "Entre na sua conta" }
                }

                // Error message
                if let Some(error) = error_message() {
                    div { class: "mb-4 p-4 bg-danger-50 border border-danger-200 rounded-lg",
                        p { class: "text-sm text-danger-700", "{error}" }
                    }
                }

                // Form
                form { class: "card",
                    onsubmit: handle_submit,

                    div { class: "space-y-4",
                        // Email field
                        Input {
                            value: email(),
                            onchange: move |v| email.set(v),
                            label: "Email",
                            r#type: "email",
                            placeholder: "seu@email.com",
                            required: true,
                            disabled: is_submitting()
                        }

                        // Password field
                        Input {
                            value: password(),
                            onchange: move |v| password.set(v),
                            label: "Senha",
                            r#type: "password",
                            placeholder: "••••••••",
                            required: true,
                            disabled: is_submitting()
                        }

                        // Submit button
                        Button {
                            r#type: "submit",
                            variant: ButtonVariant::Primary,
                            full_width: true,
                            loading: is_submitting(),
                            disabled: is_submitting(),
                            "Entrar"
                        }
                    }
                }

                // Demo credentials hint
                div { class: "mt-6 text-center",
                    p { class: "text-xs text-secondary-400",
                        "Demo: admin@menudigital.com / admin123"
                    }
                }
            }
        }
    }
}
