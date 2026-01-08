//! Database Connection Pool
//!
//! Manages the PostgreSQL connection pool for server functions.

use once_cell::sync::OnceCell;
use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use std::sync::Arc;
use thiserror::Error;

use crate::server::config::Config;

/// Global database pool
static DB_POOL: OnceCell<Arc<PgPool>> = OnceCell::new();

/// Database initialization errors
#[derive(Error, Debug)]
pub enum DbError {
    #[error("Database connection failed: {0}")]
    Connection(#[from] sqlx::Error),

    #[error("Migration failed: {0}")]
    Migration(#[from] sqlx::migrate::MigrateError),

    #[error("Database pool already initialized")]
    AlreadyInitialized,

    #[error("Database pool not initialized. Call init_pool() first.")]
    NotInitialized,

    #[error("Configuration error: {0}")]
    Config(#[from] crate::server::config::ConfigError),
}

/// Initialize the database connection pool
/// This should be called once at application startup
pub async fn init_pool() -> Result<(), DbError> {
    let config = Config::from_env()?;

    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&config.database_url)
        .await?;

    // Run migrations
    sqlx::migrate!("./migrations").run(&pool).await?;

    tracing::info!("Database connected and migrations applied");

    DB_POOL
        .set(Arc::new(pool))
        .map_err(|_| DbError::AlreadyInitialized)?;

    Ok(())
}

/// Get a reference to the database pool
/// Returns error if the pool hasn't been initialized
pub fn get_pool() -> Result<&'static PgPool, DbError> {
    DB_POOL
        .get()
        .map(|arc| arc.as_ref())
        .ok_or(DbError::NotInitialized)
}

/// Get a cloned Arc reference to the pool
pub fn get_pool_arc() -> Result<Arc<PgPool>, DbError> {
    DB_POOL.get().cloned().ok_or(DbError::NotInitialized)
}
