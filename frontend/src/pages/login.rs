use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    Route,
    api::{self, SESSION, Session, User, save_session},
};

#[derive(Serialize)]
struct LoginInput {
    email: String,
    password: String,
}

#[derive(Deserialize)]
struct LoginResponse {
    token: String,
    user: User,
}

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
                password: password().trim().to_string(),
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
        div {
            class: "center-page",
            form {
                class: "card login-card", onsubmit: submit,
                h1 { "Sign in to Rust CRM" }
                p { class:"muted",  "Enter your email and password to login."}

                if let Some(e) = error() {
                    p { class: "error", "{e}" }
                }

                label { "Email" input { r#type: "email", required: true, placeholder:"Enter your email...", value: email, oninput: move |e| email.set(e.value()) } }
                label { "Password" input { r#type: "password", required: true, placeholder:"Enter your password...", value: password, oninput: move |e| password.set(e.value()) } }

                button {
                    class: "btn", r#type: "submit", disabled: busy(),
                    if busy() {
                        "Signing in..."
                    } else {
                        "Sign in"
                    }
                 }
             }
         }
    }
}
