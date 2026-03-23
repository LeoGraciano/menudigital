//! Shared test utilities
//!
//! Provides isolated test database for integration tests.
//! Uses USE_ISOLATED_DB=true env var to create a single isolated database.
//! Each test uses a transaction that is rolled back at the end.

use std::process::Command;

use sqlx::postgres::{PgPool, PgPoolOptions};
use uuid::Uuid;

fn get_sql_files_from_dir(relative_path: &str) -> Vec<String> {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default();
    let workspace_root = if manifest_dir.contains("packages/api") {
        std::path::Path::new(&manifest_dir)
            .parent()
            .and_then(|p| p.parent())
            .unwrap_or(std::path::Path::new("."))
            .to_path_buf()
    } else {
        std::path::Path::new(".").to_path_buf()
    };
    
    let full_path = workspace_root.join(relative_path);
    let mut files: Vec<String> = Vec::new();
    
    if let Ok(entries) = std::fs::read_dir(&full_path) {
        for entry in entries.flatten() {
            if let Some(path) = entry.path().to_str() {
                if path.ends_with(".sql") {
                    files.push(path.to_string());
                }
            }
        }
    }
    
    files.sort();
    files
}

fn print_status(msg: &str) {
    eprintln!("[TEST-DB] {}", msg);
}

fn cleanup_isolated_database() {
    const DB_NAME: &str = "test_isolated";
    print_status(&format!("Cleaning up isolated database: {}", DB_NAME));
    
    // Force disconnect all sessions first
    let _ = Command::new("psql")
        .args(&["-h", "localhost", "-U", "menudigital", "-d", "postgres", "-c", &format!(
            "SELECT pg_terminate_backend(pid) FROM pg_stat_activity WHERE datname = '{}';", DB_NAME
        )])
        .env("PGPASSWORD", "menudigital")
        .output();
    
    // Small delay to let connections close
    std::thread::sleep(std::time::Duration::from_millis(500));
    
    let result = Command::new("psql")
        .args(&["-h", "localhost", "-U", "menudigital", "-d", "postgres", "-c", &format!("DROP DATABASE IF EXISTS {};", DB_NAME)])
        .env("PGPASSWORD", "menudigital")
        .output();
    
    if let Ok(output) = result {
        if output.status.success() {
            print_status("Isolated database cleaned up successfully");
        } else {
            let stderr = String::from_utf8_lossy(&output.stderr);
            eprintln!("Failed to cleanup database: {}", stderr);
        }
    }
}

fn setup_isolated_database_sync() {
    const DB_NAME: &str = "test_isolated";
    
    print_status(&format!("Setting up isolated test database: {}", DB_NAME));
    
    // Drop and create database
    let _ = Command::new("psql")
        .args(&["-h", "localhost", "-U", "menudigital", "-d", "postgres", "-c", &format!("DROP DATABASE IF EXISTS {};", DB_NAME)])
        .env("PGPASSWORD", "menudigital")
        .output();

    let create_result = Command::new("psql")
        .args(&["-h", "localhost", "-U", "menudigital", "-d", "postgres", "-c", &format!("CREATE DATABASE {};", DB_NAME)])
        .env("PGPASSWORD", "menudigital")
        .output()
        .expect("Failed to create database");
        
    if !create_result.status.success() {
        let stderr = String::from_utf8_lossy(&create_result.stderr);
        panic!("Failed to create database: {}", stderr);
    }

    // Run migrations
    print_status("Running migrations...");
    let migration_files = get_sql_files_from_dir("migrations");
    for sql_file in &migration_files {
        let output = Command::new("psql")
            .args(&["-h", "localhost", "-U", "menudigital", "-d", DB_NAME, "-f", sql_file])
            .env("PGPASSWORD", "menudigital")
            .output();
        
        if let Ok(output) = output {
            if !output.status.success() {
                let stderr = String::from_utf8_lossy(&output.stderr);
                eprintln!("Migration error in {}: {}", sql_file, stderr);
            }
        }
    }
    print_status(&format!("Ran {} migrations", migration_files.len()));
    
    // Run fixtures
    print_status("Running fixtures...");
    let fixture_files = get_sql_files_from_dir("fixtures");
    for sql_file in &fixture_files {
        let output = Command::new("psql")
            .args(&["-h", "localhost", "-U", "menudigital", "-d", DB_NAME, "-f", sql_file])
            .env("PGPASSWORD", "menudigital")
            .output();
        
        if let Ok(output) = output {
            if !output.status.success() {
                let stderr = String::from_utf8_lossy(&output.stderr);
                eprintln!("Fixture error in {}: {}", sql_file, stderr);
            }
        }
    }
    print_status(&format!("Ran {} fixtures", fixture_files.len()));
    
    print_status(&format!("Isolated database ready: {}", DB_NAME));
}

static INIT: std::sync::Once = std::sync::Once::new();
static CLEANUP_RUN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

struct DbCleanup;
impl Drop for DbCleanup {
    fn drop(&mut self) {
        if !CLEANUP_RUN.load(std::sync::atomic::Ordering::SeqCst) {
            CLEANUP_RUN.store(true, std::sync::atomic::Ordering::SeqCst);
            cleanup_isolated_database();
        }
    }
}

pub async fn create_test_pool() -> PgPool {
    let use_isolated = std::env::var("USE_ISOLATED_DB")
        .map(|v| v == "true")
        .unwrap_or(false);
    
    if !use_isolated {
        let url = std::env::var("DATABASE_URL")
            .unwrap_or_else(|_| "postgresql://menudigital:menudigital@localhost:5432/menudigital".to_string());
        
        return PgPoolOptions::new()
            .max_connections(10)
            .connect(&url)
            .await
            .expect("Should connect to test database");
    }
    
    INIT.call_once(|| {
        setup_isolated_database_sync();
        Box::leak(Box::new(DbCleanup));
    });
    
    let db_url = "postgresql://menudigital:menudigital@localhost:5432/test_isolated";
    
    PgPoolOptions::new()
        .max_connections(1)
        .connect(db_url)
        .await
        .expect("Should connect to isolated test database")
}

/// Get a transaction for the test (caller should rollback at end)
pub async fn begin_test_transaction(pool: &PgPool) -> sqlx::Transaction<'_, sqlx::Postgres> {
    pool.begin().await.expect("Should begin transaction")
}

/// Rollback transaction (call in test's finally block or drop)
pub async fn rollback_test_transaction(tx: sqlx::Transaction<'_, sqlx::Postgres>) {
    tx.rollback().await.ok();
}

pub async fn get_test_tenant_id(pool: &PgPool) -> Uuid {
    let row: (Uuid,) = sqlx::query_as("SELECT id FROM tenants ORDER BY created_at LIMIT 1")
        .fetch_one(pool)
        .await
        .expect("Should have test tenant");
    row.0
}

pub async fn get_test_unit_id(pool: &PgPool, tenant_id: Uuid) -> Uuid {
    let row: (Uuid,) = sqlx::query_as(
        "SELECT id FROM units WHERE tenant_id = $1 ORDER BY created_at LIMIT 1",
    )
    .bind(tenant_id)
    .fetch_one(pool)
    .await
    .expect("Should have test unit");
    row.0
}

pub async fn ensure_table_available(pool: &PgPool, table_id: Uuid) {
    let session_ids: Vec<(Uuid,)> = sqlx::query_as(
        "SELECT id FROM table_sessions WHERE table_id = $1 AND status IN ('active', 'awaiting_payment')"
    )
    .bind(table_id)
    .fetch_all(pool)
    .await
    .unwrap_or_default();
    
    for (session_id,) in session_ids {
        sqlx::query("DELETE FROM order_items WHERE order_id IN (SELECT id FROM orders WHERE tab_id IN (SELECT id FROM tabs WHERE session_id = $1))")
            .bind(session_id).execute(pool).await.ok();
        sqlx::query("DELETE FROM orders WHERE tab_id IN (SELECT id FROM tabs WHERE session_id = $1)")
            .bind(session_id).execute(pool).await.ok();
        sqlx::query("DELETE FROM tabs WHERE session_id = $1")
            .bind(session_id).execute(pool).await.ok();
    }
    
    sqlx::query(
        "DELETE FROM table_sessions WHERE table_id = $1 AND status IN ('active', 'awaiting_payment')",
    )
    .bind(table_id)
    .execute(pool)
    .await
    .ok();
    
    sqlx::query("UPDATE tables SET status = 'available' WHERE id = $1")
        .bind(table_id)
        .execute(pool)
        .await
        .ok();
}

pub async fn cleanup_session(pool: &PgPool, session_id: Uuid, table_id: Uuid) {
    sqlx::query("UPDATE table_sessions SET status = 'closed', ended_at = NOW() WHERE id = $1")
        .bind(session_id)
        .execute(pool)
        .await
        .ok();
    
    sqlx::query("UPDATE tables SET status = 'available' WHERE id = $1")
        .bind(table_id)
        .execute(pool)
        .await
        .ok();
}
