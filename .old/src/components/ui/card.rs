//! Card Component
//!
//! Container component for content.

use dioxus::prelude::*;

#[derive(Props, Clone, PartialEq)]
pub struct CardProps {
    /// Card content
    children: Element,
    /// Hover effect
    #[props(default = false)]
    hover: bool,
    /// Additional classes
    #[props(default = "")]
    class: &'static str,
    /// Click handler (makes card clickable)
    #[props(default)]
    onclick: Option<EventHandler<MouseEvent>>,
}

#[component]
pub fn Card(props: CardProps) -> Element {
    let base_class = if props.hover { "card-hover" } else { "card" };
    let cursor_class = if props.onclick.is_some() {
        "cursor-pointer"
    } else {
        ""
    };

    rsx! {
        div {
            class: "{base_class} {cursor_class} {props.class}",
            onclick: move |e| {
                if let Some(handler) = &props.onclick {
                    handler.call(e);
                }
            },
            {props.children}
        }
    }
}

/// Card Header component
#[component]
pub fn CardHeader(children: Element, #[props(default = "")] class: &'static str) -> Element {
    rsx! {
        div { class: "mb-4 {class}",
            {children}
        }
    }
}

/// Card Title component
#[component]
pub fn CardTitle(children: Element) -> Element {
    rsx! {
        h3 { class: "text-lg font-semibold text-secondary-900",
            {children}
        }
    }
}

/// Card Content component
#[component]
pub fn CardContent(children: Element, #[props(default = "")] class: &'static str) -> Element {
    rsx! {
        div { class: "{class}",
            {children}
        }
    }
}

/// Card Footer component
#[component]
pub fn CardFooter(children: Element, #[props(default = "")] class: &'static str) -> Element {
    rsx! {
        div { class: "mt-4 pt-4 border-t border-secondary-100 {class}",
            {children}
        }
    }
}
