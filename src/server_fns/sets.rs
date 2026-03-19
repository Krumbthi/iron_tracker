use leptos::prelude::*;
use uuid::Uuid;
use rust_decimal::Decimal;
use crate::models::set::{ExerciseSet, SetType};

#[server]
pub async fn log_set(
    session_id: Uuid,
    exercise_id: Uuid,
    set_number: i32,
    set_type: SetType,
    weight_kg: Option<Decimal>,
    reps: Option<i32>,
    rpe: Option<Decimal>,
    rir: Option<i32>,
) -> Result<ExerciseSet, ServerFnError> {
    let state = expect_context::<crate::state::AppState>();
    crate::db::sets::create_set(
        &state.pool,
        session_id,
        exercise_id,
        set_number,
        &set_type,
        weight_kg,
        reps,
        rpe,
        rir,
    )
    .await
    .map_err(|e| ServerFnError::new(format!("Database error: {}", e)))
}

#[server]
pub async fn update_set_data(
    id: Uuid,
    weight_kg: Option<Decimal>,
    reps: Option<i32>,
    rpe: Option<Decimal>,
    rir: Option<i32>,
    set_type: Option<SetType>,
) -> Result<ExerciseSet, ServerFnError> {
    let state = expect_context::<crate::state::AppState>();
    crate::db::sets::update_set(&state.pool, id, weight_kg, reps, rpe, rir, set_type.as_ref())
        .await
        .map_err(|e| ServerFnError::new(format!("Database error: {}", e)))
}

#[server]
pub async fn delete_set(id: Uuid) -> Result<(), ServerFnError> {
    let state = expect_context::<crate::state::AppState>();
    crate::db::sets::delete_set(&state.pool, id)
        .await
        .map_err(|e| ServerFnError::new(format!("Database error: {}", e)))
}
