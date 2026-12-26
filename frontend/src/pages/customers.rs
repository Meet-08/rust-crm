use chrono::NaiveDate;
use dioxus::prelude::*;

use crate::{
    Route,
    api,
    components::{
        icons::{IconArrowLeft, IconPlus},
        ui::{
            ConfirmModal, EmptyState, ErrorBanner, LoadingState, Modal, PageHeader, Pill,
            toast_err, toast_ok,
        },
    },
    models::{
        Customer, CustomerInput, Deal, DealInput, format_currency, format_date, format_date_utc,
        format_datetime,
    },
    pages::deals::StagePillPicker,
};

#[derive(Clone, PartialEq)]
enum CustomerModal {
    Create,
    Edit(Customer),
}

#[component]
pub fn Customers() -> Element {
    let mut customers = use_signal(Vec::<Customer>::new);
    let mut loading = use_signal(|| true);
    let mut error = use_signal(|| None::<String>);
    let mut search = use_signal(String::new);
    let mut applied_search = use_signal(String::new);
    let mut reload_tick = use_signal(|| 0u32);

    let mut modal = use_signal(|| None::<CustomerModal>);
    let mut delete_target = use_signal(|| None::<Customer>);
    let mut delete_busy = use_signal(|| false);

    use_effect(move || {
        let q = applied_search();
        let _tick = reload_tick();
        loading.set(true);
        error.set(None);

        spawn(async move {
            let res = if q.trim().is_empty() {
                api::get::<Vec<Customer>>("/api/customers").await
            } else {
                api::get_with::<Vec<Customer>>("/api/customers", &[("q", q.trim())]).await
            };
            match res {
                Ok(items) => {
                    customers.set(items);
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
            match api::delete(&format!("/api/customers/{}", target.id)).await {
                Ok(_) => {
                    toast_ok(format!("Deleted customer \"{}\"", target.name));
                    delete_target.set(None);
                    reload_tick.set(reload_tick() + 1);
                }
                Err(e) => toast_err(e.message),
            }
            delete_busy.set(false);
        });
    };

    let items = customers();
    let count = items.len();

    rsx! {
        PageHeader {
            title: "Customers",
            subtitle: "Manage accounts, contact details, and customer notes.",
            button {
                class: "btn",
                r#type: "button",
                onclick: move |_| modal.set(Some(CustomerModal::Create)),
                IconPlus {}
                span { "New customer" }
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
            }
            div { class: "stat-strip", style: "margin: 0;",
                span { strong { "{count}" } " customers" }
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
                LoadingState { label: "Loading customers..." }
            } else if items.is_empty() {
                EmptyState {
                    title: "No customers found",
                    description: "Add a customer directly or convert a lead from the Leads page.",
                    Link { class: "btn btn-secondary", to: Route::Leads {}, "Browse leads" }
                    button {
                        class: "btn",
                        r#type: "button",
                        onclick: move |_| modal.set(Some(CustomerModal::Create)),
                        IconPlus {}
                        span { "New customer" }
                    }
                }
            } else {
                div { class: "table-wrap",
                    table { class: "data-table",
                        thead {
                            tr {
                                th { "Customer" }
                                th { "Contact" }
                                th { "Notes" }
                                th { "Added" }
                                th { style: "text-align: end;", "Actions" }
                            }
                        }
                        tbody {
                            for customer in items {
                                {
                                    let for_edit = customer.clone();
                                    let for_delete = customer.clone();
                                    rsx! {
                                        tr { key: "{customer.id}",
                                            td {
                                                span { class: "cell-primary",
                                                    Link { to: Route::CustomerDetail { id: customer.id }, "{customer.name}" }
                                                }
                                                if !customer.company.is_empty() {
                                                    span { class: "cell-secondary", "{customer.company}" }
                                                }
                                            }
                                            td {
                                                if !customer.email.is_empty() {
                                                    span { "{customer.email}" }
                                                } else {
                                                    span { class: "cell-secondary", "No email" }
                                                }
                                                if !customer.phone.is_empty() {
                                                    span { class: "cell-secondary", "{customer.phone}" }
                                                }
                                            }
                                            td {
                                                div { class: "text-truncate",
                                                    if customer.notes.is_empty() {
                                                        span { class: "cell-secondary", "—" }
                                                    } else {
                                                        "{customer.notes}"
                                                    }
                                                }
                                            }
                                            td { "{format_date_utc(&customer.created_at)}" }
                                            td {
                                                div { class: "cell-actions",
                                                    Link {
                                                        class: "btn btn-secondary btn-sm",
                                                        to: Route::CustomerDetail { id: customer.id },
                                                        "View"
                                                    }
                                                    button {
                                                        class: "btn btn-secondary btn-sm",
                                                        r#type: "button",
                                                        onclick: move |_| modal.set(Some(CustomerModal::Edit(for_edit.clone()))),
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
            Some(CustomerModal::Create) => rsx! {
                CustomerFormModal {
                    existing: None,
                    on_close: move |_| modal.set(None),
                    on_saved: move |_| {
                        modal.set(None);
                        reload_tick.set(reload_tick() + 1);
                    },
                }
            },
            Some(CustomerModal::Edit(customer)) => rsx! {
                CustomerFormModal {
                    existing: Some(customer),
                    on_close: move |_| modal.set(None),
                    on_saved: move |_| {
                        modal.set(None);
                        reload_tick.set(reload_tick() + 1);
                    },
                }
            },
            None => rsx! {},
        }

        if let Some(target) = delete_target() {
            ConfirmModal {
                title: "Delete customer",
                message: format!("Delete customer \"{}\"? Any deals linked to this customer will remain but become unassigned.", target.name),
                confirm_label: "Delete customer",
                danger: true,
                busy: delete_busy(),
                on_confirm: confirm_delete,
                on_cancel: move |_| delete_target.set(None),
            }
        }
    }
}

#[component]
pub fn CustomerDetail(id: i64) -> Element {
    let nav = navigator();
    let mut customer = use_signal(|| None::<Customer>);
    let mut deals = use_signal(Vec::<Deal>::new);
    let mut loading = use_signal(|| true);
    let mut error = use_signal(|| None::<String>);
    let mut reload_tick = use_signal(|| 0u32);

    let mut edit_open = use_signal(|| false);
    let mut delete_open = use_signal(|| false);
    let mut delete_busy = use_signal(|| false);
    let mut new_deal_open = use_signal(|| false);

    use_effect(move || {
        let _tick = reload_tick();
        loading.set(true);
        error.set(None);
        spawn(async move {
            match api::get::<Customer>(&format!("/api/customers/{id}")).await {
                Ok(c) => {
                    customer.set(Some(c));
                    if let Ok(all_deals) = api::get::<Vec<Deal>>("/api/deals").await {
                        deals.set(all_deals.into_iter().filter(|d| d.customer_id == Some(id)).collect());
                    }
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
        delete_busy.set(true);
        spawn(async move {
            match api::delete(&format!("/api/customers/{id}")).await {
                Ok(_) => {
                    toast_ok("Customer deleted");
                    nav.replace(Route::Customers {});
                }
                Err(e) => {
                    toast_err(e.message);
                    delete_busy.set(false);
                }
            }
        });
    };

    rsx! {
        Link { class: "breadcrumb", to: Route::Customers {},
            IconArrowLeft {}
            span { "Back to customers" }
        }

        if let Some(msg) = error() {
            ErrorBanner {
                message: msg,
                on_retry: move |_| reload_tick.set(reload_tick() + 1),
            }
        }

        if loading() && customer().is_none() {
            LoadingState { label: "Loading customer..." }
        } else if let Some(c) = customer() {
            {
                let customer_deals = deals();
                let won_value: f64 = customer_deals
                    .iter()
                    .filter(|d| d.stage == "Won")
                    .map(|d| d.amount)
                    .sum();
                let active_value: f64 = customer_deals
                    .iter()
                    .filter(|d| d.stage != "Won" && d.stage != "Lost")
                    .map(|d| d.amount)
                    .sum();

                rsx! {
                    PageHeader {
                        title: c.name.clone(),
                        subtitle: if c.company.is_empty() { "Customer account".to_string() } else { c.company.clone() },
                        button {
                            class: "btn btn-secondary",
                            r#type: "button",
                            onclick: move |_| edit_open.set(true),
                            "Edit"
                        }
                        button {
                            class: "btn btn-ghost-danger",
                            r#type: "button",
                            onclick: move |_| delete_open.set(true),
                            "Delete"
                        }
                        button {
                            class: "btn",
                            r#type: "button",
                            onclick: move |_| new_deal_open.set(true),
                            IconPlus {}
                            span { "New deal" }
                        }
                    }

                    div { class: "detail-grid",
                        section { class: "card",
                            div { class: "card-header", h2 { "Contact details" } }
                            div { class: "card-body",
                                dl { class: "dl-list",
                                    div { class: "dl-row", dt { "Company" } dd { if c.company.is_empty() { "—" } else { "{c.company}" } } }
                                    div { class: "dl-row", dt { "Email" } dd { if c.email.is_empty() { "—" } else { "{c.email}" } } }
                                    div { class: "dl-row", dt { "Phone" } dd { if c.phone.is_empty() { "—" } else { "{c.phone}" } } }
                                    div { class: "dl-row", dt { "Added" } dd { "{format_datetime(&c.created_at)}" } }
                                    div { class: "dl-row", dt { "Notes" }
                                        dd {
                                            div { class: "notes-box",
                                                if c.notes.is_empty() { "No notes yet." } else { "{c.notes}" }
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        section { class: "card",
                            div { class: "card-header",
                                h2 { "Associated deals ({customer_deals.len()})" }
                                div { class: "stat-strip", style: "margin: 0;",
                                    span { "Active " strong { "{format_currency(active_value)}" } }
                                    span { "Won " strong { "{format_currency(won_value)}" } }
                                }
                            }
                            if customer_deals.is_empty() {
                                EmptyState {
                                    title: "No deals yet",
                                    description: "Create a deal linked to this customer to track opportunities.",
                                    button {
                                        class: "btn",
                                        r#type: "button",
                                        onclick: move |_| new_deal_open.set(true),
                                        IconPlus {}
                                        span { "New deal" }
                                    }
                                }
                            } else {
                                div { class: "table-wrap",
                                    table { class: "data-table",
                                        thead {
                                            tr {
                                                th { "Deal" }
                                                th { "Stage" }
                                                th { "Expected close" }
                                                th { style: "text-align: end;", "Amount" }
                                            }
                                        }
                                        tbody {
                                            for deal in customer_deals {
                                                tr { key: "{deal.id}",
                                                    td { class: "cell-primary", "{deal.name}" }
                                                    td { Pill { label: deal.stage.clone() } }
                                                    td {
                                                        match &deal.expected_close {
                                                            Some(d) => format_date(d),
                                                            None => "—".to_string(),
                                                        }
                                                    }
                                                    td { class: "cell-num", strong { "{format_currency(deal.amount)}" } }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }

                    if edit_open() {
                        CustomerFormModal {
                            existing: Some(c.clone()),
                            on_close: move |_| edit_open.set(false),
                            on_saved: move |_| {
                                edit_open.set(false);
                                reload_tick.set(reload_tick() + 1);
                            },
                        }
                    }

                    if delete_open() {
                        ConfirmModal {
                            title: "Delete customer",
                            message: format!("Delete customer \"{}\"? Associated deals will remain unassigned.", c.name),
                            confirm_label: "Delete customer",
                            danger: true,
                            busy: delete_busy(),
                            on_confirm: confirm_delete,
                            on_cancel: move |_| delete_open.set(false),
                        }
                    }

                    if new_deal_open() {
                        QuickDealModal {
                            customer_id: c.id,
                            customer_name: c.name.clone(),
                            on_close: move |_| new_deal_open.set(false),
                            on_saved: move |_| {
                                new_deal_open.set(false);
                                reload_tick.set(reload_tick() + 1);
                            },
                        }
                    }
                }
            }
        }
    }
}

#[component]
pub fn CustomerFormModal(
    existing: Option<Customer>,
    on_close: EventHandler<()>,
    on_saved: EventHandler<Customer>,
) -> Element {
    let is_edit = existing.is_some();
    let edit_id = existing.as_ref().map(|c| c.id);

    let mut name = use_signal(|| existing.as_ref().map(|c| c.name.clone()).unwrap_or_default());
    let mut company = use_signal(|| existing.as_ref().map(|c| c.company.clone()).unwrap_or_default());
    let mut email = use_signal(|| existing.as_ref().map(|c| c.email.clone()).unwrap_or_default());
    let mut phone = use_signal(|| existing.as_ref().map(|c| c.phone.clone()).unwrap_or_default());
    let mut notes = use_signal(|| existing.as_ref().map(|c| c.notes.clone()).unwrap_or_default());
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

        let payload = CustomerInput {
            name: name().trim().to_string(),
            company: company().trim().to_string(),
            email: email().trim().to_string(),
            phone: phone().trim().to_string(),
            notes: notes().trim().to_string(),
        };

        spawn(async move {
            let res = match edit_id {
                Some(id) => {
                    api::put::<CustomerInput, Customer>(&format!("/api/customers/{id}"), &payload)
                        .await
                }
                None => api::post::<CustomerInput, Customer>("/api/customers", &payload).await,
            };
            match res {
                Ok(saved) => {
                    toast_ok(if is_edit {
                        format!("Updated customer \"{}\"", saved.name)
                    } else {
                        format!("Created customer \"{}\"", saved.name)
                    });
                    on_saved.call(saved);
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
            title: if is_edit { "Edit customer" } else { "New customer" },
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
                            placeholder: "Rachel Green",
                            value: name,
                            oninput: move |e| name.set(e.value()),
                        }
                    }
                    label { class: "field", "Company"
                        input {
                            class: "input",
                            r#type: "text",
                            placeholder: "Acme Cloud Corp",
                            value: company,
                            oninput: move |e| company.set(e.value()),
                        }
                    }
                    label { class: "field", "Email"
                        input {
                            class: "input",
                            r#type: "email",
                            placeholder: "rachel@acme.example",
                            value: email,
                            oninput: move |e| email.set(e.value()),
                        }
                        span { class: "field-hint", "Must be unique across customers." }
                    }
                    label { class: "field", "Phone"
                        input {
                            class: "input",
                            r#type: "tel",
                            placeholder: "+1-415-555-0201",
                            value: phone,
                            oninput: move |e| phone.set(e.value()),
                        }
                    }
                    label { class: "field span-2", "Notes"
                        textarea {
                            class: "textarea",
                            placeholder: "Account preferences, billing cycle, renewal notes...",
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
                            "Create customer"
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn QuickDealModal(
    customer_id: i64,
    customer_name: String,
    on_close: EventHandler<()>,
    on_saved: EventHandler<()>,
) -> Element {
    let mut name = use_signal(String::new);
    let mut amount = use_signal(|| "0".to_string());
    let mut stage = use_signal(|| "New".to_string());
    let mut expected_close = use_signal(String::new);
    let mut form_error = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);

    let submit = move |e: FormEvent| {
        e.prevent_default();
        if busy() {
            return;
        }
        let parsed_amount = match amount().trim().parse::<f64>() {
            Ok(v) if v >= 0.0 && v.is_finite() => v,
            _ => {
                form_error.set(Some("Amount must be a non-negative number".to_string()));
                return;
            }
        };
        let parsed_date = if expected_close().trim().is_empty() {
            None
        } else {
            match NaiveDate::parse_from_str(expected_close().trim(), "%Y-%m-%d") {
                Ok(d) => Some(d),
                Err(_) => {
                    form_error.set(Some("Invalid expected close date".to_string()));
                    return;
                }
            }
        };

        busy.set(true);
        form_error.set(None);

        let payload = DealInput {
            name: name().trim().to_string(),
            customer_id: Some(customer_id),
            amount: parsed_amount,
            stage: stage(),
            expected_close: parsed_date,
        };

        spawn(async move {
            match api::post::<DealInput, Deal>("/api/deals", &payload).await {
                Ok(saved) => {
                    toast_ok(format!("Created deal \"{}\"", saved.name));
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
        Modal { title: format!("New deal for {customer_name}"), on_close,
            form { onsubmit: submit,
                if let Some(msg) = form_error() {
                    div { class: "error", role: "alert", "{msg}" }
                }
                div { class: "form-stack",
                    label { class: "field", "Deal name *"
                        input {
                            class: "input",
                            r#type: "text",
                            required: true,
                            placeholder: "Annual expansion license",
                            value: name,
                            oninput: move |e| name.set(e.value()),
                        }
                    }
                    label { class: "field", "Amount (₹) *"
                        input {
                            class: "input",
                            r#type: "number",
                            step: "0.01",
                            min: "0",
                            required: true,
                            value: amount,
                            oninput: move |e| amount.set(e.value()),
                        }
                    }
                    div { class: "field",
                        span { "Stage" }
                        StagePillPicker {
                            value: stage(),
                            on_change: move |next| stage.set(next),
                        }
                    }
                    label { class: "field", "Expected close date"
                        input {
                            class: "input",
                            r#type: "date",
                            value: expected_close,
                            oninput: move |e| expected_close.set(e.value()),
                        }
                    }
                }
                div { class: "modal-footer",
                    button { class: "btn btn-secondary", r#type: "button", onclick: move |_| on_close.call(()), "Cancel" }
                    button { class: "btn", r#type: "submit", disabled: busy(),
                        if busy() { "Creating..." } else { "Create deal" }
                    }
                }
            }
        }
    }
}
