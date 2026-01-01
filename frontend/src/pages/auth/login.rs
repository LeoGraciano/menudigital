//! Login Page

use dioxus::prelude::*;

#[component]
pub fn Login() -> Element {
    let mut email = use_signal(String::new);
    let mut password = use_signal(String::new);

    rsx! {
        div { class: "min-h-screen flex items-center justify-center bg-secondary-50 px-4",
            div { class: "w-full max-w-sm",
                // Logo
                div { class: "text-center mb-8",
                    h1 { class: "text-3xl font-bold text-primary-600", "Menu Digital" }
                    p { class: "text-secondary-500 mt-2", "Entre na sua conta" }
                }

                // Form
                form { class: "card",
                    onsubmit: move |e| {
                        e.prevent_default();
                        // TODO: Implement login
                    },

                    div { class: "space-y-4",
                        div {
                            label { class: "label", "Email" }
                            input {
                                class: "input",
                                r#type: "email",
                                placeholder: "seu@email.com",
                                value: "{email}",
                                oninput: move |e| email.set(e.value())
                            }
                        }

                        div {
                            label { class: "label", "Senha" }
                            input {
                                class: "input",
                                r#type: "password",
                                placeholder: "••••••••",
                                value: "{password}",
                                oninput: move |e| password.set(e.value())
                            }
                        }

                        button {
                            class: "btn-primary w-full",
                            r#type: "submit",
                            "Entrar"
                        }
                    }
                }
            }
        }
    }
}
