//! Cookie Service - HTTP-only cookie management for secure authentication
//!
//! This module provides utilities for cookie handling in Dioxus 0.7:
//! - Cookie formatting with security attributes
//! - CSRF token generation
//! - Auth context extraction
//!
//! # Dioxus 0.7 Cookie Pattern
//!
//! Reading cookies: Use `#[post("/route", headers: HeaderMap)]` extractor
//! Setting cookies: Return `axum::response::Response` with Set-Cookie headers
//!
//! # Security Features
//! - HTTP-only cookies (not accessible via JavaScript)
//! - Secure flag (HTTPS only in production)
//! - SameSite=Strict (CSRF protection)

use chrono::Duration;
use serde::{Deserialize, Serialize};

// ============================================================================
// Constants
// ============================================================================

/// Cookie name for access token
pub const ACCESS_TOKEN_COOKIE: &str = "access_token";

/// Cookie name for refresh token
pub const REFRESH_TOKEN_COOKIE: &str = "refresh_token";

/// Cookie name for CSRF token (readable by JavaScript)
pub const CSRF_TOKEN_COOKIE: &str = "csrf_token";

/// Header name for CSRF token validation
pub const CSRF_HEADER: &str = "X-CSRF-Token";

// ============================================================================
// Cookie Options
// ============================================================================

/// SameSite cookie attribute
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SameSite {
    Strict,
    Lax,
    None,
}

impl std::fmt::Display for SameSite {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SameSite::Strict => write!(f, "Strict"),
            SameSite::Lax => write!(f, "Lax"),
            SameSite::None => write!(f, "None"),
        }
    }
}

/// Options for setting a cookie
#[derive(Debug, Clone)]
pub struct CookieOptions {
    pub http_only: bool,
    pub secure: bool,
    pub same_site: SameSite,
    pub path: String,
    pub max_age_seconds: Option<i64>,
}

impl Default for CookieOptions {
    fn default() -> Self {
        Self {
            http_only: true,
            secure: true,
            same_site: SameSite::Strict,
            path: "/".to_string(),
            max_age_seconds: None,
        }
    }
}

impl CookieOptions {
    /// Create options for an auth token cookie (HTTP-only, secure)
    pub fn auth_token(duration: Duration) -> Self {
        Self {
            http_only: true,
            secure: cfg!(not(debug_assertions)), // false in debug for localhost
            same_site: SameSite::Strict,
            path: "/".to_string(),
            max_age_seconds: Some(duration.num_seconds()),
        }
    }

    /// Create options for CSRF token cookie (readable by JavaScript)
    pub fn csrf_token(duration: Duration) -> Self {
        Self {
            http_only: false, // Must be readable by JavaScript!
            secure: cfg!(not(debug_assertions)),
            same_site: SameSite::Strict,
            path: "/".to_string(),
            max_age_seconds: Some(duration.num_seconds()),
        }
    }

    /// Create options for deleting a cookie
    pub fn delete() -> Self {
        Self {
            http_only: true,
            secure: cfg!(not(debug_assertions)),
            same_site: SameSite::Strict,
            path: "/".to_string(),
            max_age_seconds: Some(0),
        }
    }
}

// ============================================================================
// Cookie Formatting
// ============================================================================

/// Format a cookie string with all attributes
pub fn format_cookie(name: &str, value: &str, options: &CookieOptions) -> String {
    let mut cookie = format!("{}={}", name, value);

    if options.http_only {
        cookie.push_str("; HttpOnly");
    }

    if options.secure {
        cookie.push_str("; Secure");
    }

    cookie.push_str(&format!("; SameSite={}", options.same_site));
    cookie.push_str(&format!("; Path={}", options.path));

    if let Some(max_age) = options.max_age_seconds {
        cookie.push_str(&format!("; Max-Age={}", max_age));
    }

    cookie
}

/// Generate all Set-Cookie header values for authentication
pub fn generate_auth_cookies(
    access_token: &str,
    refresh_token: &str,
    csrf_token: &str,
) -> Vec<String> {
    vec![
        format_cookie(
            ACCESS_TOKEN_COOKIE,
            access_token,
            &CookieOptions::auth_token(Duration::minutes(15)),
        ),
        format_cookie(
            REFRESH_TOKEN_COOKIE,
            refresh_token,
            &CookieOptions::auth_token(Duration::hours(8)),
        ),
        format_cookie(
            CSRF_TOKEN_COOKIE,
            csrf_token,
            &CookieOptions::csrf_token(Duration::hours(8)),
        ),
    ]
}

/// Generate Set-Cookie header values to clear all auth cookies
pub fn generate_clear_cookies() -> Vec<String> {
    vec![
        format_cookie(ACCESS_TOKEN_COOKIE, "", &CookieOptions::delete()),
        format_cookie(REFRESH_TOKEN_COOKIE, "", &CookieOptions::delete()),
        format_cookie(CSRF_TOKEN_COOKIE, "", &CookieOptions::delete()),
    ]
}

// ============================================================================
// Helper Functions
// ============================================================================

/// Parse a specific cookie value from a cookie header string
pub fn parse_cookie_value(cookies: &str, name: &str) -> Option<String> {
    for cookie in cookies.split(';') {
        let cookie = cookie.trim();
        if let Some((cookie_name, cookie_value)) = cookie.split_once('=')
            && cookie_name.trim() == name {
                return Some(cookie_value.trim().to_string());
            }
    }
    None
}

/// Generate a CSRF token
pub fn generate_csrf_token() -> String {
    use rand::Rng;
    let mut rng = rand::rng();
    let bytes: [u8; 32] = rng.random();
    hex::encode(bytes)
}

/// Validate CSRF token (compare cookie value with header value)
pub fn validate_csrf_token(cookie_token: &str, header_token: &str) -> bool {
    cookie_token == header_token
}

// ============================================================================
// Auth Context
// ============================================================================

/// Authenticated user context extracted from cookies
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthContext {
    pub user_id: String,
    pub tenant_id: Option<String>,
    pub unit_id: Option<String>,
    pub role: String,
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_cookie_basic() {
        let options = CookieOptions {
            http_only: true,
            secure: true,
            same_site: SameSite::Strict,
            path: "/".to_string(),
            max_age_seconds: Some(3600),
        };

        let cookie = format_cookie("test", "value", &options);

        assert!(cookie.contains("test=value"));
        assert!(cookie.contains("HttpOnly"));
        assert!(cookie.contains("Secure"));
        assert!(cookie.contains("SameSite=Strict"));
        assert!(cookie.contains("Path=/"));
        assert!(cookie.contains("Max-Age=3600"));
    }

    #[test]
    fn test_parse_cookie_value() {
        let cookies = "session=abc123; csrf_token=xyz789; other=value";

        assert_eq!(
            parse_cookie_value(cookies, "session"),
            Some("abc123".to_string())
        );
        assert_eq!(
            parse_cookie_value(cookies, "csrf_token"),
            Some("xyz789".to_string())
        );
        assert_eq!(parse_cookie_value(cookies, "missing"), None);
    }

    #[test]
    fn test_csrf_token_generation() {
        let token1 = generate_csrf_token();
        let token2 = generate_csrf_token();

        // Tokens should be 64 characters (32 bytes hex encoded)
        assert_eq!(token1.len(), 64);
        assert_eq!(token2.len(), 64);

        // Tokens should be different
        assert_ne!(token1, token2);
    }

    #[test]
    fn test_validate_csrf_token() {
        assert!(validate_csrf_token("abc123", "abc123"));
        assert!(!validate_csrf_token("abc123", "xyz789"));
    }
}
