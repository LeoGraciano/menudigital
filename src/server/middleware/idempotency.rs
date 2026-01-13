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

use once_cell::sync::Lazy;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::RwLock;

/// How long to keep idempotency results (24 hours)
const CACHE_TTL: Duration = Duration::from_secs(24 * 60 * 60);

/// Stored response for idempotent request
#[derive(Clone, Serialize, Deserialize)]
pub struct CachedResponse {
    pub data: String, // JSON serialized response
    created_at: u64,  // Unix timestamp in seconds
}

/// Global idempotency cache
static IDEMPOTENCY_CACHE: Lazy<Arc<IdempotencyCache>> =
    Lazy::new(|| Arc::new(IdempotencyCache::new()));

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
                .expect("System time is before UNIX_EPOCH")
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

        cache.insert(
            key,
            CachedResponse {
                data,
                created_at: now,
            },
        );

        // Cleanup old entries (simple approach - for production use background task)
        cache.retain(|_, v| now - v.created_at < CACHE_TTL.as_secs());
    }

    /// Check if key exists (including in-progress)
    pub async fn exists(&self, key: &str) -> bool {
        let cache = self.cache.read().await;
        if let Some(cached) = cache.get(key) {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("System time is before UNIX_EPOCH")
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
                .expect("System time is before UNIX_EPOCH")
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
pub async fn check_idempotency<T: for<'de> Deserialize<'de>>(key: &str) -> Option<T> {
    let cache = IdempotencyCache::global();
    if let Some(data) = cache.get(key).await
        && !data.is_empty() {
            return serde_json::from_str(&data).ok();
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

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_cache_set_and_get() {
        let cache = IdempotencyCache::new();
        let key = "test_key_1";
        let data = r#"{"result": "success"}"#;

        cache.set(key.to_string(), data.to_string()).await;

        let result = cache.get(key).await;
        assert_eq!(result, Some(data.to_string()));
    }

    #[tokio::test]
    async fn test_cache_get_nonexistent() {
        let cache = IdempotencyCache::new();

        let result = cache.get("nonexistent_key").await;
        assert_eq!(result, None);
    }

    #[tokio::test]
    async fn test_cache_exists() {
        let cache = IdempotencyCache::new();
        let key = "test_key_exists";

        assert!(!cache.exists(key).await);

        cache.set(key.to_string(), "data".to_string()).await;

        assert!(cache.exists(key).await);
    }

    #[tokio::test]
    async fn test_try_lock_success() {
        let cache = IdempotencyCache::new();
        let key = "lock_key";

        // First lock should succeed
        assert!(cache.try_lock(key).await);
    }

    #[tokio::test]
    async fn test_try_lock_already_locked() {
        let cache = IdempotencyCache::new();
        let key = "already_locked_key";

        // First lock succeeds
        assert!(cache.try_lock(key).await);

        // Second lock fails (already locked)
        assert!(!cache.try_lock(key).await);
    }

    #[tokio::test]
    async fn test_try_lock_prevents_duplicate_operations() {
        let cache = IdempotencyCache::new();
        let key = "order_create_abc123";

        // Simulate first request acquiring lock
        let first_request = cache.try_lock(key).await;
        assert!(first_request, "First request should get the lock");

        // Simulate second duplicate request trying to acquire lock
        let second_request = cache.try_lock(key).await;
        assert!(!second_request, "Duplicate request should be blocked");

        // After first request completes, set the result
        cache
            .set(key.to_string(), r#"{"order_id": "123"}"#.to_string())
            .await;

        // Now the result should be available
        let cached = cache.get(key).await;
        assert!(cached.is_some());
        assert!(cached.unwrap().contains("order_id"));
    }

    #[tokio::test]
    async fn test_cache_overwrites_previous_value() {
        let cache = IdempotencyCache::new();
        let key = "overwrite_key";

        cache.set(key.to_string(), "first_value".to_string()).await;
        cache.set(key.to_string(), "second_value".to_string()).await;

        let result = cache.get(key).await;
        assert_eq!(result, Some("second_value".to_string()));
    }

    #[tokio::test]
    async fn test_multiple_keys_independent() {
        let cache = IdempotencyCache::new();

        cache.set("key1".to_string(), "value1".to_string()).await;
        cache.set("key2".to_string(), "value2".to_string()).await;
        cache.set("key3".to_string(), "value3".to_string()).await;

        assert_eq!(cache.get("key1").await, Some("value1".to_string()));
        assert_eq!(cache.get("key2").await, Some("value2".to_string()));
        assert_eq!(cache.get("key3").await, Some("value3".to_string()));
    }

    #[tokio::test]
    async fn test_check_idempotency_with_typed_response() {
        #[derive(serde::Serialize, serde::Deserialize, Debug, PartialEq)]
        struct OrderResponse {
            id: String,
            status: String,
        }

        let cache = IdempotencyCache::global();
        let key = "typed_order_key";

        let response = OrderResponse {
            id: "order_123".to_string(),
            status: "created".to_string(),
        };

        // Cache the response
        let data = serde_json::to_string(&response).unwrap();
        cache.set(key.to_string(), data).await;

        // Retrieve with type
        let cached: Option<OrderResponse> = check_idempotency(key).await;
        assert!(cached.is_some());
        assert_eq!(cached.unwrap().id, "order_123");
    }

    #[tokio::test]
    async fn test_concurrent_access() {
        let cache = Arc::new(IdempotencyCache::new());
        let mut handles = vec![];

        // Spawn multiple concurrent tasks
        for i in 0..10 {
            let cache_clone = cache.clone();
            let handle = tokio::spawn(async move {
                let key = format!("concurrent_key_{}", i);
                cache_clone.set(key.clone(), format!("value_{}", i)).await;
                cache_clone.get(&key).await
            });
            handles.push(handle);
        }

        // Wait for all tasks and verify results
        for (i, handle) in handles.into_iter().enumerate() {
            let result = handle.await.unwrap();
            assert_eq!(result, Some(format!("value_{}", i)));
        }
    }

    #[tokio::test]
    async fn test_lock_race_condition_prevention() {
        let cache = Arc::new(IdempotencyCache::new());
        let key = "race_condition_key";

        let cache1 = cache.clone();
        let cache2 = cache.clone();
        let key1 = key.to_string();
        let key2 = key.to_string();

        // Spawn two concurrent lock attempts
        let handle1 = tokio::spawn(async move { cache1.try_lock(&key1).await });

        let handle2 = tokio::spawn(async move { cache2.try_lock(&key2).await });

        let result1 = handle1.await.unwrap();
        let result2 = handle2.await.unwrap();

        // Exactly one should succeed, one should fail
        assert!(
            (result1 && !result2) || (!result1 && result2),
            "Exactly one lock should succeed: result1={}, result2={}",
            result1,
            result2
        );
    }
}
