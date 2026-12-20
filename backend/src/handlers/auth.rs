use axum::{Json, extract::State, http::StatusCode};
use serde::{Deserialize, Serialize};
use sqlx::{AssertSqlSafe, prelude::FromRow};

use crate::{
    auth::{AuthUser, create_token, hash_password, verify_password},
    error::{AppError, AppResult, require},
    handlers::users::{USER_COLUMNS, User},
    state::AppState,
};

#[derive(Deserialize)]
pub struct LoginInput {
    pub email: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct LoginResponse {
    pub token: String,
    pub user: User,
}

#[derive(FromRow)]
pub struct UserWithHash {
    id: i64,
    role: String,
    password_hash: String,
}

#[derive(Deserialize)]
pub struct UpdateMeInput {
    pub name: String,
}

#[derive(Deserialize)]
pub struct ChangePasswordInput {
    pub current_password: String,
    pub new_password: String,
}

pub async fn login(
    State(state): State<AppState>,
    Json(input): Json<LoginInput>,
) -> AppResult<Json<LoginResponse>> {
    let email = input.email.trim().to_lowercase();

    let found = sqlx::query_as::<_, UserWithHash>(
        "SELECT id, role, password_hash FROM users WHERE email = $1",
    )
    .bind(&email)
    .fetch_optional(&state.db)
    .await?;

    let found = match found {
        Some(u) if verify_password(&input.password, &u.password_hash) => u,
        _ => return Err(AppError::BadRequest("Incorrect email or password".into())),
    };

    let token = create_token(found.id, &found.role, &state.jwt_secret)?;

    let user = find_user(&state, found.id).await?;

    Ok(Json(LoginResponse { user, token }))
}

pub async fn me(State(state): State<AppState>, user: AuthUser) -> AppResult<Json<User>> {
    Ok(Json(find_user(&state, user.user_id).await?))
}

pub async fn update_me(
    State(state): State<AppState>,
    user: AuthUser,
    Json(input): Json<UpdateMeInput>,
) -> AppResult<Json<User>> {
    require(&input.name, "Name")?;

    let updated = sqlx::query_as::<_, User>(AssertSqlSafe(format!(
        "UPDATE users SET name = $1 WHERE id = $2 RETURNING {}",
        USER_COLUMNS
    )))
    .bind(input.name.trim())
    .bind(user.user_id)
    .fetch_one(&state.db)
    .await?;

    Ok(Json(updated))
}

pub async fn change_password(
    State(state): State<AppState>,
    user: AuthUser,
    Json(input): Json<ChangePasswordInput>,
) -> AppResult<StatusCode> {
    if input.new_password.len() < 8 {
        return Err(AppError::BadRequest(
            "Password must be at least 8 characters long".into(),
        ));
    }

    let current_hash: String = sqlx::query_scalar("SELECT password_hash FROM users WHERE id = $1")
        .bind(user.user_id)
        .fetch_one(&state.db)
        .await?;

    if !verify_password(&input.current_password, &current_hash) {
        return Err(AppError::BadRequest("Incorrect current password".into()));
    }

    sqlx::query("UPDATE users SET password_hash = $1 WHERE id = $2")
        .bind(hash_password(&input.new_password)?)
        .bind(user.user_id)
        .execute(&state.db)
        .await?;

    Ok(StatusCode::NO_CONTENT)
}

async fn find_user(state: &AppState, id: i64) -> AppResult<User> {
    sqlx::query_as::<_, User>(AssertSqlSafe(format!(
        "SELECT {} FROM users WHERE id = $1",
        USER_COLUMNS
    )))
    .bind(id)
    .fetch_optional(&state.db)
    .await?
    .ok_or(AppError::Unauthorized)
}
