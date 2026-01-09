//! Badge Component
//!
//! Status indicators and labels.

use dioxus::prelude::*;

/// Badge variants for styling badges with different colors/meanings.
/// All variants are used by StatusBadge component for status display.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum BadgeVariant {
    #[default]
    Default,
    Success,
    Warning,
    Danger,
    Info,
}

impl BadgeVariant {
    fn class(&self) -> &'static str {
        match self {
            BadgeVariant::Default => "badge bg-secondary-100 text-secondary-700",
            BadgeVariant::Success => "badge-success",
            BadgeVariant::Warning => "badge-warning",
            BadgeVariant::Danger => "badge-danger",
            BadgeVariant::Info => "badge-info",
        }
    }
}

#[derive(Props, Clone, PartialEq)]
pub struct BadgeProps {
    /// Badge content
    children: Element,
    /// Badge variant
    #[props(default)]
    variant: BadgeVariant,
    /// Additional classes
    #[props(default = "")]
    class: &'static str,
}

#[component]
pub fn Badge(props: BadgeProps) -> Element {
    let variant_class = props.variant.class();

    rsx! {
        span { class: "{variant_class} {props.class}",
            {props.children}
        }
    }
}

// Convenience components for common badge types

#[component]
pub fn StatusBadge(status: String) -> Element {
    let (variant, label) = match status.as_str() {
        "pending" => (BadgeVariant::Warning, "Pendente"),
        "confirmed" => (BadgeVariant::Info, "Confirmado"),
        "preparing" => (BadgeVariant::Warning, "Preparando"),
        "ready" => (BadgeVariant::Success, "Pronto"),
        "delivered" => (BadgeVariant::Success, "Entregue"),
        "cancelled" => (BadgeVariant::Danger, "Cancelado"),
        "rejected" => (BadgeVariant::Danger, "Rejeitado"),
        "open" => (BadgeVariant::Success, "Aberta"),
        "awaiting_payment" => (BadgeVariant::Warning, "Aguardando"),
        "paid" => (BadgeVariant::Success, "Paga"),
        "available" => (BadgeVariant::Success, "Disponivel"),
        "occupied" => (BadgeVariant::Warning, "Ocupada"),
        "reserved" => (BadgeVariant::Info, "Reservada"),
        "inactive" => (BadgeVariant::Default, "Inativa"),
        _ => (BadgeVariant::Default, status.as_str()),
    };

    rsx! {
        Badge { variant: variant,
            "{label}"
        }
    }
}
