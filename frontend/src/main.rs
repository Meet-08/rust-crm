use components::shell::Shell;
use dioxus::prelude::*;
use pages::activities::Activities;
use pages::customers::{CustomerDetail, Customers};
use pages::dashboard::Dashboard;
use pages::deals::Deals;
use pages::leads::Leads;
use pages::login::Login;
use pages::reports::{ReportDetail, Reports};
use pages::settings::Settings;
use pages::users::Users;

mod api;
mod components;
mod models;
mod pages;

const MAIN_CSS: Asset = asset!("/assets/main.css");

#[derive(Routable, Clone, PartialEq)]
pub enum Route {
    #[route("/login")]
    Login {},

    #[layout(Shell)]
    #[route("/")]
    Dashboard {},

    #[route("/leads")]
    Leads {},

    #[route("/customers")]
    Customers {},

    #[route("/customers/:id")]
    CustomerDetail { id: i64 },

    #[route("/deals")]
    Deals {},

    #[route("/activities")]
    Activities {},

    #[route("/reports")]
    Reports {},

    #[route("/reports/:id")]
    ReportDetail { id: i64 },

    #[route("/users")]
    Users {},

    #[route("/settings")]
    Settings {},
    #[end_layout]
    #[route("/:..segments")]
    NotFound { segments: Vec<String> },
}

fn main() {
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    rsx! {
        document::Stylesheet { href: MAIN_CSS }
        Router::<Route> {}
    }
}

#[component]
fn NotFound(segments: Vec<String>) -> Element {
    let path = format!("/{}", segments.join("/"));
    rsx! {
        div { class: "center-page",
            div { class: "card empty-state",
                h1 { "Page not found" }
                p { class: "muted", "No page exists at {path}." }
                Link { class: "btn", to: Route::Dashboard {}, "Back to dashboard" }
            }
        }
    }
}
