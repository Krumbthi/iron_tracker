use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;

pub mod users;
pub mod exercises;
pub mod templates;
pub mod sessions;
pub mod sets;
pub mod progress;
pub mod body_metrics;

pub async fn create_pool(database_url: &str) -> PgPool {
    let pool = PgPoolOptions::new()
        .max_connections(20)
        .connect(database_url)
        .await
        .expect("Failed to create database pool");

    // Run migrations at startup
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .expect("Failed to run database migrations");

    pool
}

/// Create pool without running migrations (for testing)
pub async fn create_pool_no_migrate(database_url: &str) -> PgPool {
    PgPoolOptions::new()
        .max_connections(5)
        .connect(database_url)
        .await
        .expect("Failed to create database pool")
}
