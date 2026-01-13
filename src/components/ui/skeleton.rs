//! Skeleton Component
//!
//! Loading placeholder animations.

use dioxus::prelude::*;

#[derive(Props, Clone, PartialEq)]
pub struct SkeletonProps {
    /// Width class (e.g., "w-full", "w-32")
    #[props(default = "w-full".to_string())]
    width: String,
    /// Height class (e.g., "h-4", "h-8")
    #[props(default = "h-4".to_string())]
    height: String,
    /// Rounded style
    #[props(default = "rounded".to_string())]
    rounded: String,
    /// Additional classes (combined width/height/rounded shorthand)
    #[props(default = "".to_string())]
    class: String,
}

#[component]
pub fn Skeleton(props: SkeletonProps) -> Element {
    // If class is provided with dimensions, use it directly
    let classes =
        if !props.class.is_empty() && (props.class.contains("w-") || props.class.contains("h-")) {
            format!("animate-pulse bg-secondary-200 {}", props.class)
        } else {
            format!(
                "animate-pulse bg-secondary-200 {} {} {} {}",
                props.width, props.height, props.rounded, props.class
            )
        };

    rsx! {
        div { class: "{classes}" }
    }
}

/// Skeleton for text lines
#[component]
pub fn SkeletonText(
    #[props(default = 3)] lines: i32,
    #[props(default = "".to_string())] class: String,
) -> Element {
    rsx! {
        div { class: "space-y-2 {class}",
            for i in 0..lines {
                Skeleton {
                    width: if i == lines - 1 { "w-3/4".to_string() } else { "w-full".to_string() },
                    height: "h-4".to_string()
                }
            }
        }
    }
}

/// Skeleton for cards
#[component]
pub fn SkeletonCard(#[props(default = "".to_string())] class: String) -> Element {
    rsx! {
        div { class: "card animate-pulse {class}",
            // Header
            div { class: "flex items-center gap-4 mb-4",
                Skeleton { width: "w-12".to_string(), height: "h-12".to_string(), rounded: "rounded-full".to_string() }
                div { class: "flex-1 space-y-2",
                    Skeleton { width: "w-1/2".to_string(), height: "h-4".to_string() }
                    Skeleton { width: "w-1/4".to_string(), height: "h-3".to_string() }
                }
            }
            // Content
            SkeletonText { lines: 2 }
        }
    }
}

/// Skeleton for table rows
#[component]
pub fn SkeletonTable(#[props(default = 5)] rows: i32, #[props(default = 4)] cols: i32) -> Element {
    rsx! {
        div { class: "space-y-3",
            for _ in 0..rows {
                div { class: "flex gap-4",
                    for _ in 0..cols {
                        Skeleton { width: "flex-1".to_string(), height: "h-8".to_string() }
                    }
                }
            }
        }
    }
}
