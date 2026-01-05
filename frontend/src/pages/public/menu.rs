//! Public Menu Page (SSR)
//!
//! Customer-facing menu with SSR for SEO and fast first paint.

use dioxus::prelude::*;
use menudigital_shared::{CategoryResponse, MenuItemResponse, TenantPublicResponse};

use crate::components::menu::{CategoryList, MenuHeader, MenuItemCard, SearchBar, SearchOverlay};
use crate::components::ui::Skeleton;
use crate::server::functions::menu::{
    get_public_categories, get_public_menu_items, get_public_menu_item,
    get_tenant_by_slug, search_public_menu_items,
};

/// Public Menu Page
#[component]
pub fn PublicMenu(tenant_slug: String) -> Element {
    // State
    let mut selected_category = use_signal(|| Option::<String>::None);
    let mut search_open = use_signal(|| false);
    let mut search_query = use_signal(|| String::new());

    // Fetch tenant info
    let tenant_slug_clone = tenant_slug.clone();
    let tenant_future = use_server_future(move || {
        let slug = tenant_slug_clone.clone();
        async move { get_tenant_by_slug(slug).await }
    })?;

    // Fetch categories
    let tenant_slug_for_categories = tenant_slug.clone();
    let categories_future = use_server_future(move || {
        let slug = tenant_slug_for_categories.clone();
        async move { get_public_categories(slug, None).await }
    })?;

    // Fetch menu items based on selected category
    let tenant_slug_for_items = tenant_slug.clone();
    let category_id = selected_category();
    let items_future = use_resource(move || {
        let slug = tenant_slug_for_items.clone();
        let cat = category_id.clone();
        async move { get_public_menu_items(slug, cat, None, None).await }
    });

    // Search results
    let tenant_slug_for_search = tenant_slug.clone();
    let query = search_query();
    let search_future = use_resource(move || {
        let slug = tenant_slug_for_search.clone();
        let q = query.clone();
        async move {
            if q.len() >= 2 {
                search_public_menu_items(slug, q, None).await
            } else {
                Ok(vec![])
            }
        }
    });

    // Render based on loading states
    let tenant_result = tenant_future.read();
    let categories_result = categories_future.read();

    match (&*tenant_result, &*categories_result) {
        (Some(Ok(tenant)), Some(Ok(categories))) => {
            rsx! {
                div { class: "min-h-screen bg-secondary-50 safe-area-bottom",
                    // Header
                    MenuHeader {
                        tenant: tenant.clone(),
                        show_search: true,
                        on_search_click: move |_| search_open.set(true)
                    }

                    // Categories
                    div { class: "bg-white border-b border-secondary-100",
                        CategoryList {
                            categories: categories.clone(),
                            selected_id: selected_category(),
                            on_select: move |id| selected_category.set(id)
                        }
                    }

                    // Menu Items
                    main { class: "container mx-auto px-4 py-4",
                        MenuItemsList { items_future: items_future }
                    }

                    // Search Overlay
                    SearchOverlay {
                        is_open: search_open(),
                        value: search_query(),
                        on_change: move |v| search_query.set(v),
                        on_close: move |_| {
                            search_open.set(false);
                            search_query.set(String::new());
                        },
                        SearchResults { search_future: search_future, query: search_query() }
                    }
                }
            }
        }
        (Some(Err(e)), _) => {
            rsx! {
                ErrorPage { message: e.to_string() }
            }
        }
        (_, Some(Err(e))) => {
            rsx! {
                ErrorPage { message: e.to_string() }
            }
        }
        _ => {
            rsx! {
                LoadingPage {}
            }
        }
    }
}

/// Menu items list component
#[component]
fn MenuItemsList(items_future: Resource<Result<Vec<MenuItemResponse>, ServerFnError>>) -> Element {
    let items_result = items_future.read();

    match &*items_result {
        Some(Ok(items)) if items.is_empty() => {
            rsx! {
                div { class: "text-center py-12",
                    div { class: "text-4xl mb-4", "🍽️" }
                    p { class: "text-secondary-500", "Nenhum item encontrado nesta categoria." }
                }
            }
        }
        Some(Ok(items)) => {
            rsx! {
                div { class: "space-y-3",
                    for item in items {
                        MenuItemCard {
                            key: "{item.id}",
                            item: item.clone(),
                            on_click: move |_id| {
                                // TODO: Navigate to item detail or open modal
                            }
                        }
                    }
                }
            }
        }
        Some(Err(e)) => {
            rsx! {
                div { class: "text-center py-12",
                    div { class: "text-4xl mb-4", "❌" }
                    p { class: "text-danger-600", "Erro ao carregar itens: {e}" }
                }
            }
        }
        None => {
            rsx! {
                div { class: "space-y-3",
                    for _ in 0..4 {
                        MenuItemSkeleton {}
                    }
                }
            }
        }
    }
}

/// Search results component
#[component]
fn SearchResults(
    search_future: Resource<Result<Vec<MenuItemResponse>, ServerFnError>>,
    query: String,
) -> Element {
    let results = search_future.read();

    if query.len() < 2 {
        return rsx! {
            div { class: "px-4 py-8 text-center text-secondary-400",
                "Digite pelo menos 2 caracteres para buscar"
            }
        };
    }

    match &*results {
        Some(Ok(items)) if items.is_empty() => {
            rsx! {
                div { class: "px-4 py-12 text-center",
                    div { class: "text-4xl mb-4", "🔍" }
                    p { class: "text-secondary-500", "Nenhum resultado para \"{query}\"" }
                }
            }
        }
        Some(Ok(items)) => {
            rsx! {
                div { class: "px-4 py-4 space-y-3",
                    p { class: "text-sm text-secondary-500 mb-2",
                        "{items.len()} resultado(s) encontrado(s)"
                    }
                    for item in items {
                        MenuItemCard {
                            key: "{item.id}",
                            item: item.clone()
                        }
                    }
                }
            }
        }
        Some(Err(e)) => {
            rsx! {
                div { class: "px-4 py-8 text-center text-danger-600",
                    "Erro na busca: {e}"
                }
            }
        }
        None => {
            rsx! {
                div { class: "px-4 py-4 space-y-3",
                    for _ in 0..3 {
                        MenuItemSkeleton {}
                    }
                }
            }
        }
    }
}

/// Menu item skeleton for loading state
#[component]
fn MenuItemSkeleton() -> Element {
    rsx! {
        div { class: "card",
            div { class: "flex gap-4",
                // Image skeleton
                Skeleton { class: "w-24 h-24 rounded-lg" }

                // Content skeleton
                div { class: "flex-1 space-y-2",
                    Skeleton { class: "h-5 w-3/4" }
                    Skeleton { class: "h-4 w-full" }
                    Skeleton { class: "h-4 w-1/2" }
                    div { class: "flex justify-between pt-2",
                        Skeleton { class: "h-6 w-20" }
                        Skeleton { class: "h-4 w-16" }
                    }
                }
            }
        }
    }
}

/// Loading page
#[component]
fn LoadingPage() -> Element {
    rsx! {
        div { class: "min-h-screen bg-secondary-50",
            // Header skeleton
            div { class: "bg-white border-b border-secondary-100 px-4 py-3",
                div { class: "flex items-center gap-3",
                    Skeleton { class: "w-12 h-12 rounded-xl" }
                    div { class: "space-y-2",
                        Skeleton { class: "h-5 w-32" }
                        Skeleton { class: "h-3 w-20" }
                    }
                }
            }

            // Categories skeleton
            div { class: "bg-white border-b border-secondary-100 px-4 py-3",
                div { class: "flex gap-2",
                    for _ in 0..5 {
                        Skeleton { class: "h-9 w-24 rounded-full" }
                    }
                }
            }

            // Items skeleton
            div { class: "container mx-auto px-4 py-4 space-y-3",
                for _ in 0..4 {
                    MenuItemSkeleton {}
                }
            }
        }
    }
}

/// Error page with user-friendly messages
#[component]
fn ErrorPage(message: String) -> Element {
    // Parse error to show user-friendly message
    let (emoji, title, description) = parse_error_for_user(&message);

    rsx! {
        div { class: "min-h-screen bg-secondary-50 flex items-center justify-center px-4",
            div { class: "text-center max-w-md",
                div { class: "text-6xl mb-4", "{emoji}" }
                h1 { class: "text-xl font-bold text-secondary-900 mb-2",
                    "{title}"
                }
                p { class: "text-secondary-500 mb-6",
                    "{description}"
                }
                a {
                    class: "inline-flex items-center justify-center px-6 py-3 bg-primary-600 text-white font-medium rounded-lg hover:bg-primary-700 transition-colors",
                    href: "/login",
                    "Entrar no sistema"
                }
            }
        }
    }
}

/// Parse error message and return user-friendly content
fn parse_error_for_user(error: &str) -> (&'static str, &'static str, &'static str) {
    let error_lower = error.to_lowercase();

    if error_lower.contains("não encontrado") || error_lower.contains("not found") {
        (
            "🍽️",
            "Restaurante não encontrado",
            "O cardápio que você está procurando não está disponível. Verifique o endereço ou entre em contato com o estabelecimento."
        )
    } else if error_lower.contains("connection") || error_lower.contains("network") || error_lower.contains("timeout") {
        (
            "📡",
            "Problema de conexão",
            "Não foi possível conectar ao servidor. Verifique sua conexão com a internet e tente novamente."
        )
    } else if error_lower.contains("permission") || error_lower.contains("unauthorized") || error_lower.contains("forbidden") {
        (
            "🔒",
            "Acesso restrito",
            "Você não tem permissão para acessar este conteúdo."
        )
    } else if error_lower.contains("maintenance") || error_lower.contains("unavailable") {
        (
            "🔧",
            "Em manutenção",
            "O sistema está em manutenção. Por favor, tente novamente em alguns minutos."
        )
    } else {
        (
            "😕",
            "Ops! Algo deu errado",
            "Ocorreu um erro inesperado. Por favor, tente novamente mais tarde."
        )
    }
}

/// Public Menu Item Detail Page
#[component]
pub fn PublicMenuItem(tenant_slug: String, item_id: String) -> Element {
    // Fetch item details
    let tenant_slug_clone = tenant_slug.clone();
    let item_id_clone = item_id.clone();
    let item_future = use_server_future(move || {
        let slug = tenant_slug_clone.clone();
        let id = item_id_clone.clone();
        async move { get_public_menu_item(slug, id, None).await }
    })?;

    let item_result = item_future.read();

    match &*item_result {
        Some(Ok(item)) => {
            let price_display = format!("R$ {:.2}", item.effective_price);
            let original_price = if item.is_on_sale {
                Some(format!("R$ {:.2}", item.price))
            } else {
                None
            };

            rsx! {
                div { class: "min-h-screen bg-secondary-50 safe-area-top safe-area-bottom",
                    // Back header
                    header { class: "sticky top-0 z-40 bg-white/95 backdrop-blur-sm border-b border-secondary-100",
                        div { class: "container mx-auto px-4 py-3",
                            a {
                                class: "flex items-center gap-2 text-secondary-600 hover:text-secondary-900",
                                href: "/menu/{tenant_slug}",
                                svg {
                                    class: "w-5 h-5",
                                    fill: "none",
                                    stroke: "currentColor",
                                    stroke_width: "2",
                                    view_box: "0 0 24 24",
                                    path {
                                        stroke_linecap: "round",
                                        stroke_linejoin: "round",
                                        d: "M15 19l-7-7 7-7"
                                    }
                                }
                                span { "Voltar ao cardápio" }
                            }
                        }
                    }

                    // Item image
                    if let Some(image_url) = &item.image_url {
                        div { class: "aspect-video w-full bg-secondary-200",
                            img {
                                class: "w-full h-full object-cover",
                                src: "{image_url}",
                                alt: "{item.name}"
                            }
                        }
                    }

                    // Content
                    main { class: "container mx-auto px-4 py-6",
                        // Name and badges
                        div { class: "mb-4",
                            div { class: "flex items-start gap-2 mb-2",
                                h1 { class: "text-2xl font-bold text-secondary-900 flex-1",
                                    "{item.name}"
                                }
                                if item.is_featured {
                                    span { class: "px-2 py-1 text-xs font-medium bg-warning-100 text-warning-700 rounded",
                                        "Destaque"
                                    }
                                }
                            }

                            // Tags
                            if !item.tags.is_empty() {
                                div { class: "flex flex-wrap gap-1",
                                    for tag in &item.tags {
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
                        }

                        // Description
                        if let Some(desc) = &item.description {
                            p { class: "text-secondary-600 mb-6",
                                "{desc}"
                            }
                        }

                        // Price
                        div { class: "card mb-6",
                            div { class: "flex items-baseline gap-3",
                                span { class: "text-3xl font-bold text-primary-600",
                                    "{price_display}"
                                }
                                if let Some(orig) = original_price {
                                    span { class: "text-lg text-secondary-400 line-through",
                                        "{orig}"
                                    }
                                    span { class: "text-sm text-success-600 font-medium",
                                        "Em promoção!"
                                    }
                                }
                            }
                        }

                        // Info cards
                        div { class: "grid grid-cols-2 gap-3 mb-6",
                            if let Some(prep_time) = item.prep_time_minutes {
                                div { class: "card text-center",
                                    div { class: "text-2xl mb-1", "⏱️" }
                                    div { class: "text-sm text-secondary-500", "Tempo de preparo" }
                                    div { class: "font-semibold text-secondary-900", "{prep_time} min" }
                                }
                            }
                            if let Some(calories) = item.calories {
                                div { class: "card text-center",
                                    div { class: "text-2xl mb-1", "🔥" }
                                    div { class: "text-sm text-secondary-500", "Calorias" }
                                    div { class: "font-semibold text-secondary-900", "{calories} kcal" }
                                }
                            }
                        }

                        // Allergens
                        if !item.allergens.is_empty() {
                            div { class: "card bg-warning-50 border-warning-200",
                                h3 { class: "font-semibold text-warning-800 mb-2",
                                    "⚠️ Informações sobre alérgenos"
                                }
                                p { class: "text-warning-700",
                                    "Este item contém: {item.allergens.join(\", \")}"
                                }
                            }
                        }
                    }
                }
            }
        }
        Some(Err(e)) => {
            rsx! {
                ErrorPage { message: e.to_string() }
            }
        }
        None => {
            rsx! {
                LoadingPage {}
            }
        }
    }
}
