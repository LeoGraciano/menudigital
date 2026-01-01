//! Menu Header Component
//!
//! Header for the public menu page with restaurant info.

use dioxus::prelude::*;
use menudigital_shared::TenantPublicResponse;

#[derive(Props, Clone, PartialEq)]
pub struct MenuHeaderProps {
    /// Tenant (restaurant) information
    pub tenant: TenantPublicResponse,
    /// Show search button
    #[props(default = true)]
    pub show_search: bool,
    /// Search button click handler
    #[props(default)]
    pub on_search_click: Option<EventHandler<()>>,
}

#[component]
pub fn MenuHeader(props: MenuHeaderProps) -> Element {
    let tenant = &props.tenant;

    rsx! {
        header { class: "sticky top-0 z-40 bg-white/95 backdrop-blur-sm border-b border-secondary-100 safe-area-top",
            div { class: "container mx-auto px-4 py-3",
                div { class: "flex items-center justify-between",
                    // Logo and name
                    div { class: "flex items-center gap-3",
                        // Logo
                        div { class: "w-12 h-12 rounded-xl overflow-hidden bg-primary-100 flex items-center justify-center flex-shrink-0",
                            if let Some(logo_url) = &tenant.logo_url {
                                img {
                                    class: "w-full h-full object-cover",
                                    src: "{logo_url}",
                                    alt: "{tenant.name}"
                                }
                            } else {
                                span { class: "text-2xl", "🍽️" }
                            }
                        }

                        // Name
                        div {
                            h1 { class: "font-bold text-lg text-secondary-900 leading-tight",
                                "{tenant.name}"
                            }
                            p { class: "text-xs text-secondary-500",
                                {format_business_type(&tenant.business_type)}
                            }
                        }
                    }

                    // Actions
                    div { class: "flex items-center gap-2",
                        // Language toggle (future)
                        // button { class: "p-2 rounded-lg hover:bg-secondary-100 transition-colors",
                        //     span { class: "text-sm", "PT" }
                        // }

                        // Search button
                        if props.show_search {
                            button {
                                class: "p-2.5 rounded-xl bg-secondary-100 hover:bg-secondary-200 transition-colors",
                                onclick: move |_| {
                                    if let Some(handler) = &props.on_search_click {
                                        handler.call(());
                                    }
                                },
                                svg {
                                    class: "w-5 h-5 text-secondary-600",
                                    fill: "none",
                                    stroke: "currentColor",
                                    stroke_width: "2",
                                    view_box: "0 0 24 24",
                                    path {
                                        stroke_linecap: "round",
                                        stroke_linejoin: "round",
                                        d: "M21 21l-5.197-5.197m0 0A7.5 7.5 0 105.196 5.196a7.5 7.5 0 0010.607 10.607z"
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

/// Format business type for display
fn format_business_type(business_type: &str) -> &'static str {
    match business_type {
        "restaurant" => "Restaurante",
        "bar" => "Bar",
        "pub" => "Pub",
        "hybrid" => "Bar & Restaurante",
        _ => "Estabelecimento",
    }
}
