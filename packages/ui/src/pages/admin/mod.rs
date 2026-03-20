//! Admin Pages
//!
//! Administrative pages for managing menu, categories, and settings.
//! These pages require admin permissions (TenantAdmin, TenantStaff, or Manager).

use dioxus::prelude::*;
use rust_decimal::Decimal;

use crate::hooks::use_auth_guard_with_role;
use api::functions::admin::{
    AdminArea, AdminCategory, AdminMenuItem, AdminTable, AdminUser, CreateAreaInput,
    CreateCategoryInput, CreateMenuItemInput, CreateTableInput, CreateUserInput, DayHoursConfig,
    OperatingHoursConfig, UpdateAreaInput, UpdateCategoryInput, UpdateMenuItemInput,
    UpdateTableInput, UpdateUnitSettingsInput, UpdateUserInput, create_area, create_category,
    create_menu_item, create_table, create_user, delete_area, delete_category, delete_menu_item,
    delete_table, delete_user, get_admin_areas, get_admin_categories, get_admin_menu_items,
    get_admin_personas, get_admin_tables, get_admin_users, get_unit_settings, reset_user_password,
    toggle_area_status, toggle_category_status, toggle_menu_item_availability,
    toggle_menu_item_featured, toggle_table_status, toggle_user_status, update_area,
    update_category, update_menu_item, update_table, update_unit_settings, update_user,
};
use crate::stores::use_auth;

// ============================================================================
// Admin Categories Page
// ============================================================================

#[component]
pub fn AdminCategories() -> Element {
    // Require manager or above to access admin pages
    use_auth_guard_with_role("manager");

    let auth = use_auth();
    let mut show_form = use_signal(|| false);
    let mut editing_category = use_signal(|| None::<AdminCategory>);
    let mut is_saving = use_signal(|| false);

    let unit_id = auth.user().and_then(|u| u.unit_id.clone());
    let unit_id_for_resource = unit_id.clone();
    let unit_id_for_save = unit_id.clone();
    // Form fields
    let mut name_pt = use_signal(String::new);
    let mut name_en = use_signal(|| None::<String>);
    let mut description_pt = use_signal(|| None::<String>);
    let mut image_url = use_signal(|| None::<String>);
    let mut display_order = use_signal(|| 0i32);

    // Fetch categories
    let mut categories_resource = use_resource(move || {
        let uid = unit_id_for_resource.clone();
        async move {
            if let Some(id) = uid {
                get_admin_categories(id).await
            } else {
                Err(dioxus::prelude::ServerFnError::new(
                    "Unidade não encontrada ou não autenticado",
                ))
            }
        }
    });

    let categories = match categories_resource.read().as_ref() {
        Some(Ok(cats)) => cats.clone(),
        _ => vec![],
    };

    // Reset form
    let mut reset_form = move || {
        name_pt.set(String::new());
        name_en.set(None);
        description_pt.set(None);
        image_url.set(None);
        display_order.set(0);
        editing_category.set(None);
        show_form.set(false);
    };

    // Open edit form
    let mut open_edit = move |cat: AdminCategory| {
        name_pt.set(cat.name_pt.clone());
        name_en.set(cat.name_en.clone());
        description_pt.set(cat.description_pt.clone());
        image_url.set(cat.image_url.clone());
        display_order.set(cat.display_order);
        editing_category.set(Some(cat));
        show_form.set(true);
    };

    // Handle save
    let handle_save = move |_| {
        let uid = unit_id_for_save.clone();
        let name = name_pt.read().clone();
        let name_en_val = name_en.read().clone();
        let desc = description_pt.read().clone();
        let img = image_url.read().clone();
        let order = *display_order.read();
        let editing = editing_category.read().clone();

        spawn(async move {
            is_saving.set(true);
            let result =
                if let Some(cat) = editing {
                    update_category(UpdateCategoryInput {
                            id: cat.id,
                            name_pt: Some(name),
                            name_en: name_en_val,
                            description_pt: desc,
                            description_en: None,
                            image_url: img,
                            display_order: Some(order),
                            parent_category_id: None,
                            is_active: None,
                        },
                    )
                    .await
                } else if let Some(id) = uid {
                    create_category(id,
                        CreateCategoryInput {
                            name_pt: name,
                            name_en: name_en_val,
                            description_pt: desc,
                            description_en: None,
                            image_url: img,
                            display_order: Some(order),
                            parent_category_id: None,
                        },
                    )
                    .await
                } else {
                    Err(dioxus::prelude::ServerFnError::new(
                        "Unidade não encontrada",
                    ))
                };

            is_saving.set(false);

            if result.is_ok() {
                name_pt.set(String::new());
                name_en.set(None);
                description_pt.set(None);
                image_url.set(None);
                display_order.set(0);
                editing_category.set(None);
                show_form.set(false);
                categories_resource.restart();
            }
        });
    };

    // Handle delete
    let handle_delete = move |cat_id: String| {
        spawn(async move {
            if delete_category(cat_id).await.is_ok() {
                categories_resource.restart();
            }
        });
    };

    // Handle toggle status
    let handle_toggle = move |cat_id: String| {
        spawn(async move {
            if toggle_category_status(cat_id).await.is_ok() {
                categories_resource.restart();
            }
        });
    };

    rsx! {
        div { class: "min-h-screen bg-secondary-50",
            // Header
            div { class: "bg-white border-b border-secondary-200 px-6 py-4",
                div { class: "flex items-center justify-between",
                    div {
                        h1 { class: "text-2xl font-bold text-secondary-900", "Categorias" }
                        p { class: "text-sm text-secondary-500", "Gerencie as categorias do cardápio" }
                    }
                    button {
                        class: "px-4 py-2 bg-primary-600 text-white rounded-lg hover:bg-primary-700 flex items-center gap-2",
                        onclick: move |_| {
                            reset_form();
                            show_form.set(true);
                        },
                        svg { class: "w-5 h-5", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                            path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M12 4v16m8-8H4" }
                        }
                        "Nova Categoria"
                    }
                }
            }

            div { class: "p-6",
                // Categories list
                if categories.is_empty() {
                    div { class: "bg-white rounded-xl p-12 text-center",
                        div { class: "w-16 h-16 bg-secondary-100 rounded-full flex items-center justify-center mx-auto mb-4",
                            svg { class: "w-8 h-8 text-secondary-400", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M19 11H5m14 0a2 2 0 012 2v6a2 2 0 01-2 2H5a2 2 0 01-2-2v-6a2 2 0 012-2m14 0V9a2 2 0 00-2-2M5 11V9a2 2 0 012-2m0 0V5a2 2 0 012-2h6a2 2 0 012 2v2M7 7h10" }
                            }
                        }
                        h3 { class: "text-lg font-medium text-secondary-900 mb-2", "Nenhuma categoria" }
                        p { class: "text-secondary-500 mb-4", "Comece criando sua primeira categoria" }
                        button {
                            class: "px-4 py-2 bg-primary-600 text-white rounded-lg hover:bg-primary-700",
                            onclick: move |_| show_form.set(true),
                            "Criar Categoria"
                        }
                    }
                } else {
                    div { class: "bg-white rounded-xl shadow-sm overflow-hidden",
                        table { class: "w-full",
                            thead { class: "bg-secondary-50 border-b border-secondary-200",
                                tr {
                                    th { class: "text-left px-6 py-3 text-xs font-medium text-secondary-500 uppercase", "Nome" }
                                    th { class: "text-left px-6 py-3 text-xs font-medium text-secondary-500 uppercase", "Itens" }
                                    th { class: "text-left px-6 py-3 text-xs font-medium text-secondary-500 uppercase", "Ordem" }
                                    th { class: "text-left px-6 py-3 text-xs font-medium text-secondary-500 uppercase", "Status" }
                                    th { class: "text-right px-6 py-3 text-xs font-medium text-secondary-500 uppercase", "Ações" }
                                }
                            }
                            tbody { class: "divide-y divide-secondary-200",
                                for cat in categories.iter() {
                                    {
                                        let cat_for_edit = cat.clone();
                                        let cat_id_toggle = cat.id.clone();
                                        let cat_id_delete = cat.id.clone();
                                        rsx! {
                                            tr { class: "hover:bg-secondary-50",
                                                td { class: "px-6 py-4",
                                                    div { class: "flex items-center gap-3",
                                                        if let Some(ref img) = cat.image_url {
                                                            img { class: "w-10 h-10 rounded-lg object-cover", src: "{img}" }
                                                        } else {
                                                            div { class: "w-10 h-10 rounded-lg bg-secondary-200 flex items-center justify-center",
                                                                svg { class: "w-5 h-5 text-secondary-400", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                                                    path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M4 16l4.586-4.586a2 2 0 012.828 0L16 16m-2-2l1.586-1.586a2 2 0 012.828 0L20 14m-6-6h.01M6 20h12a2 2 0 002-2V6a2 2 0 00-2-2H6a2 2 0 00-2 2v12a2 2 0 002 2z" }
                                                                }
                                                            }
                                                        }
                                                        div {
                                                            div { class: "font-medium text-secondary-900", "{cat.name_pt}" }
                                                            if let Some(ref desc) = cat.description_pt {
                                                                div { class: "text-sm text-secondary-500 truncate max-w-xs", "{desc}" }
                                                            }
                                                        }
                                                    }
                                                }
                                                td { class: "px-6 py-4 text-secondary-600", "{cat.items_count} itens" }
                                                td { class: "px-6 py-4 text-secondary-600", "{cat.display_order}" }
                                                td { class: "px-6 py-4",
                                                    button {
                                                        class: if cat.is_active {
                                                            "px-2 py-1 text-xs font-medium rounded-full bg-green-100 text-green-800"
                                                        } else {
                                                            "px-2 py-1 text-xs font-medium rounded-full bg-red-100 text-red-800"
                                                        },
                                                        onclick: move |_| handle_toggle(cat_id_toggle.clone()),
                                                        if cat.is_active { "Ativo" } else { "Inativo" }
                                                    }
                                                }
                                                td { class: "px-6 py-4 text-right",
                                                    div { class: "flex items-center justify-end gap-2",
                                                        button {
                                                            class: "p-2 text-secondary-400 hover:text-secondary-600 hover:bg-secondary-100 rounded-lg",
                                                            onclick: move |_| open_edit(cat_for_edit.clone()),
                                                            svg { class: "w-4 h-4", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                                                path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M11 5H6a2 2 0 00-2 2v11a2 2 0 002 2h11a2 2 0 002-2v-5m-1.414-9.414a2 2 0 112.828 2.828L11.828 15H9v-2.828l8.586-8.586z" }
                                                            }
                                                        }
                                                        button {
                                                            class: "p-2 text-red-400 hover:text-red-600 hover:bg-red-50 rounded-lg",
                                                            onclick: move |_| handle_delete(cat_id_delete.clone()),
                                                            svg { class: "w-4 h-4", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                                                path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16" }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                // Loading
                match categories_resource.read().as_ref() {
                    None => rsx! {
                        div { class: "flex justify-center py-12",
                            div { class: "animate-spin rounded-full h-8 w-8 border-b-2 border-primary-600" }
                        }
                    },
                    Some(Err(e)) => rsx! {
                        div { class: "bg-red-50 border border-red-200 rounded-xl p-6 text-center",
                            p { class: "text-red-600", "Erro: {e}" }
                        }
                    },
                    _ => rsx! {}
                }
            }

            // Form Modal
            if *show_form.read() {
                div {
                    class: "fixed inset-0 z-50 flex items-center justify-center p-4 bg-black/50",
                    onclick: move |_| reset_form(),

                    div {
                        class: "bg-white rounded-2xl shadow-2xl w-full max-w-lg",
                        onclick: move |e| e.stop_propagation(),

                        // Modal header
                        div { class: "flex items-center justify-between px-6 py-4 border-b border-secondary-100",
                            h2 { class: "text-xl font-bold text-secondary-900",
                                if editing_category.read().is_some() { "Editar Categoria" } else { "Nova Categoria" }
                            }
                            button {
                                class: "p-2 text-secondary-400 hover:text-secondary-600 rounded-lg hover:bg-secondary-100",
                                onclick: move |_| reset_form(),
                                svg { class: "w-5 h-5", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                    path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M6 18L18 6M6 6l12 12" }
                                }
                            }
                        }

                        // Modal body
                        div { class: "p-6 space-y-4",
                            // Name PT
                            div {
                                label { class: "block text-sm font-medium text-secondary-700 mb-1", "Nome *" }
                                input {
                                    class: "w-full px-4 py-2 border border-secondary-300 rounded-lg focus:ring-2 focus:ring-primary-500 focus:border-primary-500",
                                    r#type: "text",
                                    placeholder: "Nome da categoria",
                                    value: "{name_pt}",
                                    oninput: move |e| name_pt.set(e.value())
                                }
                            }

                            // Name EN
                            div {
                                label { class: "block text-sm font-medium text-secondary-700 mb-1", "Nome (Inglês)" }
                                input {
                                    class: "w-full px-4 py-2 border border-secondary-300 rounded-lg focus:ring-2 focus:ring-primary-500 focus:border-primary-500",
                                    r#type: "text",
                                    placeholder: "Category name",
                                    value: "{name_en.read().clone().unwrap_or_default()}",
                                    oninput: move |e| {
                                        let val = e.value();
                                        name_en.set(if val.is_empty() { None } else { Some(val) });
                                    }
                                }
                            }

                            // Description
                            div {
                                label { class: "block text-sm font-medium text-secondary-700 mb-1", "Descrição" }
                                textarea {
                                    class: "w-full px-4 py-2 border border-secondary-300 rounded-lg focus:ring-2 focus:ring-primary-500 focus:border-primary-500",
                                    rows: "3",
                                    placeholder: "Descrição da categoria",
                                    value: "{description_pt.read().clone().unwrap_or_default()}",
                                    oninput: move |e| {
                                        let val = e.value();
                                        description_pt.set(if val.is_empty() { None } else { Some(val) });
                                    }
                                }
                            }

                            // Image URL
                            div {
                                label { class: "block text-sm font-medium text-secondary-700 mb-1", "URL da Imagem" }
                                input {
                                    class: "w-full px-4 py-2 border border-secondary-300 rounded-lg focus:ring-2 focus:ring-primary-500 focus:border-primary-500",
                                    r#type: "url",
                                    placeholder: "https://...",
                                    value: "{image_url.read().clone().unwrap_or_default()}",
                                    oninput: move |e| {
                                        let val = e.value();
                                        image_url.set(if val.is_empty() { None } else { Some(val) });
                                    }
                                }
                            }

                            // Display order
                            div {
                                label { class: "block text-sm font-medium text-secondary-700 mb-1", "Ordem de exibição" }
                                input {
                                    class: "w-full px-4 py-2 border border-secondary-300 rounded-lg focus:ring-2 focus:ring-primary-500 focus:border-primary-500",
                                    r#type: "number",
                                    value: "{display_order}",
                                    oninput: move |e| {
                                        if let Ok(val) = e.value().parse::<i32>() {
                                            display_order.set(val);
                                        }
                                    }
                                }
                            }
                        }

                        // Modal footer
                        div { class: "px-6 py-4 border-t border-secondary-100 bg-secondary-50 flex justify-end gap-3",
                            button {
                                class: "px-4 py-2 border border-secondary-300 text-secondary-700 rounded-lg hover:bg-secondary-100",
                                onclick: move |_| reset_form(),
                                "Cancelar"
                            }
                            button {
                                class: "px-4 py-2 bg-primary-600 text-white rounded-lg hover:bg-primary-700 disabled:opacity-50",
                                disabled: *is_saving.read() || name_pt.read().is_empty(),
                                onclick: handle_save,
                                if *is_saving.read() { "Salvando..." } else { "Salvar" }
                            }
                        }
                    }
                }
            }
        }
    }
}

// ============================================================================
// Admin Menu Page
// ============================================================================

#[component]
pub fn AdminMenu() -> Element {
    // Require manager or above to access admin pages
    use_auth_guard_with_role("manager");

    let auth = use_auth();
    let mut show_form = use_signal(|| false);
    let mut editing_item = use_signal(|| None::<AdminMenuItem>);
    let mut selected_category = use_signal(|| None::<String>);
    let mut is_saving = use_signal(|| false);

    let unit_id = auth.user().and_then(|u| u.unit_id.clone());
    let unit_id_for_cats = unit_id.clone();
    let unit_id_for_items = unit_id.clone();
    let unit_id_for_save = unit_id.clone();

    // Form fields
    let mut name_pt = use_signal(String::new);
    let mut name_en = use_signal(|| None::<String>);
    let mut description_pt = use_signal(|| None::<String>);
    let mut price = use_signal(|| Decimal::ZERO);
    let mut promotional_price = use_signal(|| None::<Decimal>);
    let mut image_url = use_signal(|| None::<String>);
    let mut category_id = use_signal(String::new);
    let mut display_order = use_signal(|| 0i32);

    // Fetch categories for dropdown
    let categories_resource = use_resource(move || {
        let uid = unit_id_for_cats.clone();
        async move {
            if let Some(id) = uid {
                get_admin_categories(id).await
            } else {
                Err(dioxus::prelude::ServerFnError::new(
                    "Unidade não encontrada ou não autenticado",
                ))
            }
        }
    });

    let categories = match categories_resource.read().as_ref() {
        Some(Ok(cats)) => cats.clone(),
        _ => vec![],
    };

    // Fetch menu items
    let mut items_resource = use_resource(move || {
        let uid = unit_id_for_items.clone();
        let cat = selected_category.read().clone();
        async move {
            if let Some(id) = uid {
                get_admin_menu_items(id, cat).await
            } else {
                Err(dioxus::prelude::ServerFnError::new(
                    "Unidade não encontrada ou não autenticado",
                ))
            }
        }
    });

    let items = match items_resource.read().as_ref() {
        Some(Ok(itms)) => itms.clone(),
        _ => vec![],
    };

    // Reset form
    let mut reset_form = move || {
        name_pt.set(String::new());
        name_en.set(None);
        description_pt.set(None);
        price.set(Decimal::ZERO);
        promotional_price.set(None);
        image_url.set(None);
        category_id.set(String::new());
        display_order.set(0);
        editing_item.set(None);
        show_form.set(false);
    };

    // Open edit form
    let mut open_edit = move |item: AdminMenuItem| {
        name_pt.set(item.name_pt.clone());
        name_en.set(item.name_en.clone());
        description_pt.set(item.description_pt.clone());
        price.set(item.price);
        promotional_price.set(item.promotional_price);
        image_url.set(item.image_url.clone());
        category_id.set(item.category_id.clone());
        display_order.set(item.display_order);
        editing_item.set(Some(item));
        show_form.set(true);
    };

    // Handle save
    let handle_save = move |_| {
        let uid = unit_id_for_save.clone();
        let name = name_pt.read().clone();
        let name_en_val = name_en.read().clone();
        let desc = description_pt.read().clone();
        let p = *price.read();
        let promo = *promotional_price.read();
        let img = image_url.read().clone();
        let cat = category_id.read().clone();
        let order = *display_order.read();
        let editing = editing_item.read().clone();

        spawn(async move {
            is_saving.set(true);
            let result =
                if let Some(item) = editing {
                    update_menu_item(UpdateMenuItemInput {
                            id: item.id,
                            name_pt: Some(name),
                            name_en: name_en_val,
                            description_pt: desc,
                            description_en: None,
                            short_description_pt: None,
                            short_description_en: None,
                            price: Some(p),
                            promotional_price: promo,
                            image_url: img,
                            category_id: Some(cat),
                            display_order: Some(order),
                            prep_time_minutes: None,
                            calories: None,
                            is_available: None,
                            is_featured: None,
                            destination: None,
                        },
                    )
                    .await
                } else if let Some(id) = uid {
                    create_menu_item(id,
                        CreateMenuItemInput {
                            name_pt: name,
                            name_en: name_en_val,
                            description_pt: desc,
                            description_en: None,
                            short_description_pt: None,
                            short_description_en: None,
                            price: p,
                            promotional_price: promo,
                            image_url: img,
                            category_id: cat,
                            display_order: Some(order),
                            prep_time_minutes: None,
                            calories: None,
                            destination: None,
                        },
                    )
                    .await
                } else {
                    Err(dioxus::prelude::ServerFnError::new(
                        "Unidade não encontrada",
                    ))
                };

            is_saving.set(false);

            if result.is_ok() {
                name_pt.set(String::new());
                name_en.set(None);
                description_pt.set(None);
                price.set(Decimal::ZERO);
                promotional_price.set(None);
                image_url.set(None);
                category_id.set(String::new());
                display_order.set(0);
                editing_item.set(None);
                show_form.set(false);
                items_resource.restart();
            }
        });
    };

    // Handle delete
    let handle_delete = move |item_id: String| {
        spawn(async move {
            if delete_menu_item(item_id).await.is_ok() {
                items_resource.restart();
            }
        });
    };

    // Handle toggle availability
    let handle_toggle_availability = move |item_id: String| {
        spawn(async move {
            if toggle_menu_item_availability(item_id).await.is_ok() {
                items_resource.restart();
            }
        });
    };

    // Handle toggle featured
    let handle_toggle_featured = move |item_id: String| {
        spawn(async move {
            if toggle_menu_item_featured(item_id).await.is_ok() {
                items_resource.restart();
            }
        });
    };

    rsx! {
        div { class: "min-h-screen bg-secondary-50",
            // Header
            div { class: "bg-white border-b border-secondary-200 px-6 py-4",
                div { class: "flex items-center justify-between",
                    div {
                        h1 { class: "text-2xl font-bold text-secondary-900", "Cardápio" }
                        p { class: "text-sm text-secondary-500", "Gerencie os itens do cardápio" }
                    }
                    button {
                        class: "px-4 py-2 bg-primary-600 text-white rounded-lg hover:bg-primary-700 flex items-center gap-2",
                        onclick: move |_| {
                            reset_form();
                            show_form.set(true);
                        },
                        svg { class: "w-5 h-5", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                            path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M12 4v16m8-8H4" }
                        }
                        "Novo Item"
                    }
                }
            }

            div { class: "p-6",
                // Category filter
                div { class: "mb-6 flex flex-wrap gap-2",
                    button {
                        class: if selected_category.read().is_none() {
                            "px-4 py-2 bg-primary-600 text-white rounded-lg"
                        } else {
                            "px-4 py-2 bg-white border border-secondary-300 text-secondary-700 rounded-lg hover:bg-secondary-50"
                        },
                        onclick: move |_| {
                            selected_category.set(None);
                            items_resource.restart();
                        },
                        "Todos"
                    }
                    for cat in categories.iter() {
                        {
                            let cat_id = cat.id.clone();
                            let is_selected = selected_category.read().as_ref() == Some(&cat.id);
                            rsx! {
                                button {
                                    class: if is_selected {
                                        "px-4 py-2 bg-primary-600 text-white rounded-lg"
                                    } else {
                                        "px-4 py-2 bg-white border border-secondary-300 text-secondary-700 rounded-lg hover:bg-secondary-50"
                                    },
                                    onclick: move |_| {
                                        selected_category.set(Some(cat_id.clone()));
                                        items_resource.restart();
                                    },
                                    "{cat.name_pt}"
                                }
                            }
                        }
                    }
                }

                // Items grid
                if items.is_empty() {
                    div { class: "bg-white rounded-xl p-12 text-center",
                        div { class: "w-16 h-16 bg-secondary-100 rounded-full flex items-center justify-center mx-auto mb-4",
                            svg { class: "w-8 h-8 text-secondary-400", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M9 5H7a2 2 0 00-2 2v12a2 2 0 002 2h10a2 2 0 002-2V7a2 2 0 00-2-2h-2M9 5a2 2 0 002 2h2a2 2 0 002-2M9 5a2 2 0 012-2h2a2 2 0 012 2" }
                            }
                        }
                        h3 { class: "text-lg font-medium text-secondary-900 mb-2", "Nenhum item" }
                        p { class: "text-secondary-500 mb-4", "Comece adicionando itens ao cardápio" }
                        button {
                            class: "px-4 py-2 bg-primary-600 text-white rounded-lg hover:bg-primary-700",
                            onclick: move |_| show_form.set(true),
                            "Adicionar Item"
                        }
                    }
                } else {
                    div { class: "grid sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4 gap-4",
                        for item in items.iter() {
                            {
                                let item_for_edit = item.clone();
                                let item_id_avail = item.id.clone();
                                let item_id_feat = item.id.clone();
                                let item_id_delete = item.id.clone();
                                let price_display = format!("{:.2}", item.price);
                                let promo_display = item.promotional_price.map(|p| format!("{:.2}", p));
                                rsx! {
                                    div { class: "bg-white rounded-xl shadow-sm overflow-hidden",
                                        // Image
                                        div { class: "aspect-video bg-secondary-100 relative",
                                            if let Some(ref img) = item.image_url {
                                                img { class: "w-full h-full object-cover", src: "{img}" }
                                            } else {
                                                div { class: "w-full h-full flex items-center justify-center",
                                                    svg { class: "w-12 h-12 text-secondary-300", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                                        path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M4 16l4.586-4.586a2 2 0 012.828 0L16 16m-2-2l1.586-1.586a2 2 0 012.828 0L20 14m-6-6h.01M6 20h12a2 2 0 002-2V6a2 2 0 00-2-2H6a2 2 0 00-2 2v12a2 2 0 002 2z" }
                                                    }
                                                }
                                            }
                                            // Badges
                                            div { class: "absolute top-2 right-2 flex gap-1",
                                                if item.is_featured {
                                                    span { class: "px-2 py-1 bg-yellow-500 text-white text-xs font-medium rounded",
                                                        "Destaque"
                                                    }
                                                }
                                                if !item.is_available {
                                                    span { class: "px-2 py-1 bg-red-500 text-white text-xs font-medium rounded",
                                                        "Indisponível"
                                                    }
                                                }
                                            }
                                        }
                                        // Content
                                        div { class: "p-4",
                                            div { class: "text-xs text-secondary-500 mb-1",
                                                "{item.category_name.clone().unwrap_or_default()}"
                                            }
                                            h3 { class: "font-medium text-secondary-900 mb-2", "{item.name_pt}" }
                                            div { class: "flex items-baseline gap-2",
                                                if let Some(ref promo) = promo_display {
                                                    span { class: "text-lg font-bold text-green-600", "R$ {promo}" }
                                                    span { class: "text-sm text-secondary-400 line-through", "R$ {price_display}" }
                                                } else {
                                                    span { class: "text-lg font-bold text-secondary-900", "R$ {price_display}" }
                                                }
                                            }
                                        }
                                        // Actions
                                        div { class: "px-4 py-3 border-t border-secondary-100 flex items-center justify-between",
                                            div { class: "flex gap-1",
                                                button {
                                                    class: if item.is_available {
                                                        "p-2 text-green-600 hover:bg-green-50 rounded-lg"
                                                    } else {
                                                        "p-2 text-secondary-400 hover:bg-secondary-100 rounded-lg"
                                                    },
                                                    title: if item.is_available { "Disponível" } else { "Indisponível" },
                                                    onclick: move |_| handle_toggle_availability(item_id_avail.clone()),
                                                    svg { class: "w-5 h-5", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                                        path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M5 13l4 4L19 7" }
                                                    }
                                                }
                                                button {
                                                    class: if item.is_featured {
                                                        "p-2 text-yellow-500 hover:bg-yellow-50 rounded-lg"
                                                    } else {
                                                        "p-2 text-secondary-400 hover:bg-secondary-100 rounded-lg"
                                                    },
                                                    title: if item.is_featured { "Em destaque" } else { "Destacar" },
                                                    onclick: move |_| handle_toggle_featured(item_id_feat.clone()),
                                                    svg { class: "w-5 h-5", fill: if item.is_featured { "currentColor" } else { "none" }, stroke: "currentColor", view_box: "0 0 24 24",
                                                        path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M11.049 2.927c.3-.921 1.603-.921 1.902 0l1.519 4.674a1 1 0 00.95.69h4.915c.969 0 1.371 1.24.588 1.81l-3.976 2.888a1 1 0 00-.363 1.118l1.518 4.674c.3.922-.755 1.688-1.538 1.118l-3.976-2.888a1 1 0 00-1.176 0l-3.976 2.888c-.783.57-1.838-.197-1.538-1.118l1.518-4.674a1 1 0 00-.363-1.118l-3.976-2.888c-.784-.57-.38-1.81.588-1.81h4.914a1 1 0 00.951-.69l1.519-4.674z" }
                                                    }
                                                }
                                            }
                                            div { class: "flex gap-1",
                                                button {
                                                    class: "p-2 text-secondary-400 hover:text-secondary-600 hover:bg-secondary-100 rounded-lg",
                                                    onclick: move |_| open_edit(item_for_edit.clone()),
                                                    svg { class: "w-5 h-5", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                                        path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M11 5H6a2 2 0 00-2 2v11a2 2 0 002 2h11a2 2 0 002-2v-5m-1.414-9.414a2 2 0 112.828 2.828L11.828 15H9v-2.828l8.586-8.586z" }
                                                    }
                                                }
                                                button {
                                                    class: "p-2 text-red-400 hover:text-red-600 hover:bg-red-50 rounded-lg",
                                                    onclick: move |_| handle_delete(item_id_delete.clone()),
                                                    svg { class: "w-5 h-5", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                                        path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16" }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                // Loading
                match items_resource.read().as_ref() {
                    None => rsx! {
                        div { class: "flex justify-center py-12",
                            div { class: "animate-spin rounded-full h-8 w-8 border-b-2 border-primary-600" }
                        }
                    },
                    Some(Err(e)) => rsx! {
                        div { class: "bg-red-50 border border-red-200 rounded-xl p-6 text-center",
                            p { class: "text-red-600", "Erro: {e}" }
                        }
                    },
                    _ => rsx! {}
                }
            }

            // Form Modal
            if *show_form.read() {
                {
                    let promo_value = (*promotional_price.read()).map(|p| p.to_string()).unwrap_or_default();
                    rsx! {
                        div {
                            class: "fixed inset-0 z-50 flex items-center justify-center p-4 bg-black/50",
                            onclick: move |_| reset_form(),

                            div {
                                class: "bg-white rounded-2xl shadow-2xl w-full max-w-lg max-h-[90vh] overflow-y-auto",
                                onclick: move |e| e.stop_propagation(),

                                // Modal header
                                div { class: "flex items-center justify-between px-6 py-4 border-b border-secondary-100 sticky top-0 bg-white",
                                    h2 { class: "text-xl font-bold text-secondary-900",
                                        if editing_item.read().is_some() { "Editar Item" } else { "Novo Item" }
                                    }
                                    button {
                                        class: "p-2 text-secondary-400 hover:text-secondary-600 rounded-lg hover:bg-secondary-100",
                                        onclick: move |_| reset_form(),
                                        svg { class: "w-5 h-5", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                            path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M6 18L18 6M6 6l12 12" }
                                        }
                                    }
                                }

                                // Modal body
                                div { class: "p-6 space-y-4",
                                    // Category
                                    div {
                                        label { class: "block text-sm font-medium text-secondary-700 mb-1", "Categoria *" }
                                        select {
                                            class: "w-full px-4 py-2 border border-secondary-300 rounded-lg focus:ring-2 focus:ring-primary-500 focus:border-primary-500",
                                            value: "{category_id}",
                                            onchange: move |e| category_id.set(e.value()),
                                            option { value: "", "Selecione..." }
                                            for cat in categories.iter() {
                                                option { value: "{cat.id}", "{cat.name_pt}" }
                                            }
                                        }
                                    }

                                    // Name PT
                                    div {
                                        label { class: "block text-sm font-medium text-secondary-700 mb-1", "Nome *" }
                                        input {
                                            class: "w-full px-4 py-2 border border-secondary-300 rounded-lg focus:ring-2 focus:ring-primary-500 focus:border-primary-500",
                                            r#type: "text",
                                            placeholder: "Nome do item",
                                            value: "{name_pt}",
                                            oninput: move |e| name_pt.set(e.value())
                                        }
                                    }

                                    // Description
                                    div {
                                        label { class: "block text-sm font-medium text-secondary-700 mb-1", "Descrição" }
                                        textarea {
                                            class: "w-full px-4 py-2 border border-secondary-300 rounded-lg focus:ring-2 focus:ring-primary-500 focus:border-primary-500",
                                            rows: "3",
                                            placeholder: "Descrição do item",
                                            value: "{description_pt.read().clone().unwrap_or_default()}",
                                            oninput: move |e| {
                                                let val = e.value();
                                                description_pt.set(if val.is_empty() { None } else { Some(val) });
                                            }
                                        }
                                    }

                                    // Prices
                                    div { class: "grid grid-cols-2 gap-4",
                                        div {
                                            label { class: "block text-sm font-medium text-secondary-700 mb-1", "Preço *" }
                                            input {
                                                class: "w-full px-4 py-2 border border-secondary-300 rounded-lg focus:ring-2 focus:ring-primary-500 focus:border-primary-500",
                                                r#type: "number",
                                                step: "0.01",
                                                min: "0",
                                                placeholder: "0.00",
                                                value: "{price}",
                                                oninput: move |e| {
                                                    if let Ok(val) = e.value().parse::<Decimal>() {
                                                        price.set(val);
                                                    }
                                                }
                                            }
                                        }
                                        div {
                                            label { class: "block text-sm font-medium text-secondary-700 mb-1", "Preço Promocional" }
                                            input {
                                                class: "w-full px-4 py-2 border border-secondary-300 rounded-lg focus:ring-2 focus:ring-primary-500 focus:border-primary-500",
                                                r#type: "number",
                                                step: "0.01",
                                                min: "0",
                                                placeholder: "0.00",
                                                value: "{promo_value}",
                                                oninput: move |e| {
                                                    let val = e.value();
                                                    if val.is_empty() {
                                                        promotional_price.set(None);
                                                    } else if let Ok(p) = val.parse::<Decimal>() {
                                                        promotional_price.set(Some(p));
                                                    }
                                                }
                                            }
                                        }
                                    }

                                    // Image URL
                                    div {
                                        label { class: "block text-sm font-medium text-secondary-700 mb-1", "URL da Imagem" }
                                        input {
                                            class: "w-full px-4 py-2 border border-secondary-300 rounded-lg focus:ring-2 focus:ring-primary-500 focus:border-primary-500",
                                            r#type: "url",
                                            placeholder: "https://...",
                                            value: "{image_url.read().clone().unwrap_or_default()}",
                                            oninput: move |e| {
                                                let val = e.value();
                                                image_url.set(if val.is_empty() { None } else { Some(val) });
                                            }
                                        }
                                    }

                                    // Display order
                                    div {
                                        label { class: "block text-sm font-medium text-secondary-700 mb-1", "Ordem de exibição" }
                                        input {
                                            class: "w-full px-4 py-2 border border-secondary-300 rounded-lg focus:ring-2 focus:ring-primary-500 focus:border-primary-500",
                                            r#type: "number",
                                            value: "{display_order}",
                                            oninput: move |e| {
                                                if let Ok(val) = e.value().parse::<i32>() {
                                                    display_order.set(val);
                                                }
                                            }
                                        }
                                    }
                                }

                                // Modal footer
                                div { class: "px-6 py-4 border-t border-secondary-100 bg-secondary-50 flex justify-end gap-3 sticky bottom-0",
                                    button {
                                        class: "px-4 py-2 border border-secondary-300 text-secondary-700 rounded-lg hover:bg-secondary-100",
                                        onclick: move |_| reset_form(),
                                        "Cancelar"
                                    }
                                    button {
                                        class: "px-4 py-2 bg-primary-600 text-white rounded-lg hover:bg-primary-700 disabled:opacity-50",
                                        disabled: *is_saving.read() || name_pt.read().is_empty() || category_id.read().is_empty(),
                                        onclick: handle_save,
                                        if *is_saving.read() { "Salvando..." } else { "Salvar" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

// ============================================================================
// Admin Users Page
// ============================================================================

#[component]
pub fn AdminUsers() -> Element {
    // Require tenant_admin to manage users (more restricted than other admin pages)
    use_auth_guard_with_role("tenant_admin");

    let auth = use_auth();
    let mut show_form = use_signal(|| false);
    let mut editing_user = use_signal(|| None::<AdminUser>);
    let mut show_password_modal = use_signal(|| None::<String>);
    let mut is_saving = use_signal(|| false);

    let unit_id = auth.user().and_then(|u| u.unit_id.clone());
    let unit_id_for_users = unit_id.clone();
    let unit_id_for_personas = unit_id.clone();
    let unit_id_for_save = unit_id.clone();

    // Form fields
    let mut form_name = use_signal(String::new);
    let mut form_email = use_signal(String::new);
    let mut form_password = use_signal(String::new);
    let mut form_phone = use_signal(|| None::<String>);
    let mut form_role = use_signal(|| "employee".to_string());
    let mut form_personas = use_signal(Vec::<String>::new);
    let mut new_password = use_signal(String::new);

    // Fetch users
    let mut users_resource = use_resource(move || {
        let uid = unit_id_for_users.clone();
        async move {
            if let Some(id) = uid {
                get_admin_users(id).await
            } else {
                Err(dioxus::prelude::ServerFnError::new(
                    "Unidade não encontrada ou não autenticado",
                ))
            }
        }
    });

    let users = match users_resource.read().as_ref() {
        Some(Ok(u)) => u.clone(),
        _ => vec![],
    };

    // Fetch personas for dropdown
    let personas_resource = use_resource(move || {
        let uid = unit_id_for_personas.clone();
        async move {
            if let Some(id) = uid {
                get_admin_personas(id).await
            } else {
                Err(dioxus::prelude::ServerFnError::new(
                    "Unidade não encontrada ou não autenticado",
                ))
            }
        }
    });

    let personas = match personas_resource.read().as_ref() {
        Some(Ok(p)) => p.clone(),
        _ => vec![],
    };

    // Reset form
    let mut reset_form = move || {
        form_name.set(String::new());
        form_email.set(String::new());
        form_password.set(String::new());
        form_phone.set(None);
        form_role.set("employee".to_string());
        form_personas.set(vec![]);
        editing_user.set(None);
        show_form.set(false);
    };

    // Open edit form
    let mut open_edit = move |user: AdminUser| {
        form_name.set(user.name.clone());
        form_email.set(user.email.clone());
        form_password.set(String::new()); // Don't show password
        form_phone.set(user.phone.clone());
        form_role.set(user.role.clone());
        form_personas.set(user.personas.iter().map(|p| p.id.clone()).collect());
        editing_user.set(Some(user));
        show_form.set(true);
    };

    // Handle save
    let handle_save = move |_| {
        let uid = unit_id_for_save.clone();
        let name = form_name.read().clone();
        let email = form_email.read().clone();
        let password = form_password.read().clone();
        let phone = form_phone.read().clone();
        let role = form_role.read().clone();
        let persona_ids = form_personas.read().clone();
        let editing = editing_user.read().clone();

        spawn(async move {
            is_saving.set(true);
            let result =
                if let Some(user) = editing {
                    update_user(UpdateUserInput {
                            id: user.id,
                            name: Some(name),
                            phone,
                            role: Some(role),
                            persona_ids: Some(persona_ids),
                        },
                    )
                    .await
                } else if let Some(id) = uid {
                    create_user(id,
                        CreateUserInput {
                            name,
                            email,
                            password,
                            phone,
                            role,
                            persona_ids,
                        },
                    )
                    .await
                } else {
                    Err(dioxus::prelude::ServerFnError::new(
                        "Unidade não encontrada",
                    ))
                };

            is_saving.set(false);

            if result.is_ok() {
                form_name.set(String::new());
                form_email.set(String::new());
                form_password.set(String::new());
                form_phone.set(None);
                form_role.set("employee".to_string());
                form_personas.set(vec![]);
                editing_user.set(None);
                show_form.set(false);
                users_resource.restart();
            }
        });
    };

    // Handle toggle status
    let handle_toggle = move |user_id: String| {
        spawn(async move {
            if toggle_user_status(user_id).await.is_ok() {
                users_resource.restart();
            }
        });
    };

    // Handle delete
    let handle_delete = move |user_id: String| {
        spawn(async move {
            if delete_user(user_id).await.is_ok() {
                users_resource.restart();
            }
        });
    };

    // Handle reset password
    let handle_reset_password = move |_| {
        let user_id = show_password_modal.read().clone();
        let pwd = new_password.read().clone();

        if let Some(uid) = user_id {
            spawn(async move {
                if reset_user_password(uid, pwd).await.is_ok() {
                    new_password.set(String::new());
                    show_password_modal.set(None);
                }
            });
        }
    };

    // Toggle persona in selection
    let mut toggle_persona = move |persona_id: String| {
        let mut current = form_personas.read().clone();
        if current.contains(&persona_id) {
            current.retain(|p| p != &persona_id);
        } else {
            current.push(persona_id);
        }
        form_personas.set(current);
    };

    // Available roles
    let roles = [
        ("tenant_admin", "Administrador"),
        ("manager", "Gerente"),
        ("employee", "Funcionário"),
    ];

    rsx! {
        div { class: "min-h-screen bg-secondary-50",
            // Header
            div { class: "bg-white border-b border-secondary-200 px-6 py-4",
                div { class: "flex items-center justify-between",
                    div {
                        h1 { class: "text-2xl font-bold text-secondary-900", "Usuários" }
                        p { class: "text-sm text-secondary-500", "Gerencie os usuários do sistema" }
                    }
                    button {
                        class: "px-4 py-2 bg-primary-600 text-white rounded-lg hover:bg-primary-700 flex items-center gap-2",
                        onclick: move |_| {
                            reset_form();
                            show_form.set(true);
                        },
                        svg { class: "w-5 h-5", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                            path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M12 4v16m8-8H4" }
                        }
                        "Novo Usuário"
                    }
                }
            }

            div { class: "p-6",
                // Users list
                if users.is_empty() {
                    div { class: "bg-white rounded-xl p-12 text-center",
                        div { class: "w-16 h-16 bg-secondary-100 rounded-full flex items-center justify-center mx-auto mb-4",
                            svg { class: "w-8 h-8 text-secondary-400", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M12 4.354a4 4 0 110 5.292M15 21H3v-1a6 6 0 0112 0v1zm0 0h6v-1a6 6 0 00-9-5.197M13 7a4 4 0 11-8 0 4 4 0 018 0z" }
                            }
                        }
                        h3 { class: "text-lg font-medium text-secondary-900 mb-2", "Nenhum usuário" }
                        p { class: "text-secondary-500 mb-4", "Comece adicionando usuários ao sistema" }
                        button {
                            class: "px-4 py-2 bg-primary-600 text-white rounded-lg hover:bg-primary-700",
                            onclick: move |_| show_form.set(true),
                            "Adicionar Usuário"
                        }
                    }
                } else {
                    div { class: "bg-white rounded-xl shadow-sm overflow-hidden",
                        table { class: "w-full",
                            thead { class: "bg-secondary-50 border-b border-secondary-200",
                                tr {
                                    th { class: "text-left px-6 py-3 text-xs font-medium text-secondary-500 uppercase", "Usuário" }
                                    th { class: "text-left px-6 py-3 text-xs font-medium text-secondary-500 uppercase", "Cargo" }
                                    th { class: "text-left px-6 py-3 text-xs font-medium text-secondary-500 uppercase", "Funções" }
                                    th { class: "text-left px-6 py-3 text-xs font-medium text-secondary-500 uppercase", "Status" }
                                    th { class: "text-right px-6 py-3 text-xs font-medium text-secondary-500 uppercase", "Ações" }
                                }
                            }
                            tbody { class: "divide-y divide-secondary-200",
                                for user in users.iter() {
                                    {
                                        let user_for_edit = user.clone();
                                        let user_id_toggle = user.id.clone();
                                        let user_id_delete = user.id.clone();
                                        let user_id_password = user.id.clone();
                                        rsx! {
                                            tr { class: "hover:bg-secondary-50",
                                                td { class: "px-6 py-4",
                                                    div { class: "flex items-center gap-3",
                                                        div { class: "w-10 h-10 rounded-full bg-primary-100 flex items-center justify-center",
                                                            span { class: "text-primary-600 font-medium",
                                                                {user.name.chars().next().unwrap_or('?').to_uppercase().to_string()}
                                                            }
                                                        }
                                                        div {
                                                            div { class: "font-medium text-secondary-900", "{user.name}" }
                                                            div { class: "text-sm text-secondary-500", "{user.email}" }
                                                        }
                                                    }
                                                }
                                                td { class: "px-6 py-4",
                                                    span { class: "px-2 py-1 text-xs font-medium rounded-full bg-secondary-100 text-secondary-700",
                                                        "{user.role_display}"
                                                    }
                                                }
                                                td { class: "px-6 py-4",
                                                    div { class: "flex flex-wrap gap-1",
                                                        for persona in user.personas.iter() {
                                                            span { class: "px-2 py-0.5 text-xs rounded bg-blue-100 text-blue-700",
                                                                "{persona.display_name}"
                                                            }
                                                        }
                                                        if user.personas.is_empty() {
                                                            span { class: "text-xs text-secondary-400", "Nenhuma" }
                                                        }
                                                    }
                                                }
                                                td { class: "px-6 py-4",
                                                    button {
                                                        class: if user.is_active {
                                                            "px-2 py-1 text-xs font-medium rounded-full bg-green-100 text-green-800"
                                                        } else {
                                                            "px-2 py-1 text-xs font-medium rounded-full bg-red-100 text-red-800"
                                                        },
                                                        onclick: move |_| handle_toggle(user_id_toggle.clone()),
                                                        if user.is_active { "Ativo" } else { "Inativo" }
                                                    }
                                                }
                                                td { class: "px-6 py-4 text-right",
                                                    div { class: "flex items-center justify-end gap-1",
                                                        // Reset password button
                                                        button {
                                                            class: "p-2 text-secondary-400 hover:text-secondary-600 hover:bg-secondary-100 rounded-lg",
                                                            title: "Redefinir senha",
                                                            onclick: move |_| {
                                                                new_password.set(String::new());
                                                                show_password_modal.set(Some(user_id_password.clone()));
                                                            },
                                                            svg { class: "w-4 h-4", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                                                path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M15 7a2 2 0 012 2m4 0a6 6 0 01-7.743 5.743L11 17H9v2H7v2H4a1 1 0 01-1-1v-2.586a1 1 0 01.293-.707l5.964-5.964A6 6 0 1121 9z" }
                                                            }
                                                        }
                                                        // Edit button
                                                        button {
                                                            class: "p-2 text-secondary-400 hover:text-secondary-600 hover:bg-secondary-100 rounded-lg",
                                                            onclick: move |_| open_edit(user_for_edit.clone()),
                                                            svg { class: "w-4 h-4", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                                                path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M11 5H6a2 2 0 00-2 2v11a2 2 0 002 2h11a2 2 0 002-2v-5m-1.414-9.414a2 2 0 112.828 2.828L11.828 15H9v-2.828l8.586-8.586z" }
                                                            }
                                                        }
                                                        // Delete button
                                                        button {
                                                            class: "p-2 text-red-400 hover:text-red-600 hover:bg-red-50 rounded-lg",
                                                            onclick: move |_| handle_delete(user_id_delete.clone()),
                                                            svg { class: "w-4 h-4", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                                                path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16" }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                // Loading
                match users_resource.read().as_ref() {
                    None => rsx! {
                        div { class: "flex justify-center py-12",
                            div { class: "animate-spin rounded-full h-8 w-8 border-b-2 border-primary-600" }
                        }
                    },
                    Some(Err(e)) => rsx! {
                        div { class: "bg-red-50 border border-red-200 rounded-xl p-6 text-center",
                            p { class: "text-red-600", "Erro: {e}" }
                        }
                    },
                    _ => rsx! {}
                }
            }

            // Form Modal
            if *show_form.read() {
                {
                    let is_editing = editing_user.read().is_some();
                    rsx! {
                        div {
                            class: "fixed inset-0 z-50 flex items-center justify-center p-4 bg-black/50",
                            onclick: move |_| reset_form(),

                            div {
                                class: "bg-white rounded-2xl shadow-2xl w-full max-w-lg max-h-[90vh] overflow-y-auto",
                                onclick: move |e| e.stop_propagation(),

                                // Modal header
                                div { class: "flex items-center justify-between px-6 py-4 border-b border-secondary-100 sticky top-0 bg-white",
                                    h2 { class: "text-xl font-bold text-secondary-900",
                                        if is_editing { "Editar Usuário" } else { "Novo Usuário" }
                                    }
                                    button {
                                        class: "p-2 text-secondary-400 hover:text-secondary-600 rounded-lg hover:bg-secondary-100",
                                        onclick: move |_| reset_form(),
                                        svg { class: "w-5 h-5", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                            path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M6 18L18 6M6 6l12 12" }
                                        }
                                    }
                                }

                                // Modal body
                                div { class: "p-6 space-y-4",
                                    // Name
                                    div {
                                        label { class: "block text-sm font-medium text-secondary-700 mb-1", "Nome *" }
                                        input {
                                            class: "w-full px-4 py-2 border border-secondary-300 rounded-lg focus:ring-2 focus:ring-primary-500 focus:border-primary-500",
                                            r#type: "text",
                                            placeholder: "Nome completo",
                                            value: "{form_name}",
                                            oninput: move |e| form_name.set(e.value())
                                        }
                                    }

                                    // Email (only for new users)
                                    if !is_editing {
                                        div {
                                            label { class: "block text-sm font-medium text-secondary-700 mb-1", "Email *" }
                                            input {
                                                class: "w-full px-4 py-2 border border-secondary-300 rounded-lg focus:ring-2 focus:ring-primary-500 focus:border-primary-500",
                                                r#type: "email",
                                                placeholder: "email@exemplo.com",
                                                value: "{form_email}",
                                                oninput: move |e| form_email.set(e.value())
                                            }
                                        }

                                        div {
                                            label { class: "block text-sm font-medium text-secondary-700 mb-1", "Senha *" }
                                            input {
                                                class: "w-full px-4 py-2 border border-secondary-300 rounded-lg focus:ring-2 focus:ring-primary-500 focus:border-primary-500",
                                                r#type: "password",
                                                placeholder: "Mínimo 6 caracteres",
                                                value: "{form_password}",
                                                oninput: move |e| form_password.set(e.value())
                                            }
                                        }
                                    }

                                    // Phone
                                    div {
                                        label { class: "block text-sm font-medium text-secondary-700 mb-1", "Telefone" }
                                        input {
                                            class: "w-full px-4 py-2 border border-secondary-300 rounded-lg focus:ring-2 focus:ring-primary-500 focus:border-primary-500",
                                            r#type: "tel",
                                            placeholder: "(00) 00000-0000",
                                            value: "{form_phone.read().clone().unwrap_or_default()}",
                                            oninput: move |e| {
                                                let val = e.value();
                                                form_phone.set(if val.is_empty() { None } else { Some(val) });
                                            }
                                        }
                                    }

                                    // Role
                                    div {
                                        label { class: "block text-sm font-medium text-secondary-700 mb-1", "Cargo *" }
                                        select {
                                            class: "w-full px-4 py-2 border border-secondary-300 rounded-lg focus:ring-2 focus:ring-primary-500 focus:border-primary-500",
                                            value: "{form_role}",
                                            onchange: move |e| form_role.set(e.value()),
                                            for (role_id, role_name) in roles.iter() {
                                                option { value: "{role_id}", "{role_name}" }
                                            }
                                        }
                                    }

                                    // Personas (checkboxes)
                                    div {
                                        label { class: "block text-sm font-medium text-secondary-700 mb-2", "Funções" }
                                        div { class: "grid grid-cols-2 gap-2",
                                            for persona in personas.iter() {
                                                {
                                                    let pid = persona.id.clone();
                                                    let is_selected = form_personas.read().contains(&persona.id);
                                                    rsx! {
                                                        label { class: "flex items-center gap-2 p-2 rounded-lg hover:bg-secondary-50 cursor-pointer",
                                                            input {
                                                                r#type: "checkbox",
                                                                class: "w-4 h-4 text-primary-600 border-secondary-300 rounded focus:ring-primary-500",
                                                                checked: is_selected,
                                                                onchange: move |_| toggle_persona(pid.clone())
                                                            }
                                                            span { class: "text-sm text-secondary-700", "{persona.display_name}" }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                        if personas.is_empty() {
                                            p { class: "text-sm text-secondary-500", "Nenhuma função disponível" }
                                        }
                                    }
                                }

                                // Modal footer
                                div { class: "px-6 py-4 border-t border-secondary-100 bg-secondary-50 flex justify-end gap-3 sticky bottom-0",
                                    button {
                                        class: "px-4 py-2 border border-secondary-300 text-secondary-700 rounded-lg hover:bg-secondary-100",
                                        onclick: move |_| reset_form(),
                                        "Cancelar"
                                    }
                                    button {
                                        class: "px-4 py-2 bg-primary-600 text-white rounded-lg hover:bg-primary-700 disabled:opacity-50",
                                        disabled: *is_saving.read() || form_name.read().is_empty() || (!is_editing && (form_email.read().is_empty() || form_password.read().len() < 6)),
                                        onclick: handle_save,
                                        if *is_saving.read() { "Salvando..." } else { "Salvar" }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            // Reset Password Modal
            if show_password_modal.read().is_some() {
                div {
                    class: "fixed inset-0 z-50 flex items-center justify-center p-4 bg-black/50",
                    onclick: move |_| show_password_modal.set(None),

                    div {
                        class: "bg-white rounded-2xl shadow-2xl w-full max-w-sm",
                        onclick: move |e| e.stop_propagation(),

                        div { class: "px-6 py-4 border-b border-secondary-100",
                            h2 { class: "text-xl font-bold text-secondary-900", "Redefinir Senha" }
                        }

                        div { class: "p-6",
                            div {
                                label { class: "block text-sm font-medium text-secondary-700 mb-1", "Nova Senha" }
                                input {
                                    class: "w-full px-4 py-2 border border-secondary-300 rounded-lg focus:ring-2 focus:ring-primary-500 focus:border-primary-500",
                                    r#type: "password",
                                    placeholder: "Mínimo 6 caracteres",
                                    value: "{new_password}",
                                    oninput: move |e| new_password.set(e.value())
                                }
                            }
                        }

                        div { class: "px-6 py-4 border-t border-secondary-100 bg-secondary-50 flex justify-end gap-3",
                            button {
                                class: "px-4 py-2 border border-secondary-300 text-secondary-700 rounded-lg hover:bg-secondary-100",
                                onclick: move |_| show_password_modal.set(None),
                                "Cancelar"
                            }
                            button {
                                class: "px-4 py-2 bg-primary-600 text-white rounded-lg hover:bg-primary-700 disabled:opacity-50",
                                disabled: new_password.read().len() < 6,
                                onclick: handle_reset_password,
                                "Redefinir"
                            }
                        }
                    }
                }
            }
        }
    }
}

// ============================================================================
// Admin Settings Page
// ============================================================================

#[component]
pub fn AdminSettings() -> Element {
    // Require tenant_admin to manage settings
    use_auth_guard_with_role("tenant_admin");

    let auth = use_auth();
    let mut is_saving = use_signal(|| false);
    let mut save_message = use_signal(|| None::<(bool, String)>);
    let mut active_tab = use_signal(|| "general".to_string());

    let unit_id = auth.user().and_then(|u| u.unit_id.clone());
    let unit_id_for_resource = unit_id.clone();
    let unit_id_for_save = unit_id.clone();

    // Form fields - General
    let mut form_name = use_signal(String::new);
    let mut form_phone = use_signal(|| None::<String>);
    let mut form_address = use_signal(|| None::<String>);
    let mut form_city = use_signal(|| None::<String>);
    let mut form_state = use_signal(|| None::<String>);
    let mut form_zip = use_signal(|| None::<String>);

    // Form fields - Cashier
    let mut form_cashier_mode = use_signal(|| "confirmation".to_string());
    let mut form_service_fee = use_signal(|| Decimal::new(10, 0));

    // Form fields - Operating Hours
    let mut form_hours = use_signal(|| None::<OperatingHoursConfig>);

    // Fetch settings
    let mut settings_resource = use_resource(move || {
        let uid = unit_id_for_resource.clone();
        async move {
            if let Some(id) = uid {
                get_unit_settings(id).await
            } else {
                Err(dioxus::prelude::ServerFnError::new(
                    "Unidade não encontrada ou não autenticado",
                ))
            }
        }
    });

    // Initialize form when settings load
    let _settings_loaded = use_memo(move || {
        if let Some(Ok(settings)) = settings_resource.read().as_ref() {
            form_name.set(settings.name.clone());
            form_phone.set(settings.phone.clone());
            form_address.set(settings.full_address.clone());
            form_city.set(settings.city.clone());
            form_state.set(settings.state.clone());
            form_zip.set(settings.zip_code.clone());
            form_cashier_mode.set(settings.cashier_mode.clone());
            form_service_fee.set(settings.default_service_fee_pct);
            form_hours.set(settings.operating_hours.clone());
            true
        } else {
            false
        }
    });

    // Handle save
    let handle_save = move |_| {
        let uid = unit_id_for_save.clone();

        if let Some(id) = uid {
            let name = form_name.read().clone();
            let phone = form_phone.read().clone();
            let address = form_address.read().clone();
            let city = form_city.read().clone();
            let state = form_state.read().clone();
            let zip = form_zip.read().clone();
            let cashier_mode = form_cashier_mode.read().clone();
            let service_fee = *form_service_fee.read();
            let hours = form_hours.read().clone();

            spawn(async move {
                is_saving.set(true);
                save_message.set(None);

                let result = update_unit_settings(UpdateUnitSettingsInput {
                        unit_id: id,
                        name: Some(name),
                        phone,
                        full_address: address,
                        city,
                        state,
                        zip_code: zip,
                        cashier_mode: Some(cashier_mode),
                        default_service_fee_pct: Some(service_fee),
                        operating_hours: hours,
                    },
                )
                .await;

                is_saving.set(false);

                match result {
                    Ok(_) => {
                        save_message.set(Some((
                            true,
                            "Configurações salvas com sucesso!".to_string(),
                        )));
                        settings_resource.restart();
                    }
                    Err(e) => {
                        save_message.set(Some((false, format!("Erro ao salvar: {}", e))));
                    }
                }
            });
        }
    };

    // Day names for operating hours
    let days = [
        ("monday", "Segunda-feira"),
        ("tuesday", "Terça-feira"),
        ("wednesday", "Quarta-feira"),
        ("thursday", "Quinta-feira"),
        ("friday", "Sexta-feira"),
        ("saturday", "Sábado"),
        ("sunday", "Domingo"),
    ];

    // Helper to get day hours
    let get_day_hours = move |day: &str| -> Option<DayHoursConfig> {
        form_hours.read().as_ref().and_then(|h| match day {
            "monday" => h.monday.clone(),
            "tuesday" => h.tuesday.clone(),
            "wednesday" => h.wednesday.clone(),
            "thursday" => h.thursday.clone(),
            "friday" => h.friday.clone(),
            "saturday" => h.saturday.clone(),
            "sunday" => h.sunday.clone(),
            _ => None,
        })
    };

    // Helper to update day hours
    let mut update_day_hours = move |day: String, hours: Option<DayHoursConfig>| {
        let mut current = form_hours.read().clone().unwrap_or(OperatingHoursConfig {
            monday: None,
            tuesday: None,
            wednesday: None,
            thursday: None,
            friday: None,
            saturday: None,
            sunday: None,
        });

        match day.as_str() {
            "monday" => current.monday = hours,
            "tuesday" => current.tuesday = hours,
            "wednesday" => current.wednesday = hours,
            "thursday" => current.thursday = hours,
            "friday" => current.friday = hours,
            "saturday" => current.saturday = hours,
            "sunday" => current.sunday = hours,
            _ => {}
        }

        form_hours.set(Some(current));
    };

    rsx! {
        div { class: "min-h-screen bg-secondary-50",
            // Header
            div { class: "bg-white border-b border-secondary-200 px-6 py-4",
                div { class: "flex items-center justify-between",
                    div {
                        h1 { class: "text-2xl font-bold text-secondary-900", "Configurações" }
                        p { class: "text-sm text-secondary-500", "Configure sua unidade" }
                    }
                    button {
                        class: "px-4 py-2 bg-primary-600 text-white rounded-lg hover:bg-primary-700 disabled:opacity-50 flex items-center gap-2",
                        disabled: *is_saving.read(),
                        onclick: handle_save,
                        if *is_saving.read() {
                            div { class: "animate-spin rounded-full h-4 w-4 border-2 border-white border-t-transparent" }
                            "Salvando..."
                        } else {
                            svg { class: "w-5 h-5", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M5 13l4 4L19 7" }
                            }
                            "Salvar Alterações"
                        }
                    }
                }
            }

            // Success/Error message
            if let Some((is_success, message)) = save_message.read().clone() {
                div { class: format!("mx-6 mt-4 p-4 rounded-lg {}", if is_success { "bg-green-50 border border-green-200" } else { "bg-red-50 border border-red-200" }),
                    div { class: "flex items-center gap-2",
                        if is_success {
                            svg { class: "w-5 h-5 text-green-600", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M5 13l4 4L19 7" }
                            }
                        } else {
                            svg { class: "w-5 h-5 text-red-600", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M6 18L18 6M6 6l12 12" }
                            }
                        }
                        span { class: if is_success { "text-green-700" } else { "text-red-700" }, "{message}" }
                    }
                }
            }

            // Tabs
            div { class: "border-b border-secondary-200 bg-white px-6",
                div { class: "flex gap-4",
                    button {
                        class: format!("py-3 px-1 border-b-2 font-medium text-sm transition-colors {}",
                            if *active_tab.read() == "general" {
                                "border-primary-600 text-primary-600"
                            } else {
                                "border-transparent text-secondary-500 hover:text-secondary-700"
                            }
                        ),
                        onclick: move |_| active_tab.set("general".to_string()),
                        "Geral"
                    }
                    button {
                        class: format!("py-3 px-1 border-b-2 font-medium text-sm transition-colors {}",
                            if *active_tab.read() == "cashier" {
                                "border-primary-600 text-primary-600"
                            } else {
                                "border-transparent text-secondary-500 hover:text-secondary-700"
                            }
                        ),
                        onclick: move |_| active_tab.set("cashier".to_string()),
                        "Caixa"
                    }
                    button {
                        class: format!("py-3 px-1 border-b-2 font-medium text-sm transition-colors {}",
                            if *active_tab.read() == "hours" {
                                "border-primary-600 text-primary-600"
                            } else {
                                "border-transparent text-secondary-500 hover:text-secondary-700"
                            }
                        ),
                        onclick: move |_| active_tab.set("hours".to_string()),
                        "Horários"
                    }
                }
            }

            div { class: "p-6",
                // Loading state
                match settings_resource.read().as_ref() {
                    None => rsx! {
                        div { class: "flex justify-center py-12",
                            div { class: "animate-spin rounded-full h-8 w-8 border-b-2 border-primary-600" }
                        }
                    },
                    Some(Err(e)) => rsx! {
                        div { class: "bg-red-50 border border-red-200 rounded-xl p-6 text-center",
                            p { class: "text-red-600", "Erro: {e}" }
                        }
                    },
                    Some(Ok(_)) => rsx! {
                        // General Tab
                        if *active_tab.read() == "general" {
                            div { class: "bg-white rounded-xl shadow-sm p-6 space-y-6",
                                h2 { class: "text-lg font-semibold text-secondary-900 mb-4", "Informações da Unidade" }

                                // Name
                                div {
                                    label { class: "block text-sm font-medium text-secondary-700 mb-1", "Nome da Unidade *" }
                                    input {
                                        class: "w-full px-4 py-2 border border-secondary-300 rounded-lg focus:ring-2 focus:ring-primary-500 focus:border-primary-500",
                                        r#type: "text",
                                        value: "{form_name}",
                                        oninput: move |e| form_name.set(e.value())
                                    }
                                }

                                // Phone
                                div {
                                    label { class: "block text-sm font-medium text-secondary-700 mb-1", "Telefone" }
                                    input {
                                        class: "w-full px-4 py-2 border border-secondary-300 rounded-lg focus:ring-2 focus:ring-primary-500 focus:border-primary-500",
                                        r#type: "tel",
                                        placeholder: "(00) 0000-0000",
                                        value: "{form_phone.read().clone().unwrap_or_default()}",
                                        oninput: move |e| {
                                            let val = e.value();
                                            form_phone.set(if val.is_empty() { None } else { Some(val) });
                                        }
                                    }
                                }

                                // Address
                                div {
                                    label { class: "block text-sm font-medium text-secondary-700 mb-1", "Endereço" }
                                    input {
                                        class: "w-full px-4 py-2 border border-secondary-300 rounded-lg focus:ring-2 focus:ring-primary-500 focus:border-primary-500",
                                        r#type: "text",
                                        placeholder: "Rua, número, complemento",
                                        value: "{form_address.read().clone().unwrap_or_default()}",
                                        oninput: move |e| {
                                            let val = e.value();
                                            form_address.set(if val.is_empty() { None } else { Some(val) });
                                        }
                                    }
                                }

                                // City, State, ZIP
                                div { class: "grid grid-cols-3 gap-4",
                                    div {
                                        label { class: "block text-sm font-medium text-secondary-700 mb-1", "Cidade" }
                                        input {
                                            class: "w-full px-4 py-2 border border-secondary-300 rounded-lg focus:ring-2 focus:ring-primary-500 focus:border-primary-500",
                                            r#type: "text",
                                            value: "{form_city.read().clone().unwrap_or_default()}",
                                            oninput: move |e| {
                                                let val = e.value();
                                                form_city.set(if val.is_empty() { None } else { Some(val) });
                                            }
                                        }
                                    }
                                    div {
                                        label { class: "block text-sm font-medium text-secondary-700 mb-1", "Estado" }
                                        input {
                                            class: "w-full px-4 py-2 border border-secondary-300 rounded-lg focus:ring-2 focus:ring-primary-500 focus:border-primary-500",
                                            r#type: "text",
                                            maxlength: "2",
                                            placeholder: "UF",
                                            value: "{form_state.read().clone().unwrap_or_default()}",
                                            oninput: move |e| {
                                                let val = e.value().to_uppercase();
                                                form_state.set(if val.is_empty() { None } else { Some(val) });
                                            }
                                        }
                                    }
                                    div {
                                        label { class: "block text-sm font-medium text-secondary-700 mb-1", "CEP" }
                                        input {
                                            class: "w-full px-4 py-2 border border-secondary-300 rounded-lg focus:ring-2 focus:ring-primary-500 focus:border-primary-500",
                                            r#type: "text",
                                            placeholder: "00000-000",
                                            value: "{form_zip.read().clone().unwrap_or_default()}",
                                            oninput: move |e| {
                                                let val = e.value();
                                                form_zip.set(if val.is_empty() { None } else { Some(val) });
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        // Cashier Tab
                        if *active_tab.read() == "cashier" {
                            div { class: "space-y-6",
                                // Cashier Mode
                                div { class: "bg-white rounded-xl shadow-sm p-6",
                                    h2 { class: "text-lg font-semibold text-secondary-900 mb-4", "Modo do Caixa" }
                                    p { class: "text-sm text-secondary-500 mb-4",
                                        "Escolha como o sistema de caixa será utilizado nesta unidade."
                                    }

                                    div { class: "space-y-4",
                                        // Confirmation Mode
                                        label { class: format!("flex items-start gap-4 p-4 border rounded-xl cursor-pointer transition-colors {}",
                                            if *form_cashier_mode.read() == "confirmation" {
                                                "border-primary-500 bg-primary-50"
                                            } else {
                                                "border-secondary-200 hover:border-secondary-300"
                                            }
                                        ),
                                            input {
                                                r#type: "radio",
                                                name: "cashier_mode",
                                                class: "mt-1",
                                                checked: *form_cashier_mode.read() == "confirmation",
                                                onchange: move |_| form_cashier_mode.set("confirmation".to_string())
                                            }
                                            div {
                                                div { class: "font-medium text-secondary-900", "Modo Conferência" }
                                                p { class: "text-sm text-secondary-500 mt-1",
                                                    "Pagamento é feito em outro sistema (PDV externo, maquininha). "
                                                    "O sistema apenas confirma que o cliente pagou e libera a mesa."
                                                }
                                                div { class: "flex flex-wrap gap-2 mt-2",
                                                    span { class: "px-2 py-1 bg-secondary-100 text-secondary-600 text-xs rounded", "Confirmar pagamento" }
                                                    span { class: "px-2 py-1 bg-secondary-100 text-secondary-600 text-xs rounded", "Liberar mesa" }
                                                    span { class: "px-2 py-1 bg-secondary-100 text-secondary-600 text-xs rounded", "Relatórios simples" }
                                                }
                                            }
                                        }

                                        // Full Mode
                                        label { class: format!("flex items-start gap-4 p-4 border rounded-xl cursor-pointer transition-colors {}",
                                            if *form_cashier_mode.read() == "full" {
                                                "border-primary-500 bg-primary-50"
                                            } else {
                                                "border-secondary-200 hover:border-secondary-300"
                                            }
                                        ),
                                            input {
                                                r#type: "radio",
                                                name: "cashier_mode",
                                                class: "mt-1",
                                                checked: *form_cashier_mode.read() == "full",
                                                onchange: move |_| form_cashier_mode.set("full".to_string())
                                            }
                                            div {
                                                div { class: "font-medium text-secondary-900", "Modo Completo" }
                                                p { class: "text-sm text-secondary-500 mt-1",
                                                    "Sistema processa e registra todos os pagamentos. "
                                                    "Selecionar forma de pagamento, registrar valor, calcular troco."
                                                }
                                                div { class: "flex flex-wrap gap-2 mt-2",
                                                    span { class: "px-2 py-1 bg-secondary-100 text-secondary-600 text-xs rounded", "Múltiplas formas" }
                                                    span { class: "px-2 py-1 bg-secondary-100 text-secondary-600 text-xs rounded", "Dividir conta" }
                                                    span { class: "px-2 py-1 bg-secondary-100 text-secondary-600 text-xs rounded", "Controle de troco" }
                                                    span { class: "px-2 py-1 bg-secondary-100 text-secondary-600 text-xs rounded", "Relatórios detalhados" }
                                                }
                                            }
                                        }
                                    }
                                }

                                // Service Fee
                                div { class: "bg-white rounded-xl shadow-sm p-6",
                                    h2 { class: "text-lg font-semibold text-secondary-900 mb-4", "Taxa de Serviço" }
                                    p { class: "text-sm text-secondary-500 mb-4",
                                        "Defina a taxa de serviço padrão aplicada às comandas."
                                    }

                                    div { class: "flex items-center gap-4",
                                        div { class: "w-32",
                                            label { class: "block text-sm font-medium text-secondary-700 mb-1", "Percentual (%)" }
                                            input {
                                                class: "w-full px-4 py-2 border border-secondary-300 rounded-lg focus:ring-2 focus:ring-primary-500 focus:border-primary-500",
                                                r#type: "number",
                                                min: "0",
                                                max: "100",
                                                step: "1",
                                                value: "{form_service_fee}",
                                                oninput: move |e| {
                                                    if let Ok(val) = e.value().parse::<Decimal>() {
                                                        form_service_fee.set(val);
                                                    }
                                                }
                                            }
                                        }
                                        div { class: "flex-1 text-sm text-secondary-500",
                                            p { "Taxa comumente usada: " span { class: "font-medium", "10%" } }
                                            p { class: "mt-1", "Esta taxa será aplicada automaticamente ao calcular o total da comanda." }
                                        }
                                    }
                                }
                            }
                        }

                        // Hours Tab
                        if *active_tab.read() == "hours" {
                            div { class: "bg-white rounded-xl shadow-sm p-6",
                                h2 { class: "text-lg font-semibold text-secondary-900 mb-4", "Horário de Funcionamento" }
                                p { class: "text-sm text-secondary-500 mb-6",
                                    "Configure os horários de funcionamento para cada dia da semana."
                                }

                                div { class: "space-y-4",
                                    for (day_key, day_name) in days.iter() {
                                        {
                                            let day_key_toggle = day_key.to_string();
                                            let day_key_open = day_key.to_string();
                                            let day_key_close = day_key.to_string();
                                            let current_hours = get_day_hours(day_key);
                                            let is_open = current_hours.as_ref().map(|h| !h.is_closed).unwrap_or(true);
                                            let open_time = current_hours.as_ref().map(|h| h.open.clone()).unwrap_or_else(|| "09:00".to_string());
                                            let close_time = current_hours.as_ref().map(|h| h.close.clone()).unwrap_or_else(|| "22:00".to_string());

                                            // Clone values for each closure
                                            let open_time_toggle = open_time.clone();
                                            let close_time_toggle = close_time.clone();
                                            let close_time_open = close_time.clone();
                                            let open_time_close = open_time.clone();

                                            rsx! {
                                                div { class: "flex items-center gap-4 py-3 border-b border-secondary-100 last:border-0",
                                                    // Day name
                                                    div { class: "w-32 font-medium text-secondary-700", "{day_name}" }

                                                    // Open/Closed toggle
                                                    label { class: "relative inline-flex items-center cursor-pointer",
                                                        input {
                                                            r#type: "checkbox",
                                                            class: "sr-only peer",
                                                            checked: is_open,
                                                            onchange: move |_| {
                                                                let new_is_open = !is_open;
                                                                update_day_hours(day_key_toggle.clone(), Some(DayHoursConfig {
                                                                    open: open_time_toggle.clone(),
                                                                    close: close_time_toggle.clone(),
                                                                    is_closed: !new_is_open,
                                                                }));
                                                            }
                                                        }
                                                        div { class: "w-11 h-6 bg-secondary-200 peer-focus:outline-none peer-focus:ring-4 peer-focus:ring-primary-300 rounded-full peer peer-checked:after:translate-x-full peer-checked:after:border-white after:content-[''] after:absolute after:top-[2px] after:left-[2px] after:bg-white after:border-secondary-300 after:border after:rounded-full after:h-5 after:w-5 after:transition-all peer-checked:bg-primary-600" }
                                                    }
                                                    span { class: "text-sm text-secondary-500 w-16",
                                                        if is_open { "Aberto" } else { "Fechado" }
                                                    }

                                                    // Time inputs
                                                    if is_open {
                                                        div { class: "flex items-center gap-2",
                                                            input {
                                                                class: "px-3 py-1.5 border border-secondary-300 rounded-lg text-sm focus:ring-2 focus:ring-primary-500",
                                                                r#type: "time",
                                                                value: "{open_time}",
                                                                onchange: move |e| {
                                                                    update_day_hours(day_key_open.clone(), Some(DayHoursConfig {
                                                                        open: e.value(),
                                                                        close: close_time_open.clone(),
                                                                        is_closed: false,
                                                                    }));
                                                                }
                                                            }
                                                            span { class: "text-secondary-400", "às" }
                                                            input {
                                                                class: "px-3 py-1.5 border border-secondary-300 rounded-lg text-sm focus:ring-2 focus:ring-primary-500",
                                                                r#type: "time",
                                                                value: "{close_time}",
                                                                onchange: move |e| {
                                                                    update_day_hours(day_key_close.clone(), Some(DayHoursConfig {
                                                                        open: open_time_close.clone(),
                                                                        close: e.value(),
                                                                        is_closed: false,
                                                                    }));
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

// ============================================================================
// Admin Areas Page
// ============================================================================

#[component]
pub fn AdminAreas() -> Element {
    // Require manager or above to access admin pages
    use_auth_guard_with_role("manager");

    let auth = use_auth();
    let mut show_form = use_signal(|| false);
    let mut editing_area = use_signal(|| None::<AdminArea>);
    let mut is_saving = use_signal(|| false);

    let unit_id = auth.user().and_then(|u| u.unit_id.clone());
    let unit_id_for_resource = unit_id.clone();
    let unit_id_for_save = unit_id.clone();

    // Form fields
    let mut name_pt = use_signal(String::new);
    let mut name_en = use_signal(|| None::<String>);
    let mut description_pt = use_signal(|| None::<String>);
    let mut max_capacity = use_signal(|| None::<i32>);
    let mut display_order = use_signal(|| 0i32);

    // Fetch areas
    let mut areas_resource = use_resource(move || {
        let uid = unit_id_for_resource.clone();
        async move {
            if let Some(id) = uid {
                get_admin_areas(id).await
            } else {
                Err(dioxus::prelude::ServerFnError::new(
                    "Unidade não encontrada ou não autenticado",
                ))
            }
        }
    });

    let areas = match areas_resource.read().as_ref() {
        Some(Ok(a)) => a.clone(),
        _ => vec![],
    };

    // Reset form
    let mut reset_form = move || {
        name_pt.set(String::new());
        name_en.set(None);
        description_pt.set(None);
        max_capacity.set(None);
        display_order.set(0);
        editing_area.set(None);
        show_form.set(false);
    };

    // Open edit form
    let mut open_edit = move |area: AdminArea| {
        name_pt.set(area.name_pt.clone());
        name_en.set(area.name_en.clone());
        description_pt.set(area.description_pt.clone());
        max_capacity.set(area.max_capacity);
        display_order.set(area.display_order);
        editing_area.set(Some(area));
        show_form.set(true);
    };

    // Handle save
    let handle_save = move |_| {
        let uid = unit_id_for_save.clone();
        let name = name_pt.read().clone();
        let name_en_val = name_en.read().clone();
        let desc = description_pt.read().clone();
        let cap = *max_capacity.read();
        let order = *display_order.read();
        let editing = editing_area.read().clone();

        spawn(async move {
            is_saving.set(true);
            let result = if let Some(area) = editing {
                update_area(UpdateAreaInput {
                    id: area.id,
                    name_pt: Some(name),
                    name_en: name_en_val,
                    description_pt: desc,
                    max_capacity: cap,
                    display_order: Some(order),
                })
                .await
            } else if let Some(id) = uid {
                create_area(CreateAreaInput {
                    unit_id: id,
                    name_pt: name,
                    name_en: name_en_val,
                    description_pt: desc,
                    max_capacity: cap,
                    display_order: Some(order),
                })
                .await
            } else {
                Err(dioxus::prelude::ServerFnError::new("Unidade não encontrada"))
            };

            is_saving.set(false);

            if result.is_ok() {
                name_pt.set(String::new());
                name_en.set(None);
                description_pt.set(None);
                max_capacity.set(None);
                display_order.set(0);
                editing_area.set(None);
                show_form.set(false);
                areas_resource.restart();
            }
        });
    };

    // Handle delete
    let handle_delete = move |area_id: String| {
        spawn(async move {
            if delete_area(area_id).await.is_ok() {
                areas_resource.restart();
            }
        });
    };

    // Handle toggle status
    let handle_toggle = move |area_id: String, current_active: bool| {
        spawn(async move {
            if toggle_area_status(area_id, !current_active).await.is_ok() {
                areas_resource.restart();
            }
        });
    };

    rsx! {
        div { class: "min-h-screen bg-secondary-50",
            // Header
            div { class: "bg-white border-b border-secondary-200 px-6 py-4",
                div { class: "flex items-center justify-between",
                    div {
                        h1 { class: "text-2xl font-bold text-secondary-900", "Áreas" }
                        p { class: "text-sm text-secondary-500", "Gerencie as áreas do estabelecimento" }
                    }
                    button {
                        class: "px-4 py-2 bg-primary-600 text-white rounded-lg hover:bg-primary-700 flex items-center gap-2",
                        onclick: move |_| {
                            reset_form();
                            show_form.set(true);
                        },
                        svg { class: "w-5 h-5", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                            path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M12 4v16m8-8H4" }
                        }
                        "Nova Área"
                    }
                }
            }

            div { class: "p-6",
                // Areas list
                if areas.is_empty() {
                    div { class: "bg-white rounded-xl p-12 text-center",
                        div { class: "w-16 h-16 bg-secondary-100 rounded-full flex items-center justify-center mx-auto mb-4",
                            svg { class: "w-8 h-8 text-secondary-400", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M19 21V5a2 2 0 00-2-2H7a2 2 0 00-2 2v16m14 0h2m-2 0h-5m-9 0H3m2 0h5M9 7h1m-1 4h1m4-4h1m-1 4h1m-2 10v-5a1 1 0 011-1h2a1 1 0 011 1v5m-4 0h4" }
                            }
                        }
                        h3 { class: "text-lg font-medium text-secondary-900 mb-2", "Nenhuma área" }
                        p { class: "text-secondary-500 mb-4", "Comece criando sua primeira área" }
                        button {
                            class: "px-4 py-2 bg-primary-600 text-white rounded-lg hover:bg-primary-700",
                            onclick: move |_| show_form.set(true),
                            "Criar Área"
                        }
                    }
                } else {
                    div { class: "bg-white rounded-xl shadow-sm overflow-hidden",
                        table { class: "w-full",
                            thead { class: "bg-secondary-50 border-b border-secondary-200",
                                tr {
                                    th { class: "text-left px-6 py-3 text-xs font-medium text-secondary-500 uppercase", "Nome" }
                                    th { class: "text-left px-6 py-3 text-xs font-medium text-secondary-500 uppercase", "Capacidade" }
                                    th { class: "text-left px-6 py-3 text-xs font-medium text-secondary-500 uppercase", "Ordem" }
                                    th { class: "text-left px-6 py-3 text-xs font-medium text-secondary-500 uppercase", "Status" }
                                    th { class: "text-right px-6 py-3 text-xs font-medium text-secondary-500 uppercase", "Ações" }
                                }
                            }
                            tbody { class: "divide-y divide-secondary-200",
                                for area in areas.iter() {
                                    {
                                        let area_for_edit = area.clone();
                                        let area_id_toggle = area.id.clone();
                                        let area_id_delete = area.id.clone();
                                        let area_active = area.is_active;
                                        rsx! {
                                            tr { class: "hover:bg-secondary-50",
                                                td { class: "px-6 py-4",
                                                    div {
                                                        div { class: "font-medium text-secondary-900", "{area.name_pt}" }
                                                        if let Some(ref desc) = area.description_pt {
                                                            div { class: "text-sm text-secondary-500 truncate max-w-xs", "{desc}" }
                                                        }
                                                    }
                                                }
                                                td { class: "px-6 py-4 text-secondary-600",
                                                    if let Some(cap) = area.max_capacity {
                                                        "{cap} pessoas"
                                                    } else {
                                                        "—"
                                                    }
                                                }
                                                td { class: "px-6 py-4 text-secondary-600", "{area.display_order}" }
                                                td { class: "px-6 py-4",
                                                    button {
                                                        class: if area.is_active {
                                                            "px-2 py-1 text-xs font-medium rounded-full bg-green-100 text-green-800"
                                                        } else {
                                                            "px-2 py-1 text-xs font-medium rounded-full bg-red-100 text-red-800"
                                                        },
                                                        onclick: move |_| handle_toggle(area_id_toggle.clone(), area_active),
                                                        if area.is_active { "Ativo" } else { "Inativo" }
                                                    }
                                                }
                                                td { class: "px-6 py-4 text-right",
                                                    div { class: "flex items-center justify-end gap-2",
                                                        button {
                                                            class: "p-2 text-secondary-400 hover:text-secondary-600 hover:bg-secondary-100 rounded-lg",
                                                            onclick: move |_| open_edit(area_for_edit.clone()),
                                                            svg { class: "w-4 h-4", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                                                path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M11 5H6a2 2 0 00-2 2v11a2 2 0 002 2h11a2 2 0 002-2v-5m-1.414-9.414a2 2 0 112.828 2.828L11.828 15H9v-2.828l8.586-8.586z" }
                                                            }
                                                        }
                                                        button {
                                                            class: "p-2 text-red-400 hover:text-red-600 hover:bg-red-50 rounded-lg",
                                                            onclick: move |_| handle_delete(area_id_delete.clone()),
                                                            svg { class: "w-4 h-4", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                                                path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16" }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                // Loading / Error state
                match areas_resource.read().as_ref() {
                    None => rsx! {
                        div { class: "flex justify-center py-12",
                            div { class: "animate-spin rounded-full h-8 w-8 border-b-2 border-primary-600" }
                        }
                    },
                    Some(Err(e)) => rsx! {
                        div { class: "bg-red-50 border border-red-200 rounded-xl p-6 text-center",
                            p { class: "text-red-600", "Erro: {e}" }
                        }
                    },
                    _ => rsx! {}
                }
            }

            // Form Modal
            if *show_form.read() {
                div {
                    class: "fixed inset-0 z-50 flex items-center justify-center p-4 bg-black/50",
                    onclick: move |_| reset_form(),

                    div {
                        class: "bg-white rounded-2xl shadow-2xl w-full max-w-lg",
                        onclick: move |e| e.stop_propagation(),

                        // Modal header
                        div { class: "flex items-center justify-between px-6 py-4 border-b border-secondary-100",
                            h2 { class: "text-xl font-bold text-secondary-900",
                                if editing_area.read().is_some() { "Editar Área" } else { "Nova Área" }
                            }
                            button {
                                class: "p-2 text-secondary-400 hover:text-secondary-600 rounded-lg hover:bg-secondary-100",
                                onclick: move |_| reset_form(),
                                svg { class: "w-5 h-5", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                    path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M6 18L18 6M6 6l12 12" }
                                }
                            }
                        }

                        // Modal body
                        div { class: "p-6 space-y-4",
                            // Name PT
                            div {
                                label { class: "block text-sm font-medium text-secondary-700 mb-1", "Nome *" }
                                input {
                                    class: "w-full px-4 py-2 border border-secondary-300 rounded-lg focus:ring-2 focus:ring-primary-500 focus:border-primary-500",
                                    r#type: "text",
                                    placeholder: "Nome da área",
                                    value: "{name_pt}",
                                    oninput: move |e| name_pt.set(e.value())
                                }
                            }

                            // Name EN
                            div {
                                label { class: "block text-sm font-medium text-secondary-700 mb-1", "Nome (Inglês)" }
                                input {
                                    class: "w-full px-4 py-2 border border-secondary-300 rounded-lg focus:ring-2 focus:ring-primary-500 focus:border-primary-500",
                                    r#type: "text",
                                    placeholder: "Area name",
                                    value: "{name_en.read().clone().unwrap_or_default()}",
                                    oninput: move |e| {
                                        let val = e.value();
                                        name_en.set(if val.is_empty() { None } else { Some(val) });
                                    }
                                }
                            }

                            // Description
                            div {
                                label { class: "block text-sm font-medium text-secondary-700 mb-1", "Descrição" }
                                textarea {
                                    class: "w-full px-4 py-2 border border-secondary-300 rounded-lg focus:ring-2 focus:ring-primary-500 focus:border-primary-500",
                                    rows: "3",
                                    placeholder: "Descrição da área",
                                    value: "{description_pt.read().clone().unwrap_or_default()}",
                                    oninput: move |e| {
                                        let val = e.value();
                                        description_pt.set(if val.is_empty() { None } else { Some(val) });
                                    }
                                }
                            }

                            // Max Capacity
                            div {
                                label { class: "block text-sm font-medium text-secondary-700 mb-1", "Capacidade Máxima" }
                                input {
                                    class: "w-full px-4 py-2 border border-secondary-300 rounded-lg focus:ring-2 focus:ring-primary-500 focus:border-primary-500",
                                    r#type: "number",
                                    placeholder: "Ex: 50",
                                    value: "{max_capacity().map(|v| v.to_string()).unwrap_or_default()}",
                                    oninput: move |e| {
                                        let val = e.value();
                                        max_capacity.set(if val.is_empty() { None } else { val.parse::<i32>().ok() });
                                    }
                                }
                            }

                            // Display order
                            div {
                                label { class: "block text-sm font-medium text-secondary-700 mb-1", "Ordem de exibição" }
                                input {
                                    class: "w-full px-4 py-2 border border-secondary-300 rounded-lg focus:ring-2 focus:ring-primary-500 focus:border-primary-500",
                                    r#type: "number",
                                    value: "{display_order}",
                                    oninput: move |e| {
                                        if let Ok(val) = e.value().parse::<i32>() {
                                            display_order.set(val);
                                        }
                                    }
                                }
                            }
                        }

                        // Modal footer
                        div { class: "flex items-center justify-end gap-3 px-6 py-4 border-t border-secondary-100",
                            button {
                                class: "px-4 py-2 text-secondary-700 bg-secondary-100 rounded-lg hover:bg-secondary-200",
                                onclick: move |_| reset_form(),
                                "Cancelar"
                            }
                            button {
                                class: "px-4 py-2 bg-primary-600 text-white rounded-lg hover:bg-primary-700 disabled:opacity-50",
                                disabled: *is_saving.read(),
                                onclick: handle_save,
                                if *is_saving.read() { "Salvando..." } else { "Salvar" }
                            }
                        }
                    }
                }
            }
        }
    }
}

// ============================================================================
// Admin Tables Page
// ============================================================================

#[component]
pub fn AdminTables() -> Element {
    // Require manager or above to access admin pages
    use_auth_guard_with_role("manager");

    let auth = use_auth();
    let mut show_form = use_signal(|| false);
    let mut editing_table = use_signal(|| None::<AdminTable>);
    let mut is_saving = use_signal(|| false);

    let unit_id = auth.user().and_then(|u| u.unit_id.clone());
    let unit_id_for_resource = unit_id.clone();
    let unit_id_for_save = unit_id.clone();

    // Form fields
    let mut number = use_signal(String::new);
    let mut display_name = use_signal(|| None::<String>);
    let mut capacity = use_signal(|| None::<i32>);
    let mut location = use_signal(|| None::<String>);

    // Fetch tables
    let mut tables_resource = use_resource(move || {
        let uid = unit_id_for_resource.clone();
        async move {
            if let Some(id) = uid {
                get_admin_tables(id).await
            } else {
                Err(dioxus::prelude::ServerFnError::new(
                    "Unidade não encontrada ou não autenticado",
                ))
            }
        }
    });

    let tables = match tables_resource.read().as_ref() {
        Some(Ok(t)) => t.clone(),
        _ => vec![],
    };

    // Reset form
    let mut reset_form = move || {
        number.set(String::new());
        display_name.set(None);
        capacity.set(None);
        location.set(None);
        editing_table.set(None);
        show_form.set(false);
    };

    // Open edit form
    let mut open_edit = move |table: AdminTable| {
        number.set(table.number.clone());
        display_name.set(table.display_name.clone());
        capacity.set(table.capacity);
        location.set(table.location.clone());
        editing_table.set(Some(table));
        show_form.set(true);
    };

    // Handle save
    let handle_save = move |_| {
        let uid = unit_id_for_save.clone();
        let num = number.read().clone();
        let dname = display_name.read().clone();
        let cap = *capacity.read();
        let loc = location.read().clone();
        let editing = editing_table.read().clone();

        spawn(async move {
            is_saving.set(true);
            let result = if let Some(table) = editing {
                update_table(UpdateTableInput {
                    id: table.id,
                    display_name: dname,
                    capacity: cap,
                    location: loc,
                })
                .await
            } else if let Some(id) = uid {
                create_table(CreateTableInput {
                    unit_id: id,
                    number: num,
                    display_name: dname,
                    capacity: cap,
                    location: loc,
                })
                .await
            } else {
                Err(dioxus::prelude::ServerFnError::new("Unidade não encontrada"))
            };

            is_saving.set(false);

            if result.is_ok() {
                number.set(String::new());
                display_name.set(None);
                capacity.set(None);
                location.set(None);
                editing_table.set(None);
                show_form.set(false);
                tables_resource.restart();
            }
        });
    };

    // Handle delete
    let handle_delete = move |table_id: String| {
        spawn(async move {
            if delete_table(table_id).await.is_ok() {
                tables_resource.restart();
            }
        });
    };

    // Handle toggle status
    let handle_toggle = move |table_id: String, current_active: bool| {
        spawn(async move {
            if toggle_table_status(table_id, !current_active).await.is_ok() {
                tables_resource.restart();
            }
        });
    };

    rsx! {
        div { class: "min-h-screen bg-secondary-50",
            // Header
            div { class: "bg-white border-b border-secondary-200 px-6 py-4",
                div { class: "flex items-center justify-between",
                    div {
                        h1 { class: "text-2xl font-bold text-secondary-900", "Mesas (Admin)" }
                        p { class: "text-sm text-secondary-500", "Gerencie as mesas do estabelecimento" }
                    }
                    button {
                        class: "px-4 py-2 bg-primary-600 text-white rounded-lg hover:bg-primary-700 flex items-center gap-2",
                        onclick: move |_| {
                            reset_form();
                            show_form.set(true);
                        },
                        svg { class: "w-5 h-5", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                            path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M12 4v16m8-8H4" }
                        }
                        "Nova Mesa"
                    }
                }
            }

            div { class: "p-6",
                // Tables list
                if tables.is_empty() {
                    div { class: "bg-white rounded-xl p-12 text-center",
                        div { class: "w-16 h-16 bg-secondary-100 rounded-full flex items-center justify-center mx-auto mb-4",
                            svg { class: "w-8 h-8 text-secondary-400", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M4 6a2 2 0 012-2h2a2 2 0 012 2v2a2 2 0 01-2 2H6a2 2 0 01-2-2V6zM14 6a2 2 0 012-2h2a2 2 0 012 2v2a2 2 0 01-2 2h-2a2 2 0 01-2-2V6zM4 16a2 2 0 012-2h2a2 2 0 012 2v2a2 2 0 01-2 2H6a2 2 0 01-2-2v-2zM14 16a2 2 0 012-2h2a2 2 0 012 2v2a2 2 0 01-2 2h-2a2 2 0 01-2-2v-2z" }
                            }
                        }
                        h3 { class: "text-lg font-medium text-secondary-900 mb-2", "Nenhuma mesa" }
                        p { class: "text-secondary-500 mb-4", "Comece criando sua primeira mesa" }
                        button {
                            class: "px-4 py-2 bg-primary-600 text-white rounded-lg hover:bg-primary-700",
                            onclick: move |_| show_form.set(true),
                            "Criar Mesa"
                        }
                    }
                } else {
                    div { class: "bg-white rounded-xl shadow-sm overflow-hidden",
                        table { class: "w-full",
                            thead { class: "bg-secondary-50 border-b border-secondary-200",
                                tr {
                                    th { class: "text-left px-6 py-3 text-xs font-medium text-secondary-500 uppercase", "Número" }
                                    th { class: "text-left px-6 py-3 text-xs font-medium text-secondary-500 uppercase", "Nome" }
                                    th { class: "text-left px-6 py-3 text-xs font-medium text-secondary-500 uppercase", "Capacidade" }
                                    th { class: "text-left px-6 py-3 text-xs font-medium text-secondary-500 uppercase", "Localização" }
                                    th { class: "text-left px-6 py-3 text-xs font-medium text-secondary-500 uppercase", "Status" }
                                    th { class: "text-left px-6 py-3 text-xs font-medium text-secondary-500 uppercase", "QR Hash" }
                                    th { class: "text-right px-6 py-3 text-xs font-medium text-secondary-500 uppercase", "Ações" }
                                }
                            }
                            tbody { class: "divide-y divide-secondary-200",
                                for table in tables.iter() {
                                    {
                                        let table_for_edit = table.clone();
                                        let table_id_toggle = table.id.clone();
                                        let table_id_delete = table.id.clone();
                                        let table_active = table.is_active;
                                        let qr_truncated = if table.qr_code_hash.len() > 12 {
                                            format!("{}...", &table.qr_code_hash[..12])
                                        } else {
                                            table.qr_code_hash.clone()
                                        };
                                        rsx! {
                                            tr { class: "hover:bg-secondary-50",
                                                td { class: "px-6 py-4 font-medium text-secondary-900", "{table.number}" }
                                                td { class: "px-6 py-4 text-secondary-600",
                                                    if let Some(ref name) = table.display_name {
                                                        "{name}"
                                                    } else {
                                                        "—"
                                                    }
                                                }
                                                td { class: "px-6 py-4 text-secondary-600",
                                                    if let Some(cap) = table.capacity {
                                                        "{cap} pessoas"
                                                    } else {
                                                        "—"
                                                    }
                                                }
                                                td { class: "px-6 py-4 text-secondary-600",
                                                    if let Some(ref loc) = table.location {
                                                        "{loc}"
                                                    } else {
                                                        "—"
                                                    }
                                                }
                                                td { class: "px-6 py-4",
                                                    button {
                                                        class: if table.is_active {
                                                            "px-2 py-1 text-xs font-medium rounded-full bg-green-100 text-green-800"
                                                        } else {
                                                            "px-2 py-1 text-xs font-medium rounded-full bg-red-100 text-red-800"
                                                        },
                                                        onclick: move |_| handle_toggle(table_id_toggle.clone(), table_active),
                                                        if table.is_active { "Ativo" } else { "Inativo" }
                                                    }
                                                }
                                                td { class: "px-6 py-4",
                                                    span { class: "font-mono text-xs text-secondary-500", "{qr_truncated}" }
                                                }
                                                td { class: "px-6 py-4 text-right",
                                                    div { class: "flex items-center justify-end gap-2",
                                                        button {
                                                            class: "p-2 text-secondary-400 hover:text-secondary-600 hover:bg-secondary-100 rounded-lg",
                                                            onclick: move |_| open_edit(table_for_edit.clone()),
                                                            svg { class: "w-4 h-4", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                                                path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M11 5H6a2 2 0 00-2 2v11a2 2 0 002 2h11a2 2 0 002-2v-5m-1.414-9.414a2 2 0 112.828 2.828L11.828 15H9v-2.828l8.586-8.586z" }
                                                            }
                                                        }
                                                        button {
                                                            class: "p-2 text-red-400 hover:text-red-600 hover:bg-red-50 rounded-lg",
                                                            onclick: move |_| handle_delete(table_id_delete.clone()),
                                                            svg { class: "w-4 h-4", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                                                path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16" }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }

                // Loading / Error state
                match tables_resource.read().as_ref() {
                    None => rsx! {
                        div { class: "flex justify-center py-12",
                            div { class: "animate-spin rounded-full h-8 w-8 border-b-2 border-primary-600" }
                        }
                    },
                    Some(Err(e)) => rsx! {
                        div { class: "bg-red-50 border border-red-200 rounded-xl p-6 text-center",
                            p { class: "text-red-600", "Erro: {e}" }
                        }
                    },
                    _ => rsx! {}
                }
            }

            // Form Modal
            if *show_form.read() {
                div {
                    class: "fixed inset-0 z-50 flex items-center justify-center p-4 bg-black/50",
                    onclick: move |_| reset_form(),

                    div {
                        class: "bg-white rounded-2xl shadow-2xl w-full max-w-lg",
                        onclick: move |e| e.stop_propagation(),

                        // Modal header
                        div { class: "flex items-center justify-between px-6 py-4 border-b border-secondary-100",
                            h2 { class: "text-xl font-bold text-secondary-900",
                                if editing_table.read().is_some() { "Editar Mesa" } else { "Nova Mesa" }
                            }
                            button {
                                class: "p-2 text-secondary-400 hover:text-secondary-600 rounded-lg hover:bg-secondary-100",
                                onclick: move |_| reset_form(),
                                svg { class: "w-5 h-5", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                    path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M6 18L18 6M6 6l12 12" }
                                }
                            }
                        }

                        // Modal body
                        div { class: "p-6 space-y-4",
                            // Number (only for create)
                            if editing_table.read().is_none() {
                                div {
                                    label { class: "block text-sm font-medium text-secondary-700 mb-1", "Número *" }
                                    input {
                                        class: "w-full px-4 py-2 border border-secondary-300 rounded-lg focus:ring-2 focus:ring-primary-500 focus:border-primary-500",
                                        r#type: "text",
                                        placeholder: "Ex: 01, 02, V1, BAR01",
                                        value: "{number}",
                                        oninput: move |e| number.set(e.value())
                                    }
                                }
                            } else {
                                div {
                                    label { class: "block text-sm font-medium text-secondary-700 mb-1", "Número" }
                                    input {
                                        class: "w-full px-4 py-2 border border-secondary-200 rounded-lg bg-secondary-50 text-secondary-500 cursor-not-allowed",
                                        r#type: "text",
                                        value: "{number}",
                                        disabled: true
                                    }
                                    p { class: "mt-1 text-xs text-secondary-400", "O número da mesa não pode ser alterado após a criação." }
                                }
                            }

                            // Display name
                            div {
                                label { class: "block text-sm font-medium text-secondary-700 mb-1", "Nome de Exibição" }
                                input {
                                    class: "w-full px-4 py-2 border border-secondary-300 rounded-lg focus:ring-2 focus:ring-primary-500 focus:border-primary-500",
                                    r#type: "text",
                                    placeholder: "Ex: Mesa da Varanda, Mesa VIP",
                                    value: "{display_name.read().clone().unwrap_or_default()}",
                                    oninput: move |e| {
                                        let val = e.value();
                                        display_name.set(if val.is_empty() { None } else { Some(val) });
                                    }
                                }
                            }

                            // Capacity
                            div {
                                label { class: "block text-sm font-medium text-secondary-700 mb-1", "Capacidade" }
                                input {
                                    class: "w-full px-4 py-2 border border-secondary-300 rounded-lg focus:ring-2 focus:ring-primary-500 focus:border-primary-500",
                                    r#type: "number",
                                    placeholder: "Ex: 4",
                                    value: "{capacity().map(|v| v.to_string()).unwrap_or_default()}",
                                    oninput: move |e| {
                                        let val = e.value();
                                        capacity.set(if val.is_empty() { None } else { val.parse::<i32>().ok() });
                                    }
                                }
                            }

                            // Location
                            div {
                                label { class: "block text-sm font-medium text-secondary-700 mb-1", "Localização" }
                                input {
                                    class: "w-full px-4 py-2 border border-secondary-300 rounded-lg focus:ring-2 focus:ring-primary-500 focus:border-primary-500",
                                    r#type: "text",
                                    placeholder: "Ex: Área Externa, Salão Principal",
                                    value: "{location.read().clone().unwrap_or_default()}",
                                    oninput: move |e| {
                                        let val = e.value();
                                        location.set(if val.is_empty() { None } else { Some(val) });
                                    }
                                }
                            }
                        }

                        // Modal footer
                        div { class: "flex items-center justify-end gap-3 px-6 py-4 border-t border-secondary-100",
                            button {
                                class: "px-4 py-2 text-secondary-700 bg-secondary-100 rounded-lg hover:bg-secondary-200",
                                onclick: move |_| reset_form(),
                                "Cancelar"
                            }
                            button {
                                class: "px-4 py-2 bg-primary-600 text-white rounded-lg hover:bg-primary-700 disabled:opacity-50",
                                disabled: *is_saving.read(),
                                onclick: handle_save,
                                if *is_saving.read() { "Salvando..." } else { "Salvar" }
                            }
                        }
                    }
                }
            }
        }
    }
}
