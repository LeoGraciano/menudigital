//! 404 Not Found Page

use crate::router::Route;
use dioxus::prelude::*;

#[component]
pub fn NotFound(route: Vec<String>) -> Element {
    let route_path = route.join("/");

    rsx! {
        div { class: "min-h-screen flex items-center justify-center bg-secondary-50 px-4",
            div { class: "text-center",
                h1 { class: "text-6xl font-bold text-secondary-300", "404" }
                p { class: "mt-4 text-xl text-secondary-600", "Pagina nao encontrada" }
                p { class: "mt-2 text-secondary-500",
                    "A pagina \"/{route_path}\" nao existe."
                }
                Link {
                    to: Route::Dashboard {},
                    class: "btn-primary mt-6 inline-block",
                    "Voltar ao inicio"
                }
            }
        }
    }
}
