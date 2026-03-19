use axum::{routing::get, Json, Router};
use axum::extract::State;
use crate::state::AppState;
use crate::models::user::{UserResponse, UpdateUser};
use crate::api::error::ApiError;
use crate::api::extractors::AuthUser;
use crate::api::response::ApiResponse;
use crate::db;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/me", get(get_me).put(update_me))
}

async fn get_me(
    auth: AuthUser,
    State(state): State<AppState>,
) -> Result<Json<ApiResponse<UserResponse>>, ApiError> {
    let user = db::users::find_by_id(&state.pool, auth.user_id)
        .await?
        .ok_or(ApiError::NotFound)?;
    Ok(ApiResponse::new(UserResponse::from(user)))
}

async fn update_me(
    auth: AuthUser,
    State(state): State<AppState>,
    Json(input): Json<UpdateUser>,
) -> Result<Json<ApiResponse<UserResponse>>, ApiError> {
    let user = db::users::update_user(&state.pool, auth.user_id, input.username, input.email).await?;
    Ok(ApiResponse::new(UserResponse::from(user)))
}
