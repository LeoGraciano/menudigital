//! Offline Cache (T5.2)
//!
//! File-backed JSON cache that persists menu and order data between app
//! launches and serves stale data when the REST API is unreachable.
#![allow(dead_code)]
//!
//! # Usage
//! ```rust,ignore
//! let cache = OfflineCache::new();
//!
//! // Store data
//! cache.set(KEY_CATEGORIES, &categories).ok();
//!
//! // Read data (returns None if cache miss or deserialization fails)
//! if let Some(entry) = cache.get::<Vec<CategoryResponse>>(KEY_CATEGORIES) {
//!     if !entry.is_stale(DEFAULT_TTL_SECS) {
//!         return Ok(entry.data);
//!     }
//! }
//! ```

use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf, time::SystemTime};

// ============================================================================
// Cache entry
// ============================================================================

/// A cached value with a Unix-epoch timestamp for TTL checks.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheEntry<T> {
    pub data: T,
    /// Seconds since the Unix epoch when this entry was written.
    pub stored_at: u64,
}

impl<T> CacheEntry<T> {
    pub fn new(data: T) -> Self {
        let stored_at = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        Self { data, stored_at }
    }

    /// Returns `true` when the entry is older than `max_age_secs`.
    pub fn is_stale(&self, max_age_secs: u64) -> bool {
        let now = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        now.saturating_sub(self.stored_at) >= max_age_secs
    }

    /// Age of this entry in seconds.
    pub fn age_secs(&self) -> u64 {
        let now = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        now.saturating_sub(self.stored_at)
    }
}

// ============================================================================
// Cache error
// ============================================================================

#[derive(Debug)]
pub enum CacheError {
    Serialization(serde_json::Error),
    Io(std::io::Error),
}

impl std::fmt::Display for CacheError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CacheError::Serialization(e) => write!(f, "Cache serialization error: {}", e),
            CacheError::Io(e) => write!(f, "Cache IO error: {}", e),
        }
    }
}

impl From<serde_json::Error> for CacheError {
    fn from(e: serde_json::Error) -> Self {
        CacheError::Serialization(e)
    }
}

impl From<std::io::Error> for CacheError {
    fn from(e: std::io::Error) -> Self {
        CacheError::Io(e)
    }
}

// ============================================================================
// OfflineCache
// ============================================================================

/// File-backed key-value cache using JSON serialization.
pub struct OfflineCache {
    base_dir: PathBuf,
}

impl OfflineCache {
    /// Creates a cache in the OS temporary directory under `menudigital_cache/`.
    pub fn new() -> Self {
        let mut dir = std::env::temp_dir();
        dir.push("menudigital_cache");
        let _ = fs::create_dir_all(&dir);
        Self { base_dir: dir }
    }

    /// Creates a cache at a custom path — useful for tests.
    pub fn with_dir(dir: PathBuf) -> Self {
        let _ = fs::create_dir_all(&dir);
        Self { base_dir: dir }
    }

    fn path(&self, key: &str) -> PathBuf {
        self.base_dir.join(format!("{}.json", key))
    }

    /// Reads and deserializes a `CacheEntry<T>`.
    ///
    /// Returns `None` on cache miss or if the stored bytes can no longer be
    /// deserialized (e.g. schema changed).
    pub fn get<T: for<'de> Deserialize<'de>>(&self, key: &str) -> Option<CacheEntry<T>> {
        let data = fs::read(self.path(key)).ok()?;
        serde_json::from_slice(&data).ok()
    }

    /// Serializes `value` and writes it to disk, wrapped in a `CacheEntry`.
    pub fn set<T: Serialize>(&self, key: &str, value: &T) -> Result<(), CacheError> {
        let entry = CacheEntry::new(value);
        let bytes = serde_json::to_vec(&entry)?;
        fs::write(self.path(key), bytes)?;
        Ok(())
    }

    /// Returns `true` if there is a file for `key` (regardless of content).
    pub fn has(&self, key: &str) -> bool {
        self.path(key).exists()
    }

    /// Removes the cache file for `key`.
    pub fn invalidate(&self, key: &str) {
        let _ = fs::remove_file(self.path(key));
    }

    /// Removes all cache files in the directory.
    pub fn clear(&self) {
        let _ = fs::remove_dir_all(&self.base_dir);
        let _ = fs::create_dir_all(&self.base_dir);
    }
}

impl Default for OfflineCache {
    fn default() -> Self {
        Self::new()
    }
}

// ============================================================================
// Well-known keys and defaults
// ============================================================================

pub const KEY_CATEGORIES: &str = "categories";
pub const KEY_MENU_ITEMS: &str = "menu_items";
pub const KEY_TABLES: &str = "tables";
pub const KEY_ORDERS: &str = "orders";

/// Default time-to-live: 5 minutes.
pub const DEFAULT_TTL_SECS: u64 = 300;
/// Long-lived TTL for rarely-changing data (menu categories, items): 1 hour.
pub const LONG_TTL_SECS: u64 = 3600;
