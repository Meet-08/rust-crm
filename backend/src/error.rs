use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde_json::json;

#[derive(Debug)]
pub enum AppError {
    BadRequest(String),
    Unauthorized,
    Forbidden,
    NotFound(&'static str),
    Conflict(String),
    Internal(String),
}

pub type AppResult<T> = Result<T, AppError>;

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            AppError::BadRequest(msg) => (StatusCode::BAD_REQUEST, msg),
            AppError::Unauthorized => (
                StatusCode::UNAUTHORIZED,
                String::from("Pleasen sign in to continue"),
            ),
            AppError::Forbidden => (
                StatusCode::FORBIDDEN,
                String::from("You don't have permission to perform this action"),
            ),
            AppError::NotFound(item) => (StatusCode::NOT_FOUND, format!("{item} not found")),
            AppError::Conflict(msg) => (StatusCode::CONFLICT, msg),
            AppError::Internal(msg) => {
                tracing::error!("internal error : {msg}");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    String::from("Something went wrong"),
                )
            }
        };

        (status, Json(json!({ "error": message }))).into_response()
    }
}

impl From<sqlx::Error> for AppError {
    fn from(err: sqlx::Error) -> Self {
        match &err {
            sqlx::Error::RowNotFound => AppError::NotFound("Record"),
            sqlx::Error::Database(db) if db.is_unique_violation() => {
                AppError::Conflict(String::from("Record already exists"))
            }
            sqlx::Error::Database(db) if db.is_check_violation() => {
                AppError::BadRequest(String::from("Invalid input"))
            }
            _ => AppError::Internal(err.to_string()),
        }
    }
}

pub fn one_of(value: &str, allowed: &[&str], field: &str) -> AppResult<()> {
    if allowed.contains(&value) {
        Ok(())
    } else {
        Err(AppError::BadRequest(format!(
            "{field} must be one of {}",
            allowed.join(", ")
        )))
    }
}

pub fn require(value: &str, field: &str) -> AppResult<()> {
    if value.trim().is_empty() {
        Err(AppError::BadRequest(format!("{field} is required")))
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    // blank text should be rejected
    fn blank_text_rejected() {
        assert!(require("  ", "Name").is_err());
        assert!(require("Sarah", "Name").is_ok());
    }

    #[test]
    // only listed values should pass
    fn only_listed_values_pass() {
        assert!(one_of("approved", &["pending", "approved"], "status").is_ok());
        assert!(one_of("rejected", &["pending", "approved"], "status").is_err());
    }
}
