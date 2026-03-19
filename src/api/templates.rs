use axum::{routing::{get, post, delete}, Json, Router};
use axum::extract::{Path, State};
use serde::Serialize;
use uuid::Uuid;
use crate::state::AppState;
use crate::models::template::{WorkoutTemplate, CreateTemplate, UpdateTemplate, TemplateExercise, CreateTemplateExercise};
use crate::api::error::ApiError;
use crate::api::extractors::AuthUser;
use crate::api::response::ApiResponse;
use crate::db;

#[derive(Serialize)]
pub struct TemplateWithExercises {
    #[serde(flatten)]
    pub template: WorkoutTemplate,
    pub exercises: Vec<TemplateExercise>,
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/", get(list_templates).post(create_template))
        .route("/{id}", get(get_template).put(update_template).delete(delete_template))
        .route("/{id}/exercises", post(add_exercise))
        .route("/{id}/exercises/{exercise_id}", delete(remove_exercise))
}

async fn list_templates(
    auth: AuthUser,
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<Vec<WorkoutTemplate>>>, ApiError> {
    let templates = db::templates::list_templates(&state.pool, auth.user_id).await?;
    Ok(ApiResponse::new(templates))
}

async fn create_template(
    auth: AuthUser,
    State(state): State<AppState>,
    Json(input): Json<CreateTemplate>,
) -> Result<Json<ApiResponse<WorkoutTemplate>>, ApiError> {
    let template = db::templates::create_template(
        &state.pool,
        auth.user_id,
        &input.name,
        input.description.as_deref(),
    ).await?;
    Ok(ApiResponse::new(template))
}

async fn get_template(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<TemplateWithExercises>>, ApiError> {
    let template = db::templates::get_template(&state.pool, id)
        .await?
        .ok_or(ApiError::NotFound)?;
    let exercises = db::templates::list_template_exercises(&state.pool, id).await?;
    Ok(ApiResponse::new(TemplateWithExercises { template, exercises }))
}

async fn update_template(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(input): Json<UpdateTemplate>,
) -> Result<Json<ApiResponse<WorkoutTemplate>>, ApiError> {
    let template = db::templates::update_template(
        &state.pool,
        id,
        input.name,
        input.description,
    ).await?;
    Ok(ApiResponse::new(template))
}

async fn delete_template(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<ApiResponse<()>>, ApiError> {
    db::templates::delete_template(&state.pool, id).await?;
    Ok(ApiResponse::new(()))
}

async fn add_exercise(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(input): Json<CreateTemplateExercise>,
) -> Result<Json<ApiResponse<TemplateExercise>>, ApiError> {
    let exercise = db::templates::add_template_exercise(
        &state.pool,
        id,
        input.exercise_id,
        input.order_index,
        input.target_sets,
        input.target_reps,
        input.notes.as_deref(),
    ).await?;
    Ok(ApiResponse::new(exercise))
}

async fn remove_exercise(
    _auth: AuthUser,
    State(state): State<AppState>,
    Path((_template_id, exercise_id)): Path<(Uuid, Uuid)>,
) -> Result<Json<ApiResponse<()>>, ApiError> {
    db::templates::remove_template_exercise(&state.pool, exercise_id).await?;
    Ok(ApiResponse::new(()))
}
