use chrono::{DateTime, Local, NaiveDate, NaiveDateTime, TimeZone, Utc};
use serde::{Deserialize, Serialize};

pub const LEAD_SOURCES: &[&str] = &[
    "Website",
    "Referral",
    "Social Media",
    "Email",
    "Cold Call",
    "Other",
];

pub const LEAD_STAGES: &[&str] = &["New", "Contacted", "Qualified", "Unqualified"];
pub const LEAD_STATUSES: &[&str] = &["Active", "Inactive"];

pub const DEAL_STAGES: &[&str] = &["New", "Qualified", "Proposal", "Negotiation", "Lost", "Won"];
pub const DEAL_PIPELINE_ORDER: &[&str] = &["New", "Qualified", "Proposal", "Negotiation", "Won", "Lost"];

pub const ACTIVITY_TYPES: &[&str] = &["Call", "Meeting", "Email", "Task"];
pub const ACTIVITY_STATUSES: &[&str] = &["Pending", "Completed"];

pub const USER_ROLES: &[&str] = &["member", "admin"];

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct HealthResponse {
    pub status: String,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct User {
    pub id: i64,
    pub name: String,
    pub email: String,
    pub role: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize)]
pub struct LoginInput {
    pub email: String,
    pub password: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct LoginResponse {
    pub token: String,
    pub user: User,
}

#[derive(Clone, Debug, Serialize)]
pub struct UpdateMeInput {
    pub name: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct ChangePasswordInput {
    pub current_password: String,
    pub new_password: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct NewUserInput {
    pub name: String,
    pub email: String,
    pub password: String,
    pub role: String,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct Lead {
    pub id: i64,
    pub name: String,
    pub company: String,
    pub email: String,
    pub phone: String,
    pub source: String,
    pub stage: String,
    pub status: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize)]
pub struct LeadInput {
    pub name: String,
    pub company: String,
    pub email: String,
    pub phone: String,
    pub source: String,
    pub stage: String,
    pub status: String,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct Customer {
    pub id: i64,
    pub name: String,
    pub company: String,
    pub email: String,
    pub phone: String,
    pub notes: String,
    pub created_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize)]
pub struct CustomerInput {
    pub name: String,
    pub company: String,
    pub email: String,
    pub phone: String,
    pub notes: String,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct Deal {
    pub id: i64,
    pub name: String,
    pub customer_id: Option<i64>,
    pub customer_name: Option<String>,
    pub amount: f64,
    pub stage: String,
    pub expected_close: Option<NaiveDate>,
    pub created_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize)]
pub struct DealInput {
    pub name: String,
    pub customer_id: Option<i64>,
    pub amount: f64,
    pub stage: String,
    pub expected_close: Option<NaiveDate>,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct Activity {
    pub id: i64,
    pub title: String,
    pub related_to: String,
    pub activity_type: Option<String>,
    pub due_at: Option<DateTime<Utc>>,
    pub status: String,
    pub notes: String,
    pub created_by: Option<i64>,
    pub created_by_name: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Clone, Debug, Serialize)]
pub struct ActivityInput {
    pub title: String,
    pub related_to: String,
    pub activity_type: String,
    pub due_at: Option<DateTime<Utc>>,
    pub status: String,
    pub notes: String,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct Report {
    pub id: i64,
    pub title: String,
    pub date_from: NaiveDate,
    pub date_to: NaiveDate,
    pub created_by_name: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct ReportSummary {
    pub new_leads: i64,
    pub new_customers: i64,
    pub deals_won: i64,
    pub deals_lost: i64,
    pub revenue_won: f64,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct ReportWithSummary {
    pub report: Report,
    pub summary: ReportSummary,
}

#[derive(Clone, Debug, Serialize)]
pub struct ReportInput {
    pub title: String,
    pub date_from: NaiveDate,
    pub date_to: NaiveDate,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct Dashboard {
    pub stats: DashboardStats,
    pub monthly_sales: Vec<MonthlySales>,
    pub pipeline: Vec<StageTotal>,
    pub latest_activities: Vec<Activity>,
    pub upcoming_follow_ups: Vec<Activity>,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct DashboardStats {
    pub deals_won: i64,
    pub deals_lost: i64,
    pub new_leads_this_month: i64,
    pub new_leads_last_month: i64,
    pub active_deals: i64,
    pub pipeline_value: f64,
    pub won_revenue: f64,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct MonthlySales {
    pub month: String,
    pub revenue: f64,
    pub deals: i64,
}

#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
pub struct StageTotal {
    pub stage: String,
    pub count: i64,
    pub value: f64,
}

// ---------- Formatting & Date Helpers ----------

pub fn format_currency(amount: f64) -> String {
    let negative = amount < 0.0;
    let abs = amount.abs();
    let rounded = format!("{abs:.2}");
    let (int_part, frac_part) = rounded.split_once('.').unwrap_or((&rounded, "00"));

    // Indian numbering system: group last 3 digits, then pairs of 2 (e.g. 1,23,45,678).
    let mut with_commas = String::with_capacity(int_part.len() + int_part.len() / 2);
    for (i, ch) in int_part.chars().rev().enumerate() {
        if i == 3 || (i > 3 && (i - 3) % 2 == 0) {
            with_commas.push(',');
        }
        with_commas.push(ch);
    }
    let formatted_int: String = with_commas.chars().rev().collect();
    let sign = if negative { "-" } else { "" };

    if frac_part == "00" {
        format!("{sign}\u{20B9}{formatted_int}")
    } else {
        format!("{sign}\u{20B9}{formatted_int}.{frac_part}")
    }
}

fn trim_decimal_zero(val: f64) -> String {
    let formatted = format!("{val:.1}");
    formatted
        .strip_suffix(".0")
        .unwrap_or(&formatted)
        .to_string()
}

pub fn format_currency_compact(amount: f64) -> String {
    let abs = amount.abs();
    let sign = if amount < 0.0 { "-" } else { "" };
    if abs >= 10_000_000.0 {
        format!("{sign}\u{20B9}{}Cr", trim_decimal_zero(abs / 10_000_000.0))
    } else if abs >= 100_000.0 {
        format!("{sign}\u{20B9}{}L", trim_decimal_zero(abs / 100_000.0))
    } else if abs >= 1_000.0 {
        format!("{sign}\u{20B9}{:.0}k", abs / 1_000.0)
    } else {
        format!("{sign}\u{20B9}{abs:.0}")
    }
}

pub fn format_date(date: &NaiveDate) -> String {
    date.format("%b %d, %Y").to_string()
}

pub fn format_date_utc(dt: &DateTime<Utc>) -> String {
    dt.with_timezone(&Local).format("%b %d, %Y").to_string()
}

pub fn format_datetime(dt: &DateTime<Utc>) -> String {
    dt.with_timezone(&Local)
        .format("%b %d, %Y · %H:%M")
        .to_string()
}

pub fn to_datetime_local(dt: &Option<DateTime<Utc>>) -> String {
    match dt {
        Some(value) => value
            .with_timezone(&Local)
            .format("%Y-%m-%dT%H:%M")
            .to_string(),
        None => String::new(),
    }
}

pub fn parse_datetime_local(raw: &str) -> Result<Option<DateTime<Utc>>, String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Ok(None);
    }
    let naive = NaiveDateTime::parse_from_str(trimmed, "%Y-%m-%dT%H:%M")
        .or_else(|_| NaiveDateTime::parse_from_str(trimmed, "%Y-%m-%dT%H:%M:%S"))
        .map_err(|_| "Invalid date/time format".to_string())?;
    let local = Local
        .from_local_datetime(&naive)
        .single()
        .or_else(|| Local.from_local_datetime(&naive).earliest())
        .ok_or_else(|| "Could not resolve local date/time".to_string())?;
    Ok(Some(local.with_timezone(&Utc)))
}

pub fn is_overdue(activity: &Activity) -> bool {
    if activity.status != "Pending" {
        return false;
    }
    match activity.due_at {
        Some(due) => due < Utc::now(),
        None => false,
    }
}

pub fn user_initials(name: &str) -> String {
    let parts: Vec<&str> = name.split_whitespace().take(2).collect();
    let initials: String = parts
        .iter()
        .filter_map(|p| p.chars().next())
        .collect::<String>()
        .to_uppercase();
    if initials.is_empty() {
        "?".to_string()
    } else {
        initials
    }
}
