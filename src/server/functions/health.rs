//! Health Check Server Functions
//!
//! Provides health and readiness endpoints for monitoring and load balancers.
//!
//! Endpoints:
//! - `health_check`: Basic health check for load balancers
//! - `readiness_check`: Deep check including database connectivity
//! - `get_system_info`: Detailed system information for debugging
//! - `get_prometheus_metrics`: Prometheus-formatted metrics

use dioxus::prelude::*;
use serde::{Deserialize, Serialize};

// ============================================================================
// Types
// ============================================================================

/// Health check response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HealthResponse {
    /// Service status: "healthy", "degraded", or "unhealthy"
    pub status: String,
    /// Service version from Cargo.toml
    pub version: String,
    /// Server uptime in seconds
    pub uptime_seconds: u64,
    /// Current timestamp (ISO 8601)
    pub timestamp: String,
}

/// Readiness check response (includes dependency status)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReadinessResponse {
    /// Overall status: "ready" or "not_ready"
    pub status: String,
    /// Database connection status
    pub database: DependencyStatus,
    /// Service version
    pub version: String,
    /// Current timestamp
    pub timestamp: String,
}

/// Status of a dependency
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DependencyStatus {
    /// Dependency name
    pub name: String,
    /// Status: "ok", "degraded", or "error"
    pub status: String,
    /// Response time in milliseconds (if available)
    pub response_time_ms: Option<u64>,
    /// Error message (if status is "error")
    pub error: Option<String>,
}

/// Detailed system information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemInfo {
    /// Service name
    pub service: String,
    /// Service version
    pub version: String,
    /// Rust version used to compile
    pub rust_version: String,
    /// Build profile (debug/release)
    pub build_profile: String,
    /// Git commit hash (if available)
    pub git_commit: Option<String>,
    /// Server uptime in seconds
    pub uptime_seconds: u64,
    /// Current timestamp
    pub timestamp: String,
    /// Environment (development/staging/production)
    pub environment: String,
    /// Database pool statistics
    pub database_pool: Option<DatabasePoolInfo>,
}

/// Database pool information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabasePoolInfo {
    /// Number of active connections
    pub active_connections: u32,
    /// Number of idle connections
    pub idle_connections: u32,
    /// Maximum pool size
    pub max_connections: u32,
}

// ============================================================================
// Server Functions
// ============================================================================

/// Basic health check
///
/// This is a lightweight check suitable for load balancer health probes.
/// Returns quickly without checking dependencies.
///
/// Use case: Kubernetes liveness probe, AWS ALB health check
#[server]
pub async fn health_check() -> Result<HealthResponse, ServerFnError> {
    use chrono::Utc;

    let uptime = get_uptime_seconds();

    Ok(HealthResponse {
        status: "healthy".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        uptime_seconds: uptime,
        timestamp: Utc::now().to_rfc3339(),
    })
}

/// Readiness check
///
/// Deep health check that verifies all dependencies are available.
/// Use this for readiness probes before routing traffic to the instance.
///
/// Checks:
/// - Database connectivity (with timeout)
///
/// Use case: Kubernetes readiness probe, pre-deployment validation
#[server]
pub async fn readiness_check() -> Result<ReadinessResponse, ServerFnError> {
    use chrono::Utc;

    // Check database
    let db_status = check_database().await;

    // Determine overall status
    let overall_status = if db_status.status == "ok" {
        "ready"
    } else {
        "not_ready"
    };

    Ok(ReadinessResponse {
        status: overall_status.to_string(),
        database: db_status,
        version: env!("CARGO_PKG_VERSION").to_string(),
        timestamp: Utc::now().to_rfc3339(),
    })
}

/// Get detailed system information
///
/// Returns comprehensive information about the running system.
/// Useful for debugging and monitoring dashboards.
///
/// Note: This endpoint may expose sensitive information.
/// Consider restricting access in production.
#[server]
pub async fn get_system_info() -> Result<SystemInfo, ServerFnError> {
    use chrono::Utc;

    use crate::server::db::get_pool;

    // Get database pool info if available
    let db_pool_info = match get_pool() {
        Ok(pool) => Some(DatabasePoolInfo {
            active_connections: pool.size(),
            idle_connections: pool.num_idle() as u32,
            max_connections: pool.options().get_max_connections(),
        }),
        Err(_) => None,
    };

    // Determine environment from config or env var
    let environment = std::env::var("ENVIRONMENT")
        .or_else(|_| std::env::var("RUST_ENV"))
        .unwrap_or_else(|_| {
            if cfg!(debug_assertions) {
                "development".to_string()
            } else {
                "production".to_string()
            }
        });

    // Try to get git commit from env (set during CI build)
    let git_commit = std::env::var("GIT_COMMIT").ok();

    let build_profile = if cfg!(debug_assertions) {
        "debug"
    } else {
        "release"
    };

    Ok(SystemInfo {
        service: env!("CARGO_PKG_NAME").to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        rust_version: env!("CARGO_PKG_RUST_VERSION").to_string(),
        build_profile: build_profile.to_string(),
        git_commit,
        uptime_seconds: get_uptime_seconds(),
        timestamp: Utc::now().to_rfc3339(),
        environment,
        database_pool: db_pool_info,
    })
}

// ============================================================================
// Helper Functions
// ============================================================================

/// Check database connectivity
#[cfg(feature = "server")]
async fn check_database() -> DependencyStatus {
    use std::time::Instant;

    use crate::server::db::get_pool;

    let start = Instant::now();

    match get_pool() {
        Ok(pool) => {
            // Execute a simple query to verify connectivity
            match sqlx::query_scalar::<_, i32>("SELECT 1")
                .fetch_one(pool)
                .await
            {
                Ok(_) => DependencyStatus {
                    name: "postgresql".to_string(),
                    status: "ok".to_string(),
                    response_time_ms: Some(start.elapsed().as_millis() as u64),
                    error: None,
                },
                Err(e) => DependencyStatus {
                    name: "postgresql".to_string(),
                    status: "error".to_string(),
                    response_time_ms: Some(start.elapsed().as_millis() as u64),
                    error: Some(format!("Query failed: {}", e)),
                },
            }
        }
        Err(e) => DependencyStatus {
            name: "postgresql".to_string(),
            status: "error".to_string(),
            response_time_ms: None,
            error: Some(format!("Pool not initialized: {}", e)),
        },
    }
}

/// Get server uptime in seconds
///
/// Uses a static start time that's set when the module loads
fn get_uptime_seconds() -> u64 {
    use std::sync::OnceLock;
    use std::time::Instant;

    static START_TIME: OnceLock<Instant> = OnceLock::new();
    let start = START_TIME.get_or_init(Instant::now);
    start.elapsed().as_secs()
}

// ============================================================================
// Prometheus Metrics
// ============================================================================

/// Prometheus metrics response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetricsResponse {
    /// Prometheus-formatted metrics text
    pub metrics: String,
    /// Content type for HTTP response
    pub content_type: String,
}

/// Get Prometheus-formatted metrics
///
/// Returns application metrics in Prometheus text format.
/// This endpoint should be scraped by Prometheus at regular intervals.
///
/// Metrics include:
/// - HTTP request counts and latencies
/// - Login attempts and success rates
/// - Order and payment counts
/// - System uptime
#[server]
pub async fn get_prometheus_metrics() -> Result<MetricsResponse, ServerFnError> {
    use crate::server::middleware::metrics::prometheus_metrics;

    Ok(MetricsResponse {
        metrics: prometheus_metrics(),
        content_type: "text/plain; version=0.0.4; charset=utf-8".to_string(),
    })
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_health_response_serialization() {
        let response = HealthResponse {
            status: "healthy".to_string(),
            version: "0.1.0".to_string(),
            uptime_seconds: 3600,
            timestamp: "2026-01-09T12:00:00Z".to_string(),
        };

        let json = serde_json::to_string(&response).unwrap();
        assert!(json.contains("healthy"));
        assert!(json.contains("0.1.0"));
    }

    #[test]
    fn test_uptime_increases() {
        let uptime1 = get_uptime_seconds();
        std::thread::sleep(std::time::Duration::from_millis(10));
        let uptime2 = get_uptime_seconds();
        // Uptime should be the same or slightly higher
        assert!(uptime2 >= uptime1);
    }
}
