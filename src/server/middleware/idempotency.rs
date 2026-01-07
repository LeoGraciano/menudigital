//! Idempotency Support for Dioxus Fullstack
//!
//! Provides idempotency checking utilities for server functions.
//! For Dioxus Fullstack, idempotency is handled at the server function level
//! rather than as HTTP middleware.
//!
//! Usage in server functions:
//! ```rust
//! #[server]
//! pub async fn create_order(idempotency_key: Option<String>, ...) -> Result<...> {
//!     if let Some(key) = idempotency_key {
//!         if let Some(cached) = IdempotencyCache::get(&key).await {
//!             return Ok(cached);
//!         }
//!     }
//!     // ... process order ...
//! }
//! ```

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::RwLock;
use once_cell::sync::Lazy;

/// How long to keep idempotency results (24 hours)
const CACHE_TTL: Duration = Duration::from_secs(24 * 60 * 60);

/// Stored response for idempotent request
#[derive(Clone, Serialize, Deserialize)]
pub struct CachedResponse {
    pub data: String, // JSON serialized response
    created_at: u64,  // Unix timestamp in seconds
}

/// Global idempotency cache
static IDEMPOTENCY_CACHE: Lazy<Arc<IdempotencyCache>> = Lazy::new(|| {
    Arc::new(IdempotencyCache::new())
});

/// In-memory idempotency cache
/// For production, consider using Redis for distributed caching
#[derive(Default)]
pub struct IdempotencyCache {
    cache: RwLock<HashMap<String, CachedResponse>>,
}

impl IdempotencyCache {
    pub fn new() -> Self {
        Self {
            cache: RwLock::new(HashMap::new()),
        }
    }

    /// Get the global cache instance
    pub fn global() -> Arc<IdempotencyCache> {
        IDEMPOTENCY_CACHE.clone()
    }

    /// Get cached response if exists and not expired
    pub async fn get(&self, key: &str) -> Option<String> {
        let cache = self.cache.read().await;
        if let Some(cached) = cache.get(key) {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs();

            // Check if not expired
            if now - cached.created_at < CACHE_TTL.as_secs() {
                return Some(cached.data.clone());
            }
        }
        None
    }

    /// Store response in cache
    pub async fn set(&self, key: String, data: String) {
        let mut cache = self.cache.write().await;

        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();

        cache.insert(key, CachedResponse {
            data,
            created_at: now,
        });

        // Cleanup old entries (simple approach - for production use background task)
        cache.retain(|_, v| now - v.created_at < CACHE_TTL.as_secs());
    }

    /// Check if key exists (including in-progress)
    pub async fn exists(&self, key: &str) -> bool {
        let cache = self.cache.read().await;
        if let Some(cached) = cache.get(key) {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs();
            return now - cached.created_at < CACHE_TTL.as_secs();
        }
        false
    }

    /// Try to acquire lock for a key (returns false if already locked)
    pub async fn try_lock(&self, key: &str) -> bool {
        let mut cache = self.cache.write().await;

        // Check if key already exists
        if let Some(cached) = cache.get(key) {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs();
            if now - cached.created_at < CACHE_TTL.as_secs() {
                return false;
            }
        }

        // Insert placeholder to lock
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();

        cache.insert(
            key.to_string(),
            CachedResponse {
                data: String::new(), // Empty = in progress
                created_at: now,
            },
        );
        true
    }
}

/// Helper function to check and return cached response
pub async fn check_idempotency<T: for<'de> Deserialize<'de>>(
    key: &str,
) -> Option<T> {
    let cache = IdempotencyCache::global();
    if let Some(data) = cache.get(key).await {
        if !data.is_empty() {
            return serde_json::from_str(&data).ok();
        }
    }
    None
}

/// Helper function to cache a response
pub async fn cache_response<T: Serialize>(key: &str, response: &T) {
    let cache = IdempotencyCache::global();
    if let Ok(data) = serde_json::to_string(response) {
        cache.set(key.to_string(), data).await;
    }
}
