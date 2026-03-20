//! Application Router
//!
//! Defines all routes for the application using Dioxus Router.
//! This module is part of ui so that layout components can reference routes directly.

use dioxus::prelude::*;

// Import page components
use crate::components::layout::MainLayout;
use crate::pages::admin::{AdminAreas, AdminCategories, AdminInvites, AdminMenu, AdminQrCodes, AdminSettings, AdminTables, AdminTags, AdminUsers};
use crate::pages::platform::PlatformDashboard;
use crate::pages::reports::Reports;
use crate::pages::auth::login::Login;
use crate::pages::cashier::Cashier;
use crate::pages::dashboard::Dashboard;
use crate::pages::kds::{KdsExpedition, KdsPanel};
use crate::pages::not_found::NotFound;
use crate::pages::orders::{NewOrder, Orders};
use crate::pages::public::landing::Landing;
use crate::pages::public::menu::{PublicMenu, PublicMenuItem};
use crate::pages::tables::Tables;

/// Application routes
#[derive(Clone, Routable, Debug, PartialEq)]
#[rustfmt::skip]
pub enum Route {
    // =========================================================================
    // PUBLIC ROUTES (SSR for SEO)
    // =========================================================================

    /// Landing page - institutional home
    #[route("/")]
    Landing {},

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

        /// Admin areas
        #[route("/admin/areas")]
        AdminAreas {},

        /// Admin tables
        #[route("/admin/tables")]
        AdminTables {},

        /// Admin QR codes
        #[route("/admin/qr-codes")]
        AdminQrCodes {},

        /// Admin tags
        #[route("/admin/tags")]
        AdminTags {},

        /// Admin invites
        #[route("/admin/invites")]
        AdminInvites {},

        /// Reports & analytics
        #[route("/reports")]
        Reports {},

        /// Platform admin dashboard
        #[route("/platform")]
        PlatformDashboard {},
    #[end_layout]

    // =========================================================================
    // FALLBACK
    // =========================================================================

    /// 404 Not Found
    #[route("/:..route")]
    NotFound { route: Vec<String> },
}
