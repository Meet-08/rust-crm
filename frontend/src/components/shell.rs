use dioxus::prelude::*;

use crate::{
    Route,
    api::{self, SESSION, clear_session, update_session_user},
    components::{
        icons::{
            IconActivities, IconBoard, IconCustomers, IconDashboard, IconLeads, IconLogOut,
            IconMenu, IconReports, IconSettings, IconUsers, IconX,
        },
        ui::ToastHost,
    },
    models::{User, user_initials},
};

pub const BRAND: &str = "Rust CRM";

#[component]
pub fn Shell() -> Element {
    let nav = navigator();
    let mut mobile_nav_open = use_signal(|| false);

    use_effect(move || {
        if SESSION.read().is_none() {
            nav.replace(Route::Login {});
        }
    });

    // Silently refresh current user once when shell mounts so role/name stay accurate
    use_effect(move || {
        if SESSION.peek().is_some() {
            spawn(async move {
                if let Ok(me) = api::get::<User>("/api/auth/me").await {
                    update_session_user(me);
                }
            });
        }
    });

    let Some(session) = SESSION.read().clone() else {
        return rsx! {};
    };

    let initials = user_initials(&session.user.name);
    let name = session.user.name;
    let role = session.user.role;

    let logout = move |_| {
        clear_session();
        nav.replace(Route::Login {});
    };

    let close_nav = move |_| mobile_nav_open.set(false);

    rsx! {
        div { class: "app",
            aside {
                class: if mobile_nav_open() { "sidebar sidebar-open" } else { "sidebar" },

                div { class: "sidebar-top",
                    Link { class: "brand", to: Route::Dashboard {}, onclick: close_nav,
                        span { class: "brand-mark", aria_hidden: "true", "RC" }
                        span { "{BRAND}" }
                    }
                    button {
                        class: "icon-btn mobile-only",
                        r#type: "button",
                        aria_label: "Close navigation",
                        onclick: close_nav,
                        IconX { size: 18 }
                    }
                }

                nav { aria_label: "Main navigation", class: "sidebar-nav",
                    p { class: "nav-heading", "SALES MANAGEMENT" }
                    Link { class: "nav-link", active_class: "active", to: Route::Dashboard {}, onclick: close_nav,
                        IconDashboard {}
                        span { "Dashboard" }
                    }
                    Link { class: "nav-link", active_class: "active", to: Route::Leads {}, onclick: close_nav,
                        IconLeads {}
                        span { "Leads" }
                    }
                    Link { class: "nav-link", active_class: "active", to: Route::Customers {}, onclick: close_nav,
                        IconCustomers {}
                        span { "Customers" }
                    }
                    Link { class: "nav-link", active_class: "active", to: Route::Deals {}, onclick: close_nav,
                        IconBoard { size: 17 }
                        span { "Sales Pipeline" }
                    }

                    p { class: "nav-heading", "OPERATIONS" }
                    Link { class: "nav-link", active_class: "active", to: Route::Activities {}, onclick: close_nav,
                        IconActivities {}
                        span { "Activities" }
                    }
                    Link { class: "nav-link", active_class: "active", to: Route::Reports {}, onclick: close_nav,
                        IconReports {}
                        span { "Reports" }
                    }

                    p { class: "nav-heading", "ADMINISTRATION" }
                    Link { class: "nav-link", active_class: "active", to: Route::Users {}, onclick: close_nav,
                        IconUsers {}
                        span { "Teams & Users" }
                    }
                    Link { class: "nav-link", active_class: "active", to: Route::Settings {}, onclick: close_nav,
                        IconSettings {}
                        span { "Settings" }
                    }
                }

                button {
                    class: "nav-link logout",
                    r#type: "button",
                    onclick: logout,
                    IconLogOut {}
                    span { "Log out" }
                }
            }

            if mobile_nav_open() {
                div {
                    class: "sidebar-overlay mobile-only",
                    onclick: close_nav,
                }
            }

            div { class: "main",
                header { class: "topbar",
                    button {
                        class: "btn btn-secondary btn-sm mobile-only",
                        r#type: "button",
                        aria_expanded: "{mobile_nav_open()}",
                        aria_label: "Open navigation menu",
                        onclick: move |_| mobile_nav_open.toggle(),
                        IconMenu { size: 16 }
                        span { "Menu" }
                    }
                    Link { class: "user-info", to: Route::Settings {},
                        span { class: "pill pill-{role}", "{role}" }
                        span { class: "user-name", "{name}" }
                        div { class: "avatar", aria_hidden: "true", "{initials}" }
                    }
                }

                main { class: "content",
                    Outlet::<Route> {}
                }
            }
        }
        ToastHost {}
    }
}
