//! User Repository
//!
//! Database operations for users.
//! Supports multi-tenant isolation with tenant_id scoping.

use sqlx::PgPool;
use uuid::Uuid;

use crate::server::error::AppResult;
use crate::server::models::user::User;

/// Create a new user via invite
pub async fn create_from_invite(
    pool: &PgPool,
    tenant_id: Option<Uuid>,
    unit_id: Option<Uuid>,
    name: &str,
    email: &str,
    password_hash: &str,
    phone: Option<&str>,
    role: &str,
    created_by: Uuid,
    invite_id: Uuid,
) -> AppResult<User> {
    let user = sqlx::query_as::<_, User>(
        r#"
        INSERT INTO users (tenant_id, unit_id, name, email, password_hash, phone, role, created_by, invite_id)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)
        RETURNING *
        "#,
    )
    .bind(tenant_id)
    .bind(unit_id)
    .bind(name)
    .bind(email)
    .bind(password_hash)
    .bind(phone)
    .bind(role)
    .bind(created_by)
    .bind(invite_id)
    .fetch_one(pool)
    .await?;

    Ok(user)
}

/// Create a super_admin (console only - no invite)
pub async fn create_super_admin(
    pool: &PgPool,
    name: &str,
    email: &str,
    password_hash: &str,
) -> AppResult<User> {
    let user = sqlx::query_as::<_, User>(
        r#"
        INSERT INTO users (name, email, password_hash, role)
        VALUES ($1, $2, $3, 'super_admin')
        RETURNING *
        "#,
    )
    .bind(name)
    .bind(email)
    .bind(password_hash)
    .fetch_one(pool)
    .await?;

    Ok(user)
}

/// Find a user by ID
pub async fn find_by_id(pool: &PgPool, id: Uuid) -> AppResult<Option<User>> {
    let user = sqlx::query_as::<_, User>(
        r#"
        SELECT * FROM users WHERE id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;

    Ok(user)
}

/// Find a user by ID within a tenant
pub async fn find_by_id_and_tenant(
    pool: &PgPool,
    id: Uuid,
    tenant_id: Uuid,
) -> AppResult<Option<User>> {
    let user = sqlx::query_as::<_, User>(
        r#"
        SELECT * FROM users WHERE id = $1 AND tenant_id = $2
        "#,
    )
    .bind(id)
    .bind(tenant_id)
    .fetch_optional(pool)
    .await?;

    Ok(user)
}

/// Find a user by email
pub async fn find_by_email(pool: &PgPool, email: &str) -> AppResult<Option<User>> {
    let user = sqlx::query_as::<_, User>(
        r#"
        SELECT * FROM users WHERE email = $1
        "#,
    )
    .bind(email)
    .fetch_optional(pool)
    .await?;

    Ok(user)
}

/// Find a user by email within a tenant
pub async fn find_by_email_and_tenant(
    pool: &PgPool,
    email: &str,
    tenant_id: Uuid,
) -> AppResult<Option<User>> {
    let user = sqlx::query_as::<_, User>(
        r#"
        SELECT * FROM users WHERE email = $1 AND tenant_id = $2
        "#,
    )
    .bind(email)
    .bind(tenant_id)
    .fetch_optional(pool)
    .await?;

    Ok(user)
}

/// Find all users for a tenant with pagination
pub async fn find_all_by_tenant(
    pool: &PgPool,
    tenant_id: Uuid,
    limit: i64,
    offset: i64,
) -> AppResult<Vec<User>> {
    let users = sqlx::query_as::<_, User>(
        r#"
        SELECT * FROM users
        WHERE tenant_id = $1
        ORDER BY name ASC
        LIMIT $2 OFFSET $3
        "#,
    )
    .bind(tenant_id)
    .bind(limit)
    .bind(offset)
    .fetch_all(pool)
    .await?;

    Ok(users)
}

/// Find users by tenant (legacy - no pagination)
pub async fn find_by_tenant(pool: &PgPool, tenant_id: Uuid) -> AppResult<Vec<User>> {
    let users = sqlx::query_as::<_, User>(
        r#"
        SELECT * FROM users WHERE tenant_id = $1 ORDER BY created_at DESC
        "#,
    )
    .bind(tenant_id)
    .fetch_all(pool)
    .await?;

    Ok(users)
}

/// Find users by unit
pub async fn find_by_unit(pool: &PgPool, unit_id: Uuid) -> AppResult<Vec<User>> {
    let users = sqlx::query_as::<_, User>(
        r#"
        SELECT * FROM users WHERE unit_id = $1 ORDER BY name ASC
        "#,
    )
    .bind(unit_id)
    .fetch_all(pool)
    .await?;

    Ok(users)
}

/// Find users by role within a tenant
pub async fn find_by_role_and_tenant(
    pool: &PgPool,
    tenant_id: Uuid,
    role: &str,
) -> AppResult<Vec<User>> {
    let users = sqlx::query_as::<_, User>(
        r#"
        SELECT * FROM users WHERE tenant_id = $1 AND role = $2 ORDER BY name ASC
        "#,
    )
    .bind(tenant_id)
    .bind(role)
    .fetch_all(pool)
    .await?;

    Ok(users)
}

/// Find active users by tenant
pub async fn find_active_by_tenant(pool: &PgPool, tenant_id: Uuid) -> AppResult<Vec<User>> {
    let users = sqlx::query_as::<_, User>(
        r#"
        SELECT * FROM users WHERE tenant_id = $1 AND is_active = true ORDER BY name ASC
        "#,
    )
    .bind(tenant_id)
    .fetch_all(pool)
    .await?;

    Ok(users)
}

/// Count users for a tenant
pub async fn count_by_tenant(pool: &PgPool, tenant_id: Uuid) -> AppResult<i64> {
    let (count,): (i64,) = sqlx::query_as(
        r#"
        SELECT COUNT(*) FROM users WHERE tenant_id = $1
        "#,
    )
    .bind(tenant_id)
    .fetch_one(pool)
    .await?;

    Ok(count)
}

/// Count active users for a tenant
pub async fn count_active_by_tenant(pool: &PgPool, tenant_id: Uuid) -> AppResult<i64> {
    let (count,): (i64,) = sqlx::query_as(
        r#"
        SELECT COUNT(*) FROM users WHERE tenant_id = $1 AND is_active = true
        "#,
    )
    .bind(tenant_id)
    .fetch_one(pool)
    .await?;

    Ok(count)
}

/// Update last access timestamp
pub async fn update_last_access(pool: &PgPool, id: Uuid) -> AppResult<()> {
    sqlx::query(
        r#"
        UPDATE users SET last_access_at = NOW() WHERE id = $1
        "#,
    )
    .bind(id)
    .execute(pool)
    .await?;

    Ok(())
}

/// Update user basic info
pub async fn update(
    pool: &PgPool,
    id: Uuid,
    name: &str,
    phone: Option<&str>,
    avatar_url: Option<&str>,
) -> AppResult<User> {
    let user = sqlx::query_as::<_, User>(
        r#"
        UPDATE users
        SET name = $2, phone = $3, avatar_url = $4, updated_at = NOW()
        WHERE id = $1
        RETURNING *
        "#,
    )
    .bind(id)
    .bind(name)
    .bind(phone)
    .bind(avatar_url)
    .fetch_one(pool)
    .await?;

    Ok(user)
}

/// Update user with unit
pub async fn update_with_unit(
    pool: &PgPool,
    id: Uuid,
    name: &str,
    phone: Option<&str>,
    avatar_url: Option<&str>,
    unit_id: Option<Uuid>,
) -> AppResult<User> {
    let user = sqlx::query_as::<_, User>(
        r#"
        UPDATE users
        SET name = $2, phone = $3, avatar_url = $4, unit_id = $5, updated_at = NOW()
        WHERE id = $1
        RETURNING *
        "#,
    )
    .bind(id)
    .bind(name)
    .bind(phone)
    .bind(avatar_url)
    .bind(unit_id)
    .fetch_one(pool)
    .await?;

    Ok(user)
}

/// Update user role
pub async fn update_role(
    pool: &PgPool,
    id: Uuid,
    role: &str,
    unit_id: Option<Uuid>,
) -> AppResult<User> {
    let user = sqlx::query_as::<_, User>(
        r#"
        UPDATE users
        SET role = $2, unit_id = $3, updated_at = NOW()
        WHERE id = $1
        RETURNING *
        "#,
    )
    .bind(id)
    .bind(role)
    .bind(unit_id)
    .fetch_one(pool)
    .await?;

    Ok(user)
}

/// Update user status (activate/deactivate)
pub async fn update_status(pool: &PgPool, id: Uuid, is_active: bool) -> AppResult<User> {
    let user = sqlx::query_as::<_, User>(
        r#"
        UPDATE users
        SET is_active = $2, updated_at = NOW()
        WHERE id = $1
        RETURNING *
        "#,
    )
    .bind(id)
    .bind(is_active)
    .fetch_one(pool)
    .await?;

    Ok(user)
}

/// Update user password
pub async fn update_password(pool: &PgPool, id: Uuid, password_hash: &str) -> AppResult<()> {
    sqlx::query(
        r#"
        UPDATE users
        SET password_hash = $2, updated_at = NOW()
        WHERE id = $1
        "#,
    )
    .bind(id)
    .bind(password_hash)
    .execute(pool)
    .await?;

    Ok(())
}

/// Check if email exists (for validation)
pub async fn email_exists(pool: &PgPool, email: &str, exclude_id: Option<Uuid>) -> AppResult<bool> {
    let exists: (bool,) = match exclude_id {
        Some(id) => {
            sqlx::query_as(
                r#"
                SELECT EXISTS(SELECT 1 FROM users WHERE email = $1 AND id != $2)
                "#,
            )
            .bind(email)
            .bind(id)
            .fetch_one(pool)
            .await?
        }
        None => {
            sqlx::query_as(
                r#"
                SELECT EXISTS(SELECT 1 FROM users WHERE email = $1)
                "#,
            )
            .bind(email)
            .fetch_one(pool)
            .await?
        }
    };

    Ok(exists.0)
}

/// Check if email exists within a tenant
pub async fn email_exists_in_tenant(
    pool: &PgPool,
    email: &str,
    tenant_id: Uuid,
    exclude_id: Option<Uuid>,
) -> AppResult<bool> {
    let exists: (bool,) = match exclude_id {
        Some(id) => {
            sqlx::query_as(
                r#"
                SELECT EXISTS(SELECT 1 FROM users WHERE email = $1 AND tenant_id = $2 AND id != $3)
                "#,
            )
            .bind(email)
            .bind(tenant_id)
            .bind(id)
            .fetch_one(pool)
            .await?
        }
        None => {
            sqlx::query_as(
                r#"
                SELECT EXISTS(SELECT 1 FROM users WHERE email = $1 AND tenant_id = $2)
                "#,
            )
            .bind(email)
            .bind(tenant_id)
            .fetch_one(pool)
            .await?
        }
    };

    Ok(exists.0)
}

/// Delete a user (use with caution - prefer deactivation)
pub async fn delete(pool: &PgPool, id: Uuid) -> AppResult<()> {
    sqlx::query(
        r#"
        DELETE FROM users WHERE id = $1
        "#,
    )
    .bind(id)
    .execute(pool)
    .await?;

    Ok(())
}
