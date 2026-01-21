//! Security Headers Middleware
//!
//! Adds security-related HTTP headers to all responses.
//!
//! Headers applied:
//! - `X-Content-Type-Options: nosniff` - Prevents MIME type sniffing
//! - `X-Frame-Options: DENY` - Prevents clickjacking
//! - `X-XSS-Protection: 1; mode=block` - Legacy XSS protection (for older browsers)
//! - `Strict-Transport-Security` - Enforces HTTPS (HSTS)
//! - `Content-Security-Policy` - Controls resource loading
//! - `Referrer-Policy` - Controls referrer information
//! - `Permissions-Policy` - Controls browser features
//!
//! Note: These headers are designed to be used with Axum/Tower middleware.
//! Integration with Dioxus fullstack requires custom setup.

use std::collections::HashMap;

/// Security header configuration
#[derive(Debug, Clone)]
pub struct SecurityHeadersConfig {
    /// Enable Strict-Transport-Security (HSTS)
    /// Only enable in production with HTTPS
    pub enable_hsts: bool,

    /// HSTS max-age in seconds (default: 1 year)
    pub hsts_max_age: u64,

    /// Include subdomains in HSTS
    pub hsts_include_subdomains: bool,

    /// Content Security Policy directives
    pub csp_directives: HashMap<String, String>,

    /// X-Frame-Options value (DENY, SAMEORIGIN, or custom)
    pub frame_options: FrameOptions,

    /// Referrer-Policy value
    pub referrer_policy: ReferrerPolicy,
}

/// X-Frame-Options values
#[derive(Debug, Clone, Default)]
pub enum FrameOptions {
    #[default]
    Deny,
    SameOrigin,
    AllowFrom(String),
}

impl FrameOptions {
    pub fn as_header_value(&self) -> String {
        match self {
            FrameOptions::Deny => "DENY".to_string(),
            FrameOptions::SameOrigin => "SAMEORIGIN".to_string(),
            FrameOptions::AllowFrom(uri) => format!("ALLOW-FROM {}", uri),
        }
    }
}

/// Referrer-Policy values
#[derive(Debug, Clone, Default)]
pub enum ReferrerPolicy {
    NoReferrer,
    NoReferrerWhenDowngrade,
    Origin,
    OriginWhenCrossOrigin,
    SameOrigin,
    #[default]
    StrictOrigin,
    StrictOriginWhenCrossOrigin,
    UnsafeUrl,
}

impl ReferrerPolicy {
    pub fn as_header_value(&self) -> &'static str {
        match self {
            ReferrerPolicy::NoReferrer => "no-referrer",
            ReferrerPolicy::NoReferrerWhenDowngrade => "no-referrer-when-downgrade",
            ReferrerPolicy::Origin => "origin",
            ReferrerPolicy::OriginWhenCrossOrigin => "origin-when-cross-origin",
            ReferrerPolicy::SameOrigin => "same-origin",
            ReferrerPolicy::StrictOrigin => "strict-origin",
            ReferrerPolicy::StrictOriginWhenCrossOrigin => "strict-origin-when-cross-origin",
            ReferrerPolicy::UnsafeUrl => "unsafe-url",
        }
    }
}

impl Default for SecurityHeadersConfig {
    fn default() -> Self {
        let mut csp_directives = HashMap::new();

        // Default CSP: restrictive but allows same-origin resources
        csp_directives.insert("default-src".to_string(), "'self'".to_string());
        csp_directives.insert(
            "script-src".to_string(),
            "'self' 'wasm-unsafe-eval'".to_string(),
        );
        csp_directives.insert(
            "style-src".to_string(),
            "'self' 'unsafe-inline'".to_string(),
        );
        csp_directives.insert("img-src".to_string(), "'self' data: https:".to_string());
        csp_directives.insert("font-src".to_string(), "'self'".to_string());
        csp_directives.insert("connect-src".to_string(), "'self' wss:".to_string());
        csp_directives.insert("frame-ancestors".to_string(), "'none'".to_string());
        csp_directives.insert("form-action".to_string(), "'self'".to_string());
        csp_directives.insert("base-uri".to_string(), "'self'".to_string());
        csp_directives.insert("upgrade-insecure-requests".to_string(), String::new());

        Self {
            enable_hsts: false,     // Disabled by default, enable in production
            hsts_max_age: 31536000, // 1 year
            hsts_include_subdomains: true,
            csp_directives,
            frame_options: FrameOptions::Deny,
            referrer_policy: ReferrerPolicy::StrictOrigin,
        }
    }
}

impl SecurityHeadersConfig {
    /// Create configuration for development (more permissive)
    pub fn development() -> Self {
        let mut config = Self {
            enable_hsts: false,
            ..Default::default()
        };

        // More permissive CSP for development (allows eval for hot reload)
        config.csp_directives.insert(
            "script-src".to_string(),
            "'self' 'unsafe-inline' 'unsafe-eval' 'wasm-unsafe-eval'".to_string(),
        );

        config
    }

    /// Create configuration for production (strict)
    pub fn production() -> Self {
        Self {
            enable_hsts: true,
            ..Default::default()
        }
    }

    /// Build Content-Security-Policy header value
    pub fn build_csp(&self) -> String {
        self.csp_directives
            .iter()
            .map(|(directive, value)| {
                if value.is_empty() {
                    directive.clone()
                } else {
                    format!("{} {}", directive, value)
                }
            })
            .collect::<Vec<_>>()
            .join("; ")
    }

    /// Build HSTS header value
    pub fn build_hsts(&self) -> String {
        let mut value = format!("max-age={}", self.hsts_max_age);
        if self.hsts_include_subdomains {
            value.push_str("; includeSubDomains");
        }
        value
    }

    /// Get all security headers as key-value pairs
    pub fn get_headers(&self) -> Vec<(&'static str, String)> {
        let mut headers = vec![
            ("X-Content-Type-Options", "nosniff".to_string()),
            ("X-Frame-Options", self.frame_options.as_header_value()),
            ("X-XSS-Protection", "1; mode=block".to_string()),
            (
                "Referrer-Policy",
                self.referrer_policy.as_header_value().to_string(),
            ),
            ("Content-Security-Policy", self.build_csp()),
            (
                "Permissions-Policy",
                "camera=(), microphone=(), geolocation=(self), payment=()".to_string(),
            ),
        ];

        if self.enable_hsts {
            headers.push(("Strict-Transport-Security", self.build_hsts()));
        }

        headers
    }
}

/// Security headers for use in responses
///
/// This struct provides a convenient way to add security headers to responses.
///
/// # Example
///
/// ```ignore
/// use crate::server::middleware::security_headers::SecurityHeaders;
///
/// // Get default security headers
/// let headers = SecurityHeaders::default();
///
/// // Apply to response
/// for (name, value) in headers.iter() {
///     response.headers_mut().insert(name, value.parse().unwrap());
/// }
/// ```
#[derive(Debug, Clone)]
pub struct SecurityHeaders {
    config: SecurityHeadersConfig,
}

impl Default for SecurityHeaders {
    fn default() -> Self {
        Self::new(SecurityHeadersConfig::default())
    }
}

impl SecurityHeaders {
    /// Create with custom configuration
    pub fn new(config: SecurityHeadersConfig) -> Self {
        Self { config }
    }

    /// Create for development environment
    pub fn development() -> Self {
        Self::new(SecurityHeadersConfig::development())
    }

    /// Create for production environment
    pub fn production() -> Self {
        Self::new(SecurityHeadersConfig::production())
    }

    /// Get headers as iterator
    pub fn iter(&self) -> impl Iterator<Item = (&'static str, String)> + '_ {
        self.config.get_headers().into_iter()
    }

    /// Get headers as Vec
    pub fn to_vec(&self) -> Vec<(&'static str, String)> {
        self.config.get_headers()
    }
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_default_headers() {
        let headers = SecurityHeaders::default();
        let header_vec = headers.to_vec();

        // Should have at least 6 headers
        assert!(header_vec.len() >= 6);

        // Check specific headers exist
        let header_names: Vec<_> = header_vec.iter().map(|(k, _)| *k).collect();
        assert!(header_names.contains(&"X-Content-Type-Options"));
        assert!(header_names.contains(&"X-Frame-Options"));
        assert!(header_names.contains(&"Content-Security-Policy"));
    }

    #[test]
    fn test_production_enables_hsts() {
        let headers = SecurityHeaders::production();
        let header_vec = headers.to_vec();

        let header_names: Vec<_> = header_vec.iter().map(|(k, _)| *k).collect();
        assert!(header_names.contains(&"Strict-Transport-Security"));
    }

    #[test]
    fn test_development_disables_hsts() {
        let headers = SecurityHeaders::development();
        let header_vec = headers.to_vec();

        let header_names: Vec<_> = header_vec.iter().map(|(k, _)| *k).collect();
        assert!(!header_names.contains(&"Strict-Transport-Security"));
    }

    #[test]
    fn test_csp_includes_wasm() {
        let config = SecurityHeadersConfig::default();
        let csp = config.build_csp();

        // WASM support is required for Dioxus
        assert!(csp.contains("wasm-unsafe-eval"));
    }

    #[test]
    fn test_frame_options_deny() {
        let options = FrameOptions::Deny;
        assert_eq!(options.as_header_value(), "DENY");
    }

    #[test]
    fn test_frame_options_sameorigin() {
        let options = FrameOptions::SameOrigin;
        assert_eq!(options.as_header_value(), "SAMEORIGIN");
    }

    #[test]
    fn test_hsts_header_format() {
        let config = SecurityHeadersConfig {
            enable_hsts: true,
            hsts_max_age: 31536000,
            hsts_include_subdomains: true,
            ..Default::default()
        };

        let hsts = config.build_hsts();
        assert!(hsts.contains("max-age=31536000"));
        assert!(hsts.contains("includeSubDomains"));
    }
}
