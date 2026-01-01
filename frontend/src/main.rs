//! Menu Digital - Dioxus Fullstack Frontend
//!
//! Entry point for the application.

#![allow(non_snake_case)]

mod app;
mod router;
mod components;
mod pages;

use dioxus::prelude::*;

fn main() {
    dioxus::launch(app::App);
}
