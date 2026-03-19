//! Header Component
//!
//! Top navigation bar with user info and actions.

use crate::server::functions::auth::logout;
use crate::stores::auth::use_auth;
use dioxus::prelude::*;

#[component]
pub fn Header(on_menu_click: EventHandler<()>) -> Element {
    let auth = use_auth();
    let user = auth.user();

    // Get user initials for avatar
    let initials = user
        .as_ref()
        .map(|u| {
            u.name
                .split_whitespace()
                .filter_map(|word| word.chars().next())
                .take(2)
                .collect::<String>()
                .to_uppercase()
        })
        .unwrap_or_else(|| "U".to_string());

    let user_name = user
        .as_ref()
        .map(|u| u.name.clone())
        .unwrap_or_else(|| "Usuario".to_string());

    rsx! {
        header { class: "sticky top-0 z-40 bg-white border-b border-secondary-200",
            div { class: "flex items-center justify-between h-16 px-4 sm:px-6 lg:px-8",
                // Left side - Menu button (mobile) or Logo (desktop)
                div { class: "flex items-center gap-4",
                    // Mobile menu button
                    button {
                        class: "lg:hidden p-2 -ml-2 text-secondary-500 hover:text-secondary-700 hover:bg-secondary-100 rounded-lg",
                        onclick: move |_| on_menu_click.call(()),
                        // Hamburger icon
                        svg {
                            class: "w-6 h-6",
                            fill: "none",
                            stroke: "currentColor",
                            view_box: "0 0 24 24",
                            path {
                                stroke_linecap: "round",
                                stroke_linejoin: "round",
                                stroke_width: "2",
                                d: "M4 6h16M4 12h16M4 18h16"
                            }
                        }
                    }

                    // Logo (desktop only)
                    div { class: "hidden lg:flex items-center",
                        span { class: "text-xl font-bold text-primary-600",
                            "Menu Digital"
                        }
                    }
                }

                // Center - Page title (mobile)
                div { class: "lg:hidden",
                    h1 { class: "text-lg font-semibold text-secondary-900",
                        "Dashboard"
                    }
                }

                // Right side - User menu
                div { class: "flex items-center gap-4",
                    // Notifications
                    button {
                        class: "p-2 text-secondary-500 hover:text-secondary-700 hover:bg-secondary-100 rounded-lg relative",
                        // Bell icon
                        svg {
                            class: "w-6 h-6",
                            fill: "none",
                            stroke: "currentColor",
                            view_box: "0 0 24 24",
                            path {
                                stroke_linecap: "round",
                                stroke_linejoin: "round",
                                stroke_width: "2",
                                d: "M15 17h5l-1.405-1.405A2.032 2.032 0 0118 14.158V11a6.002 6.002 0 00-4-5.659V5a2 2 0 10-4 0v.341C7.67 6.165 6 8.388 6 11v3.159c0 .538-.214 1.055-.595 1.436L4 17h5m6 0v1a3 3 0 11-6 0v-1m6 0H9"
                            }
                        }
                        // Notification badge
                        span { class: "absolute top-1 right-1 w-2 h-2 bg-danger-500 rounded-full" }
                    }

                    // User dropdown
                    UserDropdown {
                        initials: initials,
                        name: user_name
                    }
                }
            }
        }
    }
}

#[component]
fn UserDropdown(initials: String, name: String) -> Element {
    let mut auth = use_auth();
    let mut is_open = use_signal(|| false);

    let handle_logout = move |_| {
        let token = auth.token().unwrap_or_default();
        spawn(async move {
            // Revoke session on the server
            let _ = logout(token).await;
            // Clear local auth state
            auth.logout();
        });
    };

    rsx! {
        div { class: "relative",
            // Trigger button
            button {
                class: "flex items-center gap-2 p-1 rounded-lg hover:bg-secondary-100",
                onclick: move |_| is_open.set(!is_open()),
                div { class: "w-8 h-8 bg-primary-100 text-primary-700 rounded-full flex items-center justify-center font-medium text-sm",
                    "{initials}"
                }
                span { class: "hidden sm:block text-sm font-medium text-secondary-700",
                    "{name}"
                }
                // Chevron
                svg {
                    class: "hidden sm:block w-4 h-4 text-secondary-400",
                    fill: "none",
                    stroke: "currentColor",
                    view_box: "0 0 24 24",
                    path {
                        stroke_linecap: "round",
                        stroke_linejoin: "round",
                        stroke_width: "2",
                        d: "M19 9l-7 7-7-7"
                    }
                }
            }

            // Dropdown menu
            if is_open() {
                // Backdrop to close
                div {
                    class: "fixed inset-0 z-10",
                    onclick: move |_| is_open.set(false)
                }

                // Menu
                div { class: "absolute right-0 mt-2 w-48 bg-white rounded-lg shadow-lg border border-secondary-200 z-20 animate-fade-in",
                    div { class: "py-1",
                        // Profile link
                        button { class: "w-full px-4 py-2 text-left text-sm text-secondary-700 hover:bg-secondary-50 flex items-center gap-2",
                            svg {
                                class: "w-4 h-4",
                                fill: "none",
                                stroke: "currentColor",
                                view_box: "0 0 24 24",
                                path {
                                    stroke_linecap: "round",
                                    stroke_linejoin: "round",
                                    stroke_width: "2",
                                    d: "M16 7a4 4 0 11-8 0 4 4 0 018 0zM12 14a7 7 0 00-7 7h14a7 7 0 00-7-7z"
                                }
                            }
                            "Meu Perfil"
                        }

                        div { class: "border-t border-secondary-100 my-1" }

                        // Logout button
                        button {
                            class: "w-full px-4 py-2 text-left text-sm text-danger-600 hover:bg-danger-50 flex items-center gap-2",
                            onclick: handle_logout,
                            svg {
                                class: "w-4 h-4",
                                fill: "none",
                                stroke: "currentColor",
                                view_box: "0 0 24 24",
                                path {
                                    stroke_linecap: "round",
                                    stroke_linejoin: "round",
                                    stroke_width: "2",
                                    d: "M17 16l4-4m0 0l-4-4m4 4H7m6 4v1a3 3 0 01-3 3H6a3 3 0 01-3-3V7a3 3 0 013-3h4a3 3 0 013 3v1"
                                }
                            }
                            "Sair"
                        }
                    }
                }
            }
        }
    }
}
