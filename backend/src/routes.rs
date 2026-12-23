use axum::{Router, routing};
use tower_http::{
    cors::CorsLayer,
    services::{ServeDir, ServeFile},
    trace::TraceLayer,
};

use crate::{
    handlers::{
        activities, auth, customers, dashboard, deals, health::health, leads, report, users,
    },
    state::AppState,
};

pub fn router(state: AppState, static_dir: Option<String>) -> Router {
    let api = Router::new()
        .route("/health", routing::get(health))
        .route("/auth/login", routing::post(auth::login))
        .route("/auth/me", routing::get(auth::me).put(auth::update_me))
        .route("/auth/password", routing::put(auth::change_password))
        .route("/users", routing::get(users::list).post(users::create))
        .route("/users/{id}", routing::delete(users::delete))
        .route("/leads", routing::get(leads::list).post(leads::create))
        .route(
            "/leads/{id}",
            routing::get(leads::get_one)
                .delete(leads::delete)
                .put(leads::update),
        )
        .route("/leads/{id}/convert", routing::put(leads::convert))
        .route(
            "/customers",
            routing::get(customers::list).post(customers::create),
        )
        .route(
            "/customers/{id}",
            routing::get(customers::get_one)
                .put(customers::update)
                .delete(customers::delete),
        )
        .route("/deals", routing::get(deals::list).post(deals::create))
        .route(
            "/deals/{id}",
            routing::get(deals::get_one)
                .delete(deals::delete)
                .put(deals::update),
        )
        .route(
            "/activities",
            routing::get(activities::list).post(activities::create),
        )
        .route(
            "/activities/{id}",
            routing::get(activities::get_one)
                .put(activities::update)
                .delete(activities::delete),
        )
        .route(
            "/activities/{id}/complete",
            routing::put(activities::complete),
        )
        .route("/reports", routing::get(report::list).post(report::create))
        .route("/reports/{id}", routing::get(report::get_one))
        .route("/reports/{id}/csv", routing::get(report::csv))
        .route("/dashboard", routing::get(dashboard::summary));

    let mut app = Router::new().nest("/api", api);

    if let Some(dir) = static_dir {
        let index = format!("{}/index.html", dir);
        app = app.fallback_service(ServeDir::new(dir).not_found_service(ServeFile::new(index)));
    }

    app.layer(CorsLayer::permissive())
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}
