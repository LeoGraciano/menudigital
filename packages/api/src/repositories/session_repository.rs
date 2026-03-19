//! Session Repository
//!
//! Database operations for active sessions (staff) and customer sessions.
//! Handles session creation, validation, revocation, and cleanup.

use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::error::AppResult;
use crate::models::{ActiveSession, CustomerSession, RevokedReason, UnitSecuritySettings};

// ============================================================
// ACTIVE SESSIONS (Staff)
// ============================================================

/// Create a new active session for a staff user
pub async fn create_active_session(
    pool: &PgPool,
    user_id: Uuid,
    tenant_id: Uuid,
    access_token_hash: &str,
    refresh_token_hash: &str,
    ip_address: Option<&str>,
    user_agent: Option<&str>,
    device_fingerprint: Option<&str>,
    expires_at: DateTime<Utc>,
) -> AppResult<ActiveSession> {
    let session = sqlx::query_as::<_, ActiveSession>(
        r#"
        INSERT INTO active_sessions (
            user_id, tenant_id, access_token_hash, refresh_token_hash,
            ip_address, user_agent, device_fingerprint, expires_at
        )
        VALUES ($1, $2, $3, $4, $5::inet, $6, $7, $8)
        RETURNING id, user_id, tenant_id, access_token_hash, refresh_token_hash,
                  ip_address::text AS ip_address, user_agent, device_fingerprint,
                  created_at, expires_at, last_activity_at,
                  revoked_at, revoked_reason, revoked_by
        "#,
    )
    .bind(user_id)
    .bind(tenant_id)
    .bind(access_token_hash)
    .bind(refresh_token_hash)
    .bind(ip_address)
    .bind(user_agent)
    .bind(device_fingerprint)
    .bind(expires_at)
    .fetch_one(pool)
    .await?;

    Ok(session)
}

/// Find an active session by access token hash
pub async fn find_by_access_token(
    pool: &PgPool,
    access_token_hash: &str,
) -> AppResult<Option<ActiveSession>> {
    let session = sqlx::query_as::<_, ActiveSession>(
        r#"
        SELECT id, user_id, tenant_id, access_token_hash, refresh_token_hash,
               ip_address::text AS ip_address, user_agent, device_fingerprint,
               created_at, expires_at, last_activity_at,
               revoked_at, revoked_reason, revoked_by
        FROM active_sessions
        WHERE access_token_hash = $1 AND revoked_at IS NULL
        "#,
    )
    .bind(access_token_hash)
    .fetch_optional(pool)
    .await?;

    Ok(session)
}

/// Find an active session by refresh token hash
pub async fn find_by_refresh_token(
    pool: &PgPool,
    refresh_token_hash: &str,
) -> AppResult<Option<ActiveSession>> {
    let session = sqlx::query_as::<_, ActiveSession>(
        r#"
        SELECT id, user_id, tenant_id, access_token_hash, refresh_token_hash,
               ip_address::text AS ip_address, user_agent, device_fingerprint,
               created_at, expires_at, last_activity_at,
               revoked_at, revoked_reason, revoked_by
        FROM active_sessions
        WHERE refresh_token_hash = $1 AND revoked_at IS NULL
        "#,
    )
    .bind(refresh_token_hash)
    .fetch_optional(pool)
    .await?;

    Ok(session)
}

/// Find all active sessions for a user
pub async fn find_active_sessions_by_user(
    pool: &PgPool,
    user_id: Uuid,
) -> AppResult<Vec<ActiveSession>> {
    let sessions = sqlx::query_as::<_, ActiveSession>(
        r#"
        SELECT id, user_id, tenant_id, access_token_hash, refresh_token_hash,
               ip_address::text AS ip_address, user_agent, device_fingerprint,
               created_at, expires_at, last_activity_at,
               revoked_at, revoked_reason, revoked_by
        FROM active_sessions
        WHERE user_id = $1 AND revoked_at IS NULL AND expires_at > NOW()
        ORDER BY created_at DESC
        "#,
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;

    Ok(sessions)
}

/// Update last activity timestamp
pub async fn touch_session(pool: &PgPool, session_id: Uuid) -> AppResult<()> {
    sqlx::query(
        r#"
        UPDATE active_sessions
        SET last_activity_at = NOW()
        WHERE id = $1
        "#,
    )
    .bind(session_id)
    .execute(pool)
    .await?;

    Ok(())
}

/// Revoke a session
pub async fn revoke_session(
    pool: &PgPool,
    session_id: Uuid,
    reason: RevokedReason,
    revoked_by: Option<Uuid>,
) -> AppResult<()> {
    sqlx::query(
        r#"
        UPDATE active_sessions
        SET revoked_at = NOW(), revoked_reason = $2, revoked_by = $3
        WHERE id = $1
        "#,
    )
    .bind(session_id)
    .bind(reason.as_str())
    .bind(revoked_by)
    .execute(pool)
    .await?;

    Ok(())
}

/// Revoke all sessions for a user (e.g., password change)
pub async fn revoke_all_user_sessions(
    pool: &PgPool,
    user_id: Uuid,
    reason: RevokedReason,
    revoked_by: Option<Uuid>,
) -> AppResult<u64> {
    let result = sqlx::query(
        r#"
        UPDATE active_sessions
        SET revoked_at = NOW(), revoked_reason = $2, revoked_by = $3
        WHERE user_id = $1 AND revoked_at IS NULL
        "#,
    )
    .bind(user_id)
    .bind(reason.as_str())
    .bind(revoked_by)
    .execute(pool)
    .await?;

    Ok(result.rows_affected())
}

/// Revoke all sessions except current (for security)
pub async fn revoke_other_sessions(
    pool: &PgPool,
    user_id: Uuid,
    current_session_id: Uuid,
    reason: RevokedReason,
) -> AppResult<u64> {
    let result = sqlx::query(
        r#"
        UPDATE active_sessions
        SET revoked_at = NOW(), revoked_reason = $3
        WHERE user_id = $1 AND id != $2 AND revoked_at IS NULL
        "#,
    )
    .bind(user_id)
    .bind(current_session_id)
    .bind(reason.as_str())
    .execute(pool)
    .await?;

    Ok(result.rows_affected())
}

/// Update tokens after refresh
pub async fn update_tokens(
    pool: &PgPool,
    session_id: Uuid,
    new_access_token_hash: &str,
    new_refresh_token_hash: &str,
    new_expires_at: DateTime<Utc>,
) -> AppResult<()> {
    sqlx::query(
        r#"
        UPDATE active_sessions
        SET access_token_hash = $2, refresh_token_hash = $3,
            expires_at = $4, last_activity_at = NOW()
        WHERE id = $1
        "#,
    )
    .bind(session_id)
    .bind(new_access_token_hash)
    .bind(new_refresh_token_hash)
    .bind(new_expires_at)
    .execute(pool)
    .await?;

    Ok(())
}

/// Cleanup expired sessions (run periodically)
pub async fn cleanup_expired_sessions(pool: &PgPool) -> AppResult<u64> {
    let result = sqlx::query(
        r#"
        DELETE FROM active_sessions
        WHERE expires_at < NOW() - INTERVAL '7 days'
           OR revoked_at < NOW() - INTERVAL '7 days'
        "#,
    )
    .execute(pool)
    .await?;

    Ok(result.rows_affected())
}

/// Find a session by ID
pub async fn find_by_id(pool: &PgPool, session_id: Uuid) -> AppResult<Option<ActiveSession>> {
    let session = sqlx::query_as::<_, ActiveSession>(
        r#"
        SELECT id, user_id, tenant_id, access_token_hash, refresh_token_hash,
               ip_address::text AS ip_address, user_agent, device_fingerprint,
               created_at, expires_at, last_activity_at,
               revoked_at, revoked_reason, revoked_by
        FROM active_sessions
        WHERE id = $1
        "#,
    )
    .bind(session_id)
    .fetch_optional(pool)
    .await?;

    Ok(session)
}

/// Find active session by access token hash (alias for find_by_access_token)
pub async fn find_active_by_token(
    pool: &PgPool,
    access_token_hash: &str,
) -> AppResult<Option<ActiveSession>> {
    find_by_access_token(pool, access_token_hash).await
}

/// Revoke session by access token hash
pub async fn revoke_by_access_token(
    pool: &PgPool,
    access_token_hash: &str,
    reason: RevokedReason,
    revoked_by: Option<Uuid>,
) -> AppResult<u64> {
    let result = sqlx::query(
        r#"
        UPDATE active_sessions
        SET revoked_at = NOW(), revoked_reason = $2, revoked_by = $3
        WHERE access_token_hash = $1 AND revoked_at IS NULL
        "#,
    )
    .bind(access_token_hash)
    .bind(reason.as_str())
    .bind(revoked_by)
    .execute(pool)
    .await?;

    Ok(result.rows_affected())
}

/// Revoke session by refresh token hash
pub async fn revoke_by_refresh_token(
    pool: &PgPool,
    refresh_token_hash: &str,
    reason: RevokedReason,
    revoked_by: Option<Uuid>,
) -> AppResult<u64> {
    let result = sqlx::query(
        r#"
        UPDATE active_sessions
        SET revoked_at = NOW(), revoked_reason = $2, revoked_by = $3
        WHERE refresh_token_hash = $1 AND revoked_at IS NULL
        "#,
    )
    .bind(refresh_token_hash)
    .bind(reason.as_str())
    .bind(revoked_by)
    .execute(pool)
    .await?;

    Ok(result.rows_affected())
}

/// Revoke all sessions except the one with the given access token hash
pub async fn revoke_all_except(
    pool: &PgPool,
    user_id: Uuid,
    current_access_token_hash: &str,
    reason: RevokedReason,
) -> AppResult<u64> {
    let result = sqlx::query(
        r#"
        UPDATE active_sessions
        SET revoked_at = NOW(), revoked_reason = $3
        WHERE user_id = $1 AND access_token_hash != $2 AND revoked_at IS NULL
        "#,
    )
    .bind(user_id)
    .bind(current_access_token_hash)
    .bind(reason.as_str())
    .execute(pool)
    .await?;

    Ok(result.rows_affected())
}

/// Get all active sessions for a user (for session management UI)
pub async fn get_user_active_sessions(
    pool: &PgPool,
    user_id: Uuid,
) -> AppResult<Vec<ActiveSession>> {
    find_active_sessions_by_user(pool, user_id).await
}

// ============================================================
// CUSTOMER SESSIONS (QR Code)
// ============================================================

/// Create a new customer session
pub async fn create_customer_session(
    pool: &PgPool,
    tenant_id: Uuid,
    unit_id: Uuid,
    table_id: Uuid,
    table_session_id: Uuid,
    token_hash: &str,
    ip_address: Option<&str>,
    user_agent: Option<&str>,
    device_fingerprint: Option<&str>,
    geolocation: Option<serde_json::Value>,
    expires_at: DateTime<Utc>,
) -> AppResult<CustomerSession> {
    let session = sqlx::query_as::<_, CustomerSession>(
        r#"
        INSERT INTO customer_sessions (
            tenant_id, unit_id, initial_table_id, current_table_id,
            table_session_id, token_hash, ip_address, user_agent,
            device_fingerprint, initial_geolocation, expires_at
        )
        VALUES ($1, $2, $3, $3, $4, $5, $6, $7, $8, $9, $10)
        RETURNING *
        "#,
    )
    .bind(tenant_id)
    .bind(unit_id)
    .bind(table_id) // initial_table_id = current_table_id initially
    .bind(table_session_id)
    .bind(token_hash)
    .bind(ip_address)
    .bind(user_agent)
    .bind(device_fingerprint)
    .bind(geolocation)
    .bind(expires_at)
    .fetch_one(pool)
    .await?;

    Ok(session)
}

/// Find a customer session by token hash
pub async fn find_customer_by_token(
    pool: &PgPool,
    token_hash: &str,
) -> AppResult<Option<CustomerSession>> {
    let session = sqlx::query_as::<_, CustomerSession>(
        r#"
        SELECT * FROM customer_sessions
        WHERE token_hash = $1 AND is_active = TRUE
        "#,
    )
    .bind(token_hash)
    .fetch_optional(pool)
    .await?;

    Ok(session)
}

/// Find customer sessions by table session
pub async fn find_customers_by_table_session(
    pool: &PgPool,
    table_session_id: Uuid,
) -> AppResult<Vec<CustomerSession>> {
    let sessions = sqlx::query_as::<_, CustomerSession>(
        r#"
        SELECT * FROM customer_sessions
        WHERE table_session_id = $1 AND is_active = TRUE
        ORDER BY created_at DESC
        "#,
    )
    .bind(table_session_id)
    .fetch_all(pool)
    .await?;

    Ok(sessions)
}

/// Update customer's current table (when they move)
pub async fn update_customer_table(
    pool: &PgPool,
    session_id: Uuid,
    new_table_id: Uuid,
) -> AppResult<()> {
    sqlx::query(
        r#"
        UPDATE customer_sessions
        SET current_table_id = $2, last_activity_at = NOW()
        WHERE id = $1
        "#,
    )
    .bind(session_id)
    .bind(new_table_id)
    .execute(pool)
    .await?;

    Ok(())
}

/// Touch customer session (update last activity)
pub async fn touch_customer_session(pool: &PgPool, session_id: Uuid) -> AppResult<()> {
    sqlx::query(
        r#"
        UPDATE customer_sessions
        SET last_activity_at = NOW()
        WHERE id = $1
        "#,
    )
    .bind(session_id)
    .execute(pool)
    .await?;

    Ok(())
}

/// Increment order count for rate limiting
pub async fn increment_order_count(pool: &PgPool, session_id: Uuid) -> AppResult<i32> {
    let result = sqlx::query_scalar::<_, i32>(
        r#"
        UPDATE customer_sessions
        SET orders_count = orders_count + 1, last_order_at = NOW()
        WHERE id = $1
        RETURNING orders_count
        "#,
    )
    .bind(session_id)
    .fetch_one(pool)
    .await?;

    Ok(result)
}

/// Deactivate a customer session
pub async fn deactivate_customer_session(pool: &PgPool, session_id: Uuid) -> AppResult<()> {
    sqlx::query(
        r#"
        UPDATE customer_sessions
        SET is_active = FALSE
        WHERE id = $1
        "#,
    )
    .bind(session_id)
    .execute(pool)
    .await?;

    Ok(())
}

/// Deactivate all customer sessions for a table session (when closing)
pub async fn deactivate_sessions_for_table_session(
    pool: &PgPool,
    table_session_id: Uuid,
) -> AppResult<u64> {
    let result = sqlx::query(
        r#"
        UPDATE customer_sessions
        SET is_active = FALSE
        WHERE table_session_id = $1 AND is_active = TRUE
        "#,
    )
    .bind(table_session_id)
    .execute(pool)
    .await?;

    Ok(result.rows_affected())
}

/// Cleanup expired customer sessions
pub async fn cleanup_expired_customer_sessions(pool: &PgPool) -> AppResult<u64> {
    let result = sqlx::query(
        r#"
        DELETE FROM customer_sessions
        WHERE expires_at < NOW() - INTERVAL '1 day'
        "#,
    )
    .execute(pool)
    .await?;

    Ok(result.rows_affected())
}

// ============================================================
// UNIT SECURITY SETTINGS
// ============================================================

/// Get security settings for a unit
pub async fn get_security_settings(
    pool: &PgPool,
    unit_id: Uuid,
) -> AppResult<Option<UnitSecuritySettings>> {
    let settings = sqlx::query_as::<_, UnitSecuritySettings>(
        r#"
        SELECT * FROM unit_security_settings
        WHERE unit_id = $1
        "#,
    )
    .bind(unit_id)
    .fetch_optional(pool)
    .await?;

    Ok(settings)
}

/// Get or create security settings for a unit (with defaults)
pub async fn get_or_create_security_settings(
    pool: &PgPool,
    unit_id: Uuid,
) -> AppResult<UnitSecuritySettings> {
    let settings = sqlx::query_as::<_, UnitSecuritySettings>(
        r#"
        INSERT INTO unit_security_settings (unit_id)
        VALUES ($1)
        ON CONFLICT (unit_id) DO UPDATE SET unit_id = $1
        RETURNING *
        "#,
    )
    .bind(unit_id)
    .fetch_one(pool)
    .await?;

    Ok(settings)
}

/// Update security settings
pub async fn update_security_settings(
    pool: &PgPool,
    unit_id: Uuid,
    require_local_network: Option<bool>,
    allowed_ip_ranges: Option<Vec<String>>,
    require_geolocation: Option<bool>,
    location_lat: Option<f64>,
    location_long: Option<f64>,
    location_radius_meters: Option<i32>,
    max_orders_per_session: Option<i32>,
    max_items_per_order: Option<i32>,
    min_seconds_between_orders: Option<i32>,
    customer_token_duration_hours: Option<i32>,
) -> AppResult<UnitSecuritySettings> {
    let settings = sqlx::query_as::<_, UnitSecuritySettings>(
        r#"
        UPDATE unit_security_settings
        SET
            require_local_network = COALESCE($2, require_local_network),
            allowed_ip_ranges = COALESCE($3, allowed_ip_ranges),
            require_geolocation = COALESCE($4, require_geolocation),
            location_lat = COALESCE($5, location_lat),
            location_long = COALESCE($6, location_long),
            location_radius_meters = COALESCE($7, location_radius_meters),
            max_orders_per_session = COALESCE($8, max_orders_per_session),
            max_items_per_order = COALESCE($9, max_items_per_order),
            min_seconds_between_orders = COALESCE($10, min_seconds_between_orders),
            customer_token_duration_hours = COALESCE($11, customer_token_duration_hours),
            updated_at = NOW()
        WHERE unit_id = $1
        RETURNING *
        "#,
    )
    .bind(unit_id)
    .bind(require_local_network)
    .bind(allowed_ip_ranges)
    .bind(require_geolocation)
    .bind(location_lat)
    .bind(location_long)
    .bind(location_radius_meters)
    .bind(max_orders_per_session)
    .bind(max_items_per_order)
    .bind(min_seconds_between_orders)
    .bind(customer_token_duration_hours)
    .fetch_one(pool)
    .await?;

    Ok(settings)
}
