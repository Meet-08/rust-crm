use chrono::NaiveDate;
use dioxus::prelude::*;

use crate::{
    Route,
    api,
    components::{
        icons::{IconBoard, IconCheck, IconGrip, IconList, IconPlus, IconTrash},
        ui::{
            ConfirmModal, EmptyState, ErrorBanner, LoadingState, Modal, PageHeader, Pill,
            toast_err, toast_ok,
        },
    },
    models::{
        Customer, DEAL_PIPELINE_ORDER, DEAL_STAGES, Deal, DealInput, format_currency,
        format_currency_compact, format_date,
    },
};

#[derive(Clone, Copy, PartialEq)]
enum ViewMode {
    Board,
    List,
}

#[derive(Clone, PartialEq)]
enum DealModal {
    Create,
    Edit(Deal),
}

#[component]
pub fn Deals() -> Element {
    let mut deals = use_signal(Vec::<Deal>::new);
    let mut customers = use_signal(Vec::<Customer>::new);
    let mut loading = use_signal(|| true);
    let mut error = use_signal(|| None::<String>);
    let mut search = use_signal(String::new);
    let mut applied_search = use_signal(String::new);
    let mut stage_filter = use_signal(String::new);
    let mut view_mode = use_signal(|| ViewMode::Board);
    let mut reload_tick = use_signal(|| 0u32);

    let mut dragging_id = use_signal(|| None::<i64>);
    let mut drag_over_stage = use_signal(|| None::<String>);

    let mut modal = use_signal(|| None::<DealModal>);
    let mut delete_target = use_signal(|| None::<Deal>);
    let mut action_busy = use_signal(|| false);

    use_effect(move || {
        let q = applied_search();
        let st = stage_filter();
        let _tick = reload_tick();
        loading.set(true);
        error.set(None);

        spawn(async move {
            let mut params: Vec<(&str, &str)> = Vec::new();
            let q_trim = q.trim();
            let st_trim = st.trim();
            if !q_trim.is_empty() {
                params.push(("q", q_trim));
            }
            if !st_trim.is_empty() {
                params.push(("stage", st_trim));
            }
            let res = if params.is_empty() {
                api::get::<Vec<Deal>>("/api/deals").await
            } else {
                api::get_with::<Vec<Deal>>("/api/deals", &params).await
            };
            match res {
                Ok(items) => {
                    deals.set(items);
                    loading.set(false);
                }
                Err(e) => {
                    error.set(Some(e.message));
                    loading.set(false);
                }
            }
        });
    });

    // Load customers once for the create/edit modal dropdown
    use_effect(move || {
        spawn(async move {
            if let Ok(list) = api::get::<Vec<Customer>>("/api/customers").await {
                customers.set(list);
            }
        });
    });

    let change_stage = use_callback(move |(deal, new_stage): (Deal, String)| {
        if deal.stage == new_stage {
            return;
        }
        let id = deal.id;
        let active_filter = stage_filter();

        // Optimistically update local list so drag-and-drop feels instant
        {
            let mut list = deals.write();
            if let Some(item) = list.iter_mut().find(|d| d.id == id) {
                item.stage = new_stage.clone();
            }
            if !active_filter.is_empty() && active_filter != new_stage {
                list.retain(|d| d.id != id);
            }
        }

        let payload = DealInput {
            name: deal.name.clone(),
            customer_id: deal.customer_id,
            amount: deal.amount,
            stage: new_stage.clone(),
            expected_close: deal.expected_close,
        };

        spawn(async move {
            match api::put::<DealInput, Deal>(&format!("/api/deals/{id}"), &payload).await {
                Ok(updated) => {
                    toast_ok(format!("Moved \"{}\" to {}", updated.name, updated.stage));
                }
                Err(e) => {
                    toast_err(e.message);
                    reload_tick.set(reload_tick() + 1);
                }
            }
        });
    });

    let confirm_delete = move |_| {
        let Some(target) = delete_target() else {
            return;
        };
        action_busy.set(true);
        spawn(async move {
            match api::delete(&format!("/api/deals/{}", target.id)).await {
                Ok(_) => {
                    toast_ok(format!("Deleted deal \"{}\"", target.name));
                    delete_target.set(None);
                    reload_tick.set(reload_tick() + 1);
                }
                Err(e) => toast_err(e.message),
            }
            action_busy.set(false);
        });
    };

    let items = deals();
    let active_value: f64 = items
        .iter()
        .filter(|d| d.stage != "Won" && d.stage != "Lost")
        .map(|d| d.amount)
        .sum();
    let active_count = items
        .iter()
        .filter(|d| d.stage != "Won" && d.stage != "Lost")
        .count();
    let won_value: f64 = items
        .iter()
        .filter(|d| d.stage == "Won")
        .map(|d| d.amount)
        .sum();
    let lost_count = items.iter().filter(|d| d.stage == "Lost").count();
    let current_drag_id = dragging_id();
    let current_drag_stage = current_drag_id
        .and_then(|id| items.iter().find(|d| d.id == id))
        .map(|d| d.stage.clone());

    rsx! {
        PageHeader {
            title: "Sales Pipeline",
            subtitle: "Drag deals between stages on the board, or switch to list view to edit inline.",
            div { class: "segmented", role: "group", aria_label: "View mode",
                button {
                    class: if view_mode() == ViewMode::Board { "active" } else { "" },
                    r#type: "button",
                    onclick: move |_| view_mode.set(ViewMode::Board),
                    IconBoard {}
                    span { "Board" }
                }
                button {
                    class: if view_mode() == ViewMode::List { "active" } else { "" },
                    r#type: "button",
                    onclick: move |_| view_mode.set(ViewMode::List),
                    IconList {}
                    span { "List" }
                }
            }
            button {
                class: "btn",
                r#type: "button",
                onclick: move |_| modal.set(Some(DealModal::Create)),
                IconPlus {}
                span { "New deal" }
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
                    placeholder: "Search deal or customer name...",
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
                    for st in DEAL_STAGES {
                        option {
                            key: "{st}",
                            value: "{st}",
                            selected: *st == stage_filter(),
                            "{st}"
                        }
                    }
                }
            }
            div { class: "stat-strip", style: "margin: 0;",
                span { strong { "{active_count}" } " open (" strong { "{format_currency_compact(active_value)}" } ")" }
                span { "Won " strong { "{format_currency_compact(won_value)}" } }
                span { strong { "{lost_count}" } " lost" }
            }
        }

        if let Some(msg) = error() {
            ErrorBanner {
                message: msg,
                on_retry: move |_| reload_tick.set(reload_tick() + 1),
            }
        }

        if loading() && items.is_empty() {
            div { class: "card", LoadingState { label: "Loading pipeline..." } }
        } else if view_mode() == ViewMode::Board {
            div { class: "board-scroll",
                div { class: "board",
                    for stage in DEAL_PIPELINE_ORDER {
                        {
                            let col_deals: Vec<Deal> = items
                                .iter()
                                .filter(|d| d.stage == *stage)
                                .cloned()
                                .collect();
                            let col_sum: f64 = col_deals.iter().map(|d| d.amount).sum();
                            let col_count = col_deals.len();
                            let stage_str = (*stage).to_string();
                            let is_drop_target = drag_over_stage().as_deref() == Some(*stage)
                                && current_drag_id.is_some()
                                && current_drag_stage.as_deref() != Some(*stage);

                            let stage_over = stage_str.clone();
                            let stage_enter = stage_str.clone();
                            let stage_drop = stage_str.clone();
                            let col_class = if is_drop_target {
                                "board-col is-drop-target"
                            } else {
                                "board-col"
                            };

                            rsx! {
                                section {
                                    key: "{stage}",
                                    class: "{col_class}",
                                    ondragover: move |e| {
                                        e.prevent_default();
                                        let already = drag_over_stage.peek().as_deref()
                                            == Some(stage_over.as_str());
                                        if !already {
                                            drag_over_stage.set(Some(stage_over.clone()));
                                        }
                                    },
                                    ondragenter: move |e| {
                                        e.prevent_default();
                                        let already = drag_over_stage.peek().as_deref()
                                            == Some(stage_enter.as_str());
                                        if !already {
                                            drag_over_stage.set(Some(stage_enter.clone()));
                                        }
                                    },
                                    ondrop: move |e| {
                                        e.prevent_default();
                                        let id_opt = *dragging_id.peek();
                                        dragging_id.set(None);
                                        drag_over_stage.set(None);
                                        if let Some(id) = id_opt {
                                            let deal_opt = deals
                                                .peek()
                                                .iter()
                                                .find(|d| d.id == id)
                                                .cloned();
                                            if let Some(deal) = deal_opt {
                                                change_stage.call((deal, stage_drop.clone()));
                                            }
                                        }
                                    },

                                    div { class: "board-col-header",
                                        span { class: "board-col-title",
                                            Pill { label: *stage }
                                            span { class: "board-col-count", "{col_count}" }
                                        }
                                        span { class: "board-col-sum", "{format_currency_compact(col_sum)}" }
                                    }

                                    if is_drop_target {
                                        div { class: "board-drop-hint", "Drop to move to {stage}" }
                                    }

                                    if col_deals.is_empty() && !is_drop_target {
                                        div { class: "board-empty", "No deals" }
                                    } else {
                                        for deal in col_deals {
                                            {
                                                let d_id = deal.id;
                                                let is_dragging = current_drag_id == Some(d_id);
                                                let d_edit = deal.clone();
                                                let d_del = deal.clone();
                                                let card_class = if is_dragging {
                                                    "deal-card is-dragging"
                                                } else {
                                                    "deal-card"
                                                };
                                                rsx! {
                                                    article {
                                                        key: "{d_id}",
                                                        class: "{card_class}",
                                                        draggable: "true",
                                                        ondragstart: move |e| {
                                                            let _ = e.data_transfer().set_data("text/plain", &d_id.to_string());
                                                            dragging_id.set(Some(d_id));
                                                        },
                                                        ondragend: move |_| {
                                                            dragging_id.set(None);
                                                            drag_over_stage.set(None);
                                                        },
                                                        div { class: "deal-card-top",
                                                            div { class: "deal-card-title", "{deal.name}" }
                                                            span { class: "drag-handle", title: "Drag to move stage",
                                                                IconGrip {}
                                                            }
                                                        }
                                                        div { class: "deal-card-amount", "{format_currency(deal.amount)}" }
                                                        div { class: "deal-card-meta",
                                                            if let Some(cid) = deal.customer_id {
                                                                Link { to: Route::CustomerDetail { id: cid },
                                                                    "{deal.customer_name.clone().unwrap_or_else(|| \"Customer\".to_string())}"
                                                                }
                                                            } else {
                                                                span { "No customer linked" }
                                                            }
                                                            if let Some(close) = &deal.expected_close {
                                                                span { "Close {format_date(close)}" }
                                                            }
                                                        }
                                                        div { class: "deal-card-footer",
                                                            Pill { label: deal.stage.clone() }
                                                            div { class: "deal-card-actions",
                                                                button {
                                                                    class: "btn btn-secondary btn-sm",
                                                                    r#type: "button",
                                                                    onclick: move |_| modal.set(Some(DealModal::Edit(d_edit.clone()))),
                                                                    "Edit"
                                                                }
                                                                button {
                                                                    class: "icon-btn icon-btn-danger",
                                                                    r#type: "button",
                                                                    title: "Delete deal",
                                                                    aria_label: "Delete deal",
                                                                    onclick: move |_| delete_target.set(Some(d_del.clone())),
                                                                    IconTrash {}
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
        } else {
            div { class: "card",
                if items.is_empty() {
                    EmptyState {
                        title: "No deals found",
                        description: "Adjust your search or create a new deal to populate the pipeline.",
                        button {
                            class: "btn",
                            r#type: "button",
                            onclick: move |_| modal.set(Some(DealModal::Create)),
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
                                    th { "Customer" }
                                    th { "Stage" }
                                    th { "Expected close" }
                                    th { style: "text-align: end;", "Amount" }
                                    th { style: "text-align: end;", "Actions" }
                                }
                            }
                            tbody {
                                for deal in items {
                                    {
                                        let d_stage = deal.clone();
                                        let d_edit = deal.clone();
                                        let d_del = deal.clone();
                                        let stage_slug = deal.stage.to_lowercase();
                                        rsx! {
                                            tr { key: "{deal.id}",
                                                td { class: "cell-primary", "{deal.name}" }
                                                td {
                                                    if let Some(cid) = deal.customer_id {
                                                        Link { class: "card-link", to: Route::CustomerDetail { id: cid },
                                                            "{deal.customer_name.clone().unwrap_or_else(|| \"Customer\".to_string())}"
                                                        }
                                                    } else {
                                                        span { class: "cell-secondary", "Unassigned" }
                                                    }
                                                }
                                                td {
                                                    select {
                                                        class: "stage-pill-select pill-{stage_slug}",
                                                        aria_label: "Change deal stage",
                                                        value: "{deal.stage}",
                                                        onchange: move |e| change_stage.call((d_stage.clone(), e.value())),
                                                        for st in DEAL_PIPELINE_ORDER {
                                                            option {
                                                                key: "{st}",
                                                                value: "{st}",
                                                                selected: *st == deal.stage,
                                                                "{st}"
                                                            }
                                                        }
                                                    }
                                                }
                                                td {
                                                    match &deal.expected_close {
                                                        Some(d) => format_date(d),
                                                        None => "—".to_string(),
                                                    }
                                                }
                                                td { class: "cell-num", strong { "{format_currency(deal.amount)}" } }
                                                td {
                                                    div { class: "cell-actions",
                                                        button {
                                                            class: "btn btn-secondary btn-sm",
                                                            r#type: "button",
                                                            onclick: move |_| modal.set(Some(DealModal::Edit(d_edit.clone()))),
                                                            "Edit"
                                                        }
                                                        button {
                                                            class: "btn btn-ghost-danger btn-sm",
                                                            r#type: "button",
                                                            onclick: move |_| delete_target.set(Some(d_del.clone())),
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
        }

        match modal() {
            Some(DealModal::Create) => rsx! {
                DealFormModal {
                    existing: None,
                    customers: customers(),
                    on_close: move |_| modal.set(None),
                    on_saved: move |_| {
                        modal.set(None);
                        reload_tick.set(reload_tick() + 1);
                    },
                }
            },
            Some(DealModal::Edit(deal)) => rsx! {
                DealFormModal {
                    existing: Some(deal),
                    customers: customers(),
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
                title: "Delete deal",
                message: format!("Permanently delete deal \"{}\"? This cannot be undone.", target.name),
                confirm_label: "Delete deal",
                danger: true,
                busy: action_busy(),
                on_confirm: confirm_delete,
                on_cancel: move |_| delete_target.set(None),
            }
        }
    }
}

#[component]
pub fn StagePillPicker(value: String, on_change: EventHandler<String>) -> Element {
    rsx! {
        div { class: "stage-pill-picker", role: "radiogroup", "aria-label": "Deal stage",
            for item in DEAL_PIPELINE_ORDER {
                {
                    let is_selected = value == *item;
                    let slug = item.to_lowercase();
                    let label = (*item).to_string();
                    let cls = if is_selected {
                        format!("stage-pill-option pill-{slug} is-selected")
                    } else {
                        "stage-pill-option".to_string()
                    };
                    rsx! {
                        button {
                            key: "{item}",
                            class: "{cls}",
                            r#type: "button",
                            role: "radio",
                            "aria-checked": "{is_selected}",
                            onclick: move |_| on_change.call(label.clone()),
                            if is_selected {
                                IconCheck { size: 12 }
                            }
                            span { "{item}" }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn DealFormModal(
    existing: Option<Deal>,
    customers: Vec<Customer>,
    on_close: EventHandler<()>,
    on_saved: EventHandler<()>,
) -> Element {
    let is_edit = existing.is_some();
    let edit_id = existing.as_ref().map(|d| d.id);

    let mut name = use_signal(|| existing.as_ref().map(|d| d.name.clone()).unwrap_or_default());
    let mut customer_id = use_signal(|| {
        existing
            .as_ref()
            .and_then(|d| d.customer_id)
            .map(|id| id.to_string())
            .unwrap_or_default()
    });
    let mut amount = use_signal(|| {
        existing
            .as_ref()
            .map(|d| format!("{:.2}", d.amount))
            .unwrap_or_else(|| "0".to_string())
    });
    let mut stage = use_signal(|| {
        existing
            .as_ref()
            .map(|d| d.stage.clone())
            .unwrap_or_else(|| "New".to_string())
    });
    let mut expected_close = use_signal(|| {
        existing
            .as_ref()
            .and_then(|d| d.expected_close)
            .map(|d| d.format("%Y-%m-%d").to_string())
            .unwrap_or_default()
    });
    let mut form_error = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);

    let submit = move |e: FormEvent| {
        e.prevent_default();
        if busy() {
            return;
        }
        if name().trim().is_empty() {
            form_error.set(Some("Deal name is required".to_string()));
            return;
        }
        let parsed_amount = match amount().trim().parse::<f64>() {
            Ok(v) if v >= 0.0 && v.is_finite() => v,
            _ => {
                form_error.set(Some("Amount must be a non-negative number".to_string()));
                return;
            }
        };
        let parsed_customer_id = if customer_id().trim().is_empty() {
            None
        } else {
            customer_id().trim().parse::<i64>().ok()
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
            customer_id: parsed_customer_id,
            amount: parsed_amount,
            stage: stage(),
            expected_close: parsed_date,
        };

        spawn(async move {
            let res = match edit_id {
                Some(id) => api::put::<DealInput, Deal>(&format!("/api/deals/{id}"), &payload).await,
                None => api::post::<DealInput, Deal>("/api/deals", &payload).await,
            };
            match res {
                Ok(saved) => {
                    toast_ok(if is_edit {
                        format!("Updated deal \"{}\"", saved.name)
                    } else {
                        format!("Created deal \"{}\"", saved.name)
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
            title: if is_edit { "Edit deal" } else { "New deal" },
            on_close,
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
                            placeholder: "Enterprise platform license",
                            value: name,
                            oninput: move |e| name.set(e.value()),
                        }
                    }

                    label { class: "field", "Customer"
                        select {
                            class: "select",
                            value: customer_id,
                            onchange: move |e| customer_id.set(e.value()),
                            option { value: "", selected: customer_id().is_empty(), "No customer linked" }
                            for c in customers {
                                {
                                    let label = if c.company.is_empty() {
                                        c.name.clone()
                                    } else {
                                        format!("{} ({})", c.name, c.company)
                                    };
                                    let is_selected = customer_id() == c.id.to_string();
                                    rsx! {
                                        option {
                                            key: "{c.id}",
                                            value: "{c.id}",
                                            selected: is_selected,
                                            "{label}"
                                        }
                                    }
                                }
                            }
                        }
                    }

                    div { class: "form-grid",
                        label { class: "field", "Amount (₹) *"
                            input {
                                class: "input",
                                r#type: "number",
                                min: "0",
                                step: "0.01",
                                required: true,
                                value: amount,
                                oninput: move |e| amount.set(e.value()),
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

                    div { class: "field",
                        span { "Stage" }
                        StagePillPicker {
                            value: stage(),
                            on_change: move |next| stage.set(next),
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
                            "Create deal"
                        }
                    }
                }
            }
        }
    }
}
