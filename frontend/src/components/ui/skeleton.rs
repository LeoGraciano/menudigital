//! Skeleton Component
//!
//! Loading placeholder animations.

use dioxus::prelude::*;

#[derive(Props, Clone, PartialEq)]
pub struct SkeletonProps {
    /// Width class (e.g., "w-full", "w-32")
    #[props(default = "w-full")]
    width: &'static str,
    /// Height class (e.g., "h-4", "h-8")
    #[props(default = "h-4")]
    height: &'static str,
    /// Rounded style
    #[props(default = "rounded")]
    rounded: &'static str,
    /// Additional classes
    #[props(default = "")]
    class: &'static str,
}

#[component]
pub fn Skeleton(props: SkeletonProps) -> Element {
    rsx! {
        div {
            class: "animate-pulse bg-secondary-200 {props.width} {props.height} {props.rounded} {props.class}"
        }
    }
}

/// Skeleton for text lines
#[component]
pub fn SkeletonText(
    #[props(default = 3)] lines: i32,
    #[props(default = "")] class: &'static str
) -> Element {
    rsx! {
        div { class: "space-y-2 {class}",
            for i in 0..lines {
                Skeleton {
                    width: if i == lines - 1 { "w-3/4" } else { "w-full" },
                    height: "h-4"
                }
            }
        }
    }
}

/// Skeleton for cards
#[component]
pub fn SkeletonCard(#[props(default = "")] class: &'static str) -> Element {
    rsx! {
        div { class: "card animate-pulse {class}",
            // Header
            div { class: "flex items-center gap-4 mb-4",
                Skeleton { width: "w-12", height: "h-12", rounded: "rounded-full" }
                div { class: "flex-1 space-y-2",
                    Skeleton { width: "w-1/2", height: "h-4" }
                    Skeleton { width: "w-1/4", height: "h-3" }
                }
            }
            // Content
            SkeletonText { lines: 2 }
        }
    }
}

/// Skeleton for table rows
#[component]
pub fn SkeletonTable(
    #[props(default = 5)] rows: i32,
    #[props(default = 4)] cols: i32
) -> Element {
    rsx! {
        div { class: "space-y-3",
            for _ in 0..rows {
                div { class: "flex gap-4",
                    for _ in 0..cols {
                        Skeleton { width: "flex-1", height: "h-8" }
                    }
                }
            }
        }
    }
}
