use sqlx::PgPool;
use uuid::Uuid;

use crate::models::WorkoutSession;

pub async fn create_session(
    pool: &PgPool,
    user_id: Uuid,
    template_id: Option<Uuid>,
    name: Option<String>,
) -> Result<WorkoutSession, sqlx::Error> {
    sqlx::query_as::<_, WorkoutSession>(
        "INSERT INTO workout_sessions (id, user_id, template_id, name, started_at, status)
         VALUES (gen_random_uuid(), $1, $2, $3, NOW(), 'in_progress')
         RETURNING *"
    )
    .bind(user_id)
    .bind(template_id)
    .bind(name)
    .fetch_one(pool)
    .await
}

pub async fn list_sessions(
    pool: &PgPool,
    user_id: Uuid,
) -> Result<Vec<WorkoutSession>, sqlx::Error> {
    sqlx::query_as::<_, WorkoutSession>(
        "SELECT * FROM workout_sessions WHERE user_id = $1 ORDER BY started_at DESC"
    )
    .bind(user_id)
    .fetch_all(pool)
    .await
}

pub async fn get_session(
    pool: &PgPool,
    id: Uuid,
) -> Result<Option<WorkoutSession>, sqlx::Error> {
    sqlx::query_as::<_, WorkoutSession>(
        "SELECT * FROM workout_sessions WHERE id = $1"
    )
    .bind(id)
    .fetch_optional(pool)
    .await
}

pub async fn complete_session(
    pool: &PgPool,
    id: Uuid,
) -> Result<WorkoutSession, sqlx::Error> {
    sqlx::query_as::<_, WorkoutSession>(
        "UPDATE workout_sessions
         SET status = 'completed',
             completed_at = NOW(),
             duration_minutes = EXTRACT(EPOCH FROM (NOW() - started_at))::int / 60
         WHERE id = $1
         RETURNING *"
    )
    .bind(id)
    .fetch_one(pool)
    .await
}

pub async fn abandon_session(
    pool: &PgPool,
    id: Uuid,
) -> Result<WorkoutSession, sqlx::Error> {
    sqlx::query_as::<_, WorkoutSession>(
        "UPDATE workout_sessions
         SET status = 'abandoned',
             completed_at = NOW(),
             duration_minutes = EXTRACT(EPOCH FROM (NOW() - started_at))::int / 60
         WHERE id = $1
         RETURNING *"
    )
    .bind(id)
    .fetch_one(pool)
    .await
}

pub async fn update_session_notes(
    pool: &PgPool,
    id: Uuid,
    notes: String,
) -> Result<WorkoutSession, sqlx::Error> {
    sqlx::query_as::<_, WorkoutSession>(
        "UPDATE workout_sessions
         SET notes = $2
         WHERE id = $1
         RETURNING *"
    )
    .bind(id)
    .bind(notes)
    .fetch_one(pool)
    .await
}
