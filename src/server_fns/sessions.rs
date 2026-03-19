use leptos::prelude::*;
use uuid::Uuid;
use crate::models::session::WorkoutSession;
use crate::models::set::ExerciseSet;

#[server]
pub async fn start_workout(
    user_id: Uuid,
    template_id: Option<Uuid>,
    name: Option<String>,
) -> Result<WorkoutSession, ServerFnError> {
    let state = expect_context::<crate::state::AppState>();
    crate::db::sessions::create_session(&state.pool, user_id, template_id, name)
        .await
        .map_err(|e| ServerFnError::new(format!("Database error: {}", e)))
}

#[server]
pub async fn get_sessions(user_id: Uuid) -> Result<Vec<WorkoutSession>, ServerFnError> {
    let state = expect_context::<crate::state::AppState>();
    crate::db::sessions::list_sessions(&state.pool, user_id)
        .await
        .map_err(|e| ServerFnError::new(format!("Database error: {}", e)))
}

#[server]
pub async fn get_session(id: Uuid) -> Result<Option<WorkoutSession>, ServerFnError> {
    let state = expect_context::<crate::state::AppState>();
    crate::db::sessions::get_session(&state.pool, id)
        .await
        .map_err(|e| ServerFnError::new(format!("Database error: {}", e)))
}

#[server]
pub async fn get_session_sets(session_id: Uuid) -> Result<Vec<ExerciseSet>, ServerFnError> {
    let state = expect_context::<crate::state::AppState>();
    crate::db::sets::list_sets_for_session(&state.pool, session_id)
        .await
        .map_err(|e| ServerFnError::new(format!("Database error: {}", e)))
}

#[server]
pub async fn complete_workout(id: Uuid) -> Result<WorkoutSession, ServerFnError> {
    let state = expect_context::<crate::state::AppState>();
    crate::db::sessions::complete_session(&state.pool, id)
        .await
        .map_err(|e| ServerFnError::new(format!("Database error: {}", e)))
}

#[server]
pub async fn abandon_workout(id: Uuid) -> Result<WorkoutSession, ServerFnError> {
    let state = expect_context::<crate::state::AppState>();
    crate::db::sessions::abandon_session(&state.pool, id)
        .await
        .map_err(|e| ServerFnError::new(format!("Database error: {}", e)))
}
