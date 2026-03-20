//! Shared test utilities

use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;
use uuid::Uuid;

pub fn get_test_database_url() -> String {
    std::env::var("TEST_DATABASE_URL")
        .or_else(|_| std::env::var("DATABASE_URL"))
        .unwrap_or_else(|_| {
            "postgresql://menudigital:menudigital@localhost:5432/menudigital".to_string()
        })
}

pub async fn create_test_pool() -> PgPool {
    let url = get_test_database_url();
    PgPoolOptions::new()
        .max_connections(2)
        .connect(&url)
        .await
        .expect("Should connect to test database")
}

pub async fn get_test_tenant_id(pool: &PgPool) -> Uuid {
    let row: (Uuid,) = sqlx::query_as("SELECT id FROM tenants ORDER BY created_at LIMIT 1")
        .fetch_one(pool)
        .await
        .expect("Should have test tenant (run with --with-fixtures)");
    row.0
}

pub async fn get_test_unit_id(pool: &PgPool, tenant_id: Uuid) -> Uuid {
    let row: (Uuid,) =
        sqlx::query_as("SELECT id FROM units WHERE tenant_id = $1 ORDER BY created_at LIMIT 1")
            .bind(tenant_id)
            .fetch_one(pool)
            .await
            .expect("Should have test unit (run with --with-fixtures)");
    row.0
}
