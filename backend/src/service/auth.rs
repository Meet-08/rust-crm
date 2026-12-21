use crate::{
    config::Config,
    error::{AppError, AppResult},
    models::auth::Claims,
};
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use chrono::{Duration, Utc};
use jsonwebtoken::{EncodingKey, Header, encode};
use sqlx::PgPool;

const TOKEN_LIFETIME_HOURS: i64 = 24;

// ----- Hashing & Verification -----
pub fn hash_password(password: &str) -> AppResult<String> {
    Argon2::default()
        .hash_password(password.as_bytes())
        .map(|hash| hash.to_string())
        .map_err(|e| AppError::Internal(e.to_string()))
}

pub fn verify_password(password: &str, stored_hash: &str) -> bool {
    match PasswordHash::new(stored_hash) {
        Ok(parsed) => Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok(),
        Err(_) => false,
    }
}

// ----- Tokens -----
pub fn create_token(user_id: i64, role: &str, secret: &str) -> AppResult<String> {
    let expires = Utc::now() + Duration::hours(TOKEN_LIFETIME_HOURS);
    let claims = Claims {
        sub: user_id,
        role: role.to_string(),
        exp: expires.timestamp() as usize,
    };

    let key = EncodingKey::from_secret(secret.as_bytes())
        .map_err(|e| AppError::Internal(e.to_string()))?;

    encode(&Header::default(), &claims, &key).map_err(|e| AppError::Internal(e.to_string()))
}

pub async fn create_first_admin(db: &PgPool, config: &Config) -> AppResult<()> {
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users WHERE email = $1")
        .bind(&config.admin_email)
        .fetch_one(db)
        .await?;

    if count > 0 {
        return Ok(());
    }

    let hash = hash_password(&config.admin_password).unwrap();

    sqlx::query(
        "INSERT INTO users (name, email, password_hash, role)
        VALUES($1, $2, $3, $4)",
    )
    .bind(&config.admin_name)
    .bind(&config.admin_email)
    .bind(&hash)
    .bind("admin")
    .execute(db)
    .await?;

    tracing::info!("Created first admin user {}", config.admin_email);
    Ok(())
}
