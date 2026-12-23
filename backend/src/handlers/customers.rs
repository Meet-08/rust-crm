use axum::{
    Json,
    extract::{Path, Query, State},
};

use crate::{
    error::{AppError, AppResult},
    handlers::SearchQuery,
    models::{
        auth::AuthUser,
        customers::{Customer, CustomerInput},
    },
    state::AppState,
};

pub async fn list(
    State(state): State<AppState>,
    _user: AuthUser,
    Query(query): Query<SearchQuery>,
) -> AppResult<Json<Vec<Customer>>> {
    let customers = sqlx::query_as::<_, Customer>(
        "SELECT * FROM customers 
        WHERE email ILIKE $1 OR name ILIKE $1 OR company ILIKE $1
        ORDER BY created_at DESC",
    )
    .bind(query.pattern())
    .fetch_all(&state.db)
    .await?;

    Ok(Json(customers))
}

pub async fn get_one(
    State(state): State<AppState>,
    _user: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<Json<Customer>> {
    let customer = sqlx::query_as::<_, Customer>("SELECT * FROM customers WHERE id = $1")
        .bind(id)
        .fetch_optional(&state.db)
        .await?
        .ok_or(AppError::NotFound("Customer"))?;

    Ok(Json(customer))
}

pub async fn create(
    State(state): State<AppState>,
    _user: AuthUser,
    Json(payload): Json<CustomerInput>,
) -> AppResult<Json<Customer>> {
    let customer = sqlx::query_as::<_, Customer>(
        "INSERT INTO customers (name, company, email, phone, notes)
         VALUES ($1, $2, $3, $4, $5) 
         RETURNING *",
    )
    .bind(payload.name)
    .bind(payload.company)
    .bind(payload.email)
    .bind(payload.phone)
    .bind(payload.notes)
    .fetch_one(&state.db)
    .await?;

    Ok(Json(customer))
}

pub async fn update(
    State(state): State<AppState>,
    _user: AuthUser,
    Path(id): Path<i64>,
    Json(payload): Json<CustomerInput>,
) -> AppResult<Json<Customer>> {
    let customer = sqlx::query_as::<_, Customer>(
        "UPDATE customers SET name = $1, company = $2, email = $3, phone = $4, notes = $5
         WHERE id = $6
         RETURNING *",
    )
    .bind(payload.name)
    .bind(payload.company)
    .bind(payload.email)
    .bind(payload.phone)
    .bind(payload.notes)
    .bind(id)
    .fetch_optional(&state.db)
    .await?
    .ok_or(AppError::NotFound("Customer"))?;

    Ok(Json(customer))
}

pub async fn delete(
    State(state): State<AppState>,
    _user: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<()> {
    let result = sqlx::query("DELETE FROM customers WHERE id = $1")
        .bind(id)
        .execute(&state.db)
        .await?
        .rows_affected();

    if result == 0 {
        return Err(AppError::NotFound("Customer"));
    }

    Ok(())
}
