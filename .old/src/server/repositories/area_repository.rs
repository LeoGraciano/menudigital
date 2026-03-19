//! Area Repository
//!
//! Operações de banco de dados para áreas (bar/pub).
//!
//! Regras:
//! - Nome em português é único por unit
//! - Áreas são ordenadas por display_order

use sqlx::PgPool;
use uuid::Uuid;

use crate::server::error::{AppError, AppResult};
use crate::server::models::area::{Area, AreaFilters};

/// Cria uma nova área
pub async fn create(
    pool: &PgPool,
    tenant_id: Uuid,
    unit_id: Uuid,
    name_pt: &str,
    name_en: Option<&str>,
    description_pt: Option<&str>,
    description_en: Option<&str>,
    max_capacity: Option<i32>,
    image_url: Option<&str>,
    display_order: Option<i32>,
) -> AppResult<Area> {
    let area = sqlx::query_as::<_, Area>(
        r#"
        INSERT INTO areas (tenant_id, unit_id, name_pt, name_en, description_pt, description_en, max_capacity, image_url, display_order, is_active)
        VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, true)
        RETURNING *
        "#,
    )
    .bind(tenant_id)
    .bind(unit_id)
    .bind(name_pt)
    .bind(name_en)
    .bind(description_pt)
    .bind(description_en)
    .bind(max_capacity)
    .bind(image_url)
    .bind(display_order.unwrap_or(0))
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = e.to_string();
        if err_msg.contains("areas_unit_id_name_pt_key") {
            AppError::Conflict(format!("Área '{}' já existe nesta unidade", name_pt))
        } else {
            AppError::Database(e)
        }
    })?;

    Ok(area)
}

/// Busca área por ID
pub async fn find_by_id(pool: &PgPool, id: Uuid) -> AppResult<Option<Area>> {
    let area = sqlx::query_as::<_, Area>("SELECT * FROM areas WHERE id = $1")
        .bind(id)
        .fetch_optional(pool)
        .await?;

    Ok(area)
}

/// Busca área por ID com validação de tenant
pub async fn find_by_id_and_tenant(
    pool: &PgPool,
    id: Uuid,
    tenant_id: Uuid,
) -> AppResult<Option<Area>> {
    let area = sqlx::query_as::<_, Area>("SELECT * FROM areas WHERE id = $1 AND tenant_id = $2")
        .bind(id)
        .bind(tenant_id)
        .fetch_optional(pool)
        .await?;

    Ok(area)
}

/// Lista áreas por unit com filtros
pub async fn find_by_unit(
    pool: &PgPool,
    tenant_id: Uuid,
    unit_id: Uuid,
    filters: &AreaFilters,
) -> AppResult<Vec<Area>> {
    let mut query = String::from("SELECT * FROM areas WHERE tenant_id = $1 AND unit_id = $2");

    if filters.is_active.is_some() {
        query.push_str(" AND is_active = $3");
    }

    query.push_str(" ORDER BY display_order ASC, name_pt ASC");

    let areas = if let Some(is_active) = filters.is_active {
        sqlx::query_as::<_, Area>(&query)
            .bind(tenant_id)
            .bind(unit_id)
            .bind(is_active)
            .fetch_all(pool)
            .await?
    } else {
        sqlx::query_as::<_, Area>(&query)
            .bind(tenant_id)
            .bind(unit_id)
            .fetch_all(pool)
            .await?
    };

    Ok(areas)
}

/// Lista áreas ativas por unit (para clientes)
pub async fn find_active_by_unit(pool: &PgPool, unit_id: Uuid) -> AppResult<Vec<Area>> {
    let areas = sqlx::query_as::<_, Area>(
        "SELECT * FROM areas WHERE unit_id = $1 AND is_active = true ORDER BY display_order ASC, name_pt ASC",
    )
    .bind(unit_id)
    .fetch_all(pool)
    .await?;

    Ok(areas)
}

/// Lista todas as áreas do tenant
pub async fn find_by_tenant(pool: &PgPool, tenant_id: Uuid) -> AppResult<Vec<Area>> {
    let areas = sqlx::query_as::<_, Area>(
        "SELECT * FROM areas WHERE tenant_id = $1 ORDER BY unit_id, display_order ASC, name_pt ASC",
    )
    .bind(tenant_id)
    .fetch_all(pool)
    .await?;

    Ok(areas)
}

/// Conta áreas por unit
pub async fn count_by_unit(pool: &PgPool, unit_id: Uuid) -> AppResult<i64> {
    let (count,): (i64,) =
        sqlx::query_as("SELECT COUNT(*) FROM areas WHERE unit_id = $1 AND is_active = true")
            .bind(unit_id)
            .fetch_one(pool)
            .await?;

    Ok(count)
}

/// Atualiza área
pub async fn update(
    pool: &PgPool,
    id: Uuid,
    tenant_id: Uuid,
    name_pt: Option<&str>,
    name_en: Option<&str>,
    description_pt: Option<&str>,
    description_en: Option<&str>,
    max_capacity: Option<i32>,
    image_url: Option<&str>,
    display_order: Option<i32>,
) -> AppResult<Area> {
    let area = sqlx::query_as::<_, Area>(
        r#"
        UPDATE areas
        SET
            name_pt = COALESCE($3, name_pt),
            name_en = COALESCE($4, name_en),
            description_pt = COALESCE($5, description_pt),
            description_en = COALESCE($6, description_en),
            max_capacity = COALESCE($7, max_capacity),
            image_url = COALESCE($8, image_url),
            display_order = COALESCE($9, display_order),
            updated_at = NOW()
        WHERE id = $1 AND tenant_id = $2
        RETURNING *
        "#,
    )
    .bind(id)
    .bind(tenant_id)
    .bind(name_pt)
    .bind(name_en)
    .bind(description_pt)
    .bind(description_en)
    .bind(max_capacity)
    .bind(image_url)
    .bind(display_order)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Área não encontrada".to_string()))?;

    Ok(area)
}

/// Ativa/desativa área
pub async fn set_active(
    pool: &PgPool,
    id: Uuid,
    tenant_id: Uuid,
    is_active: bool,
) -> AppResult<Area> {
    let area = sqlx::query_as::<_, Area>(
        r#"
        UPDATE areas
        SET is_active = $3, updated_at = NOW()
        WHERE id = $1 AND tenant_id = $2
        RETURNING *
        "#,
    )
    .bind(id)
    .bind(tenant_id)
    .bind(is_active)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Área não encontrada".to_string()))?;

    Ok(area)
}

/// Reordena áreas
pub async fn update_order(
    pool: &PgPool,
    tenant_id: Uuid,
    unit_id: Uuid,
    area_orders: &[(Uuid, i32)],
) -> AppResult<()> {
    for (area_id, order) in area_orders {
        sqlx::query(
            "UPDATE areas SET display_order = $3, updated_at = NOW() WHERE id = $1 AND tenant_id = $2 AND unit_id = $4",
        )
        .bind(area_id)
        .bind(tenant_id)
        .bind(order)
        .bind(unit_id)
        .execute(pool)
        .await?;
    }

    Ok(())
}

/// Verifica se nome já existe na unit (excluindo um ID)
pub async fn name_exists_in_unit(
    pool: &PgPool,
    unit_id: Uuid,
    name_pt: &str,
    exclude_id: Option<Uuid>,
) -> AppResult<bool> {
    let exists = match exclude_id {
        Some(id) => {
            let (count,): (i64,) = sqlx::query_as(
                "SELECT COUNT(*) FROM areas WHERE unit_id = $1 AND name_pt = $2 AND id != $3",
            )
            .bind(unit_id)
            .bind(name_pt)
            .bind(id)
            .fetch_one(pool)
            .await?;
            count > 0
        }
        None => {
            let (count,): (i64,) =
                sqlx::query_as("SELECT COUNT(*) FROM areas WHERE unit_id = $1 AND name_pt = $2")
                    .bind(unit_id)
                    .bind(name_pt)
                    .fetch_one(pool)
                    .await?;
            count > 0
        }
    };

    Ok(exists)
}

/// Deleta área (apenas se não tiver comandas vinculadas)
pub async fn delete(pool: &PgPool, id: Uuid, tenant_id: Uuid) -> AppResult<()> {
    // Verificar se tem pedidos com esta área
    let (order_count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM orders WHERE area_id = $1")
        .bind(id)
        .fetch_one(pool)
        .await?;

    if order_count > 0 {
        return Err(AppError::Conflict(
            "Não é possível deletar área com histórico de pedidos. Use desativar.".to_string(),
        ));
    }

    let result = sqlx::query("DELETE FROM areas WHERE id = $1 AND tenant_id = $2")
        .bind(id)
        .bind(tenant_id)
        .execute(pool)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Área não encontrada".to_string()));
    }

    Ok(())
}
