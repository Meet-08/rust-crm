use components::shell::Shell;
use dioxus::prelude::*;
use pages::dashboard::Dashboard;
use pages::leads::Leads;
use pages::login::Login;

mod api;
mod components;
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
    rsx! {
        div { class: "center-page",
            div {
                h1 { "Page not found" }
                Link { to: Route::Dashboard {}, "Back to dashboard" }
            }
        }
    }
}
