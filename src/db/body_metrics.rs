use sqlx::PgPool;
use uuid::Uuid;
use rust_decimal::Decimal;

use crate::models::{BodyMetric, MetricType};

pub async fn create_body_metric(
    pool: &PgPool,
    user_id: Uuid,
    metric_type: &MetricType,
    value: Decimal,
    unit: &str,
) -> Result<BodyMetric, sqlx::Error> {
    sqlx::query_as::<_, BodyMetric>(
        "INSERT INTO body_metrics (id, user_id, metric_type, value, unit, recorded_at)
         VALUES (gen_random_uuid(), $1, $2, $3, $4, NOW())
         RETURNING *"
    )
    .bind(user_id)
    .bind(metric_type)
    .bind(value)
    .bind(unit)
    .fetch_one(pool)
    .await
}

pub async fn list_body_metrics(
    pool: &PgPool,
    user_id: Uuid,
    metric_type: Option<&MetricType>,
) -> Result<Vec<BodyMetric>, sqlx::Error> {
    match metric_type {
        Some(mt) => {
            sqlx::query_as::<_, BodyMetric>(
                "SELECT * FROM body_metrics
                 WHERE user_id = $1 AND metric_type = $2
                 ORDER BY recorded_at DESC"
            )
            .bind(user_id)
            .bind(mt)
            .fetch_all(pool)
            .await
        }
        None => {
            sqlx::query_as::<_, BodyMetric>(
                "SELECT * FROM body_metrics
                 WHERE user_id = $1
                 ORDER BY recorded_at DESC"
            )
            .bind(user_id)
            .fetch_all(pool)
            .await
        }
    }
}
