//! Button Component
//!
//! Reusable button with variants and sizes.

use dioxus::prelude::*;

/// Button variants for styling buttons with different purposes.
/// Part of the design system - all variants should be available.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum ButtonVariant {
    #[default]
    Primary,
    Secondary,
    Danger,
    Ghost,
}

impl ButtonVariant {
    fn class(&self) -> &'static str {
        match self {
            ButtonVariant::Primary => "btn-primary",
            ButtonVariant::Secondary => "btn-secondary",
            ButtonVariant::Danger => "btn-danger",
            ButtonVariant::Ghost => "btn-ghost",
        }
    }
}

/// Button sizes for different contexts.
/// Part of the design system - all sizes should be available.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum ButtonSize {
    Small,
    #[default]
    Medium,
    Large,
}

impl ButtonSize {
    fn class(&self) -> &'static str {
        match self {
            ButtonSize::Small => "btn-sm",
            ButtonSize::Medium => "",
            ButtonSize::Large => "btn-lg",
        }
    }
}

/// Button component props
#[derive(Props, Clone, PartialEq)]
pub struct ButtonProps {
    /// Button content
    children: Element,
    /// Click handler
    #[props(default)]
    onclick: Option<EventHandler<MouseEvent>>,
    /// Button variant
    #[props(default)]
    variant: ButtonVariant,
    /// Button size
    #[props(default)]
    size: ButtonSize,
    /// Disabled state
    #[props(default = false)]
    disabled: bool,
    /// Loading state
    #[props(default = false)]
    loading: bool,
    /// Full width
    #[props(default = false)]
    full_width: bool,
    /// Button type
    #[props(default = "button")]
    r#type: &'static str,
    /// Additional classes
    #[props(default = "")]
    class: &'static str,
}

#[component]
pub fn Button(props: ButtonProps) -> Element {
    let variant_class = props.variant.class();
    let size_class = props.size.class();
    let width_class = if props.full_width { "w-full" } else { "" };
    let loading_class = if props.loading {
        "opacity-75 cursor-wait"
    } else {
        ""
    };

    rsx! {
        button {
            r#type: "{props.r#type}",
            class: "{variant_class} {size_class} {width_class} {loading_class} {props.class}",
            disabled: props.disabled || props.loading,
            onclick: move |e| {
                if let Some(handler) = &props.onclick {
                    handler.call(e);
                }
            },
            if props.loading {
                // Loading spinner
                svg {
                    class: "animate-spin -ml-1 mr-2 h-4 w-4",
                    fill: "none",
                    view_box: "0 0 24 24",
                    circle {
                        class: "opacity-25",
                        cx: "12",
                        cy: "12",
                        r: "10",
                        stroke: "currentColor",
                        stroke_width: "4"
                    }
                    path {
                        class: "opacity-75",
                        fill: "currentColor",
                        d: "M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4zm2 5.291A7.962 7.962 0 014 12H0c0 3.042 1.135 5.824 3 7.938l3-2.647z"
                    }
                }
            }
            {props.children}
        }
    }
}
