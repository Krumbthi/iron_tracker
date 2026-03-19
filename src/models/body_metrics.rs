use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "ssr", derive(sqlx::Type))]
#[cfg_attr(feature = "ssr", sqlx(type_name = "metric_type", rename_all = "snake_case"))]
pub enum MetricType {
    Bodyweight,
    BodyFat,
    Chest,
    Waist,
    Arms,
    Legs,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "ssr", derive(sqlx::FromRow))]
pub struct BodyMetric {
    pub id: Uuid,
    pub user_id: Uuid,
    pub metric_type: MetricType,
    pub value: Decimal,
    pub unit: String,
    pub recorded_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CreateBodyMetric {
    pub metric_type: MetricType,
    pub value: Decimal,
    pub unit: Option<String>,
}
