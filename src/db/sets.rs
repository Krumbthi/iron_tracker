use sqlx::PgPool;
use uuid::Uuid;
use rust_decimal::Decimal;

use crate::models::{ExerciseSet, SetType};

pub async fn create_set(
    pool: &PgPool,
    session_id: Uuid,
    exercise_id: Uuid,
    set_number: i32,
    set_type: &SetType,
    weight_kg: Option<Decimal>,
    reps: Option<i32>,
    rpe: Option<Decimal>,
    rir: Option<i32>,
) -> Result<ExerciseSet, sqlx::Error> {
    sqlx::query_as::<_, ExerciseSet>(
        "INSERT INTO exercise_sets (id, session_id, exercise_id, set_number, set_type, weight_kg, reps, rpe, rir, completed_at)
         VALUES (gen_random_uuid(), $1, $2, $3, $4, $5, $6, $7, $8, NOW())
         RETURNING *"
    )
    .bind(session_id)
    .bind(exercise_id)
    .bind(set_number)
    .bind(set_type)
    .bind(weight_kg)
    .bind(reps)
    .bind(rpe)
    .bind(rir)
    .fetch_one(pool)
    .await
}

pub async fn update_set(
    pool: &PgPool,
    id: Uuid,
    weight_kg: Option<Decimal>,
    reps: Option<i32>,
    rpe: Option<Decimal>,
    rir: Option<i32>,
    set_type: Option<&SetType>,
) -> Result<ExerciseSet, sqlx::Error> {
    sqlx::query_as::<_, ExerciseSet>(
        "UPDATE exercise_sets
         SET weight_kg = COALESCE($2, weight_kg),
             reps = COALESCE($3, reps),
             rpe = COALESCE($4, rpe),
             rir = COALESCE($5, rir),
             set_type = COALESCE($6, set_type)
         WHERE id = $1
         RETURNING *"
    )
    .bind(id)
    .bind(weight_kg)
    .bind(reps)
    .bind(rpe)
    .bind(rir)
    .bind(set_type)
    .fetch_one(pool)
    .await
}

pub async fn delete_set(
    pool: &PgPool,
    id: Uuid,
) -> Result<(), sqlx::Error> {
    let result = sqlx::query("DELETE FROM exercise_sets WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await?;

    if result.rows_affected() == 0 {
        return Err(sqlx::Error::RowNotFound);
    }

    Ok(())
}

pub async fn list_sets_for_session(
    pool: &PgPool,
    session_id: Uuid,
) -> Result<Vec<ExerciseSet>, sqlx::Error> {
    sqlx::query_as::<_, ExerciseSet>(
        "SELECT * FROM exercise_sets WHERE session_id = $1 ORDER BY exercise_id, set_number"
    )
    .bind(session_id)
    .fetch_all(pool)
    .await
}

pub async fn list_sets_for_exercise_in_session(
    pool: &PgPool,
    session_id: Uuid,
    exercise_id: Uuid,
) -> Result<Vec<ExerciseSet>, sqlx::Error> {
    sqlx::query_as::<_, ExerciseSet>(
        "SELECT * FROM exercise_sets
         WHERE session_id = $1 AND exercise_id = $2
         ORDER BY set_number"
    )
    .bind(session_id)
    .bind(exercise_id)
    .fetch_all(pool)
    .await
}
