//! Mobile Navigation
//!
//! Slide-out navigation drawer for mobile devices.

use crate::router::Route;
use dioxus::prelude::*;

#[component]
pub fn MobileNav(on_close: EventHandler<()>) -> Element {
    rsx! {
        // Backdrop
        div {
            class: "fixed inset-0 z-50 lg:hidden",
            // Dark overlay
            div {
                class: "fixed inset-0 bg-secondary-900/80 animate-fade-in",
                onclick: move |_| on_close.call(())
            }

            // Drawer
            div { class: "fixed inset-y-0 left-0 w-full max-w-xs bg-white animate-slide-in",
                // Close button
                div { class: "absolute top-4 right-4",
                    button {
                        class: "p-2 text-secondary-500 hover:text-secondary-700 hover:bg-secondary-100 rounded-lg",
                        onclick: move |_| on_close.call(()),
                        svg {
                            class: "w-6 h-6",
                            fill: "none",
                            stroke: "currentColor",
                            view_box: "0 0 24 24",
                            path {
                                stroke_linecap: "round",
                                stroke_linejoin: "round",
                                stroke_width: "2",
                                d: "M6 18L18 6M6 6l12 12"
                            }
                        }
                    }
                }

                // Navigation content
                div { class: "flex flex-col h-full pt-16 pb-4 px-4",
                    // Logo
                    div { class: "flex items-center mb-8 px-2",
                        span { class: "text-xl font-bold text-primary-600",
                            "Menu Digital"
                        }
                    }

                    // Nav items
                    nav { class: "flex-1 space-y-1",
                        MobileNavItem {
                            to: Route::Dashboard {},
                            icon: "M3 12l2-2m0 0l7-7 7 7M5 10v10a1 1 0 001 1h3m10-11l2 2m-2-2v10a1 1 0 01-1 1h-3m-6 0a1 1 0 001-1v-4a1 1 0 011-1h2a1 1 0 011 1v4a1 1 0 001 1m-6 0h6",
                            label: "Dashboard",
                            on_click: on_close
                        }
                        MobileNavItem {
                            to: Route::Tables {},
                            icon: "M4 6a2 2 0 012-2h2a2 2 0 012 2v2a2 2 0 01-2 2H6a2 2 0 01-2-2V6zM14 6a2 2 0 012-2h2a2 2 0 012 2v2a2 2 0 01-2 2h-2a2 2 0 01-2-2V6zM4 16a2 2 0 012-2h2a2 2 0 012 2v2a2 2 0 01-2 2H6a2 2 0 01-2-2v-2zM14 16a2 2 0 012-2h2a2 2 0 012 2v2a2 2 0 01-2 2h-2a2 2 0 01-2-2v-2z",
                            label: "Mesas",
                            on_click: on_close
                        }
                        MobileNavItem {
                            to: Route::Orders {},
                            icon: "M9 5H7a2 2 0 00-2 2v12a2 2 0 002 2h10a2 2 0 002-2V7a2 2 0 00-2-2h-2M9 5a2 2 0 002 2h2a2 2 0 002-2M9 5a2 2 0 012-2h2a2 2 0 012 2m-3 7h3m-3 4h3m-6-4h.01M9 16h.01",
                            label: "Pedidos",
                            on_click: on_close
                        }
                        MobileNavItem {
                            to: Route::KdsPanel {},
                            icon: "M9.75 17L9 20l-1 1h8l-1-1-.75-3M3 13h18M5 17h14a2 2 0 002-2V5a2 2 0 00-2-2H5a2 2 0 00-2 2v10a2 2 0 002 2z",
                            label: "KDS",
                            on_click: on_close
                        }
                        MobileNavItem {
                            to: Route::Cashier {},
                            icon: "M17 9V7a2 2 0 00-2-2H5a2 2 0 00-2 2v6a2 2 0 002 2h2m2 4h10a2 2 0 002-2v-6a2 2 0 00-2-2H9a2 2 0 00-2 2v6a2 2 0 002 2zm7-5a2 2 0 11-4 0 2 2 0 014 0z",
                            label: "Caixa",
                            on_click: on_close
                        }

                        // Divider
                        div { class: "my-4 border-t border-secondary-200" }

                        // Admin section
                        div { class: "text-xs font-semibold text-secondary-400 uppercase tracking-wider px-3 mb-2",
                            "Administracao"
                        }

                        MobileNavItem {
                            to: Route::AdminMenu {},
                            icon: "M12 6.253v13m0-13C10.832 5.477 9.246 5 7.5 5S4.168 5.477 3 6.253v13C4.168 18.477 5.754 18 7.5 18s3.332.477 4.5 1.253m0-13C13.168 5.477 14.754 5 16.5 5c1.747 0 3.332.477 4.5 1.253v13C19.832 18.477 18.247 18 16.5 18c-1.746 0-3.332.477-4.5 1.253",
                            label: "Cardapio",
                            on_click: on_close
                        }
                        MobileNavItem {
                            to: Route::AdminSettings {},
                            icon: "M10.325 4.317c.426-1.756 2.924-1.756 3.35 0a1.724 1.724 0 002.573 1.066c1.543-.94 3.31.826 2.37 2.37a1.724 1.724 0 001.065 2.572c1.756.426 1.756 2.924 0 3.35a1.724 1.724 0 00-1.066 2.573c.94 1.543-.826 3.31-2.37 2.37a1.724 1.724 0 00-2.572 1.065c-.426 1.756-2.924 1.756-3.35 0a1.724 1.724 0 00-2.573-1.066c-1.543.94-3.31-.826-2.37-2.37a1.724 1.724 0 00-1.065-2.572c-1.756-.426-1.756-2.924 0-3.35a1.724 1.724 0 001.066-2.573c-.94-1.543.826-3.31 2.37-2.37.996.608 2.296.07 2.572-1.065z",
                            label: "Configuracoes",
                            on_click: on_close
                        }
                    }

                    // Logout button
                    button { class: "nav-item w-full text-danger-600 hover:bg-danger-50 hover:text-danger-700 mt-4",
                        svg {
                            class: "w-5 h-5",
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
                        span { "Sair" }
                    }
                }
            }
        }
    }
}

#[component]
fn MobileNavItem(
    to: Route,
    icon: &'static str,
    label: &'static str,
    on_click: EventHandler<()>,
) -> Element {
    rsx! {
        Link {
            to: to,
            class: "nav-item",
            onclick: move |_| on_click.call(()),
            svg {
                class: "w-5 h-5",
                fill: "none",
                stroke: "currentColor",
                view_box: "0 0 24 24",
                path {
                    stroke_linecap: "round",
                    stroke_linejoin: "round",
                    stroke_width: "2",
                    d: "{icon}"
                }
            }
            span { "{label}" }
        }
    }
}
