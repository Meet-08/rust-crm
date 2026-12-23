use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::error::{AppResult, one_of, require};

pub const TYPES: &[&str] = &["Call", "Meeting", "Email", "Task"];
pub const STATUSES: &[&str] = &["Pending", "Completed"];

pub const SELECT_ACTIVITIES: &str = "SELECT a.id, a.title, a.related_to, a.activity_type, a.due_at, a.status, a.notes, a.created_by, u.name AS created_by_name, a.created_at FROM activities a
LEFT JOIN users u ON u.id = a.created_by";

#[derive(Serialize, sqlx::FromRow)]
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

fn default_activity_type() -> String {
    "Call".to_string()
}

fn default_status() -> String {
    "Pending".to_string()
}

#[derive(Deserialize)]
pub struct ActivityInput {
    pub title: String,

    #[serde(default)]
    pub related_to: String,

    #[serde(default = "default_activity_type")]
    pub activity_type: String,

    pub due_at: Option<DateTime<Utc>>,

    #[serde(default = "default_status")]
    pub status: String,

    #[serde(default)]
    pub notes: String,
}

impl ActivityInput {
    pub fn validate(&self) -> AppResult<()> {
        require(&self.title, "Title")?;
        one_of(&self.activity_type, TYPES, "Activity type")?;
        one_of(&self.status, STATUSES, "Status")?;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn valid_input() -> ActivityInput {
        ActivityInput {
            title: "Follow-up call".to_string(),
            related_to: "Acme Cloud Corp".to_string(),
            activity_type: "Call".to_string(),
            due_at: None,
            status: "Pending".to_string(),
            notes: String::new(),
        }
    }

    #[test]
    fn valid_activity_passes() {
        assert!(valid_input().validate().is_ok());
    }

    #[test]
    fn blank_title_rejected() {
        let mut input = valid_input();
        input.title = "   ".to_string();
        assert!(input.validate().is_err());
    }

    #[test]
    fn invalid_type_rejected() {
        let mut input = valid_input();
        input.activity_type = "Fax".to_string();
        assert!(input.validate().is_err());
    }

    #[test]
    fn invalid_status_rejected() {
        let mut input = valid_input();
        input.status = "Archived".to_string();
        assert!(input.validate().is_err());
    }
}
