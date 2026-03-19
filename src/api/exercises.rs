use axum::{routing::get, Json, Router};
use axum::extract::{Path, Query, State};
use uuid::Uuid;
use crate::state::AppState;
use crate::models::exercise::{Exercise, CreateExercise, ExerciseFilter};
use crate::api::error::ApiError;
use crate::api::extractors::AuthUser;
use crate::api::response::ApiResponse;
use crate::db;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(list_exercises).post(create_exercise))
        .route("/{id}", get(get_exercise))
}

async fn list_exercises(
    auth: AuthUser,
    State(state): State<AppState>,
    Query(filter): Query<ExerciseFilter>,
) -> Result<Json<ApiResponse<Vec<Exercise>>>, ApiError> {
    let exercises = db::exercises::list_exercises(
        &state.pool,
        Some(auth.user_id),
        filter.muscle_group.as_ref(),
        filter.equipment.as_ref(),
    ).await?;
    Ok(ApiResponse::new(exercises))
}

async fn get_exercise(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<Exercise>>, ApiError> {
    let exercise = db::exercises::get_exercise(&state.pool, id)
        .await?
        .ok_or(ApiError::NotFound)?;
    Ok(ApiResponse::new(exercise))
}

async fn create_exercise(
    auth: AuthUser,
    State(state): State<AppState>,
    Json(input): Json<CreateExercise>,
) -> Result<Json<ApiResponse<Exercise>>, ApiError> {
    let exercise = db::exercises::create_exercise(
        &state.pool,
        auth.user_id,
        &input.name,
        &input.muscle_group,
        &input.equipment,
        &input.exercise_type,
        input.instructions.as_deref(),
    ).await?;
    Ok(ApiResponse::new(exercise))
}
