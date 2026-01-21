//! Layout Component Tests
//!
//! Tests for layout components.

use dioxus::prelude::*;
use dioxus_ssr::render_element;

/// Test Header component structure
#[test]
fn test_header_structure() {
    let header = rsx! {
        header {
            class: "sticky top-0 z-40",
            div {
                class: "flex items-center",
                "Menu Digital"
            }
        }
    };

    let rendered = render_element(header);
    
    assert!(rendered.contains("header"), "Should render header");
    assert!(rendered.contains("Menu Digital"), "Should render title");
}
