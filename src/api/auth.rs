use axum::{routing::post, Json, Router};
use axum::extract::State;
use crate::state::AppState;
use crate::models::user::{CreateUser, LoginRequest, AuthResponse, UserResponse};
use crate::api::error::ApiError;
use crate::db;
use crate::auth::{password, jwt};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/register", post(register))
        .route("/login", post(login))
}

async fn register(
    State(state): State<AppState>,
    Json(input): Json<CreateUser>,
) -> Result<Json<AuthResponse>, ApiError> {
    // Check if email already exists
    if db::users::find_by_email(&state.pool, &input.email).await?.is_some() {
        return Err(ApiError::Conflict("Email already registered".to_string()));
    }

    let hash = password::hash_password(&input.password)
        .map_err(|e| ApiError::BadRequest(format!("Password error: {}", e)))?;

    let user = db::users::create_user(&state.pool, &input.email, &input.username, &hash).await?;
    let token = jwt::create_token(user.id)
        .map_err(|e| ApiError::AuthError(format!("Token error: {}", e)))?;

    Ok(Json(AuthResponse {
        token,
        user: UserResponse::from(user),
    }))
}

async fn login(
    State(state): State<AppState>,
    Json(input): Json<LoginRequest>,
) -> Result<Json<AuthResponse>, ApiError> {
    let user = db::users::find_by_email(&state.pool, &input.email)
        .await?
        .ok_or(ApiError::Unauthorized)?;

    let valid = password::verify_password(&input.password, &user.password_hash)
        .map_err(|_| ApiError::Unauthorized)?;

    if !valid {
        return Err(ApiError::Unauthorized);
    }

    let token = jwt::create_token(user.id)
        .map_err(|e| ApiError::AuthError(format!("Token error: {}", e)))?;

    Ok(Json(AuthResponse {
        token,
        user: UserResponse::from(user),
    }))
}
