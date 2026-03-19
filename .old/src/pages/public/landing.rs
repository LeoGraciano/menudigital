//! Landing Page
//!
//! Página inicial institucional do Menu Digital.
//! Design moderno inspirado em Saipos, Goomer e Cardápio Web.

use dioxus::prelude::*;

/// Landing Page Component
#[component]
pub fn Landing() -> Element {
    rsx! {
        div { class: "min-h-screen bg-white",
            Header {}
            HeroSection {}
            StatsSection {}
            FeaturesSection {}
            HowItWorksSection {}
            ModulesSection {}
            TestimonialsSection {}
            TargetAudienceSection {}
            RestaurantsCatalog {}
            FaqSection {}
            CtaSection {}
            Footer {}

            // WhatsApp flutuante
            WhatsAppButton {}
        }
    }
}

// ============================================================================
// Header
// ============================================================================

#[component]
fn Header() -> Element {
    let mut mobile_menu_open = use_signal(|| false);

    rsx! {
        header { class: "sticky top-0 z-50 bg-white/95 backdrop-blur-sm border-b border-secondary-100 shadow-sm",
            div { class: "container mx-auto px-4 lg:px-8",
                div { class: "flex items-center justify-between h-16 lg:h-20",
                    // Logo
                    a { href: "/", class: "flex items-center gap-3 group",
                        div { class: "w-10 h-10 bg-gradient-to-br from-primary-500 to-primary-700 rounded-xl flex items-center justify-center shadow-lg shadow-primary-500/25 group-hover:shadow-primary-500/40 transition-shadow",
                            span { class: "text-white text-xl font-bold", "M" }
                        }
                        div { class: "hidden sm:block",
                            span { class: "text-xl font-bold text-secondary-900", "Menu" }
                            span { class: "text-xl font-bold text-primary-600", "Digital" }
                        }
                    }

                    // Desktop Navigation
                    nav { class: "hidden lg:flex items-center gap-8",
                        a { href: "#funcionalidades", class: "text-secondary-600 hover:text-primary-600 font-medium transition-colors", "Funcionalidades" }
                        a { href: "#como-funciona", class: "text-secondary-600 hover:text-primary-600 font-medium transition-colors", "Como Funciona" }
                        a { href: "#depoimentos", class: "text-secondary-600 hover:text-primary-600 font-medium transition-colors", "Depoimentos" }
                        a { href: "#restaurantes", class: "text-secondary-600 hover:text-primary-600 font-medium transition-colors", "Restaurantes" }
                        a { href: "#faq", class: "text-secondary-600 hover:text-primary-600 font-medium transition-colors", "FAQ" }
                    }

                    // CTA Buttons
                    div { class: "hidden lg:flex items-center gap-4",
                        a {
                            href: "/login",
                            class: "px-4 py-2 text-secondary-700 font-medium hover:text-primary-600 transition-colors",
                            "Entrar"
                        }
                        a {
                            href: "#contato",
                            class: "px-6 py-2.5 bg-primary-600 text-white font-medium rounded-xl hover:bg-primary-700 shadow-lg shadow-primary-600/25 hover:shadow-primary-600/40 transition-all",
                            "Começar agora"
                        }
                    }

                    // Mobile menu button
                    button {
                        class: "lg:hidden p-2 text-secondary-600 hover:text-secondary-900",
                        onclick: move |_| mobile_menu_open.set(!mobile_menu_open()),
                        svg { class: "w-6 h-6", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                            if *mobile_menu_open.read() {
                                path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M6 18L18 6M6 6l12 12" }
                            } else {
                                path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M4 6h16M4 12h16M4 18h16" }
                            }
                        }
                    }
                }

                // Mobile menu
                if *mobile_menu_open.read() {
                    div { class: "lg:hidden py-4 border-t border-secondary-100",
                        nav { class: "flex flex-col gap-4",
                            a { href: "#funcionalidades", class: "text-secondary-600 hover:text-primary-600 font-medium py-2", "Funcionalidades" }
                            a { href: "#como-funciona", class: "text-secondary-600 hover:text-primary-600 font-medium py-2", "Como Funciona" }
                            a { href: "#depoimentos", class: "text-secondary-600 hover:text-primary-600 font-medium py-2", "Depoimentos" }
                            a { href: "#restaurantes", class: "text-secondary-600 hover:text-primary-600 font-medium py-2", "Restaurantes" }
                            a { href: "#faq", class: "text-secondary-600 hover:text-primary-600 font-medium py-2", "FAQ" }
                            div { class: "flex flex-col gap-3 pt-4 border-t border-secondary-100",
                                a { href: "/login", class: "text-center py-2 text-secondary-700 font-medium", "Entrar" }
                                a { href: "#contato", class: "text-center py-3 bg-primary-600 text-white font-medium rounded-xl", "Começar agora" }
                            }
                        }
                    }
                }
            }
        }
    }
}

// ============================================================================
// Hero Section
// ============================================================================

#[component]
fn HeroSection() -> Element {
    rsx! {
        section { class: "relative overflow-hidden bg-gradient-to-br from-secondary-50 via-white to-primary-50",
            // Background decoration
            div { class: "absolute inset-0 overflow-hidden pointer-events-none",
                div { class: "absolute -top-40 -right-40 w-80 h-80 bg-primary-100 rounded-full blur-3xl opacity-50" }
                div { class: "absolute -bottom-40 -left-40 w-80 h-80 bg-primary-200 rounded-full blur-3xl opacity-30" }
            }

            div { class: "container mx-auto px-4 lg:px-8 py-16 lg:py-24 relative",
                div { class: "grid lg:grid-cols-2 gap-12 lg:gap-16 items-center",
                    // Content
                    div { class: "max-w-xl",
                        // Badge
                        div { class: "inline-flex items-center gap-2 px-4 py-2 bg-primary-100 text-primary-700 rounded-full text-sm font-medium mb-6",
                            span { class: "w-2 h-2 bg-primary-500 rounded-full animate-pulse" }
                            "Sistema completo para restaurantes"
                        }

                        h1 { class: "text-4xl md:text-5xl lg:text-6xl font-bold text-secondary-900 mb-6 leading-tight",
                            "Gerencie seu restaurante do "
                            span { class: "text-primary-600", "pedido" }
                            " ao "
                            span { class: "text-primary-600", "prato" }
                        }

                        p { class: "text-lg lg:text-xl text-secondary-600 mb-8 leading-relaxed",
                            "Cardápio digital via QR Code, comandas eletrônicas, KDS para cozinha e expedição. Tudo integrado em uma única plataforma."
                        }

                        // CTA buttons
                        div { class: "flex flex-col sm:flex-row gap-4",
                            a {
                                href: "#contato",
                                class: "inline-flex items-center justify-center gap-2 px-8 py-4 bg-primary-600 text-white font-semibold rounded-xl hover:bg-primary-700 shadow-xl shadow-primary-600/25 hover:shadow-primary-600/40 transition-all",
                                "Agendar demonstração"
                                svg { class: "w-5 h-5", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                    path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M17 8l4 4m0 0l-4 4m4-4H3" }
                                }
                            }
                            a {
                                href: "#como-funciona",
                                class: "inline-flex items-center justify-center gap-2 px-8 py-4 bg-white text-secondary-700 font-semibold rounded-xl border-2 border-secondary-200 hover:border-primary-300 hover:text-primary-600 transition-all",
                                svg { class: "w-5 h-5", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                    path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M14.752 11.168l-3.197-2.132A1 1 0 0010 9.87v4.263a1 1 0 001.555.832l3.197-2.132a1 1 0 000-1.664z" }
                                    path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M21 12a9 9 0 11-18 0 9 9 0 0118 0z" }
                                }
                                "Ver como funciona"
                            }
                        }

                        // Trust badges
                        div { class: "flex items-center gap-6 mt-10 pt-10 border-t border-secondary-200",
                            div { class: "flex items-center gap-2",
                                svg { class: "w-5 h-5 text-green-500", fill: "currentColor", view_box: "0 0 20 20",
                                    path { fill_rule: "evenodd", d: "M10 18a8 8 0 100-16 8 8 0 000 16zm3.707-9.293a1 1 0 00-1.414-1.414L9 10.586 7.707 9.293a1 1 0 00-1.414 1.414l2 2a1 1 0 001.414 0l4-4z", clip_rule: "evenodd" }
                                }
                                span { class: "text-sm text-secondary-600", "Sem fidelidade" }
                            }
                            div { class: "flex items-center gap-2",
                                svg { class: "w-5 h-5 text-green-500", fill: "currentColor", view_box: "0 0 20 20",
                                    path { fill_rule: "evenodd", d: "M10 18a8 8 0 100-16 8 8 0 000 16zm3.707-9.293a1 1 0 00-1.414-1.414L9 10.586 7.707 9.293a1 1 0 00-1.414 1.414l2 2a1 1 0 001.414 0l4-4z", clip_rule: "evenodd" }
                                }
                                span { class: "text-sm text-secondary-600", "Suporte incluso" }
                            }
                            div { class: "flex items-center gap-2",
                                svg { class: "w-5 h-5 text-green-500", fill: "currentColor", view_box: "0 0 20 20",
                                    path { fill_rule: "evenodd", d: "M10 18a8 8 0 100-16 8 8 0 000 16zm3.707-9.293a1 1 0 00-1.414-1.414L9 10.586 7.707 9.293a1 1 0 00-1.414 1.414l2 2a1 1 0 001.414 0l4-4z", clip_rule: "evenodd" }
                                }
                                span { class: "text-sm text-secondary-600", "Setup rápido" }
                            }
                        }
                    }

                    // Hero Image - Abstract illustration
                    div { class: "relative lg:pl-8",
                        div { class: "relative",
                            // Abstract visual representation
                            div { class: "relative mx-auto w-72 lg:w-80",
                                // Main visual card
                                div { class: "bg-gradient-to-br from-primary-100 to-primary-50 rounded-3xl p-8 shadow-2xl border border-primary-200",
                                    // Header icon
                                    div { class: "text-center mb-6",
                                        div { class: "w-20 h-20 mx-auto bg-white rounded-2xl shadow-lg flex items-center justify-center",
                                            span { class: "text-4xl", "🍽️" }
                                        }
                                    }

                                    // Feature highlights
                                    div { class: "space-y-4",
                                        div { class: "flex items-center gap-3 bg-white rounded-xl p-3 shadow-sm",
                                            div { class: "w-10 h-10 bg-primary-100 rounded-lg flex items-center justify-center",
                                                span { class: "text-lg", "📱" }
                                            }
                                            p { class: "text-sm font-medium text-secondary-700", "Cardápio Digital" }
                                        }
                                        div { class: "flex items-center gap-3 bg-white rounded-xl p-3 shadow-sm",
                                            div { class: "w-10 h-10 bg-green-100 rounded-lg flex items-center justify-center",
                                                span { class: "text-lg", "👨‍🍳" }
                                            }
                                            p { class: "text-sm font-medium text-secondary-700", "KDS Cozinha" }
                                        }
                                        div { class: "flex items-center gap-3 bg-white rounded-xl p-3 shadow-sm",
                                            div { class: "w-10 h-10 bg-blue-100 rounded-lg flex items-center justify-center",
                                                span { class: "text-lg", "🎫" }
                                            }
                                            p { class: "text-sm font-medium text-secondary-700", "Comandas Eletrônicas" }
                                        }
                                        div { class: "flex items-center gap-3 bg-white rounded-xl p-3 shadow-sm",
                                            div { class: "w-10 h-10 bg-purple-100 rounded-lg flex items-center justify-center",
                                                span { class: "text-lg", "💰" }
                                            }
                                            p { class: "text-sm font-medium text-secondary-700", "Fechamento de Caixa" }
                                        }
                                    }
                                }
                            }

                            // Floating decorative elements
                            div { class: "absolute -left-4 top-20 bg-white rounded-xl shadow-xl p-4 border border-secondary-100 hidden lg:block",
                                div { class: "flex items-center gap-3",
                                    div { class: "w-10 h-10 bg-green-100 rounded-lg flex items-center justify-center",
                                        svg { class: "w-5 h-5 text-green-600", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                            path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M9 12l2 2 4-4m6 2a9 9 0 11-18 0 9 9 0 0118 0z" }
                                        }
                                    }
                                    div {
                                        p { class: "text-xs text-secondary-500", "Status" }
                                        p { class: "font-semibold text-secondary-900 text-sm", "Online" }
                                    }
                                }
                            }

                            div { class: "absolute -right-4 bottom-32 bg-white rounded-xl shadow-xl p-4 border border-secondary-100 hidden lg:block",
                                div { class: "flex items-center gap-3",
                                    div { class: "w-10 h-10 bg-primary-100 rounded-lg flex items-center justify-center",
                                        span { class: "text-lg", "📊" }
                                    }
                                    div {
                                        p { class: "text-xs text-secondary-500", "Sistema" }
                                        p { class: "font-semibold text-secondary-900 text-sm", "Integrado" }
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
// Stats Section
// ============================================================================

#[component]
fn StatsSection() -> Element {
    rsx! {
        section { class: "py-12 bg-white border-y border-secondary-100",
            div { class: "container mx-auto px-4 lg:px-8",
                div { class: "grid grid-cols-2 lg:grid-cols-4 gap-8",
                    StatCard { value: "Até 30%", label: "menos tempo no atendimento", icon: "⏱️" }
                    StatCard { value: "Até 25%", label: "aumento no ticket médio", icon: "📈" }
                    StatCard { value: "Zero", label: "pedidos perdidos", icon: "✅" }
                    StatCard { value: "100%", label: "digital, sem papel", icon: "📱" }
                }
            }
        }
    }
}

#[component]
fn StatCard(value: &'static str, label: &'static str, icon: &'static str) -> Element {
    rsx! {
        div { class: "text-center",
            span { class: "text-2xl mb-2 block", "{icon}" }
            p { class: "text-2xl lg:text-3xl font-bold text-secondary-900 mb-1", "{value}" }
            p { class: "text-sm text-secondary-500", "{label}" }
        }
    }
}

// ============================================================================
// Features Section
// ============================================================================

#[component]
fn FeaturesSection() -> Element {
    rsx! {
        section { id: "funcionalidades", class: "py-20 lg:py-28 bg-secondary-50",
            div { class: "container mx-auto px-4 lg:px-8",
                // Header
                div { class: "text-center max-w-3xl mx-auto mb-16",
                    span { class: "inline-block px-4 py-2 bg-primary-100 text-primary-700 rounded-full text-sm font-medium mb-4",
                        "Funcionalidades"
                    }
                    h2 { class: "text-3xl lg:text-4xl font-bold text-secondary-900 mb-4",
                        "Tudo que seu restaurante precisa"
                    }
                    p { class: "text-lg text-secondary-600",
                        "Do cardápio digital ao fechamento de caixa, cobrimos toda a operação do seu estabelecimento."
                    }
                }

                // Features grid
                div { class: "grid md:grid-cols-2 lg:grid-cols-3 gap-6 lg:gap-8",
                    FeatureCard {
                        icon: "📱",
                        title: "Cardápio Digital",
                        description: "QR Code na mesa. Cliente visualiza fotos, descrições e preços sempre atualizados. Pedido direto do celular.",
                        color: "primary"
                    }
                    FeatureCard {
                        icon: "🎫",
                        title: "Comandas Eletrônicas",
                        description: "Comandas por mesa ou por cliente (CPF/pulseira). Divisão de conta facilitada. Sem papel, sem erros.",
                        color: "blue"
                    }
                    FeatureCard {
                        icon: "👨‍🍳",
                        title: "KDS Cozinha",
                        description: "Tela com pedidos em ordem de chegada. Indicadores visuais de tempo. Agilidade na produção.",
                        color: "orange"
                    }
                    FeatureCard {
                        icon: "🏃",
                        title: "KDS Expedição",
                        description: "Agrupa itens prontos por mesa. Garçom sabe exatamente o que levar. Zero confusão.",
                        color: "green"
                    }
                    FeatureCard {
                        icon: "💰",
                        title: "Fechamento de Caixa",
                        description: "Lista de comandas abertas. Fechamento com um toque. Múltiplas formas de pagamento.",
                        color: "purple"
                    }
                    FeatureCard {
                        icon: "📊",
                        title: "Gestão Completa",
                        description: "Cadastro de cardápio, categorias, mesas e usuários. Relatórios e configurações.",
                        color: "secondary"
                    }
                }
            }
        }
    }
}

#[component]
fn FeatureCard(
    icon: &'static str,
    title: &'static str,
    description: &'static str,
    color: &'static str,
) -> Element {
    let bg_color = match color {
        "primary" => "bg-primary-100",
        "blue" => "bg-blue-100",
        "orange" => "bg-orange-100",
        "green" => "bg-green-100",
        "purple" => "bg-purple-100",
        _ => "bg-secondary-100",
    };

    rsx! {
        div { class: "group p-6 lg:p-8 bg-white rounded-2xl border border-secondary-100 hover:border-primary-200 hover:shadow-xl hover:shadow-primary-100/50 transition-all duration-300",
            div { class: "w-14 h-14 {bg_color} rounded-xl flex items-center justify-center text-2xl mb-5 group-hover:scale-110 transition-transform",
                "{icon}"
            }
            h3 { class: "text-xl font-semibold text-secondary-900 mb-3", "{title}" }
            p { class: "text-secondary-600 leading-relaxed", "{description}" }
        }
    }
}

// ============================================================================
// How It Works Section
// ============================================================================

#[component]
fn HowItWorksSection() -> Element {
    rsx! {
        section { id: "como-funciona", class: "py-20 lg:py-28 bg-white",
            div { class: "container mx-auto px-4 lg:px-8",
                // Header
                div { class: "text-center max-w-3xl mx-auto mb-16",
                    span { class: "inline-block px-4 py-2 bg-primary-100 text-primary-700 rounded-full text-sm font-medium mb-4",
                        "Como Funciona"
                    }
                    h2 { class: "text-3xl lg:text-4xl font-bold text-secondary-900 mb-4",
                        "Simples de usar, poderoso nos resultados"
                    }
                    p { class: "text-lg text-secondary-600",
                        "Veja como o Menu Digital transforma a operação do seu restaurante."
                    }
                }

                // Steps
                div { class: "grid md:grid-cols-2 lg:grid-cols-4 gap-8",
                    StepCard {
                        step: 1,
                        title: "Cliente escaneia",
                        description: "QR Code na mesa abre o cardápio digital no celular do cliente."
                    }
                    StepCard {
                        step: 2,
                        title: "Pedido enviado",
                        description: "Cliente faz pedido que vai direto para a cozinha e garçom."
                    }
                    StepCard {
                        step: 3,
                        title: "Cozinha prepara",
                        description: "KDS mostra pedidos com prioridade visual e tempo de espera."
                    }
                    StepCard {
                        step: 4,
                        title: "Conta fechada",
                        description: "Fechamento rápido com opção de dividir entre clientes."
                    }
                }
            }
        }
    }
}

#[component]
fn StepCard(step: i32, title: &'static str, description: &'static str) -> Element {
    rsx! {
        div { class: "relative text-center",
            // Step number
            div { class: "w-16 h-16 mx-auto bg-gradient-to-br from-primary-500 to-primary-700 rounded-2xl flex items-center justify-center text-white text-2xl font-bold mb-6 shadow-lg shadow-primary-500/30",
                "{step}"
            }
            // Connector line (hidden on last item and mobile)
            div { class: "hidden lg:block absolute top-8 left-[60%] w-[80%] h-0.5 bg-gradient-to-r from-primary-300 to-transparent last:hidden" }

            h3 { class: "text-lg font-semibold text-secondary-900 mb-2", "{title}" }
            p { class: "text-secondary-600 text-sm", "{description}" }
        }
    }
}

// ============================================================================
// Modules Section
// ============================================================================

#[component]
fn ModulesSection() -> Element {
    rsx! {
        section { class: "py-20 lg:py-28 bg-gradient-to-br from-secondary-900 to-secondary-800 text-white",
            div { class: "container mx-auto px-4 lg:px-8",
                // Header
                div { class: "text-center max-w-3xl mx-auto mb-16",
                    span { class: "inline-block px-4 py-2 bg-white/10 text-primary-300 rounded-full text-sm font-medium mb-4",
                        "Módulos"
                    }
                    h2 { class: "text-3xl lg:text-4xl font-bold mb-4",
                        "Um sistema, múltiplos perfis"
                    }
                    p { class: "text-lg text-secondary-300",
                        "Cada colaborador tem sua interface otimizada para o trabalho."
                    }
                }

                // Modules grid
                div { class: "grid md:grid-cols-2 lg:grid-cols-3 gap-6",
                    ModuleCard { icon: "📱", title: "Cliente", module: "Cardápio Digital", description: "Vê o menu, faz pedidos e acompanha status" }
                    ModuleCard { icon: "🙋", title: "Garçom", module: "Painel de Mesas", description: "Gerencia mesas, abre comandas, acompanha pedidos" }
                    ModuleCard { icon: "👨‍🍳", title: "Cozinha", module: "KDS Produção", description: "Recebe pedidos, marca itens prontos" }
                    ModuleCard { icon: "🏃", title: "Cumim", module: "KDS Expedição", description: "Vê itens prontos agrupados por mesa" }
                    ModuleCard { icon: "💵", title: "Caixa", module: "Fechamento", description: "Fecha comandas, processa pagamentos" }
                    ModuleCard { icon: "👔", title: "Gerente", module: "Gestão", description: "Configura cardápio, usuários e relatórios" }
                }
            }
        }
    }
}

#[component]
fn ModuleCard(
    icon: &'static str,
    title: &'static str,
    module: &'static str,
    description: &'static str,
) -> Element {
    rsx! {
        div { class: "p-6 bg-white/5 backdrop-blur rounded-2xl border border-white/10 hover:bg-white/10 hover:border-white/20 transition-all group",
            div { class: "flex items-start gap-4",
                div { class: "w-12 h-12 bg-white/10 rounded-xl flex items-center justify-center text-2xl flex-shrink-0 group-hover:scale-110 transition-transform",
                    "{icon}"
                }
                div {
                    span { class: "text-xs text-primary-400 font-medium uppercase tracking-wide", "{title}" }
                    h3 { class: "text-lg font-semibold text-white mt-1", "{module}" }
                    p { class: "text-sm text-secondary-400 mt-2", "{description}" }
                }
            }
        }
    }
}

// ============================================================================
// Testimonials Section
// ============================================================================

#[component]
fn TestimonialsSection() -> Element {
    rsx! {
        section { id: "depoimentos", class: "py-20 lg:py-28 bg-secondary-50",
            div { class: "container mx-auto px-4 lg:px-8",
                // Header
                div { class: "text-center max-w-3xl mx-auto",
                    span { class: "inline-block px-4 py-2 bg-primary-100 text-primary-700 rounded-full text-sm font-medium mb-4",
                        "Depoimentos"
                    }
                    h2 { class: "text-3xl lg:text-4xl font-bold text-secondary-900 mb-4",
                        "O que nossos clientes dizem"
                    }

                    // Placeholder - sem dados ainda
                    div { class: "mt-12 py-16 bg-white rounded-2xl border border-secondary-200",
                        div { class: "w-16 h-16 mx-auto bg-secondary-100 rounded-full flex items-center justify-center mb-4",
                            span { class: "text-3xl", "💬" }
                        }
                        p { class: "text-secondary-500 text-lg",
                            "Em breve, depoimentos de nossos clientes."
                        }
                        p { class: "text-secondary-400 text-sm mt-2",
                            "Seja um dos primeiros a usar o Menu Digital!"
                        }
                    }
                }
            }
        }
    }
}

// ============================================================================
// Target Audience Section
// ============================================================================

#[component]
fn TargetAudienceSection() -> Element {
    rsx! {
        section { id: "para-quem", class: "py-20 lg:py-28 bg-white",
            div { class: "container mx-auto px-4 lg:px-8",
                // Header
                div { class: "text-center max-w-3xl mx-auto mb-16",
                    span { class: "inline-block px-4 py-2 bg-primary-100 text-primary-700 rounded-full text-sm font-medium mb-4",
                        "Para quem é"
                    }
                    h2 { class: "text-3xl lg:text-4xl font-bold text-secondary-900 mb-4",
                        "Ideal para diversos tipos de operação"
                    }
                }

                // Audience cards
                div { class: "grid md:grid-cols-3 gap-8",
                    AudienceCard {
                        icon: "🍽️",
                        segment: "Restaurantes",
                        features: vec![
                            "Mesas com comandas por sessão",
                            "Contas separadas no grupo",
                            "QR Code por mesa",
                        ]
                    }
                    AudienceCard {
                        icon: "🍺",
                        segment: "Bares e Pubs",
                        features: vec![
                            "Comanda individual (CPF/pulseira)",
                            "Cliente circula livremente",
                            "Consumo mínimo configurável",
                        ]
                    }
                    AudienceCard {
                        icon: "🏢",
                        segment: "Redes e Franquias",
                        features: vec![
                            "Múltiplas unidades",
                            "Cardápio centralizado ou local",
                            "Gestão unificada",
                        ]
                    }
                }
            }
        }
    }
}

#[component]
fn AudienceCard(icon: &'static str, segment: &'static str, features: Vec<&'static str>) -> Element {
    rsx! {
        div { class: "p-8 bg-secondary-50 rounded-2xl hover:shadow-lg transition-shadow",
            div { class: "w-16 h-16 bg-white rounded-2xl flex items-center justify-center text-3xl mb-6 shadow-sm",
                "{icon}"
            }
            h3 { class: "text-xl font-semibold text-secondary-900 mb-4", "{segment}" }
            ul { class: "space-y-3",
                for feature in features {
                    li { class: "flex items-start gap-3 text-secondary-600",
                        svg { class: "w-5 h-5 text-primary-500 flex-shrink-0 mt-0.5", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                            path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M5 13l4 4L19 7" }
                        }
                        span { "{feature}" }
                    }
                }
            }
        }
    }
}

// ============================================================================
// Restaurants Catalog
// ============================================================================

#[component]
fn RestaurantsCatalog() -> Element {
    let tenants =
        use_resource(move || async move { get_public_tenants().await.unwrap_or_default() });

    rsx! {
        section { id: "restaurantes", class: "py-20 lg:py-28 bg-secondary-50",
            div { class: "container mx-auto px-4 lg:px-8",
                // Header
                div { class: "text-center max-w-3xl mx-auto mb-16",
                    span { class: "inline-block px-4 py-2 bg-primary-100 text-primary-700 rounded-full text-sm font-medium mb-4",
                        "Estabelecimentos"
                    }
                    h2 { class: "text-3xl lg:text-4xl font-bold text-secondary-900 mb-4",
                        "Conheça quem já usa"
                    }
                    p { class: "text-lg text-secondary-600",
                        "Acesse o cardápio digital de nossos parceiros."
                    }
                }

                match &*tenants.read() {
                    Some(list) if !list.is_empty() => rsx! {
                        div { class: "grid sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4 gap-6",
                            for tenant in list.iter() {
                                RestaurantCard {
                                    key: "{tenant.slug}",
                                    slug: tenant.slug.clone(),
                                    name: tenant.name.clone(),
                                    business_type: tenant.business_type.clone(),
                                }
                            }
                        }
                    },
                    Some(_) => rsx! {
                        div { class: "text-center py-12",
                            div { class: "w-16 h-16 mx-auto bg-secondary-200 rounded-full flex items-center justify-center mb-4",
                                span { class: "text-2xl", "🏪" }
                            }
                            p { class: "text-secondary-500", "Em breve novos parceiros." }
                        }
                    },
                    None => rsx! {
                        div { class: "grid sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4 gap-6",
                            for _ in 0..4 {
                                div { class: "h-28 bg-white rounded-2xl animate-pulse" }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn RestaurantCard(slug: String, name: String, business_type: String) -> Element {
    let (type_label, emoji) = match business_type.as_str() {
        "restaurant" => ("Restaurante", "🍽️"),
        "bar" => ("Bar", "🍸"),
        "pub" => ("Pub", "🍺"),
        "cafe" => ("Café", "☕"),
        "bakery" => ("Padaria", "🥐"),
        "pizzeria" => ("Pizzaria", "🍕"),
        "hybrid" => ("Gastrobar", "🍷"),
        _ => ("Estabelecimento", "🏪"),
    };

    rsx! {
        a {
            href: "/menu/{slug}",
            class: "group flex items-center gap-4 p-5 bg-white rounded-2xl border border-secondary-100 hover:border-primary-200 hover:shadow-lg transition-all",

            div { class: "w-14 h-14 bg-secondary-100 group-hover:bg-primary-100 rounded-xl flex items-center justify-center text-2xl transition-colors",
                "{emoji}"
            }

            div { class: "flex-1 min-w-0",
                h3 { class: "font-semibold text-secondary-900 truncate group-hover:text-primary-600 transition-colors", "{name}" }
                p { class: "text-sm text-secondary-500", "{type_label}" }
            }

            svg { class: "w-5 h-5 text-secondary-300 group-hover:text-primary-500 transition-colors", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M9 5l7 7-7 7" }
            }
        }
    }
}

// ============================================================================
// FAQ Section
// ============================================================================

#[component]
fn FaqSection() -> Element {
    rsx! {
        section { id: "faq", class: "py-20 lg:py-28 bg-white",
            div { class: "container mx-auto px-4 lg:px-8",
                // Header
                div { class: "text-center max-w-3xl mx-auto mb-16",
                    span { class: "inline-block px-4 py-2 bg-primary-100 text-primary-700 rounded-full text-sm font-medium mb-4",
                        "FAQ"
                    }
                    h2 { class: "text-3xl lg:text-4xl font-bold text-secondary-900 mb-4",
                        "Perguntas frequentes"
                    }
                }

                // FAQ items
                div { class: "max-w-3xl mx-auto space-y-4",
                    FaqItem {
                        question: "Preciso de algum equipamento especial?",
                        answer: "Não. O sistema funciona em qualquer dispositivo com navegador web: tablets, celulares ou computadores. Para a cozinha, recomendamos um tablet ou monitor."
                    }
                    FaqItem {
                        question: "Como funciona o QR Code?",
                        answer: "Geramos QR Codes únicos para cada mesa. O cliente escaneia com o celular e acessa o cardápio digital instantaneamente, sem baixar app."
                    }
                    FaqItem {
                        question: "O cliente precisa baixar aplicativo?",
                        answer: "Não. O cardápio abre direto no navegador do celular. Experiência rápida e sem fricção."
                    }
                    FaqItem {
                        question: "Funciona offline?",
                        answer: "O sistema precisa de conexão com internet. Recomendamos ter uma boa rede Wi-Fi no estabelecimento."
                    }
                    FaqItem {
                        question: "Posso personalizar o cardápio?",
                        answer: "Sim. Você cadastra categorias, itens, fotos, preços e descrições. Pode atualizar a qualquer momento."
                    }
                    FaqItem {
                        question: "Como é o suporte?",
                        answer: "Oferecemos suporte via WhatsApp e email. Respondemos rapidamente para garantir que seu restaurante nunca pare."
                    }
                }
            }
        }
    }
}

#[component]
fn FaqItem(question: &'static str, answer: &'static str) -> Element {
    let mut is_open = use_signal(|| false);

    rsx! {
        div { class: "border border-secondary-200 rounded-xl overflow-hidden",
            button {
                class: "w-full flex items-center justify-between p-5 text-left bg-white hover:bg-secondary-50 transition-colors",
                onclick: move |_| is_open.set(!is_open()),
                span { class: "font-semibold text-secondary-900 pr-4", "{question}" }
                svg {
                    class: if *is_open.read() { "w-5 h-5 text-primary-600 transform rotate-180 transition-transform" } else { "w-5 h-5 text-secondary-400 transition-transform" },
                    fill: "none",
                    stroke: "currentColor",
                    view_box: "0 0 24 24",
                    path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M19 9l-7 7-7-7" }
                }
            }
            if *is_open.read() {
                div { class: "px-5 pb-5 text-secondary-600 leading-relaxed",
                    "{answer}"
                }
            }
        }
    }
}

// ============================================================================
// CTA Section
// ============================================================================

#[component]
fn CtaSection() -> Element {
    rsx! {
        section { id: "contato", class: "py-20 lg:py-28 bg-gradient-to-br from-primary-600 to-primary-800 relative overflow-hidden",
            // Background decoration
            div { class: "absolute inset-0 overflow-hidden pointer-events-none",
                div { class: "absolute -top-40 -right-40 w-96 h-96 bg-white/10 rounded-full blur-3xl" }
                div { class: "absolute -bottom-40 -left-40 w-96 h-96 bg-white/5 rounded-full blur-3xl" }
            }

            div { class: "container mx-auto px-4 lg:px-8 relative",
                div { class: "max-w-3xl mx-auto text-center",
                    h2 { class: "text-3xl lg:text-4xl font-bold text-white mb-6",
                        "Pronto para modernizar seu restaurante?"
                    }
                    p { class: "text-xl text-primary-100 mb-10",
                        "Agende uma demonstração gratuita. Mostramos o sistema funcionando com dados do seu cardápio."
                    }

                    div { class: "flex flex-col sm:flex-row gap-4 justify-center",
                        a {
                            href: "#contato",
                            class: "inline-flex items-center justify-center gap-3 px-8 py-4 bg-white text-primary-600 font-semibold rounded-xl hover:bg-primary-50 shadow-xl transition-all",
                            svg { class: "w-6 h-6", fill: "currentColor", view_box: "0 0 24 24",
                                path { d: "M17.472 14.382c-.297-.149-1.758-.867-2.03-.967-.273-.099-.471-.148-.67.15-.197.297-.767.966-.94 1.164-.173.199-.347.223-.644.075-.297-.15-1.255-.463-2.39-1.475-.883-.788-1.48-1.761-1.653-2.059-.173-.297-.018-.458.13-.606.134-.133.298-.347.446-.52.149-.174.198-.298.298-.497.099-.198.05-.371-.025-.52-.075-.149-.669-1.612-.916-2.207-.242-.579-.487-.5-.669-.51-.173-.008-.371-.01-.57-.01-.198 0-.52.074-.792.372-.272.297-1.04 1.016-1.04 2.479 0 1.462 1.065 2.875 1.213 3.074.149.198 2.096 3.2 5.077 4.487.709.306 1.262.489 1.694.625.712.227 1.36.195 1.871.118.571-.085 1.758-.719 2.006-1.413.248-.694.248-1.289.173-1.413-.074-.124-.272-.198-.57-.347m-5.421 7.403h-.004a9.87 9.87 0 01-5.031-1.378l-.361-.214-3.741.982.998-3.648-.235-.374a9.86 9.86 0 01-1.51-5.26c.001-5.45 4.436-9.884 9.888-9.884 2.64 0 5.122 1.03 6.988 2.898a9.825 9.825 0 012.893 6.994c-.003 5.45-4.437 9.884-9.885 9.884m8.413-18.297A11.815 11.815 0 0012.05 0C5.495 0 .16 5.335.157 11.892c0 2.096.547 4.142 1.588 5.945L.057 24l6.305-1.654a11.882 11.882 0 005.683 1.448h.005c6.554 0 11.89-5.335 11.893-11.893a11.821 11.821 0 00-3.48-8.413z" }
                            }
                            "Falar no WhatsApp"
                        }
                        a {
                            href: "/login",
                            class: "inline-flex items-center justify-center gap-2 px-8 py-4 bg-transparent text-white font-semibold rounded-xl border-2 border-white/30 hover:bg-white/10 transition-all",
                            "Já tenho conta"
                            svg { class: "w-5 h-5", fill: "none", stroke: "currentColor", view_box: "0 0 24 24",
                                path { stroke_linecap: "round", stroke_linejoin: "round", stroke_width: "2", d: "M17 8l4 4m0 0l-4 4m4-4H3" }
                            }
                        }
                    }
                }
            }
        }
    }
}

// ============================================================================
// Footer
// ============================================================================

#[component]
fn Footer() -> Element {
    rsx! {
        footer { class: "py-16 bg-secondary-900 text-white",
            div { class: "container mx-auto px-4 lg:px-8",
                div { class: "grid md:grid-cols-2 lg:grid-cols-4 gap-12 mb-12",
                    // Brand
                    div {
                        div { class: "flex items-center gap-3 mb-4",
                            div { class: "w-10 h-10 bg-gradient-to-br from-primary-500 to-primary-700 rounded-xl flex items-center justify-center",
                                span { class: "text-white text-xl font-bold", "M" }
                            }
                            div {
                                span { class: "text-xl font-bold", "Menu" }
                                span { class: "text-xl font-bold text-primary-400", "Digital" }
                            }
                        }
                        p { class: "text-secondary-400 text-sm leading-relaxed",
                            "Sistema completo para gestão de restaurantes. Do cardápio digital ao fechamento de caixa."
                        }
                    }

                    // Links
                    div {
                        h4 { class: "font-semibold mb-4", "Produto" }
                        ul { class: "space-y-3 text-sm text-secondary-400",
                            li { a { href: "#funcionalidades", class: "hover:text-white transition-colors", "Funcionalidades" } }
                            li { a { href: "#como-funciona", class: "hover:text-white transition-colors", "Como Funciona" } }
                            li { a { href: "#depoimentos", class: "hover:text-white transition-colors", "Depoimentos" } }
                            li { a { href: "#faq", class: "hover:text-white transition-colors", "FAQ" } }
                        }
                    }

                    // Support
                    div {
                        h4 { class: "font-semibold mb-4", "Suporte" }
                        p { class: "text-sm text-secondary-400",
                            "Entre em contato para configurar seu estabelecimento."
                        }
                    }

                    // Legal
                    div {
                        h4 { class: "font-semibold mb-4", "Legal" }
                        ul { class: "space-y-3 text-sm text-secondary-400",
                            li { a { href: "#", class: "hover:text-white transition-colors", "Termos de Uso" } }
                            li { a { href: "#", class: "hover:text-white transition-colors", "Política de Privacidade" } }
                        }
                    }
                }

                // Copyright
                div { class: "pt-8 border-t border-secondary-800 flex flex-col md:flex-row justify-between items-center gap-4",
                    p { class: "text-sm text-secondary-500",
                        "© 2025 Menu Digital. Todos os direitos reservados."
                    }
                    div { class: "flex gap-4",
                        a { href: "#", class: "text-secondary-500 hover:text-white transition-colors",
                            svg { class: "w-5 h-5", fill: "currentColor", view_box: "0 0 24 24",
                                path { d: "M24 4.557c-.883.392-1.832.656-2.828.775 1.017-.609 1.798-1.574 2.165-2.724-.951.564-2.005.974-3.127 1.195-.897-.957-2.178-1.555-3.594-1.555-3.179 0-5.515 2.966-4.797 6.045-4.091-.205-7.719-2.165-10.148-5.144-1.29 2.213-.669 5.108 1.523 6.574-.806-.026-1.566-.247-2.229-.616-.054 2.281 1.581 4.415 3.949 4.89-.693.188-1.452.232-2.224.084.626 1.956 2.444 3.379 4.6 3.419-2.07 1.623-4.678 2.348-7.29 2.04 2.179 1.397 4.768 2.212 7.548 2.212 9.142 0 14.307-7.721 13.995-14.646.962-.695 1.797-1.562 2.457-2.549z" }
                            }
                        }
                        a { href: "#", class: "text-secondary-500 hover:text-white transition-colors",
                            svg { class: "w-5 h-5", fill: "currentColor", view_box: "0 0 24 24",
                                path { d: "M12 2.163c3.204 0 3.584.012 4.85.07 3.252.148 4.771 1.691 4.919 4.919.058 1.265.069 1.645.069 4.849 0 3.205-.012 3.584-.069 4.849-.149 3.225-1.664 4.771-4.919 4.919-1.266.058-1.644.07-4.85.07-3.204 0-3.584-.012-4.849-.07-3.26-.149-4.771-1.699-4.919-4.92-.058-1.265-.07-1.644-.07-4.849 0-3.204.013-3.583.07-4.849.149-3.227 1.664-4.771 4.919-4.919 1.266-.057 1.645-.069 4.849-.069zm0-2.163c-3.259 0-3.667.014-4.947.072-4.358.2-6.78 2.618-6.98 6.98-.059 1.281-.073 1.689-.073 4.948 0 3.259.014 3.668.072 4.948.2 4.358 2.618 6.78 6.98 6.98 1.281.058 1.689.072 4.948.072 3.259 0 3.668-.014 4.948-.072 4.354-.2 6.782-2.618 6.979-6.98.059-1.28.073-1.689.073-4.948 0-3.259-.014-3.667-.072-4.947-.196-4.354-2.617-6.78-6.979-6.98-1.281-.059-1.69-.073-4.949-.073zm0 5.838c-3.403 0-6.162 2.759-6.162 6.162s2.759 6.163 6.162 6.163 6.162-2.759 6.162-6.163c0-3.403-2.759-6.162-6.162-6.162zm0 10.162c-2.209 0-4-1.79-4-4 0-2.209 1.791-4 4-4s4 1.791 4 4c0 2.21-1.791 4-4 4zm6.406-11.845c-.796 0-1.441.645-1.441 1.44s.645 1.44 1.441 1.44c.795 0 1.439-.645 1.439-1.44s-.644-1.44-1.439-1.44z" }
                            }
                        }
                    }
                }
            }
        }
    }
}

// ============================================================================
// WhatsApp Button (desabilitado - configurar número real)
// ============================================================================

#[component]
fn WhatsAppButton() -> Element {
    // Botão desabilitado até configurar número real de WhatsApp
    rsx! {
        // Para habilitar, configure a variável de ambiente WHATSAPP_NUMBER
        // e descomente o código abaixo
    }
}

// ============================================================================
// Server Functions
// ============================================================================

#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PublicTenantInfo {
    pub slug: String,
    pub name: String,
    pub business_type: String,
}

#[server]
pub async fn get_public_tenants() -> Result<Vec<PublicTenantInfo>, ServerFnError> {
    use crate::server::db::get_pool;

    let pool = get_pool().map_err(|e| ServerFnError::new(e.to_string()))?;

    let tenants: Vec<(String, String, String)> = sqlx::query_as(
        r#"
        SELECT slug, name, business_type
        FROM tenants
        WHERE status = 'active'
        ORDER BY name ASC
        LIMIT 20
        "#,
    )
    .fetch_all(pool)
    .await
    .map_err(|e| ServerFnError::new(format!("Erro ao buscar restaurantes: {}", e)))?;

    Ok(tenants
        .into_iter()
        .map(|(slug, name, business_type)| PublicTenantInfo {
            slug,
            name,
            business_type,
        })
        .collect())
}
