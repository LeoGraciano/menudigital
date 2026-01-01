//! Category List Component
//!
//! Horizontal scrollable list of categories for filtering menu items.

use dioxus::prelude::*;
use menudigital_shared::CategoryResponse;

#[derive(Props, Clone, PartialEq)]
pub struct CategoryListProps {
    /// List of categories
    pub categories: Vec<CategoryResponse>,
    /// Currently selected category ID (None = all)
    pub selected_id: Option<String>,
    /// Callback when category is selected
    pub on_select: EventHandler<Option<String>>,
}

#[component]
pub fn CategoryList(props: CategoryListProps) -> Element {
    rsx! {
        div { class: "w-full overflow-x-auto scrollbar-hide",
            div { class: "flex gap-2 px-4 py-3 min-w-max",
                // "Todos" button
                button {
                    class: format!(
                        "flex-shrink-0 px-4 py-2 rounded-full text-sm font-medium transition-all {}",
                        if props.selected_id.is_none() {
                            "bg-primary-500 text-white shadow-md"
                        } else {
                            "bg-secondary-100 text-secondary-700 hover:bg-secondary-200"
                        }
                    ),
                    onclick: move |_| props.on_select.call(None),
                    "Todos"
                }

                // Category buttons
                for category in &props.categories {
                    CategoryPill {
                        category: category.clone(),
                        is_selected: props.selected_id.as_ref() == Some(&category.id),
                        on_click: props.on_select.clone()
                    }
                }
            }
        }
    }
}

#[derive(Props, Clone, PartialEq)]
struct CategoryPillProps {
    category: CategoryResponse,
    is_selected: bool,
    on_click: EventHandler<Option<String>>,
}

#[component]
fn CategoryPill(props: CategoryPillProps) -> Element {
    let category_id = props.category.id.clone();

    rsx! {
        button {
            class: format!(
                "flex-shrink-0 px-4 py-2 rounded-full text-sm font-medium transition-all {}",
                if props.is_selected {
                    "bg-primary-500 text-white shadow-md"
                } else {
                    "bg-secondary-100 text-secondary-700 hover:bg-secondary-200"
                }
            ),
            onclick: move |_| props.on_click.call(Some(category_id.clone())),

            // Category name with item count
            span { "{props.category.name}" }
            if props.category.item_count > 0 {
                span { class: "ml-1.5 text-xs opacity-70",
                    "({props.category.item_count})"
                }
            }
        }
    }
}
