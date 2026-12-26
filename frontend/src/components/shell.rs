use dioxus::prelude::*;

use crate::{
    Route,
    api::{SESSION, clear_session},
};

pub const BRAND: &str = "Rust CRM";

#[component]
pub fn Shell() -> Element {
    let nav = navigator();

    use_effect(move || {
        if SESSION.read().is_none() {
            nav.replace(Route::Login {});
        }
    });

    let Some(session) = SESSION.read().clone() else {
        return rsx! {};
    };

    let initial = session
        .user
        .name
        .chars()
        .next()
        .unwrap_or('?')
        .to_string()
        .to_uppercase();

    let name = session.user.name;
    let role = session.user.role;

    let logout = move |_| {
        clear_session();
        nav.replace(Route::Login {});
    };

    rsx! {
        div {
            class: "app",
            aside {
                class: "sidebar",

                div { class: "brand", "{BRAND}" }

                p { class: "nav-heading", "SALES MANAGEMENT" }

                Link { class: "nav-link", active_class: "active", to: Route::Dashboard {}, "Dashboard" }
                Link { class: "nav-link", active_class: "active", to: Route::Leads {}, "Leads" }
                SoonLink { label: "Customers" }
                SoonLink { label: "Sales Pipeline" }
                p { class: "nav-heading", "ADMINISTRATION" }
                SoonLink { label: "Teams & Users" }
                SoonLink { label: "Activities" }
                SoonLink { label: "Reports" }
                SoonLink { label: "Settings" }

                button {
                    class: "nav-link logout",
                    r#type: "button",
                    onclick: logout,
                    "Log out"
                }
            }

            div {
                class: "main",
                header {
                    class: "topbar",
                    div {
                        class: "user-info",
                        span { class: "badge", "{role}" }
                        span { class: "user-name", "{name}" }
                        div { class: "avatar", aria_hidden: "true", "{initial}" }
                    }
                }

                main { class: "content", Outlet::<Route> {} }
            }
        }
    }
}

#[component]
fn SoonLink(#[props(into)] label: String) -> Element {
    rsx! {
        span { class: "nav-link soon", title: "Coming Soon", "{label}" }
    }
}
