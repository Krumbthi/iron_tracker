use sqlx::PgPool;
use uuid::Uuid;

use crate::models::{Exercise, MuscleGroup, Equipment, ExerciseType};

pub async fn list_exercises(
    pool: &PgPool,
    user_id: Option<Uuid>,
    muscle_group: Option<&MuscleGroup>,
    equipment: Option<&Equipment>,
) -> Result<Vec<Exercise>, sqlx::Error> {
    match (user_id, muscle_group, equipment) {
        (Some(uid), Some(mg), Some(eq)) => {
            sqlx::query_as::<_, Exercise>(
                "SELECT id, name, muscle_group, equipment, exercise_type, instructions, is_custom, user_id, created_at FROM exercises
                 WHERE (is_custom = false OR user_id = $1)
                 AND muscle_group = $2
                 AND equipment = $3
                 ORDER BY name"
            )
            .bind(uid)
            .bind(mg)
            .bind(eq)
            .fetch_all(pool)
            .await
        }
        (Some(uid), Some(mg), None) => {
            sqlx::query_as::<_, Exercise>(
                "SELECT id, name, muscle_group, equipment, exercise_type, instructions, is_custom, user_id, created_at FROM exercises
                 WHERE (is_custom = false OR user_id = $1)
                 AND muscle_group = $2
                 ORDER BY name"
            )
            .bind(uid)
            .bind(mg)
            .fetch_all(pool)
            .await
        }
        (Some(uid), None, Some(eq)) => {
            sqlx::query_as::<_, Exercise>(
                "SELECT id, name, muscle_group, equipment, exercise_type, instructions, is_custom, user_id, created_at FROM exercises
                 WHERE (is_custom = false OR user_id = $1)
                 AND equipment = $2
                 ORDER BY name"
            )
            .bind(uid)
            .bind(eq)
            .fetch_all(pool)
            .await
        }
        (Some(uid), None, None) => {
            sqlx::query_as::<_, Exercise>(
                "SELECT id, name, muscle_group, equipment, exercise_type, instructions, is_custom, user_id, created_at FROM exercises
                 WHERE (is_custom = false OR user_id = $1)
                 ORDER BY name"
            )
            .bind(uid)
            .fetch_all(pool)
            .await
        }
        (None, Some(mg), Some(eq)) => {
            sqlx::query_as::<_, Exercise>(
                "SELECT id, name, muscle_group, equipment, exercise_type, instructions, is_custom, user_id, created_at FROM exercises
                 WHERE is_custom = false
                 AND muscle_group = $1
                 AND equipment = $2
                 ORDER BY name"
            )
            .bind(mg)
            .bind(eq)
            .fetch_all(pool)
            .await
        }
        (None, Some(mg), None) => {
            sqlx::query_as::<_, Exercise>(
                "SELECT id, name, muscle_group, equipment, exercise_type, instructions, is_custom, user_id, created_at FROM exercises
                 WHERE is_custom = false
                 AND muscle_group = $1
                 ORDER BY name"
            )
            .bind(mg)
            .fetch_all(pool)
            .await
        }
        (None, None, Some(eq)) => {
            sqlx::query_as::<_, Exercise>(
                "SELECT id, name, muscle_group, equipment, exercise_type, instructions, is_custom, user_id, created_at FROM exercises
                 WHERE is_custom = false
                 AND equipment = $1
                 ORDER BY name"
            )
            .bind(eq)
            .fetch_all(pool)
            .await
        }
        (None, None, None) => {
            sqlx::query_as::<_, Exercise>(
                "SELECT id, name, muscle_group, equipment, exercise_type, instructions, is_custom, user_id, created_at FROM exercises
                 WHERE is_custom = false
                 ORDER BY name"
            )
            .fetch_all(pool)
            .await
        }
    }
}

pub async fn get_exercise(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<Exercise>, sqlx::Error> {
    sqlx::query_as::<_, Exercise>(
        "SELECT id, name, muscle_group, equipment, exercise_type, instructions, is_custom, user_id, created_at FROM exercises WHERE id = $1"
    )
    .bind(id)
    .fetch_optional(pool)
    .await
}

pub async fn create_exercise(
    pool: &PgPool,
    user_id: Uuid,
    name: &str,
    muscle_group: &MuscleGroup,
    equipment: &Equipment,
    exercise_type: &ExerciseType,
    instructions: Option<&str>,
) -> Result<Exercise, sqlx::Error> {
    sqlx::query_as::<_, Exercise>(
        "INSERT INTO exercises (id, name, muscle_group, equipment, exercise_type, instructions, is_custom, user_id, created_at)
         VALUES (gen_random_uuid(), $1, $2, $3, $4, $5, true, $6, NOW())
         RETURNING id, name, muscle_group, equipment, exercise_type, instructions, is_custom, user_id, created_at"
    )
    .bind(name)
    .bind(muscle_group)
    .bind(equipment)
    .bind(exercise_type)
    .bind(instructions)
    .bind(user_id)
    .fetch_one(pool)
    .await
}
