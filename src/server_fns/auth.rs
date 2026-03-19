use leptos::prelude::*;
use crate::models::user::AuthResponse;

#[server]
pub async fn server_login(email: String, password: String) -> Result<AuthResponse, ServerFnError> {
    let state = expect_context::<crate::state::AppState>();
    let pool = &state.pool;

    let user = crate::db::users::find_by_email(pool, &email)
        .await
        .map_err(|e| ServerFnError::new(format!("Database error: {}", e)))?
        .ok_or_else(|| ServerFnError::new("Invalid email or password"))?;

    let valid = crate::auth::password::verify_password(&password, &user.password_hash)
        .map_err(|_| ServerFnError::new("Invalid email or password"))?;

    if !valid {
        return Err(ServerFnError::new("Invalid email or password"));
    }

    let token = crate::auth::jwt::create_token(user.id)
        .map_err(|e| ServerFnError::new(format!("Token error: {}", e)))?;

    Ok(AuthResponse {
        token,
        user: user.into(),
    })
}

#[server]
pub async fn server_register(
    email: String,
    username: String,
    password: String,
) -> Result<AuthResponse, ServerFnError> {
    let state = expect_context::<crate::state::AppState>();
    let pool = &state.pool;

    if crate::db::users::find_by_email(pool, &email)
        .await
        .map_err(|e| ServerFnError::new(format!("Database error: {}", e)))?
        .is_some()
    {
        return Err(ServerFnError::new("Email already registered"));
    }

    let hash = crate::auth::password::hash_password(&password)
        .map_err(|e| ServerFnError::new(format!("Password error: {}", e)))?;

    let user = crate::db::users::create_user(pool, &email, &username, &hash)
        .await
        .map_err(|e| ServerFnError::new(format!("Database error: {}", e)))?;

    let token = crate::auth::jwt::create_token(user.id)
        .map_err(|e| ServerFnError::new(format!("Token error: {}", e)))?;

    Ok(AuthResponse {
        token,
        user: user.into(),
    })
}
