//! Metrics Collection for Prometheus
//!
//! Provides application metrics in Prometheus format for monitoring.
//!
//! Metrics collected:
//! - HTTP request counts and latencies
//! - Database connection pool stats
//! - Business metrics (orders, payments, etc.)
//! - System metrics (uptime, memory)
//!
//! Usage:
//! Call `get_metrics()` server function to get Prometheus-formatted metrics.

use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Instant;

// ============================================================================
// Metric Types
// ============================================================================

/// Counter metric (monotonically increasing)
#[derive(Debug)]
pub struct Counter {
    name: &'static str,
    help: &'static str,
    value: AtomicU64,
}

impl Counter {
    /// Create a new counter
    pub const fn new(name: &'static str, help: &'static str) -> Self {
        Self {
            name,
            help,
            value: AtomicU64::new(0),
        }
    }

    /// Increment by 1
    pub fn inc(&self) {
        self.value.fetch_add(1, Ordering::Relaxed);
    }

    /// Increment by n
    pub fn inc_by(&self, n: u64) {
        self.value.fetch_add(n, Ordering::Relaxed);
    }

    /// Get current value
    pub fn get(&self) -> u64 {
        self.value.load(Ordering::Relaxed)
    }

    /// Format for Prometheus
    pub fn to_prometheus(&self) -> String {
        format!(
            "# HELP {} {}\n# TYPE {} counter\n{} {}\n",
            self.name,
            self.help,
            self.name,
            self.name,
            self.get()
        )
    }
}

/// Gauge metric (can go up and down)
#[derive(Debug)]
pub struct Gauge {
    name: &'static str,
    help: &'static str,
    value: AtomicU64,
}

impl Gauge {
    /// Create a new gauge
    pub const fn new(name: &'static str, help: &'static str) -> Self {
        Self {
            name,
            help,
            value: AtomicU64::new(0),
        }
    }

    /// Set value
    pub fn set(&self, val: u64) {
        self.value.store(val, Ordering::Relaxed);
    }

    /// Increment by 1
    pub fn inc(&self) {
        self.value.fetch_add(1, Ordering::Relaxed);
    }

    /// Decrement by 1
    pub fn dec(&self) {
        self.value.fetch_sub(1, Ordering::Relaxed);
    }

    /// Get current value
    pub fn get(&self) -> u64 {
        self.value.load(Ordering::Relaxed)
    }

    /// Format for Prometheus
    pub fn to_prometheus(&self) -> String {
        format!(
            "# HELP {} {}\n# TYPE {} gauge\n{} {}\n",
            self.name,
            self.help,
            self.name,
            self.name,
            self.get()
        )
    }
}

/// Histogram bucket
#[derive(Debug)]
struct HistogramBucket {
    le: f64,
    count: AtomicU64,
}

/// Histogram metric for latency distribution
#[derive(Debug)]
pub struct Histogram {
    name: &'static str,
    help: &'static str,
    buckets: Vec<HistogramBucket>,
    sum: AtomicU64,
    count: AtomicU64,
}

impl Histogram {
    /// Create with default latency buckets (in milliseconds)
    pub fn new_latency(name: &'static str, help: &'static str) -> Self {
        let bucket_boundaries = vec![
            5.0, 10.0, 25.0, 50.0, 100.0, 250.0, 500.0, 1000.0, 2500.0, 5000.0, 10000.0,
        ];
        let buckets = bucket_boundaries
            .into_iter()
            .map(|le| HistogramBucket {
                le,
                count: AtomicU64::new(0),
            })
            .collect();

        Self {
            name,
            help,
            buckets,
            sum: AtomicU64::new(0),
            count: AtomicU64::new(0),
        }
    }

    /// Observe a value
    pub fn observe(&self, value_ms: f64) {
        // Increment count
        self.count.fetch_add(1, Ordering::Relaxed);

        // Add to sum (store as micros for precision)
        let micros = (value_ms * 1000.0) as u64;
        self.sum.fetch_add(micros, Ordering::Relaxed);

        // Increment appropriate buckets
        for bucket in &self.buckets {
            if value_ms <= bucket.le {
                bucket.count.fetch_add(1, Ordering::Relaxed);
            }
        }
    }

    /// Format for Prometheus
    pub fn to_prometheus(&self) -> String {
        let mut output = format!(
            "# HELP {} {}\n# TYPE {} histogram\n",
            self.name, self.help, self.name
        );

        for bucket in &self.buckets {
            output.push_str(&format!(
                "{}_bucket{{le=\"{}\"}} {}\n",
                self.name,
                bucket.le,
                bucket.count.load(Ordering::Relaxed)
            ));
        }

        // +Inf bucket
        output.push_str(&format!(
            "{}_bucket{{le=\"+Inf\"}} {}\n",
            self.name,
            self.count.load(Ordering::Relaxed)
        ));

        // Sum and count
        let sum_ms = self.sum.load(Ordering::Relaxed) as f64 / 1000.0;
        output.push_str(&format!("{}_sum {}\n", self.name, sum_ms));
        output.push_str(&format!(
            "{}_count {}\n",
            self.name,
            self.count.load(Ordering::Relaxed)
        ));

        output
    }
}

// ============================================================================
// Application Metrics
// ============================================================================

/// Global application metrics
pub struct AppMetrics {
    // HTTP metrics
    pub http_requests_total: Counter,
    pub http_requests_failed: Counter,
    pub http_request_duration_ms: Histogram,

    // Auth metrics
    pub login_attempts_total: Counter,
    pub login_success_total: Counter,
    pub login_failed_total: Counter,
    pub active_sessions: Gauge,

    // Business metrics
    pub orders_created_total: Counter,
    pub orders_completed_total: Counter,
    pub payments_processed_total: Counter,
    pub payments_amount_total: AtomicU64, // in cents

    // System metrics
    pub start_time: Instant,
}

impl AppMetrics {
    /// Create new metrics instance
    pub fn new() -> Self {
        Self {
            // HTTP
            http_requests_total: Counter::new(
                "menudigital_http_requests_total",
                "Total number of HTTP requests",
            ),
            http_requests_failed: Counter::new(
                "menudigital_http_requests_failed_total",
                "Total number of failed HTTP requests",
            ),
            http_request_duration_ms: Histogram::new_latency(
                "menudigital_http_request_duration_milliseconds",
                "HTTP request latency in milliseconds",
            ),

            // Auth
            login_attempts_total: Counter::new(
                "menudigital_login_attempts_total",
                "Total number of login attempts",
            ),
            login_success_total: Counter::new(
                "menudigital_login_success_total",
                "Total number of successful logins",
            ),
            login_failed_total: Counter::new(
                "menudigital_login_failed_total",
                "Total number of failed logins",
            ),
            active_sessions: Gauge::new(
                "menudigital_active_sessions",
                "Number of active user sessions",
            ),

            // Business
            orders_created_total: Counter::new(
                "menudigital_orders_created_total",
                "Total number of orders created",
            ),
            orders_completed_total: Counter::new(
                "menudigital_orders_completed_total",
                "Total number of orders completed",
            ),
            payments_processed_total: Counter::new(
                "menudigital_payments_processed_total",
                "Total number of payments processed",
            ),
            payments_amount_total: AtomicU64::new(0),

            // System
            start_time: Instant::now(),
        }
    }

    /// Get uptime in seconds
    pub fn uptime_seconds(&self) -> u64 {
        self.start_time.elapsed().as_secs()
    }

    /// Record a payment amount (in cents)
    pub fn record_payment(&self, amount_cents: u64) {
        self.payments_processed_total.inc();
        self.payments_amount_total
            .fetch_add(amount_cents, Ordering::Relaxed);
    }

    /// Format all metrics for Prometheus
    pub fn to_prometheus(&self) -> String {
        let mut output = String::new();

        // HTTP metrics
        output.push_str(&self.http_requests_total.to_prometheus());
        output.push_str(&self.http_requests_failed.to_prometheus());
        output.push_str(&self.http_request_duration_ms.to_prometheus());

        // Auth metrics
        output.push_str(&self.login_attempts_total.to_prometheus());
        output.push_str(&self.login_success_total.to_prometheus());
        output.push_str(&self.login_failed_total.to_prometheus());
        output.push_str(&self.active_sessions.to_prometheus());

        // Business metrics
        output.push_str(&self.orders_created_total.to_prometheus());
        output.push_str(&self.orders_completed_total.to_prometheus());
        output.push_str(&self.payments_processed_total.to_prometheus());

        // Payments amount
        let amount = self.payments_amount_total.load(Ordering::Relaxed);
        output.push_str(&format!(
            "# HELP menudigital_payments_amount_cents_total Total payment amount in cents\n\
             # TYPE menudigital_payments_amount_cents_total counter\n\
             menudigital_payments_amount_cents_total {}\n",
            amount
        ));

        // System metrics
        output.push_str(&format!(
            "# HELP menudigital_uptime_seconds Server uptime in seconds\n\
             # TYPE menudigital_uptime_seconds gauge\n\
             menudigital_uptime_seconds {}\n",
            self.uptime_seconds()
        ));

        // Build info
        output.push_str(&format!(
            "# HELP menudigital_build_info Build information\n\
             # TYPE menudigital_build_info gauge\n\
             menudigital_build_info{{version=\"{}\"}} 1\n",
            env!("CARGO_PKG_VERSION")
        ));

        output
    }
}

impl Default for AppMetrics {
    fn default() -> Self {
        Self::new()
    }
}

// Global metrics instance
static METRICS: OnceLock<AppMetrics> = OnceLock::new();

/// Get the global metrics instance
pub fn get_metrics() -> &'static AppMetrics {
    METRICS.get_or_init(AppMetrics::new)
}

// ============================================================================
// Convenience Functions
// ============================================================================

/// Record an HTTP request
pub fn record_http_request(duration_ms: f64, success: bool) {
    let m = get_metrics();
    m.http_requests_total.inc();
    m.http_request_duration_ms.observe(duration_ms);
    if !success {
        m.http_requests_failed.inc();
    }
}

/// Record a login attempt
pub fn record_login_attempt(success: bool) {
    let m = get_metrics();
    m.login_attempts_total.inc();
    if success {
        m.login_success_total.inc();
    } else {
        m.login_failed_total.inc();
    }
}

/// Record order creation
pub fn record_order_created() {
    get_metrics().orders_created_total.inc();
}

/// Record order completion
pub fn record_order_completed() {
    get_metrics().orders_completed_total.inc();
}

/// Record payment
pub fn record_payment(amount_cents: u64) {
    get_metrics().record_payment(amount_cents);
}

/// Get Prometheus-formatted metrics string
pub fn prometheus_metrics() -> String {
    get_metrics().to_prometheus()
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_counter() {
        let counter = Counter::new("test_counter", "A test counter");
        assert_eq!(counter.get(), 0);

        counter.inc();
        assert_eq!(counter.get(), 1);

        counter.inc_by(5);
        assert_eq!(counter.get(), 6);
    }

    #[test]
    fn test_gauge() {
        let gauge = Gauge::new("test_gauge", "A test gauge");
        assert_eq!(gauge.get(), 0);

        gauge.set(10);
        assert_eq!(gauge.get(), 10);

        gauge.inc();
        assert_eq!(gauge.get(), 11);

        gauge.dec();
        assert_eq!(gauge.get(), 10);
    }

    #[test]
    fn test_histogram() {
        let hist = Histogram::new_latency("test_histogram", "A test histogram");

        hist.observe(5.0);
        hist.observe(50.0);
        hist.observe(500.0);

        let output = hist.to_prometheus();
        assert!(output.contains("test_histogram_bucket"));
        assert!(output.contains("test_histogram_sum"));
        assert!(output.contains("test_histogram_count 3"));
    }

    #[test]
    fn test_prometheus_format() {
        let counter = Counter::new("my_counter", "My counter help");
        counter.inc_by(42);

        let output = counter.to_prometheus();
        assert!(output.contains("# HELP my_counter My counter help"));
        assert!(output.contains("# TYPE my_counter counter"));
        assert!(output.contains("my_counter 42"));
    }

    #[test]
    fn test_app_metrics() {
        let metrics = AppMetrics::new();

        metrics.http_requests_total.inc();
        metrics.login_attempts_total.inc();
        metrics.record_payment(1000);

        let output = metrics.to_prometheus();
        assert!(output.contains("menudigital_http_requests_total 1"));
        assert!(output.contains("menudigital_login_attempts_total 1"));
        assert!(output.contains("menudigital_payments_amount_cents_total 1000"));
        assert!(output.contains("menudigital_build_info"));
    }
}
