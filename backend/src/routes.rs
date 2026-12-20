use axum::{Router, routing};
use tower_http::{cors::CorsLayer, trace::TraceLayer};

use crate::{
    handlers::{auth, health::health, users},
    state::AppState,
};

pub fn router(state: AppState) -> Router {
    let api = Router::new()
        .route("/health", routing::get(health))
        .route("/auth/login", routing::post(auth::login))
        .route("/auth/me", routing::get(auth::me).put(auth::update_me))
        .route("/auth/password", routing::put(auth::change_password))
        .route("/users", routing::get(users::list).post(users::create))
        .route("/users/{id}", routing::delete(users::delete));

    Router::new()
        .nest("/api", api)
        .layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
