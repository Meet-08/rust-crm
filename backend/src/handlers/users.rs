use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use sqlx::AssertSqlSafe;

use crate::{
    error::{AppError, AppResult, one_of, require},
    models::{
        auth::AuthUser,
        users::{NewUser, USER_COLUMNS, User},
    },
    service::auth::hash_password,
    state::AppState,
};

pub async fn list(State(state): State<AppState>, _user: AuthUser) -> AppResult<Json<Vec<User>>> {
    let users = sqlx::query_as::<_, User>(AssertSqlSafe(format!(
        "SELECT {} FROM users ORDER BY name",
        USER_COLUMNS
    )))
    .fetch_all(&state.db)
    .await?;

    Ok(Json(users))
}

pub async fn create(
    State(state): State<AppState>,
    user: AuthUser,
    Json(input): Json<NewUser>,
) -> AppResult<(StatusCode, Json<User>)> {
    user.require_admin()?;

    require(&input.name, "name")?;
    require(&input.email, "email")?;
    one_of(&input.role, &["admin", "member"], "role")?;

    if input.password.len() < 8 {
        return Err(AppError::BadRequest(
            "Password must be at least 8 characters".to_string(),
        ));
    }

    let created = sqlx::query_as::<_, User>(AssertSqlSafe(format!(
        "INSERT INTO users (name, email, password_hash, role) VALUES ($1, $2, $3, $4) RETURNING {USER_COLUMNS}"
    )))
    .bind(input.name.trim())
    .bind(input.email.trim().to_lowercase())
    .bind(hash_password(&input.password)?)
    .bind(input.role)
    .fetch_one(&state.db)
    .await?;

    Ok((StatusCode::CREATED, Json(created)))
}

pub async fn delete(
    State(state): State<AppState>,
    user: AuthUser,
    Path(id): Path<i64>,
) -> AppResult<StatusCode> {
    user.require_admin()?;

    if user.user_id == id {
        return Err(AppError::BadRequest(
            "You cannot delete yourself".to_string(),
        ));
    }

    let result = sqlx::query("DELETE FROM users WHERE id = $1")
        .bind(id)
        .execute(&state.db)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("User not found".into()));
    }

    Ok(StatusCode::NO_CONTENT)
}
