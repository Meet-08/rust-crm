use axum::{
    Json,
    extract::{Path, State},
    http::{StatusCode, header},
    response::IntoResponse,
};
use sqlx::AssertSqlSafe;

use crate::{
    error::{AppError, AppResult},
    models::{
        auth::AuthUser,
        deals::{Deal, SELECT_DEALS},
        report::{Report, ReportInput, ReportWithSummary, SELECT_REPORT, Summary},
    },
    state::AppState,
};

pub async fn list(State(state): State<AppState>, _user: AuthUser) -> AppResult<Json<Vec<Report>>> {
    let reports = sqlx::query_as::<_, Report>(AssertSqlSafe(format!(
        "{SELECT_REPORT} ORDER BY r.created_at DESC"
    )))
    .fetch_all(&state.db)
    .await?;

    Ok(Json(reports))
}

pub async fn create(
    State(state): State<AppState>,
    user: AuthUser,
    Json(payload): Json<ReportInput>,
) -> AppResult<(StatusCode, Json<Report>)> {
    payload.validate()?;

    let id: i64 = sqlx::query_scalar(
        "INSERT INTO reports (title, date_from, date_to, created_by)
        VALUES ($1, $2, $3, $4)
        RETURNING id",
    )
    .bind(payload.title.trim())
    .bind(payload.date_from)
    .bind(payload.date_to)
    .bind(user.user_id)
    .fetch_one(&state.db)
    .await?;

    Ok((StatusCode::CREATED, Json(find(&state, id).await?)))
}

pub async fn get_one(
    State(state): State<AppState>,
    _user: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<Json<ReportWithSummary>> {
    let report = find(&state, id).await?;

    let summary = sqlx::query_as::<_, Summary>(
        "SELECT
            (SELECT COUNT(*) FROM leads WHERE created_at::DATE BETWEEN $1 AND $2) AS new_leads,
            (SELECT COUNT(*) FROM customers WHERE created_at::DATE BETWEEN $1 AND $2) AS new_customers,
            (SELECT COUNT(*) FROM deals WHERE stage = 'Won' AND COALESCE(expected_close, created_at::DATE) BETWEEN $1 AND $2) AS deals_won,
            (SELECT COUNT(*) FROM deals WHERE stage = 'Lost' AND COALESCE(expected_close, created_at::DATE) BETWEEN $1 AND $2) AS deals_lost,
            (SELECT COALESCE(SUM(amount), 0)::DOUBLE PRECISION FROM deals WHERE stage = 'Won' AND COALESCE(expected_close, created_at::DATE) BETWEEN $1 AND $2) AS revenue_won",
    )
    .bind(report.date_from)
    .bind(report.date_to)
    .fetch_one(&state.db)
    .await?;

    Ok(Json(ReportWithSummary { report, summary }))
}

pub async fn csv(
    State(state): State<AppState>,
    _user: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<impl IntoResponse> {
    let report = find(&state, id).await?;

    let deals = sqlx::query_as::<_, Deal>(AssertSqlSafe(format!(
        "{} WHERE d.created_at::DATE BETWEEN $1 AND $2
        ORDER BY d.created_at",
        SELECT_DEALS
    )))
    .bind(report.date_from)
    .bind(report.date_to)
    .fetch_all(&state.db)
    .await?;

    let mut body = String::from("Deal,Customer,Amount,Stage,Expected close,Created At\n");

    for deal in deals {
        body.push_str(&format!(
            "{},{},{:.2},{},{},{}\n",
            csv_field(&deal.name),
            csv_field(deal.customer_name.as_deref().unwrap_or("")),
            deal.amount,
            deal.stage,
            deal.expected_close
                .map(|d| d.to_string())
                .unwrap_or_default(),
            deal.created_at.date_naive()
        ));
    }

    let filename = format!("attachment; filename=\"report-{id}.csv\"");
    Ok((
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8".to_string()),
            (header::CONTENT_DISPOSITION, filename),
        ],
        body,
    ))
}

async fn find(state: &AppState, id: i64) -> AppResult<Report> {
    sqlx::query_as::<_, Report>(AssertSqlSafe(format!("{SELECT_REPORT} WHERE r.id = $1")))
        .bind(id)
        .fetch_optional(&state.db)
        .await?
        .ok_or(AppError::NotFound("Report"))
}

fn csv_field(val: &str) -> String {
    format!("\"{}\"", val.replace('"', "\"\""))
}
