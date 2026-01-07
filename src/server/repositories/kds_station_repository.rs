//! KDS Station Repository
//!
//! Database operations for KDS stations.

use sqlx::PgPool;
use uuid::Uuid;

use crate::server::error::AppResult;
use crate::server::models::kds_station::{
    CreateKdsStationRequest, KdsStation, KdsStationQuery, KdsStationType,
};

/// Create a new KDS station
pub async fn create(
    pool: &PgPool,
    tenant_id: Uuid,
    payload: &CreateKdsStationRequest,
) -> AppResult<KdsStation> {
    let station = sqlx::query_as::<_, KdsStation>(
        r#"
        INSERT INTO kds_stations (
            tenant_id, unit_id, name, type,
            category_filter, warning_minutes, critical_minutes, is_active
        )
        VALUES ($1, $2, $3, $4, $5, $6, $7, true)
        RETURNING *
        "#,
    )
    .bind(tenant_id)
    .bind(payload.unit_id)
    .bind(&payload.name)
    .bind(payload.station_type.to_string())
    .bind(&payload.category_filter)
    .bind(payload.warning_minutes)
    .bind(payload.critical_minutes)
    .fetch_one(pool)
    .await?;

    Ok(station)
}

/// Find KDS station by ID
pub async fn find_by_id(pool: &PgPool, id: Uuid) -> AppResult<Option<KdsStation>> {
    let station = sqlx::query_as::<_, KdsStation>(
        r#"
        SELECT * FROM kds_stations WHERE id = $1
        "#,
    )
    .bind(id)
    .fetch_optional(pool)
    .await?;

    Ok(station)
}

/// Find KDS station by ID scoped to tenant
pub async fn find_by_id_and_tenant(
    pool: &PgPool,
    id: Uuid,
    tenant_id: Uuid,
) -> AppResult<Option<KdsStation>> {
    let station = sqlx::query_as::<_, KdsStation>(
        r#"
        SELECT * FROM kds_stations WHERE id = $1 AND tenant_id = $2
        "#,
    )
    .bind(id)
    .bind(tenant_id)
    .fetch_optional(pool)
    .await?;

    Ok(station)
}

/// List KDS stations for a tenant with optional filters
pub async fn find_by_tenant(
    pool: &PgPool,
    tenant_id: Uuid,
    query: &KdsStationQuery,
) -> AppResult<Vec<KdsStation>> {
    let mut sql = String::from(
        r#"
        SELECT * FROM kds_stations
        WHERE tenant_id = $1
        "#,
    );

    let mut param_count = 1;

    if query.unit_id.is_some() {
        param_count += 1;
        sql.push_str(&format!(" AND unit_id = ${}", param_count));
    }

    if query.station_type.is_some() {
        param_count += 1;
        sql.push_str(&format!(" AND type = ${}", param_count));
    }

    if query.is_active.is_some() {
        param_count += 1;
        sql.push_str(&format!(" AND is_active = ${}", param_count));
    }

    sql.push_str(" ORDER BY name ASC");

    let mut query_builder = sqlx::query_as::<_, KdsStation>(&sql).bind(tenant_id);

    if let Some(unit_id) = query.unit_id {
        query_builder = query_builder.bind(unit_id);
    }

    if let Some(ref station_type) = query.station_type {
        query_builder = query_builder.bind(station_type);
    }

    if let Some(is_active) = query.is_active {
        query_builder = query_builder.bind(is_active);
    }

    let stations = query_builder.fetch_all(pool).await?;

    Ok(stations)
}

/// List active KDS stations for a unit
pub async fn find_active_by_unit(
    pool: &PgPool,
    tenant_id: Uuid,
    unit_id: Uuid,
) -> AppResult<Vec<KdsStation>> {
    let stations = sqlx::query_as::<_, KdsStation>(
        r#"
        SELECT * FROM kds_stations
        WHERE tenant_id = $1 AND unit_id = $2 AND is_active = true
        ORDER BY name ASC
        "#,
    )
    .bind(tenant_id)
    .bind(unit_id)
    .fetch_all(pool)
    .await?;

    Ok(stations)
}

/// List KDS stations by type
pub async fn find_by_type(
    pool: &PgPool,
    tenant_id: Uuid,
    unit_id: Uuid,
    station_type: &KdsStationType,
) -> AppResult<Vec<KdsStation>> {
    let stations = sqlx::query_as::<_, KdsStation>(
        r#"
        SELECT * FROM kds_stations
        WHERE tenant_id = $1 AND unit_id = $2 AND type = $3 AND is_active = true
        ORDER BY name ASC
        "#,
    )
    .bind(tenant_id)
    .bind(unit_id)
    .bind(station_type.to_string())
    .fetch_all(pool)
    .await?;

    Ok(stations)
}

/// Update a KDS station
pub async fn update(
    pool: &PgPool,
    id: Uuid,
    tenant_id: Uuid,
    name: Option<&str>,
    station_type: Option<&KdsStationType>,
    category_filter: Option<&Vec<Uuid>>,
    warning_minutes: Option<i32>,
    critical_minutes: Option<i32>,
    is_active: Option<bool>,
) -> AppResult<KdsStation> {
    let station = sqlx::query_as::<_, KdsStation>(
        r#"
        UPDATE kds_stations SET
            name = COALESCE($3, name),
            type = COALESCE($4, type),
            category_filter = COALESCE($5, category_filter),
            warning_minutes = COALESCE($6, warning_minutes),
            critical_minutes = COALESCE($7, critical_minutes),
            is_active = COALESCE($8, is_active),
            updated_at = NOW()
        WHERE id = $1 AND tenant_id = $2
        RETURNING *
        "#,
    )
    .bind(id)
    .bind(tenant_id)
    .bind(name)
    .bind(station_type.map(|t| t.to_string()))
    .bind(category_filter)
    .bind(warning_minutes)
    .bind(critical_minutes)
    .bind(is_active)
    .fetch_one(pool)
    .await?;

    Ok(station)
}

/// Update KDS station status (active/inactive)
pub async fn update_status(
    pool: &PgPool,
    id: Uuid,
    tenant_id: Uuid,
    is_active: bool,
) -> AppResult<KdsStation> {
    let station = sqlx::query_as::<_, KdsStation>(
        r#"
        UPDATE kds_stations SET
            is_active = $3,
            updated_at = NOW()
        WHERE id = $1 AND tenant_id = $2
        RETURNING *
        "#,
    )
    .bind(id)
    .bind(tenant_id)
    .bind(is_active)
    .fetch_one(pool)
    .await?;

    Ok(station)
}

/// Delete a KDS station
pub async fn delete(pool: &PgPool, id: Uuid, tenant_id: Uuid) -> AppResult<()> {
    sqlx::query(
        r#"
        DELETE FROM kds_stations WHERE id = $1 AND tenant_id = $2
        "#,
    )
    .bind(id)
    .bind(tenant_id)
    .execute(pool)
    .await?;

    Ok(())
}

/// Count KDS stations by tenant
pub async fn count_by_tenant(pool: &PgPool, tenant_id: Uuid) -> AppResult<i64> {
    let count: (i64,) = sqlx::query_as(
        r#"
        SELECT COUNT(*) FROM kds_stations WHERE tenant_id = $1
        "#,
    )
    .bind(tenant_id)
    .fetch_one(pool)
    .await?;

    Ok(count.0)
}

/// Count active KDS stations by unit
pub async fn count_active_by_unit(pool: &PgPool, tenant_id: Uuid, unit_id: Uuid) -> AppResult<i64> {
    let count: (i64,) = sqlx::query_as(
        r#"
        SELECT COUNT(*) FROM kds_stations WHERE tenant_id = $1 AND unit_id = $2 AND is_active = true
        "#,
    )
    .bind(tenant_id)
    .bind(unit_id)
    .fetch_one(pool)
    .await?;

    Ok(count.0)
}
