//! User Persona Repository
//!
//! Database operations for user-persona associations.

use sqlx::PgPool;
use uuid::Uuid;

use crate::server::error::AppResult;
use crate::server::models::user::PersonaInfo;
use crate::server::models::user_persona::UserPersona;

/// Assign a persona to a user
pub async fn assign(pool: &PgPool, user_id: Uuid, persona_id: Uuid) -> AppResult<UserPersona> {
    let user_persona = sqlx::query_as::<_, UserPersona>(
        r#"
        INSERT INTO user_personas (user_id, persona_id)
        VALUES ($1, $2)
        ON CONFLICT (user_id, persona_id) DO NOTHING
        RETURNING *
        "#,
    )
    .bind(user_id)
    .bind(persona_id)
    .fetch_one(pool)
    .await?;

    Ok(user_persona)
}

/// Assign multiple personas to a user (replaces existing)
pub async fn assign_many(pool: &PgPool, user_id: Uuid, persona_ids: &[Uuid]) -> AppResult<()> {
    // Start transaction
    let mut tx = pool.begin().await?;

    // Remove existing personas
    sqlx::query(
        r#"
        DELETE FROM user_personas WHERE user_id = $1
        "#,
    )
    .bind(user_id)
    .execute(&mut *tx)
    .await?;

    // Add new personas
    for persona_id in persona_ids {
        sqlx::query(
            r#"
            INSERT INTO user_personas (user_id, persona_id)
            VALUES ($1, $2)
            "#,
        )
        .bind(user_id)
        .bind(persona_id)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;

    Ok(())
}

/// Remove a persona from a user
pub async fn remove(pool: &PgPool, user_id: Uuid, persona_id: Uuid) -> AppResult<()> {
    sqlx::query(
        r#"
        DELETE FROM user_personas WHERE user_id = $1 AND persona_id = $2
        "#,
    )
    .bind(user_id)
    .bind(persona_id)
    .execute(pool)
    .await?;

    Ok(())
}

/// Remove all personas from a user
pub async fn remove_all(pool: &PgPool, user_id: Uuid) -> AppResult<()> {
    sqlx::query(
        r#"
        DELETE FROM user_personas WHERE user_id = $1
        "#,
    )
    .bind(user_id)
    .execute(pool)
    .await?;

    Ok(())
}

/// Find all personas for a user
pub async fn find_by_user(pool: &PgPool, user_id: Uuid) -> AppResult<Vec<UserPersona>> {
    let user_personas = sqlx::query_as::<_, UserPersona>(
        r#"
        SELECT * FROM user_personas WHERE user_id = $1
        "#,
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;

    Ok(user_personas)
}

/// Find persona info for a user (for responses)
pub async fn find_persona_info_by_user(
    pool: &PgPool,
    user_id: Uuid,
) -> AppResult<Vec<PersonaInfo>> {
    let personas = sqlx::query_as::<_, PersonaInfo>(
        r#"
        SELECT tp.id, tp.name, tp.display_name
        FROM tenant_personas tp
        INNER JOIN user_personas up ON up.persona_id = tp.id
        WHERE up.user_id = $1
        ORDER BY tp.display_name ASC
        "#,
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;

    Ok(personas)
}

/// Find all users with a specific persona
pub async fn find_users_by_persona(pool: &PgPool, persona_id: Uuid) -> AppResult<Vec<Uuid>> {
    let user_ids: Vec<(Uuid,)> = sqlx::query_as(
        r#"
        SELECT user_id FROM user_personas WHERE persona_id = $1
        "#,
    )
    .bind(persona_id)
    .fetch_all(pool)
    .await?;

    Ok(user_ids.into_iter().map(|(id,)| id).collect())
}

/// Check if user has a specific persona
pub async fn user_has_persona(pool: &PgPool, user_id: Uuid, persona_id: Uuid) -> AppResult<bool> {
    let exists: (bool,) = sqlx::query_as(
        r#"
        SELECT EXISTS(SELECT 1 FROM user_personas WHERE user_id = $1 AND persona_id = $2)
        "#,
    )
    .bind(user_id)
    .bind(persona_id)
    .fetch_one(pool)
    .await?;

    Ok(exists.0)
}

/// Check if user has a persona by name
pub async fn user_has_persona_by_name(
    pool: &PgPool,
    user_id: Uuid,
    persona_name: &str,
) -> AppResult<bool> {
    let exists: (bool,) = sqlx::query_as(
        r#"
        SELECT EXISTS(
            SELECT 1 FROM user_personas up
            INNER JOIN tenant_personas tp ON tp.id = up.persona_id
            WHERE up.user_id = $1 AND tp.name = $2
        )
        "#,
    )
    .bind(user_id)
    .bind(persona_name)
    .fetch_one(pool)
    .await?;

    Ok(exists.0)
}

/// Get persona names for a user (used for JWT expiration calculation)
pub async fn get_user_persona_names(pool: &PgPool, user_id: Uuid) -> AppResult<Vec<String>> {
    let names: Vec<(String,)> = sqlx::query_as(
        r#"
        SELECT tp.name
        FROM tenant_personas tp
        INNER JOIN user_personas up ON up.persona_id = tp.id
        WHERE up.user_id = $1 AND tp.is_active = true
        "#,
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;

    Ok(names.into_iter().map(|(name,)| name).collect())
}

/// Get all permissions for a user based on their personas
pub async fn get_user_permissions(pool: &PgPool, user_id: Uuid) -> AppResult<Vec<String>> {
    let permissions: Vec<(Option<serde_json::Value>,)> = sqlx::query_as(
        r#"
        SELECT tp.permissions
        FROM tenant_personas tp
        INNER JOIN user_personas up ON up.persona_id = tp.id
        WHERE up.user_id = $1 AND tp.is_active = true
        "#,
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;

    let mut all_permissions: Vec<String> = Vec::new();
    for (perms,) in permissions {
        if let Some(value) = perms {
            if let Ok(arr) = serde_json::from_value::<Vec<String>>(value) {
                for perm in arr {
                    if !all_permissions.contains(&perm) {
                        all_permissions.push(perm);
                    }
                }
            }
        }
    }

    Ok(all_permissions)
}
