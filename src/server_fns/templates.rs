use leptos::prelude::*;
use uuid::Uuid;
use crate::models::template::{WorkoutTemplate, TemplateExercise};

#[server]
pub async fn get_templates(user_id: Uuid) -> Result<Vec<WorkoutTemplate>, ServerFnError> {
    let state = expect_context::<crate::state::AppState>();
    crate::db::templates::list_templates(&state.pool, user_id)
        .await
        .map_err(|e| ServerFnError::new(format!("Database error: {}", e)))
}

#[server]
pub async fn create_template(
    user_id: Uuid,
    name: String,
    description: Option<String>,
) -> Result<WorkoutTemplate, ServerFnError> {
    let state = expect_context::<crate::state::AppState>();
    crate::db::templates::create_template(&state.pool, user_id, &name, description.as_deref())
        .await
        .map_err(|e| ServerFnError::new(format!("Database error: {}", e)))
}

#[server]
pub async fn delete_template(id: Uuid) -> Result<(), ServerFnError> {
    let state = expect_context::<crate::state::AppState>();
    crate::db::templates::delete_template(&state.pool, id)
        .await
        .map_err(|e| ServerFnError::new(format!("Database error: {}", e)))
}

#[server]
pub async fn get_template_exercises(
    template_id: Uuid,
) -> Result<Vec<TemplateExercise>, ServerFnError> {
    let state = expect_context::<crate::state::AppState>();
    crate::db::templates::list_template_exercises(&state.pool, template_id)
        .await
        .map_err(|e| ServerFnError::new(format!("Database error: {}", e)))
}
