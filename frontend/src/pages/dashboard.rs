use dioxus::prelude::*;

use crate::{
    Route,
    api,
    components::{
        icons::IconCheck,
        ui::{EmptyState, ErrorBanner, LoadingState, PageHeader, Pill, toast_err, toast_ok},
    },
    models::{
        Activity, Dashboard as DashboardData, MonthlySales, StageTotal, format_currency,
        format_currency_compact, format_datetime, is_overdue,
    },
};

#[derive(Clone, Copy, PartialEq)]
enum SalesMetric {
    Revenue,
    Deals,
}

#[derive(Clone, Copy, PartialEq)]
enum SalesView {
    Bars,
    Trend,
}

fn stage_color(stage: &str) -> &'static str {
    match stage {
        "New" => "#3b82f6",
        "Qualified" => "#6366f1",
        "Proposal" => "#8b5cf6",
        "Negotiation" => "#f59e0b",
        "Won" => "#10b981",
        "Lost" => "#ef4444",
        _ => "#3b6ef5",
    }
}

#[component]
pub fn Dashboard() -> Element {
    let mut data = use_signal(|| None::<DashboardData>);
    let mut error = use_signal(|| None::<String>);
    let mut loading = use_signal(|| true);
    let mut completing_id = use_signal(|| None::<i64>);
    let mut reload_tick = use_signal(|| 0u32);

    use_effect(move || {
        let _tick = reload_tick();
        loading.set(true);
        error.set(None);
        spawn(async move {
            match api::get::<DashboardData>("/api/dashboard").await {
                Ok(d) => {
                    data.set(Some(d));
                    loading.set(false);
                }
                Err(e) => {
                    error.set(Some(e.message));
                    loading.set(false);
                }
            }
        });
    });

    let complete_followup = use_callback(move |id: i64| {
        completing_id.set(Some(id));
        spawn(async move {
            match api::put_empty::<Activity>(&format!("/api/activities/{id}/complete")).await {
                Ok(_) => {
                    toast_ok("Follow-up marked as completed");
                    reload_tick.set(reload_tick() + 1);
                }
                Err(e) => toast_err(e.message),
            }
            completing_id.set(None);
        });
    });

    rsx! {
        PageHeader {
            title: "Dashboard",
            subtitle: "Overview of revenue, pipeline health, and upcoming team follow-ups.",
            Link { class: "btn btn-secondary", to: Route::Reports {}, "View reports" }
            Link { class: "btn", to: Route::Deals {}, "Open pipeline" }
        }

        if let Some(msg) = error() {
            ErrorBanner {
                message: msg,
                on_retry: move |_| reload_tick.set(reload_tick() + 1),
            }
        }

        if loading() && data().is_none() {
            LoadingState { label: "Loading dashboard..." }
        } else if let Some(d) = data() {
            {
                let total_closed = d.stats.deals_won + d.stats.deals_lost;
                let win_rate = if total_closed > 0 {
                    (d.stats.deals_won as f64 / total_closed as f64) * 100.0
                } else {
                    0.0
                };
                let lead_diff = d.stats.new_leads_this_month - d.stats.new_leads_last_month;

                rsx! {
                    div { class: "kpi-grid",
                        div { class: "card kpi-card",
                            span { class: "kpi-label", "Won revenue" }
                            span { class: "kpi-value", "{format_currency(d.stats.won_revenue)}" }
                            span { class: "kpi-meta", "{d.stats.deals_won} deals won all time" }
                        }
                        div { class: "card kpi-card",
                            span { class: "kpi-label", "Active pipeline" }
                            span { class: "kpi-value", "{format_currency(d.stats.pipeline_value)}" }
                            span { class: "kpi-meta", "{d.stats.active_deals} open deals in progress" }
                        }
                        div { class: "card kpi-card",
                            span { class: "kpi-label", "Win rate" }
                            span { class: "kpi-value", "{win_rate:.0}%" }
                            span { class: "kpi-meta", "{d.stats.deals_won} won · {d.stats.deals_lost} lost" }
                        }
                        div { class: "card kpi-card",
                            span { class: "kpi-label", "New leads (month)" }
                            span { class: "kpi-value", "{d.stats.new_leads_this_month}" }
                            span { class: "kpi-meta",
                                if lead_diff > 0 {
                                    span { class: "kpi-up", "+{lead_diff} " }
                                } else if lead_diff < 0 {
                                    span { class: "kpi-down", "{lead_diff} " }
                                }
                                "vs {d.stats.new_leads_last_month} last month"
                            }
                        }
                    }

                    div { class: "dash-grid",
                        MonthlySalesChart { sales: d.monthly_sales.clone() }
                        PipelineChart {
                            stages: d.pipeline.clone(),
                            total_value: d.stats.pipeline_value,
                            total_deals: d.stats.active_deals,
                        }
                    }

                    div { class: "dash-grid-equal",
                        section { class: "card",
                            div { class: "card-header",
                                h2 { "Upcoming follow-ups" }
                                Link { class: "card-link", to: Route::Activities {}, "Manage" }
                            }
                            if d.upcoming_follow_ups.is_empty() {
                                EmptyState {
                                    title: "All caught up",
                                    description: "No pending activities with due dates.",
                                }
                            } else {
                                div { class: "item-list",
                                    for a in d.upcoming_follow_ups.iter() {
                                        {
                                            let overdue = is_overdue(a);
                                            let activity_type = a.activity_type.clone().unwrap_or_else(|| "Task".to_string());
                                            let id = a.id;
                                            let busy = completing_id() == Some(id);
                                            rsx! {
                                                div { key: "{a.id}", class: "item-row",
                                                    div { class: "item-main",
                                                        div { class: "item-title",
                                                            span { "{a.title}" }
                                                            Pill { label: activity_type }
                                                            if overdue {
                                                                Pill { label: "Overdue", tone: "overdue" }
                                                            }
                                                        }
                                                        div { class: "item-sub",
                                                            if !a.related_to.is_empty() {
                                                                "{a.related_to} · "
                                                            }
                                                            if let Some(due) = &a.due_at {
                                                                span { class: if overdue { "overdue-text" } else { "" },
                                                                    "Due {format_datetime(due)}"
                                                                }
                                                            }
                                                        }
                                                    }
                                                    button {
                                                        class: "btn btn-success btn-sm",
                                                        r#type: "button",
                                                        disabled: busy,
                                                        onclick: move |_| complete_followup.call(id),
                                                        if busy {
                                                            span { "..." }
                                                        } else {
                                                            IconCheck {}
                                                            span { "Complete" }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }

                        section { class: "card",
                            div { class: "card-header",
                                h2 { "Latest activities" }
                                Link { class: "card-link", to: Route::Activities {}, "View all" }
                            }
                            if d.latest_activities.is_empty() {
                                EmptyState {
                                    title: "No activities yet",
                                    description: "Log calls, meetings, emails, or tasks to see them here.",
                                }
                            } else {
                                div { class: "item-list",
                                    for a in d.latest_activities.iter() {
                                        {
                                            let activity_type = a.activity_type.clone().unwrap_or_else(|| "Task".to_string());
                                            let creator = a.created_by_name.clone().unwrap_or_else(|| "Team".to_string());
                                            rsx! {
                                                div { key: "{a.id}", class: "item-row",
                                                    div { class: "item-main",
                                                        div { class: "item-title",
                                                            span { "{a.title}" }
                                                            Pill { label: activity_type }
                                                        }
                                                        div { class: "item-sub",
                                                            if !a.related_to.is_empty() {
                                                                "{a.related_to} · "
                                                            }
                                                            "by {creator} · {format_datetime(&a.created_at)}"
                                                        }
                                                    }
                                                    Pill { label: a.status.clone() }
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

#[component]
fn MonthlySalesChart(sales: Vec<MonthlySales>) -> Element {
    let mut metric = use_signal(|| SalesMetric::Revenue);
    let mut view = use_signal(|| SalesView::Bars);
    let mut hovered = use_signal(|| None::<usize>);

    let val_of = |m: &MonthlySales, met: SalesMetric| -> f64 {
        match met {
            SalesMetric::Revenue => m.revenue,
            SalesMetric::Deals => m.deals as f64,
        }
    };

    let format_val = |v: f64, met: SalesMetric, compact: bool| -> String {
        match met {
            SalesMetric::Revenue if compact => format_currency_compact(v),
            SalesMetric::Revenue => format_currency(v),
            SalesMetric::Deals => format!("{:.0}", v),
        }
    };

    let met = metric();
    let total: f64 = sales.iter().map(|m| val_of(m, met)).sum();
    let count = sales.len().max(1) as f64;
    let avg = total / count;
    let max_raw = sales.iter().map(|m| val_of(m, met)).fold(0.0_f64, f64::max);
    // Nice ceiling so top bar leaves breathing room
    let scale_max = if max_raw <= 0.0 {
        1.0
    } else if met == SalesMetric::Deals {
        (max_raw * 1.15).ceil().max(4.0)
    } else {
        max_raw * 1.15
    };
    let peak_idx = sales
        .iter()
        .enumerate()
        .max_by(|a, b| {
            val_of(a.1, met)
                .partial_cmp(&val_of(b.1, met))
                .unwrap_or(std::cmp::Ordering::Equal)
        })
        .filter(|(_, m)| val_of(m, met) > 0.0)
        .map(|(i, _)| i);

    let avg_pct = if max_raw > 0.0 {
        (avg / scale_max * 100.0).clamp(0.0, 100.0)
    } else {
        0.0
    };

    let active_idx = hovered();
    let summary_text = match (active_idx.and_then(|i| sales.get(i)), peak_idx.and_then(|i| sales.get(i))) {
        (Some(m), _) => {
            let deal_word = if m.deals == 1 { "deal" } else { "deals" };
            let avg_deal = if m.deals > 0 {
                format_currency(m.revenue / m.deals as f64)
            } else {
                "₹0".to_string()
            };
            format!("{} · {} ({} {}, avg {})", m.month, format_currency(m.revenue), m.deals, deal_word, avg_deal)
        }
        (None, Some(peak)) => format!(
            "Peak: {} ({})",
            peak.month,
            format_val(val_of(peak, met), met, true)
        ),
        _ => "No closed-won deals in the last 6 months".to_string(),
    };

    // Build SVG coordinates for Trend (Line & Area) view
    let svg_w = 560.0_f64;
    let svg_h = 186.0_f64;
    let pad_l = 18.0_f64;
    let pad_r = 18.0_f64;
    let pad_t = 18.0_f64;
    let pad_b = 12.0_f64;
    let plot_w = svg_w - pad_l - pad_r;
    let plot_h = svg_h - pad_t - pad_b;
    let pts: Vec<(f64, f64)> = sales
        .iter()
        .enumerate()
        .map(|(i, m)| {
            let x = if sales.len() <= 1 {
                pad_l + plot_w / 2.0
            } else {
                pad_l + (i as f64 / (sales.len() - 1) as f64) * plot_w
            };
            let v = val_of(m, met);
            let y = pad_t + plot_h - (v / scale_max * plot_h).clamp(0.0, plot_h);
            (x, y)
        })
        .collect();

    let mut line_d = String::new();
    let mut area_d = String::new();
    if let Some((first_x, first_y)) = pts.first().copied() {
        line_d.push_str(&format!("M {first_x:.1} {first_y:.1}"));
        for w in pts.windows(2) {
            let (x1, y1) = w[0];
            let (x2, y2) = w[1];
            let cx = (x1 + x2) / 2.0;
            line_d.push_str(&format!(" C {cx:.1} {y1:.1}, {cx:.1} {y2:.1}, {x2:.1} {y2:.1}"));
        }
        if let Some((last_x, _)) = pts.last().copied() {
            let base_y = pad_t + plot_h;
            area_d = format!("{line_d} L {last_x:.1} {base_y:.1} L {first_x:.1} {base_y:.1} Z");
        }
    }
    let avg_y = pad_t + plot_h - (avg / scale_max * plot_h).clamp(0.0, plot_h);

    rsx! {
        section { class: "card chart-card",
            div { class: "card-header chart-card-header",
                div {
                    h2 { "Monthly won sales" }
                    span { class: "chart-live-readout", "{summary_text}" }
                }
                div { class: "chart-controls",
                    div { class: "segmented segmented-sm", role: "group", aria_label: "Sales metric",
                        button {
                            class: if met == SalesMetric::Revenue { "active" } else { "" },
                            r#type: "button",
                            onclick: move |_| metric.set(SalesMetric::Revenue),
                            "Revenue"
                        }
                        button {
                            class: if met == SalesMetric::Deals { "active" } else { "" },
                            r#type: "button",
                            onclick: move |_| metric.set(SalesMetric::Deals),
                            "Deals"
                        }
                    }
                    div { class: "segmented segmented-sm", role: "group", aria_label: "Chart style",
                        button {
                            class: if view() == SalesView::Bars { "active" } else { "" },
                            r#type: "button",
                            onclick: move |_| view.set(SalesView::Bars),
                            "Bars"
                        }
                        button {
                            class: if view() == SalesView::Trend { "active" } else { "" },
                            r#type: "button",
                            onclick: move |_| view.set(SalesView::Trend),
                            "Trend"
                        }
                    }
                }
            }

            div { class: "card-body",
                if sales.is_empty() {
                    EmptyState {
                        title: "No sales data yet",
                        description: "Closed-won deals will appear here by month.",
                    }
                } else {
                    div { class: "chart-mini-stats",
                        div { class: "chart-mini-stat",
                            span { class: "chart-mini-label", "6-month total" }
                            strong { "{format_val(total, met, false)}" }
                        }
                        div { class: "chart-mini-stat",
                            span { class: "chart-mini-label", "Monthly avg" }
                            strong { "{format_val(avg, met, true)}" }
                        }
                        div { class: "chart-mini-stat",
                            span { class: "chart-mini-label", "Total deals" }
                            strong { "{sales.iter().map(|m| m.deals).sum::<i64>()}" }
                        }
                    }

                    if view() == SalesView::Bars {
                        div {
                            class: "live-bar-chart",
                            role: "img",
                            aria_label: "Monthly won sales interactive bar chart",
                            onmouseleave: move |_| hovered.set(None),

                            div { class: "chart-gridlines", aria_hidden: "true",
                                for step in [1.0_f64, 0.75, 0.5, 0.25, 0.0] {
                                    div { class: "gridline-row",
                                        span { class: "gridline-tick", "{format_val(scale_max * step, met, true)}" }
                                        div { class: "gridline-rule" }
                                    }
                                }
                            }

                            div { class: "live-bars-area",
                                if max_raw > 0.0 {
                                    div {
                                        class: "avg-ref-line",
                                        style: "bottom: {avg_pct:.1}%",
                                        span { class: "avg-ref-badge", "Avg {format_val(avg, met, true)}" }
                                    }
                                }

                                div { class: "live-bars-grid",
                                    for (idx, m) in sales.iter().enumerate() {
                                        {
                                            let v = val_of(m, met);
                                            let pct = if max_raw > 0.0 {
                                                (v / scale_max * 100.0).clamp(0.0, 100.0)
                                            } else {
                                                0.0
                                            };
                                            let is_peak = peak_idx == Some(idx);
                                            let is_hovered = active_idx == Some(idx);
                                            let is_dimmed = active_idx.is_some() && !is_hovered;
                                            let deal_word = if m.deals == 1 { "deal" } else { "deals" };
                                            let prev_delta = if idx > 0 {
                                                let prev_v = val_of(&sales[idx - 1], met);
                                                if prev_v > 0.0 {
                                                    let d_pct = ((v - prev_v) / prev_v) * 100.0;
                                                    if d_pct >= 0.0 {
                                                        Some((format!("+{d_pct:.0}% vs {}", sales[idx - 1].month), true))
                                                    } else {
                                                        Some((format!("{d_pct:.0}% vs {}", sales[idx - 1].month), false))
                                                    }
                                                } else if v > 0.0 {
                                                    Some((format!("New activity vs {}", sales[idx - 1].month), true))
                                                } else {
                                                    None
                                                }
                                            } else {
                                                None
                                            };

                                            let col_class = if is_hovered {
                                                "live-bar-col is-hovered"
                                            } else if is_dimmed {
                                                "live-bar-col is-dimmed"
                                            } else {
                                                "live-bar-col"
                                            };
                                            let fill_class = if v <= 0.0 {
                                                "live-bar-fill is-zero"
                                            } else if is_peak {
                                                "live-bar-fill is-peak"
                                            } else {
                                                "live-bar-fill"
                                            };
                                            let delay_ms = idx * 60;
                                            rsx! {
                                                div {
                                                    key: "{m.month}-{idx}",
                                                    class: "{col_class}",
                                                    tabindex: "0",
                                                    onmouseenter: move |_| hovered.set(Some(idx)),
                                                    onfocus: move |_| hovered.set(Some(idx)),
                                                    onblur: move |_| hovered.set(None),

                                                    if is_hovered {
                                                        div { class: "chart-tooltip", role: "tooltip",
                                                            div { class: "tooltip-head",
                                                                strong { "{m.month}" }
                                                                if is_peak {
                                                                    span { class: "tooltip-tag", "Peak" }
                                                                }
                                                            }
                                                            div { class: "tooltip-val", "{format_val(v, met, false)}" }
                                                            div { class: "tooltip-sub", "{m.deals} {deal_word} closed won" }
                                                            if let Some((delta_txt, positive)) = prev_delta {
                                                                div {
                                                                    class: if positive { "tooltip-delta up" } else { "tooltip-delta down" },
                                                                    "{delta_txt}"
                                                                }
                                                            }
                                                        }
                                                    }

                                                    div { class: "live-bar-track",
                                                        div {
                                                            class: "{fill_class}",
                                                            style: "height: {pct:.1}%; animation-delay: {delay_ms}ms;",
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            }

                            div { class: "live-bars-labels",
                                for (idx, m) in sales.iter().enumerate() {
                                    {
                                        let is_peak = peak_idx == Some(idx);
                                        let is_hovered = active_idx == Some(idx);
                                        let deal_word = if m.deals == 1 { "deal" } else { "deals" };
                                        rsx! {
                                            div {
                                                key: "lbl-{m.month}-{idx}",
                                                class: if is_hovered { "live-bar-caption is-hovered" } else { "live-bar-caption" },
                                                span { class: "bar-label",
                                                    "{m.month}"
                                                    if is_peak {
                                                        span { class: "peak-dot", title: "Peak month" }
                                                    }
                                                }
                                                span { class: "bar-sub", "{m.deals} {deal_word}" }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    } else {
                        div {
                            class: "trend-chart-wrap",
                            onmouseleave: move |_| hovered.set(None),
                            svg {
                                class: "trend-svg",
                                view_box: "0 0 {svg_w} {svg_h}",
                                role: "img",
                                "aria-label": "Monthly won sales trend area chart",
                                defs {
                                    linearGradient { id: "salesAreaGrad", x1: "0", y1: "0", x2: "0", y2: "1",
                                        stop { offset: "0%", stop_color: "#3b6ef5", stop_opacity: "0.28" }
                                        stop { offset: "100%", stop_color: "#3b6ef5", stop_opacity: "0.02" }
                                    }
                                }
                                for step in [0.0_f64, 0.25, 0.5, 0.75, 1.0] {
                                    {
                                        let y = pad_t + plot_h * step;
                                        rsx! {
                                            line {
                                                x1: "{pad_l}",
                                                x2: "{svg_w - pad_r}",
                                                y1: "{y:.1}",
                                                y2: "{y:.1}",
                                                stroke: "#e8eaf0",
                                                stroke_width: "1",
                                            }
                                        }
                                    }
                                }
                                if max_raw > 0.0 {
                                    line {
                                        x1: "{pad_l}",
                                        x2: "{svg_w - pad_r}",
                                        y1: "{avg_y:.1}",
                                        y2: "{avg_y:.1}",
                                        stroke: "#94a3b8",
                                        stroke_width: "1.2",
                                        stroke_dasharray: "5 5",
                                    }
                                }
                                if !area_d.is_empty() {
                                    path {
                                        class: "trend-area",
                                        d: "{area_d}",
                                        fill: "url(#salesAreaGrad)",
                                    }
                                }
                                if !line_d.is_empty() {
                                    path {
                                        class: "trend-line",
                                        d: "{line_d}",
                                        fill: "none",
                                        stroke: "#2563eb",
                                        stroke_width: "3",
                                        stroke_linecap: "round",
                                        stroke_linejoin: "round",
                                    }
                                }
                                for (idx, ((x, y), m)) in pts.iter().zip(sales.iter()).enumerate() {
                                    {
                                        let v = val_of(m, met);
                                        let is_hovered = active_idx == Some(idx);
                                        let is_peak = peak_idx == Some(idx);
                                        let r = if is_hovered { "7" } else if is_peak { "5.5" } else { "4.5" };
                                        let fill = if is_hovered { "#1d4ed8" } else if is_peak { "#0f172a" } else { "#ffffff" };
                                        let stroke = if is_peak { "#0f172a" } else { "#2563eb" };
                                        rsx! {
                                            g {
                                                key: "pt-{idx}",
                                                class: "trend-point",
                                                onmouseenter: move |_| hovered.set(Some(idx)),
                                                if is_hovered {
                                                    line {
                                                        x1: "{x:.1}",
                                                        x2: "{x:.1}",
                                                        y1: "{pad_t}",
                                                        y2: "{pad_t + plot_h}",
                                                        stroke: "#93c5fd",
                                                        stroke_width: "1.5",
                                                        stroke_dasharray: "3 3",
                                                    }
                                                }
                                                // Generous hit target
                                                circle {
                                                    cx: "{x:.1}",
                                                    cy: "{y:.1}",
                                                    r: "16",
                                                    fill: "transparent",
                                                }
                                                circle {
                                                    cx: "{x:.1}",
                                                    cy: "{y:.1}",
                                                    r: "{r}",
                                                    fill: "{fill}",
                                                    stroke: "{stroke}",
                                                    stroke_width: "2.5",
                                                    class: "trend-dot",
                                                }
                                                text {
                                                    x: "{x:.1}",
                                                    y: "{(y - 11.0).max(11.0):.1}",
                                                    text_anchor: "middle",
                                                    class: if is_hovered { "trend-val is-hovered" } else { "trend-val" },
                                                    "{format_val(v, met, true)}"
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                            div { class: "trend-x-labels",
                                for (idx, m) in sales.iter().enumerate() {
                                    div {
                                        key: "xlbl-{idx}",
                                        class: if active_idx == Some(idx) { "live-bar-caption is-hovered" } else { "live-bar-caption" },
                                        onmouseenter: move |_| hovered.set(Some(idx)),
                                        span { class: "bar-label", "{m.month}" }
                                        span { class: "bar-sub", "{m.deals} deals" }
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

#[component]
fn PipelineChart(stages: Vec<StageTotal>, total_value: f64, total_deals: i64) -> Element {
    let mut hovered = use_signal(|| None::<usize>);

    let sum_val: f64 = stages.iter().map(|s| s.value).sum();
    let denom = if sum_val > 0.0 { sum_val } else { total_value.max(1.0) };

    let radius = 56.0_f64;
    let circumference = 2.0 * std::f64::consts::PI * radius;
    let mut cumulative = 0.0_f64;
    let segments: Vec<(f64, f64, &'static str)> = stages
        .iter()
        .map(|s| {
            let frac = if sum_val > 0.0 { s.value / sum_val } else { 0.0 };
            let dash = (frac * circumference).max(0.0);
            let offset = -cumulative;
            cumulative += dash;
            (dash, offset, stage_color(&s.stage))
        })
        .collect();

    let active_idx = hovered();
    let center_label = active_idx
        .and_then(|i| stages.get(i))
        .map(|s| s.stage.clone())
        .unwrap_or_else(|| "Total pipeline".to_string());
    let center_value = active_idx
        .and_then(|i| stages.get(i))
        .map(|s| format_currency_compact(s.value))
        .unwrap_or_else(|| format_currency_compact(total_value));
    let center_sub = active_idx
        .and_then(|i| stages.get(i))
        .map(|s| {
            let pct = if sum_val > 0.0 { (s.value / sum_val) * 100.0 } else { 0.0 };
            let word = if s.count == 1 { "deal" } else { "deals" };
            format!("{pct:.0}% · {} {word}", s.count)
        })
        .unwrap_or_else(|| format!("{total_deals} open deals"));

    rsx! {
        section { class: "card chart-card",
            div { class: "card-header",
                h2 { "Active pipeline stages" }
                Link { class: "card-link", to: Route::Deals {}, "View all" }
            }
            div { class: "card-body",
                if stages.is_empty() {
                    EmptyState {
                        title: "Pipeline is empty",
                        description: "Create a deal to track active revenue stages.",
                    }
                } else {
                    div {
                        class: "pipeline-donut-layout",
                        onmouseleave: move |_| hovered.set(None),

                        div { class: "donut-wrap",
                            svg {
                                class: "donut-svg",
                                view_box: "0 0 150 150",
                                role: "img",
                                "aria-label": "Active pipeline distribution donut chart",
                                circle {
                                    cx: "75",
                                    cy: "75",
                                    r: "{radius}",
                                    fill: "none",
                                    stroke: "#eef1f7",
                                    stroke_width: "18",
                                }
                                for (idx, (dash, offset, color)) in segments.iter().enumerate() {
                                    {
                                        let is_hovered = active_idx == Some(idx);
                                        let is_dimmed = active_idx.is_some() && !is_hovered;
                                        let stroke_w = if is_hovered { "22" } else { "18" };
                                        let opacity = if is_dimmed { "0.35" } else { "1" };
                                        rsx! {
                                            circle {
                                                key: "seg-{idx}",
                                                class: "donut-seg",
                                                cx: "75",
                                                cy: "75",
                                                r: "{radius}",
                                                fill: "none",
                                                stroke: "{color}",
                                                stroke_width: "{stroke_w}",
                                                stroke_dasharray: "{dash:.2} {circumference:.2}",
                                                stroke_dashoffset: "{offset:.2}",
                                                transform: "rotate(-90 75 75)",
                                                opacity: "{opacity}",
                                                onmouseenter: move |_| hovered.set(Some(idx)),
                                            }
                                        }
                                    }
                                }
                            }
                            div { class: "donut-center",
                                span { class: "donut-center-label", "{center_label}" }
                                strong { class: "donut-center-val", "{center_value}" }
                                span { class: "donut-center-sub", "{center_sub}" }
                            }
                        }

                        div { class: "pipeline-bars",
                            for (idx, s) in stages.iter().enumerate() {
                                {
                                    let share = (s.value / denom * 100.0).clamp(0.0, 100.0);
                                    let deal_word = if s.count == 1 { "deal" } else { "deals" };
                                    let color = stage_color(&s.stage);
                                    let is_hovered = active_idx == Some(idx);
                                    let is_dimmed = active_idx.is_some() && !is_hovered;
                                    let delay_ms = idx * 70;
                                    rsx! {
                                        div {
                                            key: "{s.stage}",
                                            onmouseenter: move |_| hovered.set(Some(idx)),
                                            Link {
                                                class: if is_hovered {
                                                    "pipeline-row is-hovered"
                                                } else if is_dimmed {
                                                    "pipeline-row is-dimmed"
                                                } else {
                                                    "pipeline-row"
                                                },
                                                to: Route::Deals {},
                                                div { class: "pipeline-meta",
                                                    span { class: "pipeline-stage",
                                                        span { class: "stage-dot", style: "background: {color};" }
                                                        "{s.stage}"
                                                        span { class: "pipeline-share", "{share:.0}%" }
                                                    }
                                                    span { class: "pipeline-num", "{format_currency(s.value)} · {s.count} {deal_word}" }
                                                }
                                                div { class: "progress-track",
                                                    div {
                                                        class: "progress-fill",
                                                        style: "width: {share.max(2.0):.1}%; background: {color}; animation-delay: {delay_ms}ms;",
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
