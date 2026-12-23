use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};
use sqlx::AssertSqlSafe;

use crate::{
    error::{AppError, AppResult},
    handlers::SearchQuery,
    models::{
        auth::AuthUser,
        deals::{Deal, DealInput, SELECT_DEALS},
    },
    state::AppState,
};

pub async fn list(
    State(state): State<AppState>,
    _user: AuthUser,
    Query(q): Query<SearchQuery>,
) -> AppResult<Json<Vec<Deal>>> {
    let stage = q.stage.clone().filter(|s| !s.is_empty());
    let deals = sqlx::query_as::<_, Deal>(AssertSqlSafe(format!(
        "{} WHERE (d.name ILIKE $1 OR COALESCE(c.name, '') ILIKE $1)
            AND ($2::TEXT IS NULL OR d.stage = $2)
            ORDER BY d.created_at DESC",
        SELECT_DEALS
    )))
    .bind(q.pattern())
    .bind(stage)
    .fetch_all(&state.db)
    .await?;

    Ok(Json(deals))
}

pub async fn get_one(
    State(state): State<AppState>,
    _user: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<Json<Deal>> {
    Ok(Json(find(&state, id).await?))
}

pub async fn create(
    State(state): State<AppState>,
    _user: AuthUser,
    Json(payload): Json<DealInput>,
) -> AppResult<(StatusCode, Json<Deal>)> {
    payload.validate()?;

    let id: i64 = sqlx::query_scalar(
        "INSERT INTO deals (name, customer_id, amount, stage, expected_close)
        VALUES ($1, $2, $3, $4, $5)
        RETURNING id",
    )
    .bind(payload.name.trim())
    .bind(payload.customer_id)
    .bind(payload.amount)
    .bind(payload.stage)
    .bind(payload.expected_close)
    .fetch_one(&state.db)
    .await?;

    Ok((StatusCode::CREATED, Json(find(&state, id).await?)))
}

pub async fn update(
    State(state): State<AppState>,
    _user: AuthUser,
    Path(id): Path<i64>,
    Json(payload): Json<DealInput>,
) -> AppResult<Json<Deal>> {
    payload.validate()?;

    let result = sqlx::query(
        "UPDATE deals SET name = $1, customer_id = $2, amount = $3, stage = $4, expected_close = $5
        WHERE id = $6",
    )
    .bind(payload.name.trim())
    .bind(payload.customer_id)
    .bind(payload.amount)
    .bind(payload.stage)
    .bind(payload.expected_close)
    .bind(id)
    .execute(&state.db)
    .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Deal"));
    }

    Ok(Json(find(&state, id).await?))
}

pub async fn delete(
    State(state): State<AppState>,
    _user: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<()> {
    let result = sqlx::query("DELETE FROM deals WHERE id = $1")
        .bind(id)
        .execute(&state.db)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Deal"));
    }

    Ok(())
}

async fn find(state: &AppState, id: i64) -> AppResult<Deal> {
    sqlx::query_as::<_, Deal>(AssertSqlSafe(format!("{} WHERE d.id = $1", SELECT_DEALS)))
        .bind(id)
        .fetch_optional(&state.db)
        .await?
        .ok_or(AppError::NotFound("Deal"))
}
