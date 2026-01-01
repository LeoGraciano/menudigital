//! Header Component
//!
//! Top navigation bar with user info and actions.

use dioxus::prelude::*;

#[component]
pub fn Header(on_menu_click: EventHandler<()>) -> Element {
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

                    // User avatar
                    button { class: "flex items-center gap-2",
                        div { class: "w-8 h-8 bg-primary-100 text-primary-700 rounded-full flex items-center justify-center font-medium",
                            "U"
                        }
                        span { class: "hidden sm:block text-sm font-medium text-secondary-700",
                            "Usuario"
                        }
                    }
                }
            }
        }
    }
}
