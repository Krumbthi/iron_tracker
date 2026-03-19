use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use uuid::Uuid;
use crate::auth::jwt;
use crate::api::error::ApiError;

#[derive(Debug, Clone)]
pub struct AuthUser {
    pub user_id: Uuid,
}

impl<S> FromRequestParts<S> for AuthUser
where
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request_parts(parts: &mut Parts, _state: &S) -> Result<Self, Self::Rejection> {
        let auth_header = parts
            .headers
            .get("Authorization")
            .and_then(|v| v.to_str().ok())
            .ok_or(ApiError::Unauthorized)?;

        let token = auth_header
            .strip_prefix("Bearer ")
            .ok_or(ApiError::Unauthorized)?;

        let token_data = jwt::validate_token(token)
            .map_err(|e| ApiError::AuthError(format!("Invalid token: {}", e)))?;

        Ok(AuthUser {
            user_id: token_data.claims.sub,
        })
    }
}
