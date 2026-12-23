use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::error::{AppResult, one_of, require};

pub const SOURCES: &[&str] = &[
    "Website",
    "Referral",
    "Social Media",
    "Email",
    "Cold Call",
    "Other",
];

pub const STAGES: &[&str] = &["New", "Contacted", "Qualified", "Unqualified"];

pub const STATUSES: &[&str] = &["Active", "Inactive"];

#[derive(Serialize, sqlx::FromRow)]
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

#[derive(Deserialize)]
pub struct LeadInput {
    pub name: String,

    #[serde(default)]
    pub company: String,

    #[serde(default)]
    pub email: String,

    #[serde(default)]
    pub phone: String,

    pub source: String,
    pub stage: String,
    pub status: String,
}

impl LeadInput {
    pub fn validate(&self) -> AppResult<()> {
        require(&self.name, "Name")?;
        one_of(&self.source, SOURCES, "Source")?;
        one_of(&self.stage, STAGES, "Stage")?;
        one_of(&self.status, STATUSES, "Status")?;

        Ok(())
    }
}
