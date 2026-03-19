use leptos::prelude::*;
use uuid::Uuid;
use crate::models::exercise::{Exercise, MuscleGroup, Equipment};

#[server]
pub async fn get_exercises(
    muscle_group: Option<MuscleGroup>,
    equipment: Option<Equipment>,
) -> Result<Vec<Exercise>, ServerFnError> {
    let state = expect_context::<crate::state::AppState>();
    crate::db::exercises::list_exercises(
        &state.pool,
        None,
        muscle_group.as_ref(),
        equipment.as_ref(),
    )
    .await
    .map_err(|e| ServerFnError::new(format!("Database error: {}", e)))
}

#[server]
pub async fn get_exercise_detail(id: Uuid) -> Result<Option<Exercise>, ServerFnError> {
    let state = expect_context::<crate::state::AppState>();
    crate::db::exercises::get_exercise(&state.pool, id)
        .await
        .map_err(|e| ServerFnError::new(format!("Database error: {}", e)))
}
