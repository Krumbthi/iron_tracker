use serde::{Deserialize, Serialize};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use rust_decimal::Decimal;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
#[cfg_attr(feature = "ssr", derive(sqlx::Type))]
#[cfg_attr(feature = "ssr", sqlx(type_name = "set_type", rename_all = "snake_case"))]
pub enum SetType {
    Warmup,
    Working,
    Dropset,
    Failure,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "ssr", derive(sqlx::FromRow))]
pub struct ExerciseSet {
    pub id: Uuid,
    pub session_id: Uuid,
    pub exercise_id: Uuid,
    pub set_number: i32,
    pub set_type: SetType,
    pub weight_kg: Option<Decimal>,
    pub reps: Option<i32>,
    pub rpe: Option<Decimal>,
    pub rir: Option<i32>,
    pub completed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Deserialize)]
pub struct CreateSet {
    pub exercise_id: Uuid,
    pub set_number: i32,
    pub set_type: SetType,
    pub weight_kg: Option<Decimal>,
    pub reps: Option<i32>,
    pub rpe: Option<Decimal>,
    pub rir: Option<i32>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateSet {
    pub weight_kg: Option<Decimal>,
    pub reps: Option<i32>,
    pub rpe: Option<Decimal>,
    pub rir: Option<i32>,
    pub set_type: Option<SetType>,
}
