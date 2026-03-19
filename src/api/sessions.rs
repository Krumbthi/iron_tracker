use axum::{routing::{get, post, put}, Json, Router};
use axum::extract::{Path, State};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::state::AppState;
use crate::models::session::{WorkoutSession, CreateSession};
use crate::models::set::ExerciseSet;
use crate::api::error::ApiError;
use crate::api::extractors::AuthUser;
use crate::api::response::ApiResponse;
use crate::db;

#[derive(Serialize)]
pub struct SessionWithSets {
    #[serde(flatten)]
    pub session: WorkoutSession,
    pub sets: Vec<ExerciseSet>,
}

#[derive(Deserialize)]
pub struct UpdateNotes {
    pub notes: String,
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", post(create_session).get(list_sessions))
        .route("/{id}", get(get_session))
        .route("/{id}/complete", put(complete_session))
        .route("/{id}/abandon", put(abandon_session))
        .route("/{id}/notes", put(update_notes))
}

async fn create_session(
    auth: AuthUser,
    State(state): State<AppState>,
    Json(input): Json<CreateSession>,
) -> Result<Json<ApiResponse<WorkoutSession>>, ApiError> {
    let session = db::sessions::create_session(
        &state.pool,
        auth.user_id,
        input.template_id,
        input.name,
    ).await?;
    Ok(ApiResponse::new(session))
}

async fn list_sessions(
    auth: AuthUser,
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<Vec<WorkoutSession>>>, ApiError> {
    let sessions = db::sessions::list_sessions(&state.pool, auth.user_id).await?;
    Ok(ApiResponse::new(sessions))
}

async fn get_session(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<SessionWithSets>>, ApiError> {
    let session = db::sessions::get_session(&state.pool, id)
        .await?
        .ok_or(ApiError::NotFound)?;
    let sets = db::sets::list_sets_for_session(&state.pool, id).await?;
    Ok(ApiResponse::new(SessionWithSets { session, sets }))
}

async fn complete_session(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<WorkoutSession>>, ApiError> {
    let session = db::sessions::complete_session(&state.pool, id).await?;
    Ok(ApiResponse::new(session))
}

async fn abandon_session(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<WorkoutSession>>, ApiError> {
    let session = db::sessions::abandon_session(&state.pool, id).await?;
    Ok(ApiResponse::new(session))
}

async fn update_notes(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateNotes>,
) -> Result<Json<ApiResponse<WorkoutSession>>, ApiError> {
    let session = db::sessions::update_session_notes(&state.pool, id, input.notes).await?;
    Ok(ApiResponse::new(session))
}
