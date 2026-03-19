use sqlx::PgPool;
use uuid::Uuid;

use crate::models::{WorkoutTemplate, TemplateExercise};

pub async fn list_templates(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Vec<WorkoutTemplate>, sqlx::Error> {
    sqlx::query_as::<_, WorkoutTemplate>(
        "SELECT * FROM workout_templates WHERE user_id = $1 ORDER BY updated_at DESC"
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn get_template(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<WorkoutTemplate>, sqlx::Error> {
    sqlx::query_as::<_, WorkoutTemplate>(
        "SELECT * FROM workout_templates WHERE id = $1"
    )
    .bind(id)
    .fetch_optional(pool)
    .await
}

pub async fn create_template(
    pool: &PgPool,
    user_id: Uuid,
    name: &str,
    description: Option<&str>,
) -> Result<WorkoutTemplate, sqlx::Error> {
    sqlx::query_as::<_, WorkoutTemplate>(
        "INSERT INTO workout_templates (id, user_id, name, description, created_at, updated_at)
         VALUES (gen_random_uuid(), $1, $2, $3, NOW(), NOW())
         RETURNING *"
    )
    .bind(user_id)
    .bind(name)
    .bind(description)
    .fetch_one(pool)
    .await
}

pub async fn update_template(
    pool: &PgPool,
    id: Uuid,
    name: Option<String>,
    description: Option<String>,
) -> Result<WorkoutTemplate, sqlx::Error> {
    sqlx::query_as::<_, WorkoutTemplate>(
        "UPDATE workout_templates
         SET name = COALESCE($2, name),
             description = COALESCE($3, description),
             updated_at = NOW()
         WHERE id = $1
         RETURNING *"
    )
    .bind(id)
    .bind(name)
    .bind(description)
    .fetch_one(pool)
    .await
}

pub async fn delete_template(
    pool: &PgPool,
    id: Uuid,
) -> Result<(), sqlx::Error> {
    let result = sqlx::query("DELETE FROM workout_templates WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?;

    if result.rows_affected() == 0 {
        return Err(sqlx::Error::RowNotFound);
    }

    Ok(())
}

pub async fn list_template_exercises(
    pool: &PgPool,
    template_id: Uuid,
) -> Result<Vec<TemplateExercise>, sqlx::Error> {
    sqlx::query_as::<_, TemplateExercise>(
        "SELECT * FROM template_exercises WHERE template_id = $1 ORDER BY order_index"
    )
    .bind(template_id)
    .fetch_all(pool)
    .await
}

pub async fn add_template_exercise(
    pool: &PgPool,
    template_id: Uuid,
    exercise_id: Uuid,
    order_index: i32,
    target_sets: i32,
    target_reps: i32,
    notes: Option<&str>,
) -> Result<TemplateExercise, sqlx::Error> {
    sqlx::query_as::<_, TemplateExercise>(
        "INSERT INTO template_exercises (id, template_id, exercise_id, order_index, target_sets, target_reps, notes)
         VALUES (gen_random_uuid(), $1, $2, $3, $4, $5, $6)
         RETURNING *"
    )
    .bind(template_id)
    .bind(exercise_id)
    .bind(order_index)
    .bind(target_sets)
    .bind(target_reps)
    .bind(notes)
    .fetch_one(pool)
    .await
}

pub async fn remove_template_exercise(
    pool: &PgPool,
    id: Uuid,
) -> Result<(), sqlx::Error> {
    let result = sqlx::query("DELETE FROM template_exercises WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?;

    if result.rows_affected() == 0 {
        return Err(sqlx::Error::RowNotFound);
    }

    Ok(())
}
