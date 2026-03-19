use sqlx::PgPool;
use uuid::Uuid;

use crate::server::error::AppResult;
use crate::server::models::tenant::Tenant;

pub async fn create(
    pool: &PgPool,
    slug: &str,
    name: &str,
    business_type: &str,
    cnpj: Option<&str>,
    contact_email: &str,
    phone: Option<&str>,
    settings: Option<serde_json::Value>,
) -> AppResult<Tenant> {
    let tenant = sqlx::query_as::<_, Tenant>(
        r#"
        INSERT INTO tenants (slug, name, business_type, cnpj, contact_email, phone, settings)
        VALUES ($1, $2, $3, $4, $5, $6, $7)
        RETURNING *
        "#,
    )
    .bind(slug)
    .bind(name)
    .bind(business_type)
    .bind(cnpj)
    .bind(contact_email)
    .bind(phone)
    .bind(settings.unwrap_or(serde_json::json!({})))
    .fetch_one(pool)
    .await?;

    Ok(tenant)
}

pub async fn find_by_id(pool: &PgPool, id: Uuid) -> AppResult<Option<Tenant>> {
    let tenant = sqlx::query_as::<_, Tenant>(
        r#"
        SELECT * FROM tenants WHERE id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;

    Ok(tenant)
}

pub async fn find_by_slug(pool: &PgPool, slug: &str) -> AppResult<Option<Tenant>> {
    let tenant = sqlx::query_as::<_, Tenant>(
        r#"
        SELECT * FROM tenants WHERE slug = $1
        "#,
    )
    .bind(slug)
    .fetch_optional(pool)
    .await?;

    Ok(tenant)
}

pub async fn find_all(pool: &PgPool, limit: i64, offset: i64) -> AppResult<Vec<Tenant>> {
    let tenants = sqlx::query_as::<_, Tenant>(
        r#"
        SELECT * FROM tenants
        ORDER BY created_at DESC
        LIMIT $1 OFFSET $2
        "#,
    )
    .bind(limit)
    .bind(offset)
    .fetch_all(pool)
    .await?;

    Ok(tenants)
}

pub async fn find_by_status(pool: &PgPool, status: &str) -> AppResult<Vec<Tenant>> {
    let tenants = sqlx::query_as::<_, Tenant>(
        r#"
        SELECT * FROM tenants WHERE status = $1
        ORDER BY created_at DESC
        "#,
    )
    .bind(status)
    .fetch_all(pool)
    .await?;

    Ok(tenants)
}

pub async fn count(pool: &PgPool) -> AppResult<i64> {
    let (count,): (i64,) = sqlx::query_as(
        r#"
        SELECT COUNT(*) FROM tenants
        "#,
    )
    .fetch_one(pool)
    .await?;

    Ok(count)
}

pub async fn update(
    pool: &PgPool,
    id: Uuid,
    name: &str,
    business_type: &str,
    cnpj: Option<&str>,
    contact_email: &str,
    phone: Option<&str>,
    logo_url: Option<&str>,
) -> AppResult<Tenant> {
    let tenant = sqlx::query_as::<_, Tenant>(
        r#"
        UPDATE tenants
        SET name = $2, business_type = $3, cnpj = $4, contact_email = $5,
            phone = $6, logo_url = $7, updated_at = NOW()
        WHERE id = $1
        RETURNING *
        "#,
    )
    .bind(id)
    .bind(name)
    .bind(business_type)
    .bind(cnpj)
    .bind(contact_email)
    .bind(phone)
    .bind(logo_url)
    .fetch_one(pool)
    .await?;

    Ok(tenant)
}

pub async fn update_settings(
    pool: &PgPool,
    id: Uuid,
    settings: serde_json::Value,
) -> AppResult<Tenant> {
    let tenant = sqlx::query_as::<_, Tenant>(
        r#"
        UPDATE tenants
        SET settings = $2, updated_at = NOW()
        WHERE id = $1
        RETURNING *
        "#,
    )
    .bind(id)
    .bind(settings)
    .fetch_one(pool)
    .await?;

    Ok(tenant)
}

pub async fn update_status(pool: &PgPool, id: Uuid, status: &str) -> AppResult<Tenant> {
    let tenant = sqlx::query_as::<_, Tenant>(
        r#"
        UPDATE tenants
        SET status = $2, updated_at = NOW()
        WHERE id = $1
        RETURNING *
        "#,
    )
    .bind(id)
    .bind(status)
    .fetch_one(pool)
    .await?;

    Ok(tenant)
}

pub async fn update_subscription(
    pool: &PgPool,
    id: Uuid,
    subscription_plan: &str,
    billing_type: &str,
    payment_mode: &str,
) -> AppResult<Tenant> {
    let tenant = sqlx::query_as::<_, Tenant>(
        r#"
        UPDATE tenants
        SET subscription_plan = $2, billing_type = $3, payment_mode = $4, updated_at = NOW()
        WHERE id = $1
        RETURNING *
        "#,
    )
    .bind(id)
    .bind(subscription_plan)
    .bind(billing_type)
    .bind(payment_mode)
    .fetch_one(pool)
    .await?;

    Ok(tenant)
}

// Note: Tenants cannot be deleted once created.
// Use update_status with "suspended" or "cancelled" instead.

pub async fn slug_exists(pool: &PgPool, slug: &str, exclude_id: Option<Uuid>) -> AppResult<bool> {
    let exists: (bool,) = match exclude_id {
        Some(id) => {
            sqlx::query_as(
                r#"
                SELECT EXISTS(SELECT 1 FROM tenants WHERE slug = $1 AND id != $2)
                "#,
            )
            .bind(slug)
            .bind(id)
            .fetch_one(pool)
            .await?
        }
        None => {
            sqlx::query_as(
                r#"
                SELECT EXISTS(SELECT 1 FROM tenants WHERE slug = $1)
                "#,
            )
            .bind(slug)
            .fetch_one(pool)
            .await?
        }
    };

    Ok(exists.0)
}

/// Verifica se o tenant está ativo (status = 'active' ou 'trial')
/// Retorna true se o tenant existe E está operacional
pub async fn is_active(pool: &PgPool, id: Uuid) -> AppResult<bool> {
    let result: Option<(bool,)> = sqlx::query_as(
        r#"
        SELECT status IN ('active', 'trial') as is_active
        FROM tenants
        WHERE id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;

    // Se não encontrou o tenant, retorna false
    Ok(result.map(|(active,)| active).unwrap_or(false))
}

pub async fn cnpj_exists(pool: &PgPool, cnpj: &str, exclude_id: Option<Uuid>) -> AppResult<bool> {
    let exists: (bool,) = match exclude_id {
        Some(id) => {
            sqlx::query_as(
                r#"
                SELECT EXISTS(SELECT 1 FROM tenants WHERE cnpj = $1 AND id != $2)
                "#,
            )
            .bind(cnpj)
            .bind(id)
            .fetch_one(pool)
            .await?
        }
        None => {
            sqlx::query_as(
                r#"
                SELECT EXISTS(SELECT 1 FROM tenants WHERE cnpj = $1)
                "#,
            )
            .bind(cnpj)
            .fetch_one(pool)
            .await?
        }
    };

    Ok(exists.0)
}
