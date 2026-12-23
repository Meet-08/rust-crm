use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use serde::Deserialize;
use sqlx::AssertSqlSafe;

use crate::{
    error::{AppError, AppResult},
    models::{
        activities::{Activity, ActivityInput, SELECT_ACTIVITIES},
        auth::AuthUser,
    },
    state::AppState,
};

#[derive(Deserialize, Default)]
pub struct ActivityQuery {
    pub q: Option<String>,
    pub status: Option<String>,
    pub activity_type: Option<String>,
}

impl ActivityQuery {
    pub fn pattern(&self) -> String {
        match self.q.as_deref().map(str::trim) {
            Some(text) if !text.is_empty() => format!("%{text}%"),
            _ => "%".to_string(),
        }
    }
}

pub async fn list(
    State(state): State<AppState>,
    _user: AuthUser,
    Query(query): Query<ActivityQuery>,
) -> AppResult<Json<Vec<Activity>>> {
    let status = query.status.as_deref().filter(|s| !s.is_empty());
    let activity_type = query.activity_type.as_deref().filter(|t| !t.is_empty());

    let activities = sqlx::query_as::<_, Activity>(AssertSqlSafe(format!(
        "{SELECT_ACTIVITIES}
        WHERE (a.title ILIKE $1 OR a.related_to ILIKE $1)
            AND ($2::TEXT IS NULL OR a.status = $2)
            AND ($3::TEXT IS NULL OR a.activity_type = $3)
        ORDER BY a.due_at ASC NULLS LAST, a.created_at DESC"
    )))
    .bind(query.pattern())
    .bind(status)
    .bind(activity_type)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(activities))
}

pub async fn get_one(
    State(state): State<AppState>,
    _user: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<Json<Activity>> {
    Ok(Json(find(&state, id).await?))
}

pub async fn create(
    State(state): State<AppState>,
    user: AuthUser,
    Json(payload): Json<ActivityInput>,
) -> AppResult<(StatusCode, Json<Activity>)> {
    payload.validate()?;

    let id: i64 = sqlx::query_scalar(
        "INSERT INTO activities (title, related_to, activity_type, due_at, status, notes, created_by)
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        RETURNING id",
    )
    .bind(payload.title.trim())
    .bind(payload.related_to.trim())
    .bind(payload.activity_type)
    .bind(payload.due_at)
    .bind(payload.status)
    .bind(payload.notes.trim())
    .bind(user.user_id)
    .fetch_one(&state.db)
    .await?;

    Ok((StatusCode::CREATED, Json(find(&state, id).await?)))
}

pub async fn update(
    State(state): State<AppState>,
    _user: AuthUser,
    Path(id): Path<i64>,
    Json(payload): Json<ActivityInput>,
) -> AppResult<Json<Activity>> {
    payload.validate()?;

    let result = sqlx::query(
        "UPDATE activities
        SET title = $1, related_to = $2, activity_type = $3, due_at = $4, status = $5, notes = $6
        WHERE id = $7",
    )
    .bind(payload.title.trim())
    .bind(payload.related_to.trim())
    .bind(payload.activity_type)
    .bind(payload.due_at)
    .bind(payload.status)
    .bind(payload.notes.trim())
    .bind(id)
    .execute(&state.db)
    .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Activity"));
    }

    Ok(Json(find(&state, id).await?))
}

pub async fn complete(
    State(state): State<AppState>,
    _user: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<Json<Activity>> {
    let result = sqlx::query("UPDATE activities SET status = 'Completed' WHERE id = $1")
        .bind(id)
        .execute(&state.db)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Activity"));
    }

    Ok(Json(find(&state, id).await?))
}

pub async fn delete(
    State(state): State<AppState>,
    _user: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<StatusCode> {
    let result = sqlx::query("DELETE FROM activities WHERE id = $1")
        .bind(id)
        .execute(&state.db)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Activity"));
    }

    Ok(StatusCode::NO_CONTENT)
}

async fn find(state: &AppState, id: i64) -> AppResult<Activity> {
    sqlx::query_as::<_, Activity>(AssertSqlSafe(format!(
        "{SELECT_ACTIVITIES} WHERE a.id = $1"
    )))
    .bind(id)
    .fetch_optional(&state.db)
    .await?
    .ok_or(AppError::NotFound("Activity"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn activity_query_pattern_trims_or_wildcards() {
        let with_q = ActivityQuery {
            q: Some("  Acme  ".to_string()),
            ..Default::default()
        };
        assert_eq!(with_q.pattern(), "%Acme%");

        let empty = ActivityQuery::default();
        assert_eq!(empty.pattern(), "%");
    }
}
