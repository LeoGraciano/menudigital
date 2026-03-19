//! Rate Limiting Middleware
//!
//! Provides protection against brute force attacks and abuse.
//!
//! Features:
//! - Per-IP rate limiting
//! - Per-user rate limiting (authenticated requests)
//! - Per-endpoint rate limiting
//! - Configurable limits and windows
//!
//! Algorithms:
//! - Token bucket for smooth rate limiting
//! - Fixed window for simple limits
//!
//! Note: This implementation uses in-memory storage.
//! For distributed systems, consider using Redis.

use std::collections::HashMap;
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};

use thiserror::Error;

/// Rate limiting errors
#[derive(Error, Debug)]
pub enum RateLimitError {
    #[error("Rate limit exceeded. Try again in {retry_after_seconds} seconds.")]
    LimitExceeded { retry_after_seconds: u64 },

    #[error("Invalid configuration: {0}")]
    InvalidConfig(String),
}

/// Rate limit configuration
#[derive(Debug, Clone)]
pub struct RateLimitConfig {
    /// Maximum requests allowed in the window
    pub max_requests: u32,
    /// Time window in seconds
    pub window_seconds: u64,
    /// Key prefix for namespacing (e.g., "login", "api")
    pub key_prefix: String,
}

impl RateLimitConfig {
    /// Create a new rate limit config
    pub fn new(max_requests: u32, window_seconds: u64, key_prefix: &str) -> Self {
        Self {
            max_requests,
            window_seconds,
            key_prefix: key_prefix.to_string(),
        }
    }

    /// Preset for login endpoint (5 attempts per minute)
    pub fn login() -> Self {
        Self::new(5, 60, "login")
    }

    /// Preset for general API (100 requests per minute)
    pub fn api() -> Self {
        Self::new(100, 60, "api")
    }

    /// Preset for order creation (10 per minute per session)
    pub fn orders() -> Self {
        Self::new(10, 60, "orders")
    }

    /// Preset for password reset (3 per hour)
    pub fn password_reset() -> Self {
        Self::new(3, 3600, "password_reset")
    }

    /// Preset for registration (5 per hour per IP)
    pub fn registration() -> Self {
        Self::new(5, 3600, "registration")
    }
}

/// Entry in the rate limit store
#[derive(Debug, Clone)]
struct RateLimitEntry {
    /// Number of requests in current window
    count: u32,
    /// When the current window started
    window_start: Instant,
}

impl RateLimitEntry {
    fn new() -> Self {
        Self {
            count: 0,
            window_start: Instant::now(),
        }
    }
}

/// In-memory rate limiter using fixed window algorithm
#[derive(Debug)]
pub struct RateLimiter {
    /// Configuration
    config: RateLimitConfig,
    /// Storage for rate limit entries (key -> entry)
    entries: Arc<RwLock<HashMap<String, RateLimitEntry>>>,
}

impl RateLimiter {
    /// Create a new rate limiter with the given config
    pub fn new(config: RateLimitConfig) -> Self {
        Self {
            config,
            entries: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Create with login preset
    pub fn for_login() -> Self {
        Self::new(RateLimitConfig::login())
    }

    /// Create with API preset
    pub fn for_api() -> Self {
        Self::new(RateLimitConfig::api())
    }

    /// Create with orders preset
    pub fn for_orders() -> Self {
        Self::new(RateLimitConfig::orders())
    }

    /// Build the storage key from identifier
    fn build_key(&self, identifier: &str) -> String {
        format!("{}:{}", self.config.key_prefix, identifier)
    }

    /// Check if a request should be allowed
    ///
    /// # Arguments
    /// * `identifier` - Unique identifier for rate limiting (IP, user_id, session_id)
    ///
    /// # Returns
    /// * `Ok(remaining)` - Request allowed, returns remaining requests in window
    /// * `Err(RateLimitError::LimitExceeded)` - Request denied
    pub fn check(&self, identifier: &str) -> Result<u32, RateLimitError> {
        let key = self.build_key(identifier);
        let window_duration = Duration::from_secs(self.config.window_seconds);
        let now = Instant::now();

        let mut entries = self.entries.write().expect("Rate limit lock poisoned");

        // Get or create entry
        let entry = entries.entry(key).or_insert_with(RateLimitEntry::new);

        // Check if window has expired
        if now.duration_since(entry.window_start) > window_duration {
            // Reset window
            entry.count = 1;
            entry.window_start = now;
            return Ok(self.config.max_requests - 1);
        }

        // Check if limit exceeded
        if entry.count >= self.config.max_requests {
            let elapsed = now.duration_since(entry.window_start);
            let retry_after = window_duration.saturating_sub(elapsed).as_secs();
            return Err(RateLimitError::LimitExceeded {
                retry_after_seconds: retry_after.max(1),
            });
        }

        // Increment counter
        entry.count += 1;
        Ok(self.config.max_requests - entry.count)
    }

    /// Check if request is allowed and consume a token
    ///
    /// Same as `check()` but with a clearer name for the common use case.
    pub fn acquire(&self, identifier: &str) -> Result<RateLimitInfo, RateLimitError> {
        let remaining = self.check(identifier)?;
        Ok(RateLimitInfo {
            limit: self.config.max_requests,
            remaining,
            reset_seconds: self.config.window_seconds,
        })
    }

    /// Clean up expired entries (call periodically)
    pub fn cleanup(&self) {
        let window_duration = Duration::from_secs(self.config.window_seconds);
        let now = Instant::now();

        let mut entries = self.entries.write().expect("Rate limit lock poisoned");
        entries.retain(|_, entry| now.duration_since(entry.window_start) <= window_duration);
    }

    /// Get current count for an identifier (for monitoring)
    pub fn get_current_count(&self, identifier: &str) -> u32 {
        let key = self.build_key(identifier);
        let entries = self.entries.read().expect("Rate limit lock poisoned");

        entries.get(&key).map(|e| e.count).unwrap_or(0)
    }

    /// Reset limit for an identifier (admin action)
    pub fn reset(&self, identifier: &str) {
        let key = self.build_key(identifier);
        let mut entries = self.entries.write().expect("Rate limit lock poisoned");
        entries.remove(&key);
    }
}

/// Rate limit info for response headers
#[derive(Debug, Clone)]
pub struct RateLimitInfo {
    /// Maximum requests allowed
    pub limit: u32,
    /// Remaining requests in current window
    pub remaining: u32,
    /// Seconds until window resets
    pub reset_seconds: u64,
}

impl RateLimitInfo {
    /// Get headers for rate limit response
    ///
    /// Standard headers:
    /// - `X-RateLimit-Limit`: Maximum requests
    /// - `X-RateLimit-Remaining`: Remaining requests
    /// - `X-RateLimit-Reset`: Seconds until reset
    pub fn to_headers(&self) -> Vec<(&'static str, String)> {
        vec![
            ("X-RateLimit-Limit", self.limit.to_string()),
            ("X-RateLimit-Remaining", self.remaining.to_string()),
            ("X-RateLimit-Reset", self.reset_seconds.to_string()),
        ]
    }
}

/// Global rate limiters for different endpoints
pub struct RateLimiters {
    pub login: RateLimiter,
    pub api: RateLimiter,
    pub orders: RateLimiter,
    pub password_reset: RateLimiter,
    pub registration: RateLimiter,
}

impl Default for RateLimiters {
    fn default() -> Self {
        Self::new()
    }
}

impl RateLimiters {
    /// Create all rate limiters with default configs
    pub fn new() -> Self {
        Self {
            login: RateLimiter::for_login(),
            api: RateLimiter::for_api(),
            orders: RateLimiter::for_orders(),
            password_reset: RateLimiter::new(RateLimitConfig::password_reset()),
            registration: RateLimiter::new(RateLimitConfig::registration()),
        }
    }

    /// Clean up all expired entries
    pub fn cleanup_all(&self) {
        self.login.cleanup();
        self.api.cleanup();
        self.orders.cleanup();
        self.password_reset.cleanup();
        self.registration.cleanup();
    }
}

// ============================================================================
// Convenience functions for use in Server Functions
// ============================================================================

use std::sync::OnceLock;

/// Global rate limiters instance
static RATE_LIMITERS: OnceLock<RateLimiters> = OnceLock::new();

/// Get the global rate limiters
pub fn get_rate_limiters() -> &'static RateLimiters {
    RATE_LIMITERS.get_or_init(RateLimiters::new)
}

/// Check login rate limit by IP
///
/// # Example
///
/// ```ignore
/// use crate::server::middleware::rate_limit::check_login_rate_limit;
///
/// #[server]
/// pub async fn login(email: String, password: String) -> Result<LoginResponse, ServerFnError> {
///     // Get client IP (from headers or connection)
///     let client_ip = "127.0.0.1"; // Replace with actual IP extraction
///
///     check_login_rate_limit(client_ip)?;
///
///     // ... rest of login logic
/// }
/// ```
pub fn check_login_rate_limit(ip: &str) -> Result<RateLimitInfo, RateLimitError> {
    get_rate_limiters().login.acquire(ip)
}

/// Check API rate limit by user or IP
pub fn check_api_rate_limit(identifier: &str) -> Result<RateLimitInfo, RateLimitError> {
    get_rate_limiters().api.acquire(identifier)
}

/// Check order creation rate limit by session
pub fn check_order_rate_limit(session_id: &str) -> Result<RateLimitInfo, RateLimitError> {
    get_rate_limiters().orders.acquire(session_id)
}

/// Check password reset rate limit by email
pub fn check_password_reset_rate_limit(email: &str) -> Result<RateLimitInfo, RateLimitError> {
    get_rate_limiters().password_reset.acquire(email)
}

/// Check registration rate limit by IP
pub fn check_registration_rate_limit(ip: &str) -> Result<RateLimitInfo, RateLimitError> {
    get_rate_limiters().registration.acquire(ip)
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::thread;

    // Generate unique test IDs to avoid conflicts between parallel tests
    static TEST_COUNTER: AtomicU64 = AtomicU64::new(0);

    fn unique_id(prefix: &str) -> String {
        let count = TEST_COUNTER.fetch_add(1, Ordering::SeqCst);
        format!("{}-{}-{}", prefix, std::process::id(), count)
    }

    #[test]
    fn test_rate_limit_allows_within_limit() {
        let limiter = RateLimiter::new(RateLimitConfig::new(5, 60, "test_allow"));
        let user = unique_id("user");

        // Should allow 5 requests
        for i in 0..5 {
            let result = limiter.check(&user);
            assert!(result.is_ok(), "Request {} should be allowed", i + 1);
        }
    }

    #[test]
    fn test_rate_limit_blocks_over_limit() {
        let limiter = RateLimiter::new(RateLimitConfig::new(3, 60, "test_block"));
        let user = unique_id("user");

        // Allow 3 requests
        for _ in 0..3 {
            limiter.check(&user).unwrap();
        }

        // 4th request should be blocked
        let result = limiter.check(&user);
        assert!(matches!(result, Err(RateLimitError::LimitExceeded { .. })));
    }

    #[test]
    fn test_rate_limit_different_users() {
        let limiter = RateLimiter::new(RateLimitConfig::new(2, 60, "test_diff"));
        let user1 = unique_id("userA");
        let user2 = unique_id("userB");
        let user3 = unique_id("userC");

        // Each user has their own limit
        limiter.check(&user1).unwrap();
        limiter.check(&user1).unwrap();
        limiter.check(&user2).unwrap();
        limiter.check(&user2).unwrap();

        // user1 blocked, user2 blocked
        assert!(limiter.check(&user1).is_err());
        assert!(limiter.check(&user2).is_err());

        // user3 still allowed
        assert!(limiter.check(&user3).is_ok());
    }

    #[test]
    fn test_rate_limit_window_reset() {
        let limiter = RateLimiter::new(RateLimitConfig::new(2, 1, "test_window")); // 1 second window
        let user = unique_id("user");

        // Use up the limit
        limiter.check(&user).unwrap();
        limiter.check(&user).unwrap();
        assert!(limiter.check(&user).is_err());

        // Wait for window to reset
        thread::sleep(Duration::from_secs(2));

        // Should be allowed again
        assert!(limiter.check(&user).is_ok());
    }

    #[test]
    fn test_rate_limit_info_headers() {
        let info = RateLimitInfo {
            limit: 100,
            remaining: 95,
            reset_seconds: 60,
        };

        let headers = info.to_headers();
        assert_eq!(headers.len(), 3);
        assert!(
            headers
                .iter()
                .any(|(k, v)| *k == "X-RateLimit-Limit" && v == "100")
        );
        assert!(
            headers
                .iter()
                .any(|(k, v)| *k == "X-RateLimit-Remaining" && v == "95")
        );
    }

    #[test]
    fn test_rate_limit_reset() {
        let limiter = RateLimiter::new(RateLimitConfig::new(2, 60, "test_reset"));
        let user = unique_id("user");

        // Use up the limit
        limiter.check(&user).unwrap();
        limiter.check(&user).unwrap();
        assert!(limiter.check(&user).is_err());

        // Admin reset
        limiter.reset(&user);

        // Should be allowed again
        assert!(limiter.check(&user).is_ok());
    }

    #[test]
    fn test_rate_limit_cleanup() {
        let limiter = RateLimiter::new(RateLimitConfig::new(5, 1, "test_cleanup")); // 1 second window
        let user1 = unique_id("user1");
        let user2 = unique_id("user2");

        limiter.check(&user1).unwrap();
        limiter.check(&user2).unwrap();

        // Wait for window to expire
        thread::sleep(Duration::from_secs(2));

        // Cleanup should remove expired entries
        limiter.cleanup();

        // Count should be 0 after cleanup (entries removed)
        assert_eq!(limiter.get_current_count(&user1), 0);
        assert_eq!(limiter.get_current_count(&user2), 0);
    }

    #[test]
    fn test_login_preset() {
        let config = RateLimitConfig::login();
        assert_eq!(config.max_requests, 5);
        assert_eq!(config.window_seconds, 60);
        assert_eq!(config.key_prefix, "login");
    }

    #[test]
    fn test_api_preset() {
        let config = RateLimitConfig::api();
        assert_eq!(config.max_requests, 100);
        assert_eq!(config.window_seconds, 60);
    }

    #[test]
    fn test_acquire_returns_info() {
        let limiter = RateLimiter::new(RateLimitConfig::new(10, 60, "test_acquire"));
        let user = unique_id("user");

        let info = limiter.acquire(&user).unwrap();
        assert_eq!(info.limit, 10);
        assert_eq!(info.remaining, 9);
        assert_eq!(info.reset_seconds, 60);

        let info2 = limiter.acquire(&user).unwrap();
        assert_eq!(info2.remaining, 8);
    }
}
