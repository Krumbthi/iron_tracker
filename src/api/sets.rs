use axum::{routing::{post, put}, Json, Router};
use axum::extract::{Path, State};
use uuid::Uuid;
use crate::state::AppState;
use crate::models::set::{ExerciseSet, CreateSet, UpdateSet};
use crate::api::error::ApiError;
use crate::api::extractors::AuthUser;
use crate::api::response::ApiResponse;
use crate::db;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/sessions/{session_id}/sets", post(create_set))
        .route("/{id}", put(update_set).delete(delete_set))
}

async fn create_set(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(session_id): Path<Uuid>,
    Json(input): Json<CreateSet>,
) -> Result<Json<ApiResponse<ExerciseSet>>, ApiError> {
    let set = db::sets::create_set(
        &state.pool,
        session_id,
        input.exercise_id,
        input.set_number,
        &input.set_type,
        input.weight_kg,
        input.reps,
        input.rpe,
        input.rir,
    ).await?;
    Ok(ApiResponse::new(set))
}

async fn update_set(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateSet>,
) -> Result<Json<ApiResponse<ExerciseSet>>, ApiError> {
    let set = db::sets::update_set(
        &state.pool,
        id,
        input.weight_kg,
        input.reps,
        input.rpe,
        input.rir,
        input.set_type.as_ref(),
    ).await?;
    Ok(ApiResponse::new(set))
}

async fn delete_set(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<()>>, ApiError> {
    db::sets::delete_set(&state.pool, id).await?;
    Ok(ApiResponse::new(()))
}
