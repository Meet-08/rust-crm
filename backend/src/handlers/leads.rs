use axum::{
    Json,
    extract::{Path, Query, State},
    http::StatusCode,
};

use crate::{
    error::{AppError, AppResult},
    handlers::SearchQuery,
    models::{
        auth::AuthUser,
        customers::Customer,
        leads::{Lead, LeadInput},
    },
    state::AppState,
};

pub async fn list(
    State(state): State<AppState>,
    _user: AuthUser,
    Query(query): Query<SearchQuery>,
) -> AppResult<Json<Vec<Lead>>> {
    let leads = sqlx::query_as::<_, Lead>(
        "SELECT * FROM leads 
        WHERE name ILIKE $1 OR company ILIKE $1 OR email LIKE $1
        ORDER BY id",
    )
    .bind(query.pattern())
    .fetch_all(&state.db)
    .await?;

    Ok(Json(leads))
}

pub async fn get_one(
    State(state): State<AppState>,
    _user: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<Json<Lead>> {
    Ok(Json(find(&state, id).await?))
}

pub async fn create(
    State(state): State<AppState>,
    _user: AuthUser,
    Json(payload): Json<LeadInput>,
) -> AppResult<(StatusCode, Json<Lead>)> {
    payload.validate()?;

    let lead = sqlx::query_as::<_, Lead>(
        "INSERT INTO leads (name, phone, email, company, stage, status, source) 
        VALUES ($1, $2, $3, $4, $5, $6, $7) 
        RETURNING *",
    )
    .bind(&payload.name.trim())
    .bind(&payload.phone.trim())
    .bind(&payload.email.trim())
    .bind(&payload.company.trim())
    .bind(&payload.stage)
    .bind(&payload.status)
    .bind(&payload.source)
    .fetch_one(&state.db)
    .await?;

    Ok((StatusCode::CREATED, Json(lead)))
}

pub async fn update(
    State(state): State<AppState>,
    _user: AuthUser,
    Path(id): Path<i64>,
    Json(payload): Json<LeadInput>,
) -> AppResult<Json<Lead>> {
    payload.validate()?;

    let lead = sqlx::query_as::<_, Lead>(
        "UPDATE leads SET name = $2, phone = $3, email = $4, company = $5, stage = $6, status = $7, source = $8 WHERE id = $1 RETURNING *",
    )
    .bind(id)
    .bind(&payload.name.trim())
    .bind(&payload.phone.trim())
    .bind(&payload.email.trim())
    .bind(&payload.company.trim())
    .bind(&payload.stage)
    .bind(&payload.status)
    .bind(&payload.source)
    .fetch_optional(&state.db)
    .await?
    .ok_or(AppError::NotFound("Lead"))?;

    Ok(Json(lead))
}

pub async fn delete(
    State(state): State<AppState>,
    _user: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<StatusCode> {
    let result = sqlx::query("DELETE FROM leads WHERE id = $1")
        .bind(id)
        .execute(&state.db)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Lead"));
    }

    Ok(StatusCode::NO_CONTENT)
}

pub async fn convert(
    State(state): State<AppState>,
    _user: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<(StatusCode, Json<Customer>)> {
    let mut tx = state.db.begin().await?;

    let lead = sqlx::query_as::<_, Lead>("DELETE FROM leads WHERE id = $1 RETURNING *")
        .bind(id)
        .fetch_optional(&mut *tx)
        .await?
        .ok_or(AppError::NotFound("Lead"))?;

    let customers = sqlx::query_as::<_, Customer>(
        "INSERT INTO customers (name, phone, email, company, notes) 
        VALUES ($1, $2, $3, $4, 'Converted from lead') RETURNING *",
    )
    .bind(&lead.name)
    .bind(&lead.phone)
    .bind(&lead.email)
    .bind(&lead.company)
    .fetch_one(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok((StatusCode::CREATED, Json(customers)))
}

async fn find(state: &AppState, id: i64) -> AppResult<Lead> {
    sqlx::query_as::<_, Lead>("SELECT * FROM leads WHERE id = $1")
        .bind(id)
        .fetch_optional(&state.db)
        .await?
        .ok_or(AppError::NotFound("Lead"))
}
