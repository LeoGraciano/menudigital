//! Application Router
//!
//! Defines all routes for the application using Dioxus Router.

use dioxus::prelude::*;

// Import page components
use crate::pages::public::menu::{PublicMenu, PublicMenuItem};
use crate::pages::auth::login::Login;
use crate::pages::dashboard::Dashboard;
use crate::pages::tables::Tables;
use crate::pages::orders::{Orders, NewOrder};
use crate::pages::kds::{KdsPanel, KdsExpedition};
use crate::pages::cashier::Cashier;
use crate::pages::admin::{AdminMenu, AdminCategories, AdminUsers, AdminSettings};
use crate::pages::not_found::NotFound;
use crate::components::layout::MainLayout;

/// Application routes
#[derive(Clone, Routable, Debug, PartialEq)]
#[rustfmt::skip]
pub enum Route {
    // =========================================================================
    // PUBLIC ROUTES (SSR for SEO)
    // =========================================================================

    /// Public menu page - SSR for SEO
    #[route("/menu/:tenant_slug")]
    PublicMenu { tenant_slug: String },

    /// Public menu item detail
    #[route("/menu/:tenant_slug/item/:item_id")]
    PublicMenuItem { tenant_slug: String, item_id: String },

    // =========================================================================
    // AUTH ROUTES
    // =========================================================================

    /// Login page
    #[route("/login")]
    Login {},

    // =========================================================================
    // HOME - Redirect to menu
    // =========================================================================

    /// Home redirects to a default menu (restaurante-bom-sabor tenant)
    #[redirect("/", || Route::PublicMenu { tenant_slug: "restaurante-bom-sabor".to_string() })]

    // =========================================================================
    // PROTECTED ROUTES (with layout)
    // =========================================================================

    #[layout(MainLayout)]
        /// Dashboard - home for authenticated users
        #[route("/dashboard")]
        Dashboard {},

        // ----- WAITER (Garcom) -----

        /// Tables overview
        #[route("/tables")]
        Tables {},

        /// Orders list
        #[route("/orders")]
        Orders {},

        /// Create new order for a tab
        #[route("/orders/new/:tab_id")]
        NewOrder { tab_id: String },

        // ----- KDS -----

        /// KDS Kitchen panel
        #[route("/kds")]
        KdsPanel {},

        /// KDS Expedition panel
        #[route("/kds/expedition")]
        KdsExpedition {},

        // ----- CASHIER (Caixa) -----

        /// Cashier panel
        #[route("/cashier")]
        Cashier {},

        // ----- ADMIN -----

        /// Admin menu items
        #[route("/admin/menu")]
        AdminMenu {},

        /// Admin categories
        #[route("/admin/categories")]
        AdminCategories {},

        /// Admin users
        #[route("/admin/users")]
        AdminUsers {},

        /// Admin settings
        #[route("/admin/settings")]
        AdminSettings {},
    #[end_layout]

    // =========================================================================
    // FALLBACK
    // =========================================================================

    /// 404 Not Found
    #[route("/:..route")]
    NotFound { route: Vec<String> },
}
