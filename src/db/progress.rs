use sqlx::PgPool;
use uuid::Uuid;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use crate::models::{PersonalRecord, PrType};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "ssr", derive(sqlx::FromRow))]
pub struct VolumeEntry {
    pub date: chrono::NaiveDate,
    pub total_volume: Decimal,
    pub session_count: i64,
}

pub async fn get_personal_records(
    pool: &PgPool,
    user_id: Uuid,
    exercise_id: Option<Uuid>,
) -> Result<Vec<PersonalRecord>, sqlx::Error> {
    match exercise_id {
        Some(eid) => {
            sqlx::query_as::<_, PersonalRecord>(
                "SELECT * FROM personal_records
                 WHERE user_id = $1 AND exercise_id = $2
                 ORDER BY pr_type"
            )
            .bind(user_id)
            .bind(eid)
            .fetch_all(pool)
            .await
        }
        None => {
            sqlx::query_as::<_, PersonalRecord>(
                "SELECT * FROM personal_records
                 WHERE user_id = $1
                 ORDER BY exercise_id, pr_type"
            )
            .bind(user_id)
            .fetch_all(pool)
            .await
        }
    }
}

pub async fn upsert_personal_record(
    pool: &PgPool,
    user_id: Uuid,
    exercise_id: Uuid,
    pr_type: &PrType,
    value: Decimal,
    session_id: Option<Uuid>,
) -> Result<PersonalRecord, sqlx::Error> {
    sqlx::query_as::<_, PersonalRecord>(
        "INSERT INTO personal_records (id, user_id, exercise_id, pr_type, value, achieved_at, session_id)
         VALUES (gen_random_uuid(), $1, $2, $3, $4, NOW(), $5)
         ON CONFLICT (user_id, exercise_id, pr_type)
         DO UPDATE SET value = $4, achieved_at = NOW(), session_id = $5
         WHERE personal_records.value < $4
         RETURNING *"
    )
    .bind(user_id)
    .bind(exercise_id)
    .bind(pr_type)
    .bind(value)
    .bind(session_id)
    .fetch_one(pool)
    .await
}

pub async fn get_volume_over_time(
    pool: &PgPool,
    user_id: Uuid,
    exercise_id: Option<Uuid>,
    days: i32,
) -> Result<Vec<VolumeEntry>, sqlx::Error> {
    match exercise_id {
        Some(eid) => {
            sqlx::query_as::<_, VolumeEntry>(
                "SELECT
                     DATE(ws.started_at) as date,
                     COALESCE(SUM(es.weight_kg * es.reps), 0) as total_volume,
                     COUNT(DISTINCT ws.id) as session_count
                 FROM workout_sessions ws
                 JOIN exercise_sets es ON es.session_id = ws.id
                 WHERE ws.user_id = $1
                   AND es.exercise_id = $2
                   AND ws.started_at >= NOW() - make_interval(days => $3)
                   AND ws.status = 'completed'
                 GROUP BY DATE(ws.started_at)
                 ORDER BY date"
            )
            .bind(user_id)
            .bind(eid)
            .bind(days)
            .fetch_all(pool)
            .await
        }
        None => {
            sqlx::query_as::<_, VolumeEntry>(
                "SELECT
                     DATE(ws.started_at) as date,
                     COALESCE(SUM(es.weight_kg * es.reps), 0) as total_volume,
                     COUNT(DISTINCT ws.id) as session_count
                 FROM workout_sessions ws
                 JOIN exercise_sets es ON es.session_id = ws.id
                 WHERE ws.user_id = $1
                   AND ws.started_at >= NOW() - make_interval(days => $2)
                   AND ws.status = 'completed'
                 GROUP BY DATE(ws.started_at)
                 ORDER BY date"
            )
            .bind(user_id)
            .bind(days)
            .fetch_all(pool)
            .await
        }
    }
}
