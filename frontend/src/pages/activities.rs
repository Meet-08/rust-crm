use dioxus::prelude::*;

use crate::{
    api,
    components::{
        icons::{IconCheck, IconPlus},
        ui::{
            ConfirmModal, EmptyState, ErrorBanner, LoadingState, Modal, PageHeader, Pill,
            toast_err, toast_ok,
        },
    },
    models::{
        ACTIVITY_STATUSES, ACTIVITY_TYPES, Activity, ActivityInput, format_datetime, is_overdue,
        parse_datetime_local, to_datetime_local,
    },
};

#[derive(Clone, PartialEq)]
enum ActivityModal {
    Create,
    Edit(Activity),
    View(Activity),
}

#[component]
pub fn Activities() -> Element {
    let mut activities = use_signal(Vec::<Activity>::new);
    let mut loading = use_signal(|| true);
    let mut error = use_signal(|| None::<String>);
    let mut search = use_signal(String::new);
    let mut applied_search = use_signal(String::new);
    let mut status_filter = use_signal(String::new);
    let mut type_filter = use_signal(String::new);
    let mut reload_tick = use_signal(|| 0u32);

    let mut modal = use_signal(|| None::<ActivityModal>);
    let mut delete_target = use_signal(|| None::<Activity>);
    let mut completing_id = use_signal(|| None::<i64>);
    let mut delete_busy = use_signal(|| false);

    use_effect(move || {
        let q = applied_search();
        let st = status_filter();
        let tp = type_filter();
        let _tick = reload_tick();
        loading.set(true);
        error.set(None);

        spawn(async move {
            let mut params: Vec<(&str, &str)> = Vec::new();
            let q_trim = q.trim();
            if !q_trim.is_empty() {
                params.push(("q", q_trim));
            }
            if !st.is_empty() {
                params.push(("status", &st));
            }
            if !tp.is_empty() {
                params.push(("activity_type", &tp));
            }
            let res = if params.is_empty() {
                api::get::<Vec<Activity>>("/api/activities").await
            } else {
                api::get_with::<Vec<Activity>>("/api/activities", &params).await
            };
            match res {
                Ok(items) => {
                    activities.set(items);
                    loading.set(false);
                }
                Err(e) => {
                    error.set(Some(e.message));
                    loading.set(false);
                }
            }
        });
    });

    let complete_activity = use_callback(move |id: i64| {
        completing_id.set(Some(id));
        spawn(async move {
            match api::put_empty::<Activity>(&format!("/api/activities/{id}/complete")).await {
                Ok(updated) => {
                    toast_ok(format!("Completed \"{}\"", updated.title));
                    reload_tick.set(reload_tick() + 1);
                }
                Err(e) => toast_err(e.message),
            }
            completing_id.set(None);
        });
    });

    let open_view = move |id: i64| {
        spawn(async move {
            match api::get::<Activity>(&format!("/api/activities/{id}")).await {
                Ok(act) => modal.set(Some(ActivityModal::View(act))),
                Err(e) => toast_err(e.message),
            }
        });
    };

    let confirm_delete = move |_| {
        let Some(target) = delete_target() else {
            return;
        };
        delete_busy.set(true);
        spawn(async move {
            match api::delete(&format!("/api/activities/{}", target.id)).await {
                Ok(_) => {
                    toast_ok(format!("Deleted \"{}\"", target.title));
                    delete_target.set(None);
                    reload_tick.set(reload_tick() + 1);
                }
                Err(e) => toast_err(e.message),
            }
            delete_busy.set(false);
        });
    };

    let items = activities();
    let total = items.len();
    let pending = items.iter().filter(|a| a.status == "Pending").count();
    let completed = items.iter().filter(|a| a.status == "Completed").count();
    let overdue_count = items.iter().filter(|a| is_overdue(a)).count();

    rsx! {
        PageHeader {
            title: "Activities",
            subtitle: "Schedule calls, meetings, emails, and tasks with due dates and notes.",
            button {
                class: "btn",
                r#type: "button",
                onclick: move |_| modal.set(Some(ActivityModal::Create)),
                IconPlus {}
                span { "Log activity" }
            }
        }

        div { class: "card toolbar",
            form {
                class: "toolbar-group",
                onsubmit: move |e| {
                    e.prevent_default();
                    applied_search.set(search());
                },
                input {
                    class: "input search-input",
                    r#type: "search",
                    placeholder: "Search title or related account...",
                    value: search,
                    oninput: move |e| {
                        let val = e.value();
                        search.set(val.clone());
                        if val.is_empty() && !applied_search().is_empty() {
                            applied_search.set(String::new());
                        }
                    },
                }
                button { class: "btn btn-secondary btn-sm", r#type: "submit", "Search" }
                select {
                    class: "select filter-select",
                    aria_label: "Filter by status",
                    value: status_filter,
                    onchange: move |e| status_filter.set(e.value()),
                    option { value: "", selected: status_filter().is_empty(), "All statuses" }
                    for s in ACTIVITY_STATUSES {
                        option {
                            key: "{s}",
                            value: "{s}",
                            selected: *s == status_filter(),
                            "{s}"
                        }
                    }
                }
                select {
                    class: "select filter-select",
                    aria_label: "Filter by type",
                    value: type_filter,
                    onchange: move |e| type_filter.set(e.value()),
                    option { value: "", selected: type_filter().is_empty(), "All types" }
                    for t in ACTIVITY_TYPES {
                        option {
                            key: "{t}",
                            value: "{t}",
                            selected: *t == type_filter(),
                            "{t}"
                        }
                    }
                }
            }
            div { class: "stat-strip", style: "margin: 0;",
                span { strong { "{total}" } " total" }
                span { strong { "{pending}" } " pending" }
                span { strong { "{completed}" } " completed" }
                if overdue_count > 0 {
                    span { class: "overdue-text", "{overdue_count} overdue" }
                }
            }
        }

        if let Some(msg) = error() {
            ErrorBanner {
                message: msg,
                on_retry: move |_| reload_tick.set(reload_tick() + 1),
            }
        }

        div { class: "card",
            if loading() && items.is_empty() {
                LoadingState { label: "Loading activities..." }
            } else if items.is_empty() {
                EmptyState {
                    title: "No activities found",
                    description: "Try resetting filters or log a new call, meeting, email, or task.",
                    button {
                        class: "btn btn-secondary",
                        r#type: "button",
                        onclick: move |_| {
                            search.set(String::new());
                            applied_search.set(String::new());
                            status_filter.set(String::new());
                            type_filter.set(String::new());
                        },
                        "Reset filters"
                    }
                    button {
                        class: "btn",
                        r#type: "button",
                        onclick: move |_| modal.set(Some(ActivityModal::Create)),
                        IconPlus {}
                        span { "Log activity" }
                    }
                }
            } else {
                div { class: "table-wrap",
                    table { class: "data-table",
                        thead {
                            tr {
                                th { "Activity" }
                                th { "Type" }
                                th { "Related to" }
                                th { "Due" }
                                th { "Status" }
                                th { "Created by" }
                                th { style: "text-align: end;", "Actions" }
                            }
                        }
                        tbody {
                            for act in items {
                                {
                                    let overdue = is_overdue(&act);
                                    let act_type = act.activity_type.clone().unwrap_or_else(|| "Task".to_string());
                                    let creator = act.created_by_name.clone().unwrap_or_else(|| "—".to_string());
                                    let view_id = act.id;
                                    let complete_id = act.id;
                                    let is_completing = completing_id() == Some(complete_id);
                                    let for_edit = act.clone();
                                    let for_delete = act.clone();
                                    rsx! {
                                        tr { key: "{act.id}",
                                            td {
                                                span { class: "cell-primary",
                                                    a {
                                                        href: "#",
                                                        onclick: move |e| {
                                                            e.prevent_default();
                                                            open_view(view_id);
                                                        },
                                                        "{act.title}"
                                                    }
                                                }
                                                if !act.notes.is_empty() {
                                                    span { class: "cell-secondary text-truncate", "{act.notes}" }
                                                }
                                            }
                                            td { Pill { label: act_type } }
                                            td { if act.related_to.is_empty() { "—" } else { "{act.related_to}" } }
                                            td {
                                                match &act.due_at {
                                                    Some(due) => rsx! {
                                                        span { class: if overdue { "overdue-text" } else { "" },
                                                            "{format_datetime(due)}"
                                                        }
                                                    },
                                                    None => rsx! { span { class: "cell-secondary", "No due date" } },
                                                }
                                            }
                                            td {
                                                if overdue {
                                                    Pill { label: "Overdue", tone: "overdue" }
                                                } else {
                                                    Pill { label: act.status.clone() }
                                                }
                                            }
                                            td { "{creator}" }
                                            td {
                                                div { class: "cell-actions",
                                                    if act.status != "Completed" {
                                                        button {
                                                            class: "btn btn-success btn-sm",
                                                            r#type: "button",
                                                            disabled: is_completing,
                                                            onclick: move |_| complete_activity.call(complete_id),
                                                            if is_completing {
                                                                span { "..." }
                                                            } else {
                                                                IconCheck {}
                                                                span { "Complete" }
                                                            }
                                                        }
                                                    }
                                                    button {
                                                        class: "btn btn-secondary btn-sm",
                                                        r#type: "button",
                                                        onclick: move |_| modal.set(Some(ActivityModal::Edit(for_edit.clone()))),
                                                        "Edit"
                                                    }
                                                    button {
                                                        class: "btn btn-ghost-danger btn-sm",
                                                        r#type: "button",
                                                        onclick: move |_| delete_target.set(Some(for_delete.clone())),
                                                        "Delete"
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

        match modal() {
            Some(ActivityModal::Create) => rsx! {
                ActivityFormModal {
                    existing: None,
                    on_close: move |_| modal.set(None),
                    on_saved: move |_| {
                        modal.set(None);
                        reload_tick.set(reload_tick() + 1);
                    },
                }
            },
            Some(ActivityModal::Edit(act)) => rsx! {
                ActivityFormModal {
                    existing: Some(act),
                    on_close: move |_| modal.set(None),
                    on_saved: move |_| {
                        modal.set(None);
                        reload_tick.set(reload_tick() + 1);
                    },
                }
            },
            Some(ActivityModal::View(act)) => {
                let for_edit = act.clone();
                let act_type = act.activity_type.clone().unwrap_or_else(|| "Task".to_string());
                let act_id = act.id;
                rsx! {
                    Modal { title: act.title.clone(), on_close: move |_| modal.set(None),
                        dl { class: "dl-list",
                            div { class: "dl-row", dt { "Type" } dd { Pill { label: act_type } } }
                            div { class: "dl-row", dt { "Status" } dd { Pill { label: act.status.clone() } } }
                            div { class: "dl-row", dt { "Related to" } dd { if act.related_to.is_empty() { "—" } else { "{act.related_to}" } } }
                            div { class: "dl-row", dt { "Due" }
                                dd {
                                    match &act.due_at {
                                        Some(d) => format_datetime(d),
                                        None => "No due date".to_string(),
                                    }
                                }
                            }
                            div { class: "dl-row", dt { "Created by" }
                                dd { "{act.created_by_name.clone().unwrap_or_else(|| \"—\".to_string())} · {format_datetime(&act.created_at)}" }
                            }
                            div { class: "dl-row", dt { "Notes" }
                                dd {
                                    div { class: "notes-box",
                                        if act.notes.is_empty() { "No notes recorded." } else { "{act.notes}" }
                                    }
                                }
                            }
                        }
                        div { class: "modal-footer",
                            button { class: "btn btn-secondary", r#type: "button", onclick: move |_| modal.set(None), "Close" }
                            button { class: "btn btn-secondary", r#type: "button", onclick: move |_| modal.set(Some(ActivityModal::Edit(for_edit.clone()))), "Edit" }
                            if act.status != "Completed" {
                                button {
                                    class: "btn btn-success",
                                    r#type: "button",
                                    onclick: move |_| {
                                        modal.set(None);
                                        complete_activity.call(act_id);
                                    },
                                    "Mark completed"
                                }
                            }
                        }
                    }
                }
            },
            None => rsx! {},
        }

        if let Some(target) = delete_target() {
            ConfirmModal {
                title: "Delete activity",
                message: format!("Permanently delete activity \"{}\"? This cannot be undone.", target.title),
                confirm_label: "Delete activity",
                danger: true,
                busy: delete_busy(),
                on_confirm: confirm_delete,
                on_cancel: move |_| delete_target.set(None),
            }
        }
    }
}

#[component]
fn ActivityFormModal(
    existing: Option<Activity>,
    on_close: EventHandler<()>,
    on_saved: EventHandler<()>,
) -> Element {
    let is_edit = existing.is_some();
    let edit_id = existing.as_ref().map(|a| a.id);

    let mut title = use_signal(|| existing.as_ref().map(|a| a.title.clone()).unwrap_or_default());
    let mut related_to = use_signal(|| existing.as_ref().map(|a| a.related_to.clone()).unwrap_or_default());
    let mut activity_type = use_signal(|| {
        existing
            .as_ref()
            .and_then(|a| a.activity_type.clone())
            .unwrap_or_else(|| "Call".to_string())
    });
    let mut due_at = use_signal(|| {
        existing
            .as_ref()
            .map(|a| to_datetime_local(&a.due_at))
            .unwrap_or_default()
    });
    let mut status = use_signal(|| {
        existing
            .as_ref()
            .map(|a| a.status.clone())
            .unwrap_or_else(|| "Pending".to_string())
    });
    let mut notes = use_signal(|| existing.as_ref().map(|a| a.notes.clone()).unwrap_or_default());
    let mut form_error = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);

    let submit = move |e: FormEvent| {
        e.prevent_default();
        if busy() {
            return;
        }
        if title().trim().is_empty() {
            form_error.set(Some("Title is required".to_string()));
            return;
        }
        let parsed_due = match parse_datetime_local(&due_at()) {
            Ok(dt) => dt,
            Err(msg) => {
                form_error.set(Some(msg));
                return;
            }
        };

        busy.set(true);
        form_error.set(None);

        let payload = ActivityInput {
            title: title().trim().to_string(),
            related_to: related_to().trim().to_string(),
            activity_type: activity_type(),
            due_at: parsed_due,
            status: status(),
            notes: notes().trim().to_string(),
        };

        spawn(async move {
            let res = match edit_id {
                Some(id) => {
                    api::put::<ActivityInput, Activity>(&format!("/api/activities/{id}"), &payload)
                        .await
                }
                None => api::post::<ActivityInput, Activity>("/api/activities", &payload).await,
            };
            match res {
                Ok(saved) => {
                    toast_ok(if is_edit {
                        format!("Updated \"{}\"", saved.title)
                    } else {
                        format!("Logged \"{}\"", saved.title)
                    });
                    on_saved.call(());
                }
                Err(err) => {
                    form_error.set(Some(err.message));
                    busy.set(false);
                }
            }
        });
    };

    rsx! {
        Modal {
            title: if is_edit { "Edit activity" } else { "Log activity" },
            wide: true,
            on_close,
            form { onsubmit: submit,
                if let Some(msg) = form_error() {
                    div { class: "error", role: "alert", "{msg}" }
                }

                div { class: "form-grid",
                    label { class: "field span-2", "Title *"
                        input {
                            class: "input",
                            r#type: "text",
                            required: true,
                            placeholder: "Follow-up call on proposal",
                            value: title,
                            oninput: move |e| title.set(e.value()),
                        }
                    }
                    label { class: "field", "Related to"
                        input {
                            class: "input",
                            r#type: "text",
                            placeholder: "Acme Cloud Corp",
                            value: related_to,
                            oninput: move |e| related_to.set(e.value()),
                        }
                    }
                    label { class: "field", "Type"
                        select {
                            class: "select",
                            value: activity_type,
                            onchange: move |e| activity_type.set(e.value()),
                            for item in ACTIVITY_TYPES {
                                option {
                                    key: "{item}",
                                    value: "{item}",
                                    selected: *item == activity_type(),
                                    "{item}"
                                }
                            }
                        }
                    }
                    label { class: "field", "Due date & time"
                        input {
                            class: "input",
                            r#type: "datetime-local",
                            value: due_at,
                            oninput: move |e| due_at.set(e.value()),
                        }
                    }
                    label { class: "field", "Status"
                        select {
                            class: "select",
                            value: status,
                            onchange: move |e| status.set(e.value()),
                            for item in ACTIVITY_STATUSES {
                                option {
                                    key: "{item}",
                                    value: "{item}",
                                    selected: *item == status(),
                                    "{item}"
                                }
                            }
                        }
                    }
                    label { class: "field span-2", "Notes"
                        textarea {
                            class: "textarea",
                            placeholder: "Key talking points, next steps, or outcomes...",
                            value: notes,
                            oninput: move |e| notes.set(e.value()),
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
                        if busy() {
                            "Saving..."
                        } else if is_edit {
                            "Save changes"
                        } else {
                            "Save activity"
                        }
                    }
                }
            }
        }
    }
}
