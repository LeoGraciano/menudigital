//! Database Connection Pool
//!
//! Manages the PostgreSQL connection pool for server functions.

use std::time::Duration;

use once_cell::sync::OnceCell;
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use std::sync::Arc;
use thiserror::Error;

use crate::config::Config;

/// Default pool configuration constants
const DEFAULT_MAX_CONNECTIONS: u32 = 10;
const DEFAULT_CONNECTION_TIMEOUT_SECS: u64 = 5;
const DEFAULT_IDLE_TIMEOUT_SECS: u64 = 600;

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
    Config(#[from] crate::config::ConfigError),
}

/// Initialize the database connection pool with timeouts
/// This should be called once at application startup
pub async fn init_pool() -> Result<(), DbError> {
    let config = Config::from_env()?;

    let pool = PgPoolOptions::new()
        .max_connections(DEFAULT_MAX_CONNECTIONS)
        .acquire_timeout(Duration::from_secs(DEFAULT_CONNECTION_TIMEOUT_SECS))
        .idle_timeout(Duration::from_secs(DEFAULT_IDLE_TIMEOUT_SECS))
        .connect(&config.database_url)
        .await?;

    // Run migrations
    sqlx::migrate!("../../migrations").run(&pool).await?;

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_pool_config() {
        assert_eq!(DEFAULT_MAX_CONNECTIONS, 10);
        assert_eq!(DEFAULT_CONNECTION_TIMEOUT_SECS, 5);
        assert_eq!(DEFAULT_IDLE_TIMEOUT_SECS, 600);
    }
}
