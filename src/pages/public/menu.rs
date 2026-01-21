//! Public Menu Page (SSR)
//!
//! Customer-facing menu with SSR for SEO and fast first paint.

use crate::shared::MenuItemResponse;
use dioxus::prelude::*;

use crate::components::menu::{CategoryList, MenuHeader, MenuItemCard, SearchOverlay};
use crate::components::ui::Skeleton;
use crate::server::functions::menu::{
    get_public_categories, get_public_menu_item, get_public_menu_items, get_tenant_by_slug,
    search_public_menu_items,
};

/// Public Menu Page
#[component]
pub fn PublicMenu(tenant_slug: String) -> Element {
    // State
    let mut selected_category = use_signal(|| Option::<String>::None);
    let mut search_open = use_signal(|| false);
    let mut search_query = use_signal(String::new);
    let mut selected_item = use_signal(|| Option::<MenuItemResponse>::None);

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
                        MenuItemsList {
                            items_future: items_future,
                            on_item_click: move |item: MenuItemResponse| {
                                selected_item.set(Some(item));
                            }
                        }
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
                        SearchResults {
                            search_future: search_future,
                            query: search_query(),
                            on_item_click: move |item: MenuItemResponse| {
                                selected_item.set(Some(item));
                                search_open.set(false);
                                search_query.set(String::new());
                            }
                        }
                    }

                    // Item Detail Modal
                    if let Some(item) = selected_item() {
                        ItemDetailModal {
                            item: item,
                            on_close: move |_| selected_item.set(None),
                        }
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
fn MenuItemsList(
    items_future: Resource<Result<Vec<MenuItemResponse>, ServerFnError>>,
    on_item_click: EventHandler<MenuItemResponse>,
) -> Element {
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
                            on_click: {
                                let item_clone = item.clone();
                                move |_id| {
                                    on_item_click.call(item_clone.clone());
                                }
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
    on_item_click: EventHandler<MenuItemResponse>,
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
                            item: item.clone(),
                            on_click: {
                                let item_clone = item.clone();
                                move |_id| {
                                    on_item_click.call(item_clone.clone());
                                }
                            }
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

// ============================================================================
// Item Detail Modal
// ============================================================================

/// Item detail modal component
#[component]
fn ItemDetailModal(item: MenuItemResponse, on_close: EventHandler<()>) -> Element {
    // Handle escape key and backdrop click to close
    let handle_backdrop_click = move |_| {
        on_close.call(());
    };

    rsx! {
        // Modal backdrop
        div {
            class: "fixed inset-0 z-50 flex items-end sm:items-center justify-center bg-black/50 animate-fade-in",
            onclick: handle_backdrop_click,

            // Modal content (prevent click propagation)
            div {
                class: "bg-white w-full sm:max-w-lg sm:rounded-2xl rounded-t-2xl max-h-[90vh] overflow-y-auto animate-slide-up",
                onclick: move |e| e.stop_propagation(),

                // Close button (mobile swipe indicator)
                div { class: "sticky top-0 bg-white pt-3 pb-2 px-4 flex justify-center sm:hidden",
                    div { class: "w-10 h-1 bg-gray-300 rounded-full" }
                }

                // Image section
                if let Some(ref image_url) = item.image_url {
                    div { class: "relative w-full aspect-video bg-gray-100",
                        img {
                            class: "w-full h-full object-cover",
                            src: "{image_url}",
                            alt: "{item.name}",
                        }
                        // Close button (desktop)
                        button {
                            class: "absolute top-4 right-4 w-10 h-10 bg-white/90 rounded-full flex items-center justify-center hover:bg-white transition-colors shadow-lg",
                            onclick: move |_| on_close.call(()),
                            svg { class: "w-5 h-5 text-gray-600", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M6 18L18 6M6 6l12 12" }
                            }
                        }
                    }
                } else {
                    // Close button when no image
                    div { class: "hidden sm:flex justify-end px-4 pt-4",
                        button {
                            class: "w-10 h-10 bg-gray-100 rounded-full flex items-center justify-center hover:bg-gray-200 transition-colors",
                            onclick: move |_| on_close.call(()),
                            svg { class: "w-5 h-5 text-gray-600", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M6 18L18 6M6 6l12 12" }
                            }
                        }
                    }
                }

                // Content section
                div { class: "p-6 space-y-4",
                    // Header with name and price
                    div { class: "flex justify-between items-start gap-4",
                        div { class: "flex-1",
                            h2 { class: "text-2xl font-bold text-gray-900", "{item.name}" }
                        }
                        div { class: "text-right",
                            if let Some(promo) = item.promotional_price {
                                p { class: "text-sm text-gray-400 line-through", "R$ {item.price:.2}" }
                                p { class: "text-2xl font-bold text-green-600", "R$ {promo:.2}" }
                            } else {
                                p { class: "text-2xl font-bold text-primary-600", "R$ {item.price:.2}" }
                            }
                        }
                    }

                    // Description
                    if let Some(ref desc) = item.description {
                        div { class: "prose prose-gray max-w-none",
                            p { class: "text-gray-600 leading-relaxed", "{desc}" }
                        }
                    }

                    // Tags
                    if !item.tags.is_empty() {
                        div { class: "flex flex-wrap gap-2",
                            for tag in &item.tags {
                                span {
                                    class: "inline-flex items-center px-3 py-1 rounded-full text-sm font-medium bg-primary-100 text-primary-700",
                                    "{tag.name}"
                                }
                            }
                        }
                    }

                    // Preparation time
                    if let Some(prep_time) = item.prep_time_minutes {
                        div { class: "flex items-center gap-2 text-gray-500",
                            svg { class: "w-5 h-5", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M12 8v4l3 3m6-3a9 9 0 11-18 0 9 9 0 0118 0z" }
                            }
                            span { "Tempo de preparo: {prep_time} minutos" }
                        }
                    }

                    // Availability badge
                    div { class: "pt-2",
                        if item.is_available {
                            span { class: "inline-flex items-center px-3 py-1 rounded-full text-sm font-medium bg-green-100 text-green-700",
                                svg { class: "w-4 h-4 mr-1", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                    path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M5 13l4 4L19 7" }
                                }
                                "Disponível"
                            }
                        } else {
                            span { class: "inline-flex items-center px-3 py-1 rounded-full text-sm font-medium bg-red-100 text-red-700",
                                svg { class: "w-4 h-4 mr-1", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                    path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M6 18L18 6M6 6l12 12" }
                                }
                                "Indisponível"
                            }
                        }
                    }
                }

                // Footer with close button (mobile)
                div { class: "p-4 border-t border-gray-100 sm:hidden",
                    button {
                        class: "w-full py-3 bg-gray-100 text-gray-700 font-medium rounded-xl hover:bg-gray-200 transition-colors",
                        onclick: move |_| on_close.call(()),
                        "Fechar"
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
            "O cardápio que você está procurando não está disponível. Verifique o endereço ou entre em contato com o estabelecimento.",
        )
    } else if error_lower.contains("connection")
        || error_lower.contains("network")
        || error_lower.contains("timeout")
    {
        (
            "📡",
            "Problema de conexão",
            "Não foi possível conectar ao servidor. Verifique sua conexão com a internet e tente novamente.",
        )
    } else if error_lower.contains("permission")
        || error_lower.contains("unauthorized")
        || error_lower.contains("forbidden")
    {
        (
            "🔒",
            "Acesso restrito",
            "Você não tem permissão para acessar este conteúdo.",
        )
    } else if error_lower.contains("maintenance") || error_lower.contains("unavailable") {
        (
            "🔧",
            "Em manutenção",
            "O sistema está em manutenção. Por favor, tente novamente em alguns minutos.",
        )
    } else {
        (
            "😕",
            "Ops! Algo deu errado",
            "Ocorreu um erro inesperado. Por favor, tente novamente mais tarde.",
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
