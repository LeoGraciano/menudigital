//! Menu Item Card Component
//!
//! Card component for displaying a menu item in the public cardápio.

use dioxus::prelude::*;
use menudigital_shared::MenuItemResponse;

#[derive(Props, Clone, PartialEq)]
pub struct MenuItemCardProps {
    /// The menu item to display
    pub item: MenuItemResponse,
    /// Optional click handler
    #[props(default)]
    pub on_click: Option<EventHandler<String>>,
    /// Show full details (expanded mode)
    #[props(default = false)]
    pub expanded: bool,
}

#[component]
pub fn MenuItemCard(props: MenuItemCardProps) -> Element {
    let item = &props.item;
    let item_id = item.id.clone();

    // Format price for display
    let price_display = format!("R$ {:.2}", item.effective_price);
    let original_price = if item.is_on_sale {
        Some(format!("R$ {:.2}", item.price))
    } else {
        None
    };

    rsx! {
        div {
            class: format!(
                "card group cursor-pointer transition-all hover:shadow-lg {}",
                if !item.is_available { "opacity-60" } else { "" }
            ),
            onclick: move |_| {
                if let Some(handler) = &props.on_click {
                    handler.call(item_id.clone());
                }
            },

            div { class: "flex gap-4",
                // Image
                div { class: "flex-shrink-0 w-24 h-24 sm:w-28 sm:h-28 rounded-lg overflow-hidden bg-secondary-100",
                    if let Some(image_url) = &item.image_url {
                        img {
                            class: "w-full h-full object-cover group-hover:scale-105 transition-transform duration-300",
                            src: "{image_url}",
                            alt: "{item.name}",
                            loading: "lazy"
                        }
                    } else {
                        div { class: "w-full h-full flex items-center justify-center text-3xl text-secondary-300",
                            "🍽️"
                        }
                    }
                }

                // Content
                div { class: "flex-1 min-w-0",
                    // Header row with name and badges
                    div { class: "flex items-start gap-2 mb-1",
                        h3 { class: "font-semibold text-secondary-900 truncate flex-1",
                            "{item.name}"
                        }

                        // Badges
                        div { class: "flex gap-1 flex-shrink-0",
                            if item.is_featured {
                                span { class: "px-1.5 py-0.5 text-xs font-medium bg-warning-100 text-warning-700 rounded",
                                    "Destaque"
                                }
                            }
                            if item.is_on_sale {
                                span { class: "px-1.5 py-0.5 text-xs font-medium bg-success-100 text-success-700 rounded",
                                    "Promo"
                                }
                            }
                        }
                    }

                    // Description
                    if let Some(desc) = &item.short_description {
                        p { class: "text-sm text-secondary-500 line-clamp-2 mb-2",
                            "{desc}"
                        }
                    } else if let Some(desc) = &item.description {
                        p { class: "text-sm text-secondary-500 line-clamp-2 mb-2",
                            "{desc}"
                        }
                    }

                    // Tags
                    if !item.tags.is_empty() {
                        div { class: "flex flex-wrap gap-1 mb-2",
                            for tag in item.tags.iter().take(3) {
                                span {
                                    class: "px-2 py-0.5 text-xs rounded-full",
                                    style: format!(
                                        "background-color: {}20; color: {}",
                                        tag.color.as_deref().unwrap_or("#6B7280"),
                                        tag.color.as_deref().unwrap_or("#6B7280")
                                    ),
                                    "{tag.name}"
                                }
                            }
                        }
                    }

                    // Footer with price and info
                    div { class: "flex items-end justify-between",
                        // Price
                        div { class: "flex items-baseline gap-2",
                            span { class: "text-lg font-bold text-primary-600",
                                "{price_display}"
                            }
                            if let Some(orig) = original_price {
                                span { class: "text-sm text-secondary-400 line-through",
                                    "{orig}"
                                }
                            }
                        }

                        // Prep time
                        if let Some(prep_time) = item.prep_time_minutes {
                            div { class: "flex items-center gap-1 text-xs text-secondary-400",
                                span { "⏱️" }
                                span { "{prep_time} min" }
                            }
                        }
                    }
                }
            }

            // Expanded details
            if props.expanded {
                div { class: "mt-4 pt-4 border-t border-secondary-100",
                    // Full description
                    if let Some(desc) = &item.description {
                        p { class: "text-sm text-secondary-600 mb-3",
                            "{desc}"
                        }
                    }

                    // Info grid
                    div { class: "grid grid-cols-2 gap-3 text-sm",
                        // Calories
                        if let Some(cal) = item.calories {
                            div { class: "flex items-center gap-2 text-secondary-500",
                                span { "🔥" }
                                span { "{cal} kcal" }
                            }
                        }

                        // Prep time
                        if let Some(prep) = item.prep_time_minutes {
                            div { class: "flex items-center gap-2 text-secondary-500",
                                span { "⏱️" }
                                span { "{prep} min de preparo" }
                            }
                        }
                    }

                    // Allergens
                    if !item.allergens.is_empty() {
                        div { class: "mt-3 p-2 bg-warning-50 rounded-lg",
                            p { class: "text-xs font-medium text-warning-700 mb-1",
                                "Alérgenos:"
                            }
                            p { class: "text-xs text-warning-600",
                                "{item.allergens.join(\", \")}"
                            }
                        }
                    }
                }
            }

            // Unavailable overlay
            if !item.is_available {
                div { class: "mt-2 text-center",
                    span { class: "text-sm font-medium text-danger-600",
                        "Indisponível"
                    }
                }
            }
        }
    }
}

/// Compact version for grid layouts
#[component]
pub fn MenuItemCardCompact(props: MenuItemCardProps) -> Element {
    let item = &props.item;
    let item_id = item.id.clone();

    let price_display = format!("R$ {:.2}", item.effective_price);

    rsx! {
        div {
            class: format!(
                "card p-3 cursor-pointer transition-all hover:shadow-lg {}",
                if !item.is_available { "opacity-60" } else { "" }
            ),
            onclick: move |_| {
                if let Some(handler) = &props.on_click {
                    handler.call(item_id.clone());
                }
            },

            // Image
            div { class: "aspect-square rounded-lg overflow-hidden bg-secondary-100 mb-3",
                if let Some(image_url) = &item.image_url {
                    img {
                        class: "w-full h-full object-cover",
                        src: "{image_url}",
                        alt: "{item.name}",
                        loading: "lazy"
                    }
                } else {
                    div { class: "w-full h-full flex items-center justify-center text-4xl text-secondary-300",
                        "🍽️"
                    }
                }
            }

            // Name
            h3 { class: "font-semibold text-secondary-900 truncate text-sm mb-1",
                "{item.name}"
            }

            // Price
            div { class: "flex items-baseline gap-2",
                span { class: "font-bold text-primary-600",
                    "{price_display}"
                }
                if item.is_on_sale {
                    span { class: "text-xs text-secondary-400 line-through",
                        "R$ {item.price:.2}"
                    }
                }
            }
        }
    }
}
