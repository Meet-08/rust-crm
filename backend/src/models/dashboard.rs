use serde::Serialize;
use sqlx::prelude::FromRow;

use crate::models::activities::Activity;

#[derive(Serialize)]
pub struct Dashboard {
    pub stats: Stats,
    pub monthly_sales: Vec<MonthlySales>,
    pub pipeline: Vec<StageTotal>,
    pub latest_activities: Vec<Activity>,
    pub upcoming_follow_ups: Vec<Activity>,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct Stats {
    pub deals_won: i64,
    pub deals_lost: i64,
    pub new_leads_this_month: i64,
    pub new_leads_last_month: i64,
    pub active_deals: i64,
    pub pipeline_value: f64,
    pub won_revenue: f64,
}

#[derive(Serialize, FromRow)]
pub struct MonthlySales {
    pub month: String,
    pub revenue: f64,
    pub deals: i64,
}

#[derive(Serialize, FromRow)]
pub struct StageTotal {
    pub stage: String,
    pub count: i64,
    pub value: f64,
}
