use axum::{routing::get, Json, Router};
use axum::extract::{Query, State};
use serde::Deserialize;
use uuid::Uuid;
use crate::state::AppState;
use crate::models::progress::PersonalRecord;
use crate::models::body_metrics::{BodyMetric, MetricType, CreateBodyMetric};
use crate::db;
use crate::api::error::ApiError;
use crate::api::extractors::AuthUser;
use crate::api::response::ApiResponse;

#[derive(Deserialize)]
pub struct PrFilter {
    pub exercise_id: Option<Uuid>,
}

#[derive(Deserialize)]
pub struct VolumeFilter {
    pub exercise_id: Option<Uuid>,
    #[serde(default = "default_days")]
    pub days: i32,
}

fn default_days() -> i32 {
    30
}

#[derive(Deserialize)]
pub struct BodyMetricFilter {
    pub metric_type: Option<MetricType>,
}

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/prs", get(list_prs))
        .route("/volume", get(get_volume))
        .route("/bodymetrics", get(list_body_metrics).post(create_body_metric))
}

async fn list_prs(
    auth: AuthUser,
    State(state): State<AppState>,
    Query(filter): Query<PrFilter>,
) -> Result<Json<ApiResponse<Vec<PersonalRecord>>>, ApiError> {
    let prs = db::progress::get_personal_records(
        &state.pool,
        auth.user_id,
        filter.exercise_id,
    ).await?;
    Ok(ApiResponse::new(prs))
}

async fn get_volume(
    auth: AuthUser,
    State(state): State<AppState>,
    Query(filter): Query<VolumeFilter>,
) -> Result<Json<ApiResponse<Vec<db::progress::VolumeEntry>>>, ApiError> {
    let volume = db::progress::get_volume_over_time(
        &state.pool,
        auth.user_id,
        filter.exercise_id,
        filter.days,
    ).await?;
    Ok(ApiResponse::new(volume))
}

async fn list_body_metrics(
    auth: AuthUser,
    State(state): State<AppState>,
    Query(filter): Query<BodyMetricFilter>,
) -> Result<Json<ApiResponse<Vec<BodyMetric>>>, ApiError> {
    let metrics = db::body_metrics::list_body_metrics(
        &state.pool,
        auth.user_id,
        filter.metric_type.as_ref(),
    ).await?;
    Ok(ApiResponse::new(metrics))
}

async fn create_body_metric(
    auth: AuthUser,
    State(state): State<AppState>,
    Json(input): Json<CreateBodyMetric>,
) -> Result<Json<ApiResponse<BodyMetric>>, ApiError> {
    let metric = db::body_metrics::create_body_metric(
        &state.pool,
        auth.user_id,
        &input.metric_type,
        input.value,
        input.unit.as_deref().unwrap_or("kg"),
    ).await?;
    Ok(ApiResponse::new(metric))
}
