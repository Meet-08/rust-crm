use dioxus::prelude::*;

use crate::{
    api::{self, SESSION},
    components::{
        icons::IconPlus,
        ui::{
            ConfirmModal, EmptyState, ErrorBanner, LoadingState, Modal, PageHeader, Pill,
            toast_err, toast_ok,
        },
    },
    models::{NewUserInput, USER_ROLES, User, format_date_utc, user_initials},
};

#[component]
pub fn Users() -> Element {
    let mut users = use_signal(Vec::<User>::new);
    let mut loading = use_signal(|| true);
    let mut error = use_signal(|| None::<String>);
    let mut reload_tick = use_signal(|| 0u32);
    let mut create_open = use_signal(|| false);
    let mut delete_target = use_signal(|| None::<User>);
    let mut delete_busy = use_signal(|| false);

    let current_user = SESSION.read().as_ref().map(|s| s.user.clone());
    let is_admin = current_user
        .as_ref()
        .map(|u| u.role == "admin")
        .unwrap_or(false);
    let current_id = current_user.as_ref().map(|u| u.id);

    use_effect(move || {
        let _tick = reload_tick();
        loading.set(true);
        error.set(None);
        spawn(async move {
            match api::get::<Vec<User>>("/api/users").await {
                Ok(list) => {
                    users.set(list);
                    loading.set(false);
                }
                Err(e) => {
                    error.set(Some(e.message));
                    loading.set(false);
                }
            }
        });
    });

    let confirm_delete = move |_| {
        let Some(target) = delete_target() else {
            return;
        };
        delete_busy.set(true);
        spawn(async move {
            match api::delete(&format!("/api/users/{}", target.id)).await {
                Ok(_) => {
                    toast_ok(format!("Removed user \"{}\"", target.name));
                    delete_target.set(None);
                    reload_tick.set(reload_tick() + 1);
                }
                Err(e) => toast_err(e.message),
            }
            delete_busy.set(false);
        });
    };

    let items = users();
    let admin_count = items.iter().filter(|u| u.role == "admin").count();

    rsx! {
        PageHeader {
            title: "Teams & Users",
            subtitle: "View workspace members and manage team access.",
            if is_admin {
                button {
                    class: "btn",
                    r#type: "button",
                    onclick: move |_| create_open.set(true),
                    IconPlus {}
                    span { "Add member" }
                }
            }
        }

        if !is_admin {
            div { class: "info-banner",
                "You are signed in as a member. Only administrators can add or remove team accounts."
            }
        }

        if let Some(msg) = error() {
            ErrorBanner {
                message: msg,
                on_retry: move |_| reload_tick.set(reload_tick() + 1),
            }
        }

        div { class: "card",
            div { class: "card-header",
                h2 { "Team directory" }
                div { class: "stat-strip", style: "margin: 0;",
                    span { strong { "{items.len()}" } " members" }
                    span { strong { "{admin_count}" } " admins" }
                }
            }
            if loading() && items.is_empty() {
                LoadingState { label: "Loading team members..." }
            } else if items.is_empty() {
                EmptyState {
                    title: "No users found",
                    description: "Add team members to collaborate in Rust CRM.",
                }
            } else {
                div { class: "table-wrap",
                    table { class: "data-table",
                        thead {
                            tr {
                                th { "Member" }
                                th { "Email" }
                                th { "Role" }
                                th { "Joined" }
                                if is_admin {
                                    th { style: "text-align: end;", "Actions" }
                                }
                            }
                        }
                        tbody {
                            for user in items {
                                {
                                    let is_self = current_id == Some(user.id);
                                    let initials = user_initials(&user.name);
                                    let for_delete = user.clone();
                                    rsx! {
                                        tr { key: "{user.id}",
                                            td {
                                                div { class: "cell-user",
                                                    div { class: "avatar avatar-sm", aria_hidden: "true", "{initials}" }
                                                    div {
                                                        span { class: "cell-primary",
                                                            "{user.name}"
                                                            if is_self {
                                                                span { class: "cell-secondary", style: "display: inline; margin-inline-start: 6px;", "(You)" }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                            td { "{user.email}" }
                                            td { Pill { label: user.role.clone() } }
                                            td { "{format_date_utc(&user.created_at)}" }
                                            if is_admin {
                                                td {
                                                    div { class: "cell-actions",
                                                        if is_self {
                                                            span { class: "cell-secondary", "Current user" }
                                                        } else {
                                                            button {
                                                                class: "btn btn-ghost-danger btn-sm",
                                                                r#type: "button",
                                                                onclick: move |_| delete_target.set(Some(for_delete.clone())),
                                                                "Remove"
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        if create_open() {
            AddUserModal {
                on_close: move |_| create_open.set(false),
                on_created: move |_| {
                    create_open.set(false);
                    reload_tick.set(reload_tick() + 1);
                },
            }
        }

        if let Some(target) = delete_target() {
            ConfirmModal {
                title: "Remove team member",
                message: format!("Remove \"{}\" ({}) from Rust CRM? Their previously created records will be kept.", target.name, target.email),
                confirm_label: "Remove member",
                danger: true,
                busy: delete_busy(),
                on_confirm: confirm_delete,
                on_cancel: move |_| delete_target.set(None),
            }
        }
    }
}

#[component]
fn AddUserModal(
    on_close: EventHandler<()>,
    on_created: EventHandler<()>,
) -> Element {
    let mut name = use_signal(String::new);
    let mut email = use_signal(String::new);
    let mut password = use_signal(String::new);
    let mut role = use_signal(|| "member".to_string());
    let mut form_error = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);

    let submit = move |e: FormEvent| {
        e.prevent_default();
        if busy() {
            return;
        }
        if name().trim().is_empty() {
            form_error.set(Some("Name is required".to_string()));
            return;
        }
        if password().len() < 8 {
            form_error.set(Some("Password must be at least 8 characters".to_string()));
            return;
        }

        busy.set(true);
        form_error.set(None);

        let payload = NewUserInput {
            name: name().trim().to_string(),
            email: email().trim().to_lowercase(),
            password: password(),
            role: role(),
        };

        spawn(async move {
            match api::post::<NewUserInput, User>("/api/users", &payload).await {
                Ok(created) => {
                    toast_ok(format!("Added team member \"{}\"", created.name));
                    on_created.call(());
                }
                Err(err) => {
                    form_error.set(Some(err.message));
                    busy.set(false);
                }
            }
        });
    };

    rsx! {
        Modal { title: "Add team member", on_close,
            form { onsubmit: submit,
                if let Some(msg) = form_error() {
                    div { class: "error", role: "alert", "{msg}" }
                }

                div { class: "form-stack",
                    label { class: "field", "Full name *"
                        input {
                            class: "input",
                            r#type: "text",
                            required: true,
                            placeholder: "Alex Rivera",
                            value: name,
                            oninput: move |e| name.set(e.value()),
                        }
                    }
                    label { class: "field", "Email *"
                        input {
                            class: "input",
                            r#type: "email",
                            required: true,
                            placeholder: "alex@company.com",
                            value: email,
                            oninput: move |e| email.set(e.value()),
                        }
                    }
                    div { class: "form-grid",
                        label { class: "field", "Temporary password *"
                            input {
                                class: "input",
                                r#type: "password",
                                required: true,
                                minlength: "8",
                                placeholder: "Min 8 characters",
                                value: password,
                                oninput: move |e| password.set(e.value()),
                            }
                        }
                        label { class: "field", "Role"
                            select {
                                class: "select",
                                value: role,
                                onchange: move |e| role.set(e.value()),
                                for item in USER_ROLES {
                                    option {
                                        key: "{item}",
                                        value: "{item}",
                                        selected: *item == role(),
                                        "{item}"
                                    }
                                }
                            }
                        }
                    }
                }

                div { class: "modal-footer",
                    button {
                        class: "btn btn-secondary",
                        r#type: "button",
                        disabled: busy(),
                        onclick: move |_| on_close.call(()),
                        "Cancel"
                    }
                    button {
                        class: "btn",
                        r#type: "submit",
                        disabled: busy(),
                        if busy() { "Adding..." } else { "Add member" }
                    }
                }
            }
        }
    }
}
