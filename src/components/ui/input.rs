//! Input Component
//!
//! Form input fields.

use dioxus::prelude::*;

#[derive(Props, Clone, PartialEq)]
pub struct InputProps {
    /// Input value
    value: String,
    /// Change handler
    onchange: EventHandler<String>,
    /// Placeholder text
    #[props(default = "")]
    placeholder: &'static str,
    /// Input type
    #[props(default = "text")]
    r#type: &'static str,
    /// Label text
    #[props(default)]
    label: Option<&'static str>,
    /// Error message
    #[props(default)]
    error: Option<String>,
    /// Disabled state
    #[props(default = false)]
    disabled: bool,
    /// Required field
    #[props(default = false)]
    required: bool,
    /// Additional classes
    #[props(default = "")]
    class: &'static str,
    /// Input name
    #[props(default = "")]
    name: &'static str,
}

#[component]
pub fn Input(props: InputProps) -> Element {
    let input_class = if props.error.is_some() {
        "input-error"
    } else {
        "input"
    };

    rsx! {
        div { class: "{props.class}",
            // Label
            if let Some(label) = props.label {
                label { class: "label",
                    "{label}"
                    if props.required {
                        span { class: "text-danger-500 ml-1", "*" }
                    }
                }
            }

            // Input field
            input {
                class: "{input_class}",
                r#type: "{props.r#type}",
                name: "{props.name}",
                placeholder: "{props.placeholder}",
                value: "{props.value}",
                disabled: props.disabled,
                required: props.required,
                oninput: move |e| props.onchange.call(e.value())
            }

            // Error message
            if let Some(error) = &props.error {
                p { class: "mt-1 text-sm text-danger-600",
                    "{error}"
                }
            }
        }
    }
}

/// Textarea component
#[derive(Props, Clone, PartialEq)]
pub struct TextareaProps {
    /// Textarea value
    value: String,
    /// Change handler
    onchange: EventHandler<String>,
    /// Placeholder text
    #[props(default = "")]
    placeholder: &'static str,
    /// Label text
    #[props(default)]
    label: Option<&'static str>,
    /// Number of rows
    #[props(default = 3)]
    rows: i32,
    /// Error message
    #[props(default)]
    error: Option<String>,
    /// Disabled state
    #[props(default = false)]
    disabled: bool,
    /// Additional classes
    #[props(default = "")]
    class: &'static str,
}

#[component]
pub fn Textarea(props: TextareaProps) -> Element {
    let input_class = if props.error.is_some() {
        "input-error"
    } else {
        "input"
    };

    rsx! {
        div { class: "{props.class}",
            if let Some(label) = props.label {
                label { class: "label",
                    "{label}"
                }
            }

            textarea {
                class: "{input_class} resize-none",
                placeholder: "{props.placeholder}",
                rows: "{props.rows}",
                disabled: props.disabled,
                value: "{props.value}",
                oninput: move |e| props.onchange.call(e.value())
            }

            if let Some(error) = &props.error {
                p { class: "mt-1 text-sm text-danger-600",
                    "{error}"
                }
            }
        }
    }
}
