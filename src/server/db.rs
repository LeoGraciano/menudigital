//! Database Connection Pool
//!
//! Manages the PostgreSQL connection pool for server functions.

use once_cell::sync::OnceCell;
use sqlx::postgres::PgPoolOptions;
use sqlx::PgPool;
use std::sync::Arc;

use crate::server::config::Config;

/// Global database pool
static DB_POOL: OnceCell<Arc<PgPool>> = OnceCell::new();

/// Initialize the database connection pool
/// This should be called once at application startup
pub async fn init_pool() -> Result<(), sqlx::Error> {
    let config = Config::from_env();

    let pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(&config.database_url)
        .await?;

    // Run migrations
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await?;

    tracing::info!("Database connected and migrations applied");

    DB_POOL.set(Arc::new(pool)).expect("Database pool already initialized");

    Ok(())
}

/// Get a reference to the database pool
/// Panics if the pool hasn't been initialized
pub fn get_pool() -> &'static PgPool {
    DB_POOL.get().expect("Database pool not initialized. Call init_pool() first.")
}

/// Get a cloned Arc reference to the pool
pub fn get_pool_arc() -> Arc<PgPool> {
    DB_POOL.get().expect("Database pool not initialized").clone()
}
