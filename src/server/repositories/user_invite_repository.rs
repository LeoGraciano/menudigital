//! User Invite Repository
//!
//! Database operations for user invites.

use chrono::{DateTime, Utc};
use sqlx::PgPool;
use uuid::Uuid;

use crate::server::error::AppResult;
use crate::server::models::user_invite::UserInvite;

/// Create a new invite
pub async fn create(
    pool: &PgPool,
    tenant_id: Option<Uuid>,
    email: &str,
    role: &str,
    unit_id: Option<Uuid>,
    persona_ids: Option<Vec<Uuid>>,
    invited_by: Uuid,
    token: &str,
    expires_at: DateTime<Utc>,
) -> AppResult<UserInvite> {
    let invite = sqlx::query_as::<_, UserInvite>(
        r#"
        INSERT INTO user_invites (tenant_id, email, role, unit_id, persona_ids, invited_by, token, expires_at)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8)
        RETURNING *
        "#,
    )
    .bind(tenant_id)
    .bind(email)
    .bind(role)
    .bind(unit_id)
    .bind(persona_ids.as_deref())
    .bind(invited_by)
    .bind(token)
    .bind(expires_at)
    .fetch_one(pool)
    .await?;

    Ok(invite)
}

/// Find an invite by ID
pub async fn find_by_id(pool: &PgPool, id: Uuid) -> AppResult<Option<UserInvite>> {
    let invite = sqlx::query_as::<_, UserInvite>(
        r#"
        SELECT * FROM user_invites WHERE id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;

    Ok(invite)
}

/// Find an invite by token
pub async fn find_by_token(pool: &PgPool, token: &str) -> AppResult<Option<UserInvite>> {
    let invite = sqlx::query_as::<_, UserInvite>(
        r#"
        SELECT * FROM user_invites WHERE token = $1
        "#,
    )
    .bind(token)
    .fetch_optional(pool)
    .await?;

    Ok(invite)
}

/// Find an invite by ID within a tenant
pub async fn find_by_id_and_tenant(
    pool: &PgPool,
    id: Uuid,
    tenant_id: Uuid,
) -> AppResult<Option<UserInvite>> {
    let invite = sqlx::query_as::<_, UserInvite>(
        r#"
        SELECT * FROM user_invites WHERE id = $1 AND tenant_id = $2
        "#,
    )
    .bind(id)
    .bind(tenant_id)
    .fetch_optional(pool)
    .await?;

    Ok(invite)
}

/// Find all invites for a tenant
pub async fn find_by_tenant(pool: &PgPool, tenant_id: Uuid) -> AppResult<Vec<UserInvite>> {
    let invites = sqlx::query_as::<_, UserInvite>(
        r#"
        SELECT * FROM user_invites
        WHERE tenant_id = $1
        ORDER BY created_at DESC
        "#,
    )
    .bind(tenant_id)
    .fetch_all(pool)
    .await?;

    Ok(invites)
}

/// Find pending invites for a tenant
pub async fn find_pending_by_tenant(pool: &PgPool, tenant_id: Uuid) -> AppResult<Vec<UserInvite>> {
    let invites = sqlx::query_as::<_, UserInvite>(
        r#"
        SELECT * FROM user_invites
        WHERE tenant_id = $1
          AND accepted_at IS NULL
          AND expires_at > NOW()
        ORDER BY created_at DESC
        "#,
    )
    .bind(tenant_id)
    .fetch_all(pool)
    .await?;

    Ok(invites)
}

/// Find invites for platform (platform_admin invites)
pub async fn find_platform_invites(pool: &PgPool) -> AppResult<Vec<UserInvite>> {
    let invites = sqlx::query_as::<_, UserInvite>(
        r#"
        SELECT * FROM user_invites
        WHERE tenant_id IS NULL
        ORDER BY created_at DESC
        "#,
    )
    .fetch_all(pool)
    .await?;

    Ok(invites)
}

/// Find invites by email
pub async fn find_by_email(pool: &PgPool, email: &str) -> AppResult<Vec<UserInvite>> {
    let invites = sqlx::query_as::<_, UserInvite>(
        r#"
        SELECT * FROM user_invites
        WHERE email = $1
        ORDER BY created_at DESC
        "#,
    )
    .bind(email)
    .fetch_all(pool)
    .await?;

    Ok(invites)
}

/// Find pending invite by email within a tenant
pub async fn find_pending_by_email_and_tenant(
    pool: &PgPool,
    email: &str,
    tenant_id: Option<Uuid>,
) -> AppResult<Option<UserInvite>> {
    let invite = match tenant_id {
        Some(tid) => {
            sqlx::query_as::<_, UserInvite>(
                r#"
                SELECT * FROM user_invites
                WHERE email = $1
                  AND tenant_id = $2
                  AND accepted_at IS NULL
                  AND expires_at > NOW()
                ORDER BY created_at DESC
                LIMIT 1
                "#,
            )
            .bind(email)
            .bind(tid)
            .fetch_optional(pool)
            .await?
        }
        None => {
            sqlx::query_as::<_, UserInvite>(
                r#"
                SELECT * FROM user_invites
                WHERE email = $1
                  AND tenant_id IS NULL
                  AND accepted_at IS NULL
                  AND expires_at > NOW()
                ORDER BY created_at DESC
                LIMIT 1
                "#,
            )
            .bind(email)
            .fetch_optional(pool)
            .await?
        }
    };

    Ok(invite)
}

/// Mark invite as accepted
pub async fn mark_accepted(pool: &PgPool, id: Uuid) -> AppResult<UserInvite> {
    let invite = sqlx::query_as::<_, UserInvite>(
        r#"
        UPDATE user_invites
        SET accepted_at = NOW()
        WHERE id = $1
        RETURNING *
        "#,
    )
    .bind(id)
    .fetch_one(pool)
    .await?;

    Ok(invite)
}

/// Check if there's a valid pending invite for email
pub async fn has_pending_invite(
    pool: &PgPool,
    email: &str,
    tenant_id: Option<Uuid>,
) -> AppResult<bool> {
    let exists: (bool,) = match tenant_id {
        Some(tid) => {
            sqlx::query_as(
                r#"
                SELECT EXISTS(
                    SELECT 1 FROM user_invites
                    WHERE email = $1
                      AND tenant_id = $2
                      AND accepted_at IS NULL
                      AND expires_at > NOW()
                )
                "#,
            )
            .bind(email)
            .bind(tid)
            .fetch_one(pool)
            .await?
        }
        None => {
            sqlx::query_as(
                r#"
                SELECT EXISTS(
                    SELECT 1 FROM user_invites
                    WHERE email = $1
                      AND tenant_id IS NULL
                      AND accepted_at IS NULL
                      AND expires_at > NOW()
                )
                "#,
            )
            .bind(email)
            .fetch_one(pool)
            .await?
        }
    };

    Ok(exists.0)
}

/// Delete an invite
pub async fn delete(pool: &PgPool, id: Uuid) -> AppResult<()> {
    sqlx::query(
        r#"
        DELETE FROM user_invites WHERE id = $1
        "#,
    )
    .bind(id)
    .execute(pool)
    .await?;

    Ok(())
}

/// Delete expired invites (cleanup job)
pub async fn delete_expired(pool: &PgPool) -> AppResult<u64> {
    let result = sqlx::query(
        r#"
        DELETE FROM user_invites
        WHERE expires_at < NOW() AND accepted_at IS NULL
        "#,
    )
    .execute(pool)
    .await?;

    Ok(result.rows_affected())
}
