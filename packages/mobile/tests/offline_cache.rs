//! Offline Cache Tests (T5.2)

use mobile::cache::{CacheEntry, CacheError, DEFAULT_TTL_SECS, KEY_CATEGORIES, OfflineCache};

// ============================================================================
// CacheEntry tests
// ============================================================================

#[test]
fn test_cache_entry_is_not_stale_immediately() {
    let entry = CacheEntry::new(42u32);
    assert!(!entry.is_stale(DEFAULT_TTL_SECS));
}

#[test]
fn test_cache_entry_is_stale_with_zero_ttl() {
    let entry = CacheEntry::new("hello");
    assert!(entry.is_stale(0));
}

#[test]
fn test_cache_entry_age_is_small() {
    let entry = CacheEntry::new(vec![1u8, 2, 3]);
    assert!(entry.age_secs() < 5, "Age should be less than 5 seconds after creation");
}

#[test]
fn test_cache_entry_stored_at_is_recent() {
    use std::time::{SystemTime, UNIX_EPOCH};
    let entry = CacheEntry::new(true);
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs();
    assert!(entry.stored_at <= now);
    assert!(now - entry.stored_at < 5);
}

// ============================================================================
// OfflineCache read/write tests
// ============================================================================

fn temp_cache() -> (OfflineCache, tempfile::TempDir) {
    let dir = tempfile::tempdir().expect("tempdir");
    let cache = OfflineCache::with_dir(dir.path().to_path_buf());
    (cache, dir)
}

#[test]
fn test_set_and_get_string() {
    let (cache, _dir) = temp_cache();
    cache.set("greeting", &"Olá mundo".to_string()).expect("set");
    let entry: mobile::cache::CacheEntry<String> = cache.get("greeting").expect("get");
    assert_eq!(entry.data, "Olá mundo");
}

#[test]
fn test_set_and_get_vec() {
    let (cache, _dir) = temp_cache();
    let items = vec![1u32, 2, 3, 42];
    cache.set(KEY_CATEGORIES, &items).expect("set");
    let entry: mobile::cache::CacheEntry<Vec<u32>> = cache.get(KEY_CATEGORIES).expect("get");
    assert_eq!(entry.data, items);
}

#[test]
fn test_get_missing_key_returns_none() {
    let (cache, _dir) = temp_cache();
    let result: Option<mobile::cache::CacheEntry<String>> = cache.get("nonexistent");
    assert!(result.is_none());
}

#[test]
fn test_has_returns_false_for_missing_key() {
    let (cache, _dir) = temp_cache();
    assert!(!cache.has("missing_key"));
}

#[test]
fn test_has_returns_true_after_set() {
    let (cache, _dir) = temp_cache();
    cache.set("flag", &true).expect("set");
    assert!(cache.has("flag"));
}

#[test]
fn test_invalidate_removes_entry() {
    let (cache, _dir) = temp_cache();
    cache.set("temp_key", &"value").expect("set");
    assert!(cache.has("temp_key"));
    cache.invalidate("temp_key");
    assert!(!cache.has("temp_key"));
}

#[test]
fn test_clear_removes_all_entries() {
    let (cache, _dir) = temp_cache();
    cache.set("a", &1u32).expect("set a");
    cache.set("b", &2u32).expect("set b");
    cache.set("c", &3u32).expect("set c");
    cache.clear();
    assert!(!cache.has("a"));
    assert!(!cache.has("b"));
    assert!(!cache.has("c"));
}

#[test]
fn test_overwrite_existing_entry() {
    let (cache, _dir) = temp_cache();
    cache.set("counter", &1u32).expect("set first");
    cache.set("counter", &99u32).expect("set second");
    let entry: mobile::cache::CacheEntry<u32> = cache.get("counter").expect("get");
    assert_eq!(entry.data, 99);
}

#[test]
fn test_set_nested_struct() {
    use serde::{Deserialize, Serialize};

    #[derive(Debug, PartialEq, Serialize, Deserialize)]
    struct Item {
        id: u32,
        name: String,
    }

    let (cache, _dir) = temp_cache();
    let items = vec![
        Item { id: 1, name: "Frango".to_string() },
        Item { id: 2, name: "Arroz".to_string() },
    ];

    cache.set("items", &items).expect("set");
    let entry: mobile::cache::CacheEntry<Vec<Item>> = cache.get("items").expect("get");
    assert_eq!(entry.data, items);
}
