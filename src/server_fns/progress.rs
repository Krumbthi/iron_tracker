use leptos::prelude::*;
use uuid::Uuid;
use crate::models::progress::PersonalRecord;
use crate::models::body_metrics::{BodyMetric, MetricType, CreateBodyMetric};

#[server]
pub async fn get_personal_records(
    user_id: Uuid,
    exercise_id: Option<Uuid>,
) -> Result<Vec<PersonalRecord>, ServerFnError> {
    let state = expect_context::<crate::state::AppState>();
    crate::db::progress::get_personal_records(&state.pool, user_id, exercise_id)
        .await
        .map_err(|e| ServerFnError::new(format!("Database error: {}", e)))
}

#[server]
pub async fn get_body_metrics(
    user_id: Uuid,
    metric_type: Option<MetricType>,
) -> Result<Vec<BodyMetric>, ServerFnError> {
    let state = expect_context::<crate::state::AppState>();
    crate::db::body_metrics::list_body_metrics(&state.pool, user_id, metric_type.as_ref())
        .await
        .map_err(|e| ServerFnError::new(format!("Database error: {}", e)))
}

#[server]
pub async fn log_body_metric(
    user_id: Uuid,
    input: CreateBodyMetric,
) -> Result<BodyMetric, ServerFnError> {
    let state = expect_context::<crate::state::AppState>();
    crate::db::body_metrics::create_body_metric(
        &state.pool,
        user_id,
        &input.metric_type,
        input.value,
        input.unit.as_deref().unwrap_or("kg"),
    )
    .await
    .map_err(|e| ServerFnError::new(format!("Database error: {}", e)))
}
