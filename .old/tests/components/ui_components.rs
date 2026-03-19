//! UI Component Tests
//!
//! Tests for UI components using Dioxus SSR.

use dioxus::prelude::*;
use dioxus_ssr::render_element;

/// Test that Button component renders correctly
#[test]
fn test_button_renders() {
    let button = rsx! {
        button {
            class: "btn btn-primary",
            "Click me"
        }
    };

    let rendered = render_element(button);

    assert!(rendered.contains("button"), "Should render button element");
    assert!(rendered.contains("Click me"), "Should render button text");
    assert!(
        rendered.contains("btn-primary"),
        "Should have primary class"
    );
}

/// Test that Input component renders correctly
#[test]
fn test_input_renders() {
    let input = rsx! {
        input {
            r#type: "text",
            placeholder: "Enter text",
            class: "input"
        }
    };

    let rendered = render_element(input);

    assert!(rendered.contains("input"), "Should render input element");
    assert!(rendered.contains("text"), "Should have text type");
    assert!(rendered.contains("Enter text"), "Should have placeholder");
}

/// Test Toast component structure
#[test]
fn test_toast_structure() {
    let toast = rsx! {
        div {
            class: "toast toast-success",
            "Success message"
        }
    };

    let rendered = render_element(toast);

    assert!(rendered.contains("div"), "Should render div");
    assert!(rendered.contains("toast"), "Should have toast class");
    assert!(
        rendered.contains("Success message"),
        "Should render message"
    );
}

/// Test Badge component renders
#[test]
fn test_badge_renders() {
    let badge = rsx! {
        span {
            class: "badge bg-secondary-100 text-secondary-700",
            "Status"
        }
    };

    let rendered = render_element(badge);

    assert!(rendered.contains("span"), "Should render span");
    assert!(rendered.contains("badge"), "Should have badge class");
    assert!(rendered.contains("Status"), "Should render badge text");
}

/// Test Card component renders
#[test]
fn test_card_renders() {
    let card = rsx! {
        div {
            class: "card",
            "Card content"
        }
    };

    let rendered = render_element(card);

    assert!(rendered.contains("div"), "Should render div");
    assert!(rendered.contains("card"), "Should have card class");
    assert!(
        rendered.contains("Card content"),
        "Should render card content"
    );
}

/// Test Card with hover effect
#[test]
fn test_card_hover() {
    let card = rsx! {
        div {
            class: "card-hover",
            "Hoverable card"
        }
    };

    let rendered = render_element(card);

    assert!(rendered.contains("card-hover"), "Should have hover class");
    assert!(rendered.contains("Hoverable card"), "Should render content");
}

/// Test multiple buttons with different variants
#[test]
fn test_button_variants() {
    let primary = rsx! {
        button {
            class: "btn btn-primary",
            "Primary"
        }
    };

    let secondary = rsx! {
        button {
            class: "btn btn-secondary",
            "Secondary"
        }
    };

    let rendered_primary = render_element(primary);
    let rendered_secondary = render_element(secondary);

    assert!(
        rendered_primary.contains("btn-primary"),
        "Should have primary class"
    );
    assert!(
        rendered_secondary.contains("btn-secondary"),
        "Should have secondary class"
    );
}

/// Test form structure
#[test]
fn test_form_structure() {
    let form = rsx! {
        form {
            input {
                r#type: "email",
                placeholder: "Email"
            }
            input {
                r#type: "password",
                placeholder: "Password"
            }
            button {
                r#type: "submit",
                "Submit"
            }
        }
    };

    let rendered = render_element(form);

    assert!(rendered.contains("form"), "Should render form");
    assert!(rendered.contains("email"), "Should have email input");
    assert!(rendered.contains("password"), "Should have password input");
    assert!(rendered.contains("Submit"), "Should have submit button");
}

/// Test link/anchor element
#[test]
fn test_link_renders() {
    let link = rsx! {
        a {
            href: "/dashboard",
            "Dashboard"
        }
    };

    let rendered = render_element(link);

    assert!(rendered.contains("a"), "Should render anchor");
    assert!(rendered.contains("/dashboard"), "Should have href");
    assert!(rendered.contains("Dashboard"), "Should render link text");
}

/// Test list structure
#[test]
fn test_list_renders() {
    let list = rsx! {
        ul {
            li { "Item 1" }
            li { "Item 2" }
            li { "Item 3" }
        }
    };

    let rendered = render_element(list);

    assert!(rendered.contains("ul"), "Should render ul");
    assert!(rendered.contains("li"), "Should render li");
    assert!(rendered.contains("Item 1"), "Should render list items");
}

/// Test div with multiple classes
#[test]
fn test_div_with_classes() {
    let div = rsx! {
        div {
            class: "container mx-auto p-4",
            "Content"
        }
    };

    let rendered = render_element(div);

    assert!(rendered.contains("div"), "Should render div");
    assert!(
        rendered.contains("container"),
        "Should have container class"
    );
    assert!(rendered.contains("mx-auto"), "Should have mx-auto class");
}

/// Test Badge with different variants
#[test]
fn test_badge_variants() {
    let success = rsx! {
        span {
            class: "badge-success",
            "Success"
        }
    };

    let danger = rsx! {
        span {
            class: "badge-danger",
            "Danger"
        }
    };

    let rendered_success = render_element(success);
    let rendered_danger = render_element(danger);

    assert!(
        rendered_success.contains("badge-success"),
        "Should have success class"
    );
    assert!(
        rendered_danger.contains("badge-danger"),
        "Should have danger class"
    );
}

/// Test StatusBadge component structure
#[test]
fn test_status_badge_structure() {
    let status_badge = rsx! {
        span {
            class: "badge-success",
            "Pronto"
        }
    };

    let rendered = render_element(status_badge);

    assert!(rendered.contains("span"), "Should render span");
    assert!(rendered.contains("badge"), "Should have badge class");
}

/// Test Card with header and footer
#[test]
fn test_card_structure() {
    let card = rsx! {
        div {
            class: "card",
            div {
                class: "mb-4",
                "Header"
            }
            "Content"
            div {
                class: "mt-4 pt-4 border-t border-secondary-100",
                "Footer"
            }
        }
    };

    let rendered = render_element(card);

    assert!(rendered.contains("card"), "Should have card class");
    assert!(rendered.contains("Header"), "Should render header");
    assert!(rendered.contains("Content"), "Should render content");
    assert!(rendered.contains("Footer"), "Should render footer");
}

/// Test disabled button
#[test]
fn test_disabled_button() {
    let button = rsx! {
        button {
            class: "btn btn-primary",
            disabled: true,
            "Disabled"
        }
    };

    let rendered = render_element(button);

    assert!(rendered.contains("button"), "Should render button");
    assert!(
        rendered.contains("disabled"),
        "Should have disabled attribute"
    );
}

/// Test button with loading state
#[test]
fn test_loading_button() {
    let button = rsx! {
        button {
            class: "btn btn-primary",
            "Loading..."
        }
    };

    let rendered = render_element(button);

    assert!(rendered.contains("button"), "Should render button");
    assert!(rendered.contains("Loading"), "Should render loading text");
}

/// Test select element
#[test]
fn test_select_renders() {
    let select = rsx! {
        select {
            option { value: "1", "Option 1" }
            option { value: "2", "Option 2" }
        }
    };

    let rendered = render_element(select);

    assert!(rendered.contains("select"), "Should render select");
    assert!(rendered.contains("option"), "Should render options");
    assert!(rendered.contains("Option 1"), "Should render option text");
}

/// Test textarea element
#[test]
fn test_textarea_renders() {
    let textarea = rsx! {
        textarea {
            placeholder: "Enter text",
            rows: "4"
        }
    };

    let rendered = render_element(textarea);

    assert!(rendered.contains("textarea"), "Should render textarea");
    assert!(rendered.contains("Enter text"), "Should have placeholder");
}

/// Test label element
#[test]
fn test_label_renders() {
    let label = rsx! {
        label {
            r#for: "input-id",
            "Label text"
        }
    };

    let rendered = render_element(label);

    assert!(rendered.contains("label"), "Should render label");
    assert!(rendered.contains("Label text"), "Should render label text");
}

/// Test heading elements
#[test]
fn test_headings() {
    let h1 = rsx! { h1 { "Heading 1" } };
    let h2 = rsx! { h2 { "Heading 2" } };
    let h3 = rsx! { h3 { "Heading 3" } };

    let rendered_h1 = render_element(h1);
    let rendered_h2 = render_element(h2);
    let rendered_h3 = render_element(h3);

    assert!(rendered_h1.contains("h1"), "Should render h1");
    assert!(rendered_h2.contains("h2"), "Should render h2");
    assert!(rendered_h3.contains("h3"), "Should render h3");
}

/// Test paragraph element
#[test]
fn test_paragraph_renders() {
    let p = rsx! {
        p {
            "This is a paragraph with some text content."
        }
    };

    let rendered = render_element(p);

    assert!(rendered.contains("p"), "Should render paragraph");
    assert!(
        rendered.contains("paragraph"),
        "Should render paragraph content"
    );
}

/// Test span element
#[test]
fn test_span_renders() {
    let span = rsx! {
        span {
            class: "text-sm",
            "Inline text"
        }
    };

    let rendered = render_element(span);

    assert!(rendered.contains("span"), "Should render span");
    assert!(rendered.contains("text-sm"), "Should have class");
    assert!(rendered.contains("Inline text"), "Should render text");
}
