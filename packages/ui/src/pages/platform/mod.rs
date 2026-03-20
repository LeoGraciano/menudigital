//! Platform Admin Pages
//!
//! Only accessible to users with the `platform_admin` role.
//! Manage tenants (companies) registered in the system.

use dioxus::prelude::*;

use crate::hooks::use_auth_guard_with_role;

use api::functions::platform::{
    CreateTenantInput, PlatformStats, PlatformTenant, create_tenant, get_platform_stats,
    list_tenants, update_tenant_status,
};

// ============================================================================
// Platform Dashboard
// ============================================================================

#[component]
pub fn PlatformDashboard() -> Element {
    use_auth_guard_with_role("platform_admin");

    let mut stats_resource = use_resource(|| async { get_platform_stats().await.ok() });
    let mut tenants_resource = use_resource(|| async { list_tenants(100, 0).await.ok() });

    let stats: Option<PlatformStats> = match stats_resource.read().as_ref() {
        Some(Some(s)) => Some(s.clone()),
        _ => None,
    };

    let tenants: Vec<PlatformTenant> = match tenants_resource.read().as_ref() {
        Some(Some(list)) => list.clone(),
        _ => vec![],
    };

    let mut show_form = use_signal(|| false);
    let mut is_saving = use_signal(|| false);
    let mut error_msg = use_signal(|| None::<String>);

    // Form fields
    let mut f_slug = use_signal(String::new);
    let mut f_name = use_signal(String::new);
    let mut f_business_type = use_signal(|| "restaurant".to_string());
    let mut f_email = use_signal(String::new);
    let mut f_phone = use_signal(String::new);

    let mut reset_form = move || {
        f_slug.set(String::new());
        f_name.set(String::new());
        f_business_type.set("restaurant".to_string());
        f_email.set(String::new());
        f_phone.set(String::new());
        show_form.set(false);
    };

    let handle_create = move |_| {
        let slug = f_slug.read().trim().to_string();
        let name = f_name.read().trim().to_string();
        if slug.is_empty() || name.is_empty() {
            error_msg.set(Some("Slug e nome são obrigatórios".to_string()));
            return;
        }
        let phone_val = f_phone.read().trim().to_string();
        let input = CreateTenantInput {
            slug,
            name,
            business_type: f_business_type.read().clone(),
            cnpj: None,
            contact_email: f_email.read().trim().to_string(),
            phone: if phone_val.is_empty() { None } else { Some(phone_val) },
        };
        is_saving.set(true);
        error_msg.set(None);
        spawn(async move {
            match create_tenant(input).await {
                Ok(_) => {
                    show_form.set(false);
                    tenants_resource.restart();
                    stats_resource.restart();
                }
                Err(e) => {
                    error_msg.set(Some(e.to_string()));
                }
            }
            is_saving.set(false);
        });
    };

    rsx! {
        div { class: "p-6 max-w-6xl mx-auto",
            h1 { class: "text-2xl font-bold text-secondary-900 mb-6", "Platform Admin" }

            // Stats
            if let Some(ref s) = stats {
                div { class: "grid grid-cols-3 gap-4 mb-6",
                    div { class: "bg-white rounded-xl border border-secondary-100 p-5",
                        p { class: "text-sm text-secondary-500", "Total Tenants" }
                        p { class: "text-2xl font-bold mt-1", "{s.total_tenants}" }
                    }
                    div { class: "bg-white rounded-xl border border-green-100 p-5",
                        p { class: "text-sm text-green-600", "Ativos" }
                        p { class: "text-2xl font-bold text-green-700 mt-1", "{s.active_tenants}" }
                    }
                    div { class: "bg-white rounded-xl border border-red-100 p-5",
                        p { class: "text-sm text-red-500", "Suspensos" }
                        p { class: "text-2xl font-bold text-red-600 mt-1", "{s.suspended_tenants}" }
                    }
                }
            }

            // Header + action
            div { class: "flex items-center justify-between mb-4",
                h2 { class: "text-lg font-semibold text-secondary-900", "Tenants" }
                button {
                    class: "px-4 py-2 bg-primary-600 text-white rounded-lg hover:bg-primary-700",
                    onclick: move |_| show_form.set(true),
                    "+ Novo Tenant"
                }
            }

            if let Some(err) = error_msg.read().as_ref() {
                div { class: "mb-4 p-3 bg-red-50 border border-red-200 rounded-lg text-red-700 text-sm",
                    "{err}"
                }
            }

            // Tenants list
            div { class: "bg-white rounded-xl border border-secondary-100 overflow-hidden",
                if tenants.is_empty() {
                    div { class: "p-8 text-center text-secondary-400",
                        "Nenhum tenant cadastrado"
                    }
                } else {
                    table { class: "w-full text-sm",
                        thead {
                            tr { class: "border-b border-secondary-100 text-secondary-500 text-left",
                                th { class: "px-4 py-3", "Nome" }
                                th { class: "px-4 py-3", "Slug" }
                                th { class: "px-4 py-3", "Tipo" }
                                th { class: "px-4 py-3", "Email" }
                                th { class: "px-4 py-3", "Plano" }
                                th { class: "px-4 py-3", "Status" }
                                th { class: "px-4 py-3", "Ações" }
                            }
                        }
                        tbody {
                            for tenant in tenants.iter() {
                                {
                                    let tenant = tenant.clone();
                                    let tid = tenant.id.clone();
                                    let tid_suspend = tid.clone();
                                    let tid_activate = tid.clone();
                                    let status_badge = match tenant.status.as_str() {
                                        "active" => "bg-green-100 text-green-700",
                                        "suspended" => "bg-red-100 text-red-600",
                                        "trial" => "bg-yellow-100 text-yellow-700",
                                        _ => "bg-secondary-100 text-secondary-500",
                                    };
                                    rsx! {
                                        tr { class: "border-b border-secondary-50 hover:bg-secondary-50",
                                            td { class: "px-4 py-3 font-medium", "{tenant.name}" }
                                            td { class: "px-4 py-3 font-mono text-secondary-500", "{tenant.slug}" }
                                            td { class: "px-4 py-3 text-secondary-500", "{tenant.business_type}" }
                                            td { class: "px-4 py-3 text-secondary-500", "{tenant.contact_email}" }
                                            td { class: "px-4 py-3 text-secondary-500", "{tenant.subscription_plan}" }
                                            td { class: "px-4 py-3",
                                                span { class: "px-2 py-1 rounded text-xs font-medium {status_badge}",
                                                    "{tenant.status}"
                                                }
                                            }
                                            td { class: "px-4 py-3",
                                                div { class: "flex gap-2",
                                                    if tenant.status != "active" {
                                                        button {
                                                            class: "text-green-600 hover:text-green-800 text-xs",
                                                            onclick: move |_| {
                                                                let id = tid_activate.clone();
                                                                spawn(async move {
                                                                    if update_tenant_status(id, "active".to_string()).await.is_ok() {
                                                                        tenants_resource.restart();
                                                                        stats_resource.restart();
                                                                    }
                                                                });
                                                            },
                                                            "Ativar"
                                                        }
                                                    }
                                                    if tenant.status == "active" {
                                                        button {
                                                            class: "text-red-500 hover:text-red-700 text-xs",
                                                            onclick: move |_| {
                                                                let id = tid_suspend.clone();
                                                                spawn(async move {
                                                                    if update_tenant_status(id, "suspended".to_string()).await.is_ok() {
                                                                        tenants_resource.restart();
                                                                        stats_resource.restart();
                                                                    }
                                                                });
                                                            },
                                                            "Suspender"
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

            // Create tenant modal
            if *show_form.read() {
                div { class: "fixed inset-0 bg-black/50 flex items-center justify-center z-50",
                    div { class: "bg-white rounded-xl shadow-xl w-full max-w-md mx-4",
                        div { class: "px-6 py-4 border-b border-secondary-100",
                            h2 { class: "text-lg font-semibold", "Novo Tenant" }
                        }
                        div { class: "px-6 py-4 space-y-4",
                            div {
                                label { class: "block text-sm font-medium text-secondary-700 mb-1", "Slug" }
                                input {
                                    class: "w-full border border-secondary-200 rounded-lg px-3 py-2 text-sm font-mono",
                                    placeholder: "ex: bom-sabor",
                                    value: "{f_slug}",
                                    oninput: move |e| f_slug.set(e.value()),
                                }
                            }
                            div {
                                label { class: "block text-sm font-medium text-secondary-700 mb-1", "Nome" }
                                input {
                                    class: "w-full border border-secondary-200 rounded-lg px-3 py-2 text-sm",
                                    placeholder: "ex: Restaurante Bom Sabor",
                                    value: "{f_name}",
                                    oninput: move |e| f_name.set(e.value()),
                                }
                            }
                            div {
                                label { class: "block text-sm font-medium text-secondary-700 mb-1", "Tipo de Negócio" }
                                select {
                                    class: "w-full border border-secondary-200 rounded-lg px-3 py-2 text-sm",
                                    onchange: move |e| f_business_type.set(e.value()),
                                    option { value: "restaurant", "Restaurante" }
                                    option { value: "bar", "Bar" }
                                    option { value: "pub", "Pub" }
                                    option { value: "cafe", "Café" }
                                    option { value: "pizzeria", "Pizzaria" }
                                }
                            }
                            div {
                                label { class: "block text-sm font-medium text-secondary-700 mb-1", "Email de Contato" }
                                input {
                                    class: "w-full border border-secondary-200 rounded-lg px-3 py-2 text-sm",
                                    r#type: "email",
                                    placeholder: "contato@empresa.com",
                                    value: "{f_email}",
                                    oninput: move |e| f_email.set(e.value()),
                                }
                            }
                            div {
                                label { class: "block text-sm font-medium text-secondary-700 mb-1", "Telefone (opcional)" }
                                input {
                                    class: "w-full border border-secondary-200 rounded-lg px-3 py-2 text-sm",
                                    placeholder: "(11) 99999-9999",
                                    value: "{f_phone}",
                                    oninput: move |e| f_phone.set(e.value()),
                                }
                            }
                        }
                        div { class: "flex items-center justify-end gap-3 px-6 py-4 border-t border-secondary-100",
                            button {
                                class: "px-4 py-2 text-secondary-700 bg-secondary-100 rounded-lg hover:bg-secondary-200",
                                onclick: move |_| reset_form(),
                                "Cancelar"
                            }
                            button {
                                class: "px-4 py-2 bg-primary-600 text-white rounded-lg hover:bg-primary-700 disabled:opacity-50",
                                disabled: *is_saving.read(),
                                onclick: handle_create,
                                if *is_saving.read() { "Criando..." } else { "Criar Tenant" }
                            }
                        }
                    }
                }
            }
        }
    }
}
