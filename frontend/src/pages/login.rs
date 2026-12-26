use dioxus::prelude::*;

use crate::{
    Route,
    api::{self, SESSION, Session, save_session},
    models::{LoginInput, LoginResponse},
};

#[component]
pub fn Login() -> Element {
    let nav = navigator();
    let mut email = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut error = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);

    use_effect(move || {
        if SESSION.read().is_some() {
            nav.replace(Route::Dashboard {});
        }
    });

    let submit = move |evt: FormEvent| {
        evt.prevent_default();
        if busy() {
            return;
        }

        busy.set(true);
        error.set(None);

        spawn(async move {
            let input = LoginInput {
                email: email().trim().to_string(),
                password: password(),
            };

            match api::post::<LoginInput, LoginResponse>("/api/auth/login", &input).await {
                Ok(r) => {
                    save_session(Session {
                        token: r.token,
                        user: r.user,
                    });
                    nav.replace(Route::Dashboard {});
                }
                Err(e) => {
                    error.set(Some(e.message));
                    busy.set(false);
                }
            }
        });
    };

    rsx! {
        div { class: "center-page",
            form { class: "card login-card", onsubmit: submit,
                div { class: "login-brand",
                    span { class: "brand-mark", aria_hidden: "true", "RC" }
                    span { "Rust CRM" }
                }
                h1 { "Sign in" }
                p { class: "muted", "Enter your email and password to access your workspace." }

                if let Some(e) = error() {
                    div { class: "error", role: "alert", "{e}" }
                }

                label { "Email"
                    input {
                        r#type: "email",
                        autocomplete: "email",
                        required: true,
                        placeholder: "you@company.com",
                        value: email,
                        oninput: move |e| email.set(e.value()),
                    }
                }
                label { "Password"
                    input {
                        r#type: "password",
                        autocomplete: "current-password",
                        required: true,
                        placeholder: "Enter your password",
                        value: password,
                        oninput: move |e| password.set(e.value()),
                    }
                }

                button {
                    class: "btn btn-full",
                    r#type: "submit",
                    disabled: busy(),
                    if busy() { "Signing in..." } else { "Sign in" }
                }
            }
        }
    }
}
