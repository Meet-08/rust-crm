use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};

use crate::error::{AppError, AppResult, require};

pub const SELECT_REPORT: &str = "
    SELECT r.id, r.title, r.date_from, r.date_to, u.name as created_by_name, r.created_at
    FROM reports r
    LEFT JOIN users u ON r.created_by = u.id
";

#[derive(Serialize, sqlx::FromRow)]
pub struct Report {
    pub id: i64,
    pub title: String,
    pub date_from: NaiveDate,
    pub date_to: NaiveDate,
    pub created_by_name: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Serialize, sqlx::FromRow)]
pub struct Summary {
    pub new_leads: i64,
    pub new_customers: i64,
    pub deals_won: i64,
    pub deals_lost: i64,
    pub revenue_won: f64,
}

#[derive(Serialize)]
pub struct ReportWithSummary {
    pub report: Report,
    pub summary: Summary,
}

#[derive(Deserialize)]
pub struct ReportInput {
    pub title: String,
    pub date_from: NaiveDate,
    pub date_to: NaiveDate,
}

impl ReportInput {
    pub fn validate(&self) -> AppResult<()> {
        require(&self.title, "Title")?;

        if self.date_from > self.date_to {
            return Err(AppError::BadRequest(
                "date_from must be on or before date_to".to_string(),
            ));
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_report_passes() {
        let input = ReportInput {
            title: "Q4 Summary".to_string(),
            date_from: NaiveDate::from_ymd_opt(2026, 10, 1).unwrap(),
            date_to: NaiveDate::from_ymd_opt(2026, 12, 31).unwrap(),
        };
        assert!(input.validate().is_ok());
    }

    #[test]
    fn blank_title_rejected() {
        let input = ReportInput {
            title: "   ".to_string(),
            date_from: NaiveDate::from_ymd_opt(2026, 10, 1).unwrap(),
            date_to: NaiveDate::from_ymd_opt(2026, 12, 31).unwrap(),
        };
        assert!(input.validate().is_err());
    }

    #[test]
    fn inverted_date_range_rejected() {
        let input = ReportInput {
            title: "Bad Range".to_string(),
            date_from: NaiveDate::from_ymd_opt(2026, 12, 31).unwrap(),
            date_to: NaiveDate::from_ymd_opt(2026, 10, 1).unwrap(),
        };
        assert!(input.validate().is_err());
    }
}
