//! Request ID Middleware
//!
//! Generates and tracks unique request IDs for distributed tracing and debugging.
//!
//! Features:
//! - Generates UUID v7 (time-ordered) for each request
//! - Respects incoming X-Request-ID header (for distributed tracing)
//! - Adds request ID to response headers
//! - Integrates with tracing for structured logging
//!
//! Usage in Server Functions:
//! ```ignore
//! use crate::server::middleware::request_id::get_request_id;
//!
//! #[server]
//! pub async fn my_function() -> Result<T, ServerFnError> {
//!     let request_id = get_request_id();
//!     tracing::info!(request_id = %request_id, "Processing request");
//!     // ...
//! }
//! ```

use std::cell::RefCell;
use uuid::Uuid;

// Thread-local storage for current request ID
thread_local! {
    static CURRENT_REQUEST_ID: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// Request ID configuration
#[derive(Debug, Clone)]
pub struct RequestIdConfig {
    /// Header name for incoming request ID
    pub header_name: String,
    /// Whether to generate ID if not provided
    pub generate_if_missing: bool,
    /// Prefix for generated IDs (e.g., "req-")
    pub id_prefix: String,
}

impl Default for RequestIdConfig {
    fn default() -> Self {
        Self {
            header_name: "X-Request-ID".to_string(),
            generate_if_missing: true,
            id_prefix: String::new(),
        }
    }
}

/// Generate a new request ID using UUID v7 (time-ordered)
pub fn generate_request_id() -> String {
    Uuid::now_v7().to_string()
}

/// Generate a new request ID with optional prefix
pub fn generate_request_id_with_prefix(prefix: &str) -> String {
    if prefix.is_empty() {
        generate_request_id()
    } else {
        format!("{}{}", prefix, Uuid::now_v7())
    }
}

/// Set the current request ID for this thread/task
///
/// Call this at the start of request processing
pub fn set_request_id(id: String) {
    CURRENT_REQUEST_ID.with(|cell| {
        *cell.borrow_mut() = Some(id);
    });
}

/// Get the current request ID for this thread/task
///
/// Returns the request ID if set, otherwise generates a new one
pub fn get_request_id() -> String {
    CURRENT_REQUEST_ID.with(|cell| {
        let borrowed = cell.borrow();
        match &*borrowed {
            Some(id) => id.clone(),
            None => {
                drop(borrowed);
                let new_id = generate_request_id();
                *cell.borrow_mut() = Some(new_id.clone());
                new_id
            }
        }
    })
}

/// Get the current request ID if set, without generating a new one
pub fn try_get_request_id() -> Option<String> {
    CURRENT_REQUEST_ID.with(|cell| cell.borrow().clone())
}

/// Clear the current request ID (call at end of request)
pub fn clear_request_id() {
    CURRENT_REQUEST_ID.with(|cell| {
        *cell.borrow_mut() = None;
    });
}

/// Request context with ID and metadata
#[derive(Debug, Clone)]
pub struct RequestContext {
    /// Unique request ID
    pub id: String,
    /// Start time of the request
    pub start_time: std::time::Instant,
    /// Optional user ID if authenticated
    pub user_id: Option<String>,
    /// Optional tenant ID
    pub tenant_id: Option<String>,
}

impl RequestContext {
    /// Create a new request context with generated ID
    pub fn new() -> Self {
        Self {
            id: generate_request_id(),
            start_time: std::time::Instant::now(),
            user_id: None,
            tenant_id: None,
        }
    }

    /// Create with a specific request ID
    pub fn with_id(id: String) -> Self {
        Self {
            id,
            start_time: std::time::Instant::now(),
            user_id: None,
            tenant_id: None,
        }
    }

    /// Set user ID
    pub fn with_user(mut self, user_id: String) -> Self {
        self.user_id = Some(user_id);
        self
    }

    /// Set tenant ID
    pub fn with_tenant(mut self, tenant_id: String) -> Self {
        self.tenant_id = Some(tenant_id);
        self
    }

    /// Get elapsed time since request start
    pub fn elapsed_ms(&self) -> u64 {
        self.start_time.elapsed().as_millis() as u64
    }

    /// Create a tracing span for this request
    pub fn create_span(&self) -> tracing::Span {
        tracing::info_span!(
            "request",
            request_id = %self.id,
            user_id = ?self.user_id,
            tenant_id = ?self.tenant_id,
        )
    }
}

impl Default for RequestContext {
    fn default() -> Self {
        Self::new()
    }
}

/// Guard that clears request ID when dropped
pub struct RequestIdGuard {
    _private: (),
}

impl RequestIdGuard {
    /// Create a new guard and set the request ID
    pub fn new(id: String) -> Self {
        set_request_id(id);
        Self { _private: () }
    }

    /// Create a guard with a new generated ID
    pub fn generate() -> Self {
        Self::new(generate_request_id())
    }
}

impl Drop for RequestIdGuard {
    fn drop(&mut self) {
        clear_request_id();
    }
}

// ============================================================================
// Macros for convenient logging with request ID
// ============================================================================

/// Log with request ID automatically included
#[macro_export]
macro_rules! log_with_request_id {
    ($level:ident, $($arg:tt)*) => {
        {
            let request_id = $crate::server::middleware::request_id::get_request_id();
            tracing::$level!(request_id = %request_id, $($arg)*);
        }
    };
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_generate_request_id() {
        let id1 = generate_request_id();
        let id2 = generate_request_id();

        // Should be valid UUIDs
        assert!(Uuid::parse_str(&id1).is_ok());
        assert!(Uuid::parse_str(&id2).is_ok());

        // Should be unique
        assert_ne!(id1, id2);
    }

    #[test]
    fn test_generate_with_prefix() {
        let id = generate_request_id_with_prefix("req-");
        assert!(id.starts_with("req-"));
    }

    #[test]
    fn test_set_and_get_request_id() {
        let test_id = "test-123".to_string();
        set_request_id(test_id.clone());

        assert_eq!(get_request_id(), test_id);

        clear_request_id();
        // After clear, should generate new ID
        let new_id = get_request_id();
        assert_ne!(new_id, test_id);
    }

    #[test]
    fn test_try_get_request_id() {
        clear_request_id();

        // Should be None when not set
        assert!(try_get_request_id().is_none());

        set_request_id("test-456".to_string());
        assert_eq!(try_get_request_id(), Some("test-456".to_string()));

        clear_request_id();
    }

    #[test]
    fn test_request_id_guard() {
        clear_request_id();

        {
            let _guard = RequestIdGuard::new("guard-test".to_string());
            assert_eq!(get_request_id(), "guard-test");
        }

        // After guard is dropped, ID should be cleared
        assert!(try_get_request_id().is_none());
    }

    #[test]
    fn test_request_context() {
        let ctx = RequestContext::new()
            .with_user("user-123".to_string())
            .with_tenant("tenant-456".to_string());

        assert!(!ctx.id.is_empty());
        assert_eq!(ctx.user_id, Some("user-123".to_string()));
        assert_eq!(ctx.tenant_id, Some("tenant-456".to_string()));

        // Elapsed should be very small
        assert!(ctx.elapsed_ms() < 100);
    }
}
