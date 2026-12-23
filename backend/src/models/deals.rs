use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

use crate::error::{AppError, AppResult, one_of, require};

pub const STAGES: &[&str] = &["New", "Qualified", "Proposal", "Negotiation", "Lost", "Won"];

pub const SELECT_DEALS: &str = "SELECT d.id, d.name, d.customer_id, c.name AS customer_name, d.amount, d.stage, d.expected_close, d.created_at FROM deals d 
LEFT JOIN customers c ON c.id = d.customer_id";

#[derive(Serialize, sqlx::FromRow)]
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

#[derive(Deserialize)]
pub struct DealInput {
    pub name: String,
    pub customer_id: Option<i64>,
    pub amount: f64,
    pub stage: String,
    pub expected_close: Option<NaiveDate>,
}

impl DealInput {
    pub fn validate(&self) -> AppResult<()> {
        require(&self.name, "Deal Name")?;
        one_of(&self.stage, STAGES, "Stage")?;

        if self.amount < 0.0 || !self.amount.is_finite() {
            return Err(AppError::BadRequest(
                "Amount must be zero finite".to_string(),
            ));
        }

        Ok(())
    }
}
