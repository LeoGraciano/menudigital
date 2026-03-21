//! Device Token Repository (T5.1)
//!
//! Manages FCM/APNs token persistence for push notification delivery.

use sqlx::PgPool;
use uuid::Uuid;

use crate::error::AppResult;
use crate::models::device_token::DeviceToken;

// ============================================================================
// Write operations
// ============================================================================

/// Registers a device token for a user.
///
/// Upserts: if the (user_id, token) pair already exists, the platform is
/// updated and `updated_at` is refreshed.
pub async fn register(
    pool: &PgPool,
    user_id: Uuid,
    tenant_id: Option<Uuid>,
    token: &str,
    platform: &str,
) -> AppResult<DeviceToken> {
    let row = sqlx::query_as::<_, DeviceToken>(
        r#"
        INSERT INTO device_tokens (user_id, tenant_id, token, platform)
        VALUES ($1, $2, $3, $4)
        ON CONFLICT (user_id, token)
        DO UPDATE SET platform = EXCLUDED.platform, updated_at = NOW()
        RETURNING *
        "#,
    )
    .bind(user_id)
    .bind(tenant_id)
    .bind(token)
    .bind(platform)
    .fetch_one(pool)
    .await?;

    Ok(row)
}

/// Removes a specific device token for a user.
pub async fn unregister(pool: &PgPool, user_id: Uuid, token: &str) -> AppResult<()> {
    sqlx::query("DELETE FROM device_tokens WHERE user_id = $1 AND token = $2")
        .bind(user_id)
        .bind(token)
        .execute(pool)
        .await?;
    Ok(())
}

/// Removes all tokens for a user (e.g. on full logout).
pub async fn unregister_all(pool: &PgPool, user_id: Uuid) -> AppResult<u64> {
    let res = sqlx::query("DELETE FROM device_tokens WHERE user_id = $1")
        .bind(user_id)
        .execute(pool)
        .await?;
    Ok(res.rows_affected())
}

// ============================================================================
// Read operations
// ============================================================================

/// Returns all tokens registered for a user.
pub async fn find_by_user(pool: &PgPool, user_id: Uuid) -> AppResult<Vec<DeviceToken>> {
    let rows = sqlx::query_as::<_, DeviceToken>(
        "SELECT * FROM device_tokens WHERE user_id = $1 ORDER BY created_at DESC",
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

/// Returns all tokens registered under a tenant — used for broadcast notifications.
pub async fn find_by_tenant(pool: &PgPool, tenant_id: Uuid) -> AppResult<Vec<DeviceToken>> {
    let rows = sqlx::query_as::<_, DeviceToken>(
        "SELECT * FROM device_tokens WHERE tenant_id = $1 ORDER BY created_at DESC",
    )
    .bind(tenant_id)
    .fetch_all(pool)
    .await?;
    Ok(rows)
}
