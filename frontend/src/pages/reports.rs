use chrono::{Duration, Local, NaiveDate};
use dioxus::prelude::*;

use crate::{
    Route,
    api,
    components::{
        icons::{IconArrowLeft, IconArrowRight, IconDownload, IconPlus},
        ui::{EmptyState, ErrorBanner, LoadingState, Modal, PageHeader, toast_err, toast_ok},
    },
    models::{
        Report, ReportInput, ReportWithSummary, format_currency, format_date, format_date_utc,
        format_datetime,
    },
};

#[component]
pub fn Reports() -> Element {
    let nav = navigator();
    let mut reports = use_signal(Vec::<Report>::new);
    let mut loading = use_signal(|| true);
    let mut error = use_signal(|| None::<String>);
    let mut reload_tick = use_signal(|| 0u32);
    let mut create_open = use_signal(|| false);
    let mut downloading_id = use_signal(|| None::<i64>);

    use_effect(move || {
        let _tick = reload_tick();
        loading.set(true);
        error.set(None);
        spawn(async move {
            match api::get::<Vec<Report>>("/api/reports").await {
                Ok(items) => {
                    reports.set(items);
                    loading.set(false);
                }
                Err(e) => {
                    error.set(Some(e.message));
                    loading.set(false);
                }
            }
        });
    });

    let download_csv = use_callback(move |id: i64| {
        downloading_id.set(Some(id));
        spawn(async move {
            match api::get_text(&format!("/api/reports/{id}/csv")).await {
                Ok(csv) => {
                    api::trigger_csv_download(&format!("report-{id}.csv"), &csv);
                    toast_ok(format!("Downloaded report-{id}.csv"));
                }
                Err(e) => toast_err(e.message),
            }
            downloading_id.set(None);
        });
    });

    let items = reports();

    rsx! {
        PageHeader {
            title: "Reports",
            subtitle: "Generate date-range performance summaries and export deal data as CSV.",
            button {
                class: "btn",
                r#type: "button",
                onclick: move |_| create_open.set(true),
                IconPlus {}
                span { "Create report" }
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
                LoadingState { label: "Loading reports..." }
            } else if items.is_empty() {
                EmptyState {
                    title: "No reports yet",
                    description: "Create a report for any date range to view aggregated KPIs and export CSV deals.",
                    button {
                        class: "btn",
                        r#type: "button",
                        onclick: move |_| create_open.set(true),
                        IconPlus {}
                        span { "Create report" }
                    }
                }
            } else {
                div { class: "table-wrap",
                    table { class: "data-table",
                        thead {
                            tr {
                                th { "Report title" }
                                th { "Date range" }
                                th { "Created by" }
                                th { "Created" }
                                th { style: "text-align: end;", "Actions" }
                            }
                        }
                        tbody {
                            for report in items {
                                {
                                    let id = report.id;
                                    let creator = report.created_by_name.clone().unwrap_or_else(|| "—".to_string());
                                    let busy = downloading_id() == Some(id);
                                    rsx! {
                                        tr { key: "{id}",
                                            td {
                                                span { class: "cell-primary",
                                                    Link { to: Route::ReportDetail { id }, "{report.title}" }
                                                }
                                            }
                                            td {
                                                span { class: "date-range",
                                                    span { "{format_date(&report.date_from)}" }
                                                    IconArrowRight {}
                                                    span { "{format_date(&report.date_to)}" }
                                                }
                                            }
                                            td { "{creator}" }
                                            td { "{format_date_utc(&report.created_at)}" }
                                            td {
                                                div { class: "cell-actions",
                                                    Link {
                                                        class: "btn btn-secondary btn-sm",
                                                        to: Route::ReportDetail { id },
                                                        "View summary"
                                                    }
                                                    button {
                                                        class: "btn btn-sm",
                                                        r#type: "button",
                                                        disabled: busy,
                                                        onclick: move |_| download_csv.call(id),
                                                        if busy {
                                                            span { "Downloading..." }
                                                        } else {
                                                            IconDownload {}
                                                            span { "Download CSV" }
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
            CreateReportModal {
                on_close: move |_| create_open.set(false),
                on_created: move |created: Report| {
                    create_open.set(false);
                    nav.push(Route::ReportDetail { id: created.id });
                },
            }
        }
    }
}

#[component]
pub fn ReportDetail(id: i64) -> Element {
    let mut data = use_signal(|| None::<ReportWithSummary>);
    let mut loading = use_signal(|| true);
    let mut error = use_signal(|| None::<String>);
    let mut downloading = use_signal(|| false);
    let mut reload_tick = use_signal(|| 0u32);

    use_effect(move || {
        let _tick = reload_tick();
        loading.set(true);
        error.set(None);
        spawn(async move {
            match api::get::<ReportWithSummary>(&format!("/api/reports/{id}")).await {
                Ok(res) => {
                    data.set(Some(res));
                    loading.set(false);
                }
                Err(e) => {
                    error.set(Some(e.message));
                    loading.set(false);
                }
            }
        });
    });

    let download_csv = move |_| {
        downloading.set(true);
        spawn(async move {
            match api::get_text(&format!("/api/reports/{id}/csv")).await {
                Ok(csv) => {
                    api::trigger_csv_download(&format!("report-{id}.csv"), &csv);
                    toast_ok(format!("Downloaded report-{id}.csv"));
                }
                Err(e) => toast_err(e.message),
            }
            downloading.set(false);
        });
    };

    rsx! {
        Link { class: "breadcrumb", to: Route::Reports {},
            IconArrowLeft {}
            span { "Back to reports" }
        }

        if let Some(msg) = error() {
            ErrorBanner {
                message: msg,
                on_retry: move |_| reload_tick.set(reload_tick() + 1),
            }
        }

        if loading() && data().is_none() {
            LoadingState { label: "Loading report summary..." }
        } else if let Some(d) = data() {
            {
                let total_closed = d.summary.deals_won + d.summary.deals_lost;
                let win_rate = if total_closed > 0 {
                    (d.summary.deals_won as f64 / total_closed as f64) * 100.0
                } else {
                    0.0
                };
                let avg_won = if d.summary.deals_won > 0 {
                    d.summary.revenue_won / d.summary.deals_won as f64
                } else {
                    0.0
                };
                let creator = d.report.created_by_name.clone().unwrap_or_else(|| "Team member".to_string());

                rsx! {
                    PageHeader {
                        title: d.report.title.clone(),
                        subtitle: format!(
                            "{} to {} · Created by {} on {}",
                            format_date(&d.report.date_from),
                            format_date(&d.report.date_to),
                            creator,
                            format_datetime(&d.report.created_at)
                        ),
                        button {
                            class: "btn",
                            r#type: "button",
                            disabled: downloading(),
                            onclick: download_csv,
                            if downloading() {
                                span { "Exporting..." }
                            } else {
                                IconDownload {}
                                span { "Download CSV" }
                            }
                        }
                    }

                    div { class: "kpi-grid",
                        div { class: "card kpi-card",
                            span { class: "kpi-label", "Revenue won" }
                            span { class: "kpi-value", "{format_currency(d.summary.revenue_won)}" }
                            span { class: "kpi-meta", "Avg deal: {format_currency(avg_won)}" }
                        }
                        div { class: "card kpi-card",
                            span { class: "kpi-label", "Deals won" }
                            span { class: "kpi-value", "{d.summary.deals_won}" }
                            span { class: "kpi-meta", "{win_rate:.0}% win rate" }
                        }
                        div { class: "card kpi-card",
                            span { class: "kpi-label", "Deals lost" }
                            span { class: "kpi-value", "{d.summary.deals_lost}" }
                            span { class: "kpi-meta", "{total_closed} total closed" }
                        }
                        div { class: "card kpi-card",
                            span { class: "kpi-label", "New leads" }
                            span { class: "kpi-value", "{d.summary.new_leads}" }
                            span { class: "kpi-meta", "Created in range" }
                        }
                        div { class: "card kpi-card",
                            span { class: "kpi-label", "New customers" }
                            span { class: "kpi-value", "{d.summary.new_customers}" }
                            span { class: "kpi-meta", "Added in range" }
                        }
                    }

                    section { class: "card card-pad",
                        h2 { style: "margin: 0 0 8px; font-size: 1rem;", "About this export" }
                        p { class: "muted", style: "margin: 0;",
                            "Summary metrics use lead/customer creation dates and deal expected close date (falling back to creation date). "
                            "The downloadable CSV includes all deals created between {format_date(&d.report.date_from)} and {format_date(&d.report.date_to)} "
                            "with Deal, Customer, Amount, Stage, Expected close, and Created At columns."
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn CreateReportModal(
    on_close: EventHandler<()>,
    on_created: EventHandler<Report>,
) -> Element {
    let today = Local::now().date_naive();
    let default_from = (today - Duration::days(30)).format("%Y-%m-%d").to_string();
    let default_to = today.format("%Y-%m-%d").to_string();

    let mut title = use_signal(String::new);
    let mut date_from = use_signal(move || default_from.clone());
    let mut date_to = use_signal(move || default_to.clone());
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
        let from = match NaiveDate::parse_from_str(date_from().trim(), "%Y-%m-%d") {
            Ok(d) => d,
            Err(_) => {
                form_error.set(Some("Please choose a valid start date".to_string()));
                return;
            }
        };
        let to = match NaiveDate::parse_from_str(date_to().trim(), "%Y-%m-%d") {
            Ok(d) => d,
            Err(_) => {
                form_error.set(Some("Please choose a valid end date".to_string()));
                return;
            }
        };
        if from > to {
            form_error.set(Some("Start date must be on or before end date".to_string()));
            return;
        }

        busy.set(true);
        form_error.set(None);

        let payload = ReportInput {
            title: title().trim().to_string(),
            date_from: from,
            date_to: to,
        };

        spawn(async move {
            match api::post::<ReportInput, Report>("/api/reports", &payload).await {
                Ok(created) => {
                    toast_ok(format!("Created report \"{}\"", created.title));
                    on_created.call(created);
                }
                Err(err) => {
                    form_error.set(Some(err.message));
                    busy.set(false);
                }
            }
        });
    };

    rsx! {
        Modal { title: "Create report", on_close,
            form { onsubmit: submit,
                if let Some(msg) = form_error() {
                    div { class: "error", role: "alert", "{msg}" }
                }

                div { class: "form-stack",
                    label { class: "field", "Report title *"
                        input {
                            class: "input",
                            r#type: "text",
                            required: true,
                            placeholder: "Q4 Pipeline Summary",
                            value: title,
                            oninput: move |e| title.set(e.value()),
                        }
                    }

                    div { class: "form-grid",
                        label { class: "field", "Date from *"
                            input {
                                class: "input",
                                r#type: "date",
                                required: true,
                                value: date_from,
                                oninput: move |e| date_from.set(e.value()),
                            }
                        }
                        label { class: "field", "Date to *"
                            input {
                                class: "input",
                                r#type: "date",
                                required: true,
                                value: date_to,
                                oninput: move |e| date_to.set(e.value()),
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
                        if busy() { "Creating..." } else { "Create report" }
                    }
                }
            }
        }
    }
}
