use dioxus::prelude::*;

use crate::{
    api::{self, SESSION, update_session_user},
    components::ui::{PageHeader, Pill, toast_err, toast_ok},
    models::{
        ChangePasswordInput, HealthResponse, UpdateMeInput, User, format_date_utc, user_initials,
    },
};

#[component]
pub fn Settings() -> Element {
    let session_user = SESSION.read().as_ref().map(|s| s.user.clone());

    let mut profile = use_signal(move || session_user.clone());
    let mut name_input = use_signal(|| {
        SESSION
            .peek()
            .as_ref()
            .map(|s| s.user.name.clone())
            .unwrap_or_default()
    });
    let mut profile_busy = use_signal(|| false);
    let mut profile_error = use_signal(|| None::<String>);
    let mut profile_success = use_signal(|| None::<String>);

    let mut current_password = use_signal(String::new);
    let mut new_password = use_signal(String::new);
    let mut confirm_password = use_signal(String::new);
    let mut pw_busy = use_signal(|| false);
    let mut pw_error = use_signal(|| None::<String>);
    let mut pw_success = use_signal(|| None::<String>);

    let mut health = use_signal(|| None::<Result<String, String>>);
    let mut health_busy = use_signal(|| false);

    use_effect(move || {
        spawn(async move {
            if let Ok(me) = api::get::<User>("/api/auth/me").await {
                name_input.set(me.name.clone());
                profile.set(Some(me.clone()));
                update_session_user(me);
            }
        });
    });

    let check_health = use_callback(move |_: ()| {
        health_busy.set(true);
        spawn(async move {
            match api::get::<HealthResponse>("/api/health").await {
                Ok(h) => health.set(Some(Ok(h.status))),
                Err(e) => health.set(Some(Err(e.message))),
            }
            health_busy.set(false);
        });
    });

    use_effect(move || {
        check_health.call(());
    });

    let save_profile = move |e: FormEvent| {
        e.prevent_default();
        if profile_busy() {
            return;
        }
        if name_input().trim().is_empty() {
            profile_error.set(Some("Name is required".to_string()));
            return;
        }

        profile_busy.set(true);
        profile_error.set(None);
        profile_success.set(None);

        let payload = UpdateMeInput {
            name: name_input().trim().to_string(),
        };

        spawn(async move {
            match api::put::<UpdateMeInput, User>("/api/auth/me", &payload).await {
                Ok(updated) => {
                    name_input.set(updated.name.clone());
                    profile.set(Some(updated.clone()));
                    update_session_user(updated);
                    profile_success.set(Some("Profile updated successfully.".to_string()));
                    toast_ok("Profile updated");
                }
                Err(err) => {
                    profile_error.set(Some(err.message.clone()));
                    toast_err(err.message);
                }
            }
            profile_busy.set(false);
        });
    };

    let save_password = move |e: FormEvent| {
        e.prevent_default();
        if pw_busy() {
            return;
        }
        pw_error.set(None);
        pw_success.set(None);

        if new_password().len() < 8 {
            pw_error.set(Some("New password must be at least 8 characters long.".to_string()));
            return;
        }
        if new_password() != confirm_password() {
            pw_error.set(Some("New passwords do not match.".to_string()));
            return;
        }

        pw_busy.set(true);

        let payload = ChangePasswordInput {
            current_password: current_password(),
            new_password: new_password(),
        };

        spawn(async move {
            match api::put_no_content("/api/auth/password", &payload).await {
                Ok(_) => {
                    current_password.set(String::new());
                    new_password.set(String::new());
                    confirm_password.set(String::new());
                    pw_success.set(Some("Password changed successfully.".to_string()));
                    toast_ok("Password updated");
                }
                Err(err) => {
                    pw_error.set(Some(err.message));
                }
            }
            pw_busy.set(false);
        });
    };

    rsx! {
        PageHeader {
            title: "Settings",
            subtitle: "Update your profile details, change your password, and verify API health.",
        }

        div { class: "settings-grid",
            section { class: "card",
                div { class: "card-header", h2 { "Profile" } }
                div { class: "card-body",
                    if let Some(u) = profile() {
                        div { class: "profile-banner",
                            div { class: "avatar avatar-lg", aria_hidden: "true", "{user_initials(&u.name)}" }
                            div {
                                h3 { "{u.name}" }
                                p { "{u.email}" }
                                div { style: "margin-block-start: 6px; display: flex; gap: 8px; align-items: center;",
                                    Pill { label: u.role.clone() }
                                    span { class: "field-hint", "Joined {format_date_utc(&u.created_at)}" }
                                }
                            }
                        }
                    }

                    form { class: "form-stack", onsubmit: save_profile,
                        if let Some(msg) = profile_error() {
                            div { class: "error", role: "alert", "{msg}" }
                        }
                        if let Some(msg) = profile_success() {
                            div { class: "success-banner", role: "status", "{msg}" }
                        }

                        label { class: "field", "Display name"
                            input {
                                class: "input",
                                r#type: "text",
                                required: true,
                                value: name_input,
                                oninput: move |e| name_input.set(e.value()),
                            }
                        }
                        label { class: "field", "Email address"
                            input {
                                class: "input",
                                r#type: "email",
                                readonly: true,
                                value: profile().map(|u| u.email).unwrap_or_default(),
                            }
                        }

                        div {
                            button { class: "btn", r#type: "submit", disabled: profile_busy(),
                                if profile_busy() { "Saving..." } else { "Save profile" }
                            }
                        }
                    }
                }
            }

            section { class: "card",
                div { class: "card-header", h2 { "Change password" } }
                div { class: "card-body",
                    form { class: "form-stack", onsubmit: save_password,
                        if let Some(msg) = pw_error() {
                            div { class: "error", role: "alert", "{msg}" }
                        }
                        if let Some(msg) = pw_success() {
                            div { class: "success-banner", role: "status", "{msg}" }
                        }

                        label { class: "field", "Current password"
                            input {
                                class: "input",
                                r#type: "password",
                                autocomplete: "current-password",
                                required: true,
                                value: current_password,
                                oninput: move |e| current_password.set(e.value()),
                            }
                        }
                        label { class: "field", "New password"
                            input {
                                class: "input",
                                r#type: "password",
                                autocomplete: "new-password",
                                required: true,
                                minlength: "8",
                                placeholder: "At least 8 characters",
                                value: new_password,
                                oninput: move |e| new_password.set(e.value()),
                            }
                        }
                        label { class: "field", "Confirm new password"
                            input {
                                class: "input",
                                r#type: "password",
                                autocomplete: "new-password",
                                required: true,
                                minlength: "8",
                                value: confirm_password,
                                oninput: move |e| confirm_password.set(e.value()),
                            }
                        }

                        div {
                            button { class: "btn", r#type: "submit", disabled: pw_busy(),
                                if pw_busy() { "Updating..." } else { "Update password" }
                            }
                        }
                    }
                }
            }

            section { class: "card",
                div { class: "card-header",
                    h2 { "System status" }
                    button {
                        class: "btn btn-secondary btn-sm",
                        r#type: "button",
                        disabled: health_busy(),
                        onclick: move |_| check_health.call(()),
                        if health_busy() { "Checking..." } else { "Check now" }
                    }
                }
                div { class: "card-body",
                    match health() {
                        Some(Ok(status)) => rsx! {
                            div { style: "display: flex; align-items: center; gap: 10px;",
                                Pill { label: status.to_uppercase(), tone: "ok" }
                                span { "Backend API and PostgreSQL database are healthy." }
                            }
                        },
                        Some(Err(err)) => rsx! {
                            div { class: "error", role: "alert", "API unreachable: {err}" }
                        },
                        None => rsx! {
                            p { class: "muted", style: "margin: 0;", "Checking backend health..." }
                        },
                    }
                }
            }
        }
    }
}
