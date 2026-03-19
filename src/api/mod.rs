use axum::Router;
use crate::state::AppState;

mod auth;
mod users;
mod exercises;
mod templates;
mod sessions;
mod sets;
mod progress;
pub mod error;
pub mod extractors;
pub mod response;

pub fn api_router(_state: AppState) -> Router<AppState> {
    Router::new()
        .nest("/auth", auth::router())
        .nest("/users", users::router())
        .nest("/exercises", exercises::router())
        .nest("/templates", templates::router())
        .nest("/sessions", sessions::router())
        .nest("/sets", sets::router())
        .nest("/progress", progress::router())
}
