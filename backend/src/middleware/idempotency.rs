//! Idempotency Middleware
//!
//! Protege contra requisições duplicadas causadas por:
//! - Conexão lenta / timeout do cliente
//! - Retry automático do cliente
//! - Double-click do usuário
//!
//! Funcionamento:
//! 1. Cliente envia header `Idempotency-Key: <uuid>` em POST/PUT/PATCH
//! 2. Servidor armazena resultado associado à key (cache 24h)
//! 3. Se mesma key for reenviada, retorna resultado anterior sem reprocessar
//!
//! Uso:
//! - Adicionar layer IdempotencyLayer nas rotas que precisam de proteção
//! - Cliente gera UUID único para cada operação (não para cada retry)

use axum::{
    body::Body,
    extract::{Request, State},
    http::{Method, StatusCode},
    middleware::Next,
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::RwLock;

/// Header name for idempotency key
pub const IDEMPOTENCY_KEY_HEADER: &str = "Idempotency-Key";

/// How long to keep idempotency results (24 hours)
const CACHE_TTL: Duration = Duration::from_secs(24 * 60 * 60);

/// Stored response for idempotent request
#[derive(Clone, Serialize, Deserialize)]
struct CachedResponse {
    status: u16,
    body: Vec<u8>,
    headers: Vec<(String, String)>,
    created_at: u64, // Unix timestamp in seconds
}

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

    /// Get cached response if exists and not expired
    async fn get(&self, key: &str) -> Option<CachedResponse> {
        let cache = self.cache.read().await;
        if let Some(cached) = cache.get(key) {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_secs();

            // Check if not expired
            if now - cached.created_at < CACHE_TTL.as_secs() {
                return Some(cached.clone());
            }
        }
        None
    }

    /// Store response in cache
    async fn set(&self, key: String, response: CachedResponse) {
        let mut cache = self.cache.write().await;
        cache.insert(key, response);

        // Cleanup old entries (simple approach - for production use background task)
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();

        cache.retain(|_, v| now - v.created_at < CACHE_TTL.as_secs());
    }

    /// Mark a key as "in progress" to prevent concurrent duplicate requests
    async fn try_lock(&self, key: &str) -> bool {
        let mut cache = self.cache.write().await;
        if cache.contains_key(key) {
            return false;
        }
        // Insert placeholder
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        cache.insert(
            key.to_string(),
            CachedResponse {
                status: 0, // Placeholder indicating "in progress"
                body: vec![],
                headers: vec![],
                created_at: now,
            },
        );
        true
    }
}

/// Idempotency middleware
///
/// Intercepts POST/PUT/PATCH requests with Idempotency-Key header
/// and returns cached response if the same key was seen before.
pub async fn idempotency_middleware(
    State(cache): State<Arc<IdempotencyCache>>,
    request: Request,
    next: Next,
) -> Response {
    // Only apply to mutating methods
    let method = request.method().clone();
    if !matches!(method, Method::POST | Method::PUT | Method::PATCH) {
        return next.run(request).await;
    }

    // Check for idempotency key header
    let idempotency_key = match request.headers().get(IDEMPOTENCY_KEY_HEADER) {
        Some(value) => match value.to_str() {
            Ok(key) if !key.is_empty() => key.to_string(),
            _ => return next.run(request).await,
        },
        None => return next.run(request).await,
    };

    // Create composite key: method + path + idempotency_key
    let path = request.uri().path().to_string();
    let cache_key = format!("{}:{}:{}", method, path, idempotency_key);

    // Check if we have a cached response
    if let Some(cached) = cache.get(&cache_key).await {
        // Return cached response if it's complete (status != 0)
        if cached.status != 0 {
            let mut response = Response::builder().status(cached.status);

            // Restore headers
            for (name, value) in &cached.headers {
                if let (Ok(name), Ok(value)) = (
                    axum::http::header::HeaderName::try_from(name.as_str()),
                    axum::http::header::HeaderValue::from_str(value),
                ) {
                    response = response.header(name, value);
                }
            }

            // Add header indicating this is a cached response
            response = response.header("X-Idempotent-Replayed", "true");

            return response
                .body(Body::from(cached.body))
                .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response());
        } else {
            // Request is still in progress (concurrent duplicate)
            return (
                StatusCode::CONFLICT,
                [(axum::http::header::CONTENT_TYPE, "application/json")],
                r#"{"error":{"code":409,"message":"Request with this Idempotency-Key is already being processed"}}"#,
            )
                .into_response();
        }
    }

    // Try to acquire lock for this key
    if !cache.try_lock(&cache_key).await {
        return (
            StatusCode::CONFLICT,
            [(axum::http::header::CONTENT_TYPE, "application/json")],
            r#"{"error":{"code":409,"message":"Request with this Idempotency-Key is already being processed"}}"#,
        )
            .into_response();
    }

    // Execute the actual request
    let response = next.run(request).await;

    // Cache the response
    let (parts, body) = response.into_parts();
    let body_bytes = match axum::body::to_bytes(body, usize::MAX).await {
        Ok(bytes) => bytes,
        Err(_) => {
            return StatusCode::INTERNAL_SERVER_ERROR.into_response();
        }
    };

    // Extract headers to store
    let headers: Vec<(String, String)> = parts
        .headers
        .iter()
        .filter_map(|(name, value)| {
            value
                .to_str()
                .ok()
                .map(|v| (name.to_string(), v.to_string()))
        })
        .collect();

    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();

    let cached_response = CachedResponse {
        status: parts.status.as_u16(),
        body: body_bytes.to_vec(),
        headers,
        created_at: now,
    };

    cache.set(cache_key, cached_response).await;

    // Reconstruct and return response
    Response::from_parts(parts, Body::from(body_bytes))
}
