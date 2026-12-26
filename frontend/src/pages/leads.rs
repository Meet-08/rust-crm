use dioxus::prelude::*;

use crate::{
    Route,
    api,
    components::{
        icons::{IconPlus, IconUserPlus},
        ui::{
            ConfirmModal, EmptyState, ErrorBanner, LoadingState, Modal, PageHeader, Pill,
            toast_err, toast_ok,
        },
    },
    models::{
        Customer, LEAD_SOURCES, LEAD_STAGES, LEAD_STATUSES, Lead, LeadInput, format_date_utc,
        format_datetime,
    },
};

#[derive(Clone, PartialEq)]
enum LeadModal {
    Create,
    Edit(Lead),
    View(Lead),
}

#[component]
pub fn Leads() -> Element {
    let nav = navigator();
    let mut leads = use_signal(Vec::<Lead>::new);
    let mut loading = use_signal(|| true);
    let mut error = use_signal(|| None::<String>);
    let mut search = use_signal(String::new);
    let mut applied_search = use_signal(String::new);
    let mut stage_filter = use_signal(String::new);
    let mut status_filter = use_signal(String::new);
    let mut reload_tick = use_signal(|| 0u32);

    let mut modal = use_signal(|| None::<LeadModal>);
    let mut delete_target = use_signal(|| None::<Lead>);
    let mut convert_target = use_signal(|| None::<Lead>);
    let mut action_busy = use_signal(|| false);

    use_effect(move || {
        let q = applied_search();
        let _tick = reload_tick();
        loading.set(true);
        error.set(None);

        spawn(async move {
            let res = if q.trim().is_empty() {
                api::get::<Vec<Lead>>("/api/leads").await
            } else {
                api::get_with::<Vec<Lead>>("/api/leads", &[("q", q.trim())]).await
            };
            match res {
                Ok(items) => {
                    leads.set(items);
                    loading.set(false);
                }
                Err(e) => {
                    error.set(Some(e.message));
                    loading.set(false);
                }
            }
        });
    });

    let open_view = move |id: i64| {
        spawn(async move {
            match api::get::<Lead>(&format!("/api/leads/{id}")).await {
                Ok(lead) => modal.set(Some(LeadModal::View(lead))),
                Err(e) => toast_err(e.message),
            }
        });
    };

    let confirm_delete = move |_| {
        let Some(target) = delete_target() else {
            return;
        };
        action_busy.set(true);
        spawn(async move {
            match api::delete(&format!("/api/leads/{}", target.id)).await {
                Ok(_) => {
                    toast_ok(format!("Deleted lead \"{}\"", target.name));
                    delete_target.set(None);
                    reload_tick.set(reload_tick() + 1);
                }
                Err(e) => toast_err(e.message),
            }
            action_busy.set(false);
        });
    };

    let confirm_convert = move |_| {
        let Some(target) = convert_target() else {
            return;
        };
        action_busy.set(true);
        spawn(async move {
            match api::put_empty::<Customer>(&format!("/api/leads/{}/convert", target.id)).await {
                Ok(customer) => {
                    toast_ok(format!("Converted \"{}\" to a customer", customer.name));
                    convert_target.set(None);
                    nav.push(Route::CustomerDetail { id: customer.id });
                }
                Err(e) => {
                    toast_err(e.message);
                    action_busy.set(false);
                }
            }
        });
    };

    let all_leads = leads();
    let total_count = all_leads.len();
    let active_count = all_leads.iter().filter(|l| l.status == "Active").count();
    let qualified_count = all_leads.iter().filter(|l| l.stage == "Qualified").count();

    let stage_f = stage_filter();
    let status_f = status_filter();
    let filtered: Vec<Lead> = all_leads
        .into_iter()
        .filter(|l| stage_f.is_empty() || l.stage == stage_f)
        .filter(|l| status_f.is_empty() || l.status == status_f)
        .collect();

    rsx! {
        PageHeader {
            title: "Leads",
            subtitle: "Track incoming prospects and convert qualified leads into customers.",
            button {
                class: "btn",
                r#type: "button",
                onclick: move |_| modal.set(Some(LeadModal::Create)),
                IconPlus {}
                span { "New lead" }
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
                    placeholder: "Search name, company, or email...",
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
                    aria_label: "Filter by stage",
                    value: stage_filter,
                    onchange: move |e| stage_filter.set(e.value()),
                    option { value: "", selected: stage_filter().is_empty(), "All stages" }
                    for st in LEAD_STAGES {
                        option {
                            key: "{st}",
                            value: "{st}",
                            selected: *st == stage_filter(),
                            "{st}"
                        }
                    }
                }
                select {
                    class: "select filter-select",
                    aria_label: "Filter by status",
                    value: status_filter,
                    onchange: move |e| status_filter.set(e.value()),
                    option { value: "", selected: status_filter().is_empty(), "All statuses" }
                    for s in LEAD_STATUSES {
                        option {
                            key: "{s}",
                            value: "{s}",
                            selected: *s == status_filter(),
                            "{s}"
                        }
                    }
                }
            }
            div { class: "stat-strip", style: "margin: 0;",
                span { strong { "{total_count}" } " total" }
                span { strong { "{active_count}" } " active" }
                span { strong { "{qualified_count}" } " qualified" }
            }
        }

        if let Some(msg) = error() {
            ErrorBanner {
                message: msg,
                on_retry: move |_| reload_tick.set(reload_tick() + 1),
            }
        }

        div { class: "card",
            if loading() && leads().is_empty() {
                LoadingState { label: "Loading leads..." }
            } else if filtered.is_empty() {
                EmptyState {
                    title: "No leads found",
                    description: "Try clearing your filters or create a new lead to get started.",
                    button {
                        class: "btn btn-secondary",
                        r#type: "button",
                        onclick: move |_| {
                            search.set(String::new());
                            applied_search.set(String::new());
                            stage_filter.set(String::new());
                            status_filter.set(String::new());
                        },
                        "Reset filters"
                    }
                    button {
                        class: "btn",
                        r#type: "button",
                        onclick: move |_| modal.set(Some(LeadModal::Create)),
                        IconPlus {}
                        span { "New lead" }
                    }
                }
            } else {
                div { class: "table-wrap",
                    table { class: "data-table",
                        thead {
                            tr {
                                th { "Lead" }
                                th { "Contact" }
                                th { "Source" }
                                th { "Stage" }
                                th { "Status" }
                                th { "Created" }
                                th { style: "text-align: end;", "Actions" }
                            }
                        }
                        tbody {
                            for lead in filtered {
                                {
                                    let lead_view_id = lead.id;
                                    let lead_for_edit = lead.clone();
                                    let lead_for_convert = lead.clone();
                                    let lead_for_delete = lead.clone();
                                    rsx! {
                                        tr { key: "{lead.id}",
                                            td {
                                                span { class: "cell-primary",
                                                    a {
                                                        href: "#",
                                                        onclick: move |e| {
                                                            e.prevent_default();
                                                            open_view(lead_view_id);
                                                        },
                                                        "{lead.name}"
                                                    }
                                                }
                                                if !lead.company.is_empty() {
                                                    span { class: "cell-secondary", "{lead.company}" }
                                                }
                                            }
                                            td {
                                                if !lead.email.is_empty() {
                                                    span { "{lead.email}" }
                                                } else {
                                                    span { class: "cell-secondary", "No email" }
                                                }
                                                if !lead.phone.is_empty() {
                                                    span { class: "cell-secondary", "{lead.phone}" }
                                                }
                                            }
                                            td { "{lead.source}" }
                                            td { Pill { label: lead.stage.clone() } }
                                            td { Pill { label: lead.status.clone() } }
                                            td { "{format_date_utc(&lead.created_at)}" }
                                            td {
                                                div { class: "cell-actions",
                                                    button {
                                                        class: "btn btn-success btn-sm",
                                                        r#type: "button",
                                                        onclick: move |_| convert_target.set(Some(lead_for_convert.clone())),
                                                        IconUserPlus {}
                                                        span { "Convert" }
                                                    }
                                                    button {
                                                        class: "btn btn-secondary btn-sm",
                                                        r#type: "button",
                                                        onclick: move |_| modal.set(Some(LeadModal::Edit(lead_for_edit.clone()))),
                                                        "Edit"
                                                    }
                                                    button {
                                                        class: "btn btn-ghost-danger btn-sm",
                                                        r#type: "button",
                                                        onclick: move |_| delete_target.set(Some(lead_for_delete.clone())),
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
            Some(LeadModal::Create) => rsx! {
                LeadFormModal {
                    existing: None,
                    on_close: move |_| modal.set(None),
                    on_saved: move |_| {
                        modal.set(None);
                        reload_tick.set(reload_tick() + 1);
                    },
                }
            },
            Some(LeadModal::Edit(lead)) => rsx! {
                LeadFormModal {
                    existing: Some(lead),
                    on_close: move |_| modal.set(None),
                    on_saved: move |_| {
                        modal.set(None);
                        reload_tick.set(reload_tick() + 1);
                    },
                }
            },
            Some(LeadModal::View(lead)) => {
                let for_edit = lead.clone();
                let for_convert = lead.clone();
                rsx! {
                    Modal {
                        title: lead.name.clone(),
                        on_close: move |_| modal.set(None),
                        dl { class: "dl-list",
                            div { class: "dl-row", dt { "Company" } dd { if lead.company.is_empty() { "—" } else { "{lead.company}" } } }
                            div { class: "dl-row", dt { "Email" } dd { if lead.email.is_empty() { "—" } else { "{lead.email}" } } }
                            div { class: "dl-row", dt { "Phone" } dd { if lead.phone.is_empty() { "—" } else { "{lead.phone}" } } }
                            div { class: "dl-row", dt { "Source" } dd { "{lead.source}" } }
                            div { class: "dl-row", dt { "Stage" } dd { Pill { label: lead.stage.clone() } } }
                            div { class: "dl-row", dt { "Status" } dd { Pill { label: lead.status.clone() } } }
                            div { class: "dl-row", dt { "Created" } dd { "{format_datetime(&lead.created_at)}" } }
                        }
                        div { class: "modal-footer",
                            button {
                                class: "btn btn-secondary",
                                r#type: "button",
                                onclick: move |_| modal.set(None),
                                "Close"
                            }
                            button {
                                class: "btn btn-secondary",
                                r#type: "button",
                                onclick: move |_| modal.set(Some(LeadModal::Edit(for_edit.clone()))),
                                "Edit"
                            }
                            button {
                                class: "btn",
                                r#type: "button",
                                onclick: move |_| {
                                    modal.set(None);
                                    convert_target.set(Some(for_convert.clone()));
                                },
                                "Convert to customer"
                            }
                        }
                    }
                }
            },
            None => rsx! {},
        }

        if let Some(target) = delete_target() {
            ConfirmModal {
                title: "Delete lead",
                message: format!("Are you sure you want to permanently delete lead \"{}\"? This cannot be undone.", target.name),
                confirm_label: "Delete lead",
                danger: true,
                busy: action_busy(),
                on_confirm: confirm_delete,
                on_cancel: move |_| delete_target.set(None),
            }
        }

        if let Some(target) = convert_target() {
            ConfirmModal {
                title: "Convert lead to customer",
                message: format!("Convert \"{}\" into a customer? The lead record will be removed and a new customer will be created with its contact details.", target.name),
                confirm_label: "Convert to customer",
                busy: action_busy(),
                on_confirm: confirm_convert,
                on_cancel: move |_| convert_target.set(None),
            }
        }
    }
}

#[component]
fn LeadFormModal(
    existing: Option<Lead>,
    on_close: EventHandler<()>,
    on_saved: EventHandler<()>,
) -> Element {
    let is_edit = existing.is_some();
    let edit_id = existing.as_ref().map(|l| l.id);

    let mut name = use_signal(|| existing.as_ref().map(|l| l.name.clone()).unwrap_or_default());
    let mut company = use_signal(|| existing.as_ref().map(|l| l.company.clone()).unwrap_or_default());
    let mut email = use_signal(|| existing.as_ref().map(|l| l.email.clone()).unwrap_or_default());
    let mut phone = use_signal(|| existing.as_ref().map(|l| l.phone.clone()).unwrap_or_default());
    let mut source = use_signal(|| {
        existing
            .as_ref()
            .map(|l| l.source.clone())
            .unwrap_or_else(|| "Website".to_string())
    });
    let mut stage = use_signal(|| {
        existing
            .as_ref()
            .map(|l| l.stage.clone())
            .unwrap_or_else(|| "New".to_string())
    });
    let mut status = use_signal(|| {
        existing
            .as_ref()
            .map(|l| l.status.clone())
            .unwrap_or_else(|| "Active".to_string())
    });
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

        busy.set(true);
        form_error.set(None);

        let payload = LeadInput {
            name: name().trim().to_string(),
            company: company().trim().to_string(),
            email: email().trim().to_string(),
            phone: phone().trim().to_string(),
            source: source(),
            stage: stage(),
            status: status(),
        };

        spawn(async move {
            let res = match edit_id {
                Some(id) => api::put::<LeadInput, Lead>(&format!("/api/leads/{id}"), &payload).await,
                None => api::post::<LeadInput, Lead>("/api/leads", &payload).await,
            };
            match res {
                Ok(saved) => {
                    toast_ok(if is_edit {
                        format!("Updated lead \"{}\"", saved.name)
                    } else {
                        format!("Created lead \"{}\"", saved.name)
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
            title: if is_edit { "Edit lead" } else { "New lead" },
            wide: true,
            on_close,
            form { onsubmit: submit,
                if let Some(msg) = form_error() {
                    div { class: "error", role: "alert", "{msg}" }
                }

                div { class: "form-grid",
                    label { class: "field", "Name *"
                        input {
                            class: "input",
                            r#type: "text",
                            required: true,
                            placeholder: "Jane Doe",
                            value: name,
                            oninput: move |e| name.set(e.value()),
                        }
                    }
                    label { class: "field", "Company"
                        input {
                            class: "input",
                            r#type: "text",
                            placeholder: "Acme Corp",
                            value: company,
                            oninput: move |e| company.set(e.value()),
                        }
                    }
                    label { class: "field", "Email"
                        input {
                            class: "input",
                            r#type: "email",
                            placeholder: "jane@acme.example",
                            value: email,
                            oninput: move |e| email.set(e.value()),
                        }
                        span { class: "field-hint", "Must be unique across leads." }
                    }
                    label { class: "field", "Phone"
                        input {
                            class: "input",
                            r#type: "tel",
                            placeholder: "+1-415-555-0199",
                            value: phone,
                            oninput: move |e| phone.set(e.value()),
                        }
                    }
                    label { class: "field", "Source"
                        select {
                            class: "select",
                            value: source,
                            onchange: move |e| source.set(e.value()),
                            for item in LEAD_SOURCES {
                                option {
                                    key: "{item}",
                                    value: "{item}",
                                    selected: *item == source(),
                                    "{item}"
                                }
                            }
                        }
                    }
                    label { class: "field", "Stage"
                        select {
                            class: "select",
                            value: stage,
                            onchange: move |e| stage.set(e.value()),
                            for item in LEAD_STAGES {
                                option {
                                    key: "{item}",
                                    value: "{item}",
                                    selected: *item == stage(),
                                    "{item}"
                                }
                            }
                        }
                    }
                    label { class: "field", "Status"
                        select {
                            class: "select",
                            value: status,
                            onchange: move |e| status.set(e.value()),
                            for item in LEAD_STATUSES {
                                option {
                                    key: "{item}",
                                    value: "{item}",
                                    selected: *item == status(),
                                    "{item}"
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
                        if busy() {
                            "Saving..."
                        } else if is_edit {
                            "Save changes"
                        } else {
                            "Create lead"
                        }
                    }
                }
            }
        }
    }
}
