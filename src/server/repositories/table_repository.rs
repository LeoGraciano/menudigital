//! Table Repository
//!
//! Operações de banco de dados para mesas.
//!
//! Regras:
//! - Número da mesa é único por unit
//! - QR code hash é único globalmente
//! - Não deleta mesa com sessões ativas (apenas desativa)

use sqlx::PgPool;
use uuid::Uuid;

use crate::server::error::{AppError, AppResult};
use crate::server::models::table::{Table, TableFilters};

/// Cria uma nova mesa
pub async fn create(
    pool: &PgPool,
    tenant_id: Uuid,
    unit_id: Uuid,
    number: &str,
    display_name: Option<&str>,
    capacity: Option<i32>,
    location: Option<&str>,
    qr_code_hash: &str,
) -> AppResult<Table> {
    let table = sqlx::query_as::<_, Table>(
        r#"
        INSERT INTO tables (tenant_id, unit_id, number, display_name, capacity, location, qr_code_hash, status, is_active)
        VALUES ($1, $2, $3, $4, $5, $6, $7, 'available', true)
        RETURNING *
        "#,
    )
    .bind(tenant_id)
    .bind(unit_id)
    .bind(number)
    .bind(display_name)
    .bind(capacity)
    .bind(location)
    .bind(qr_code_hash)
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = e.to_string();
        if err_msg.contains("tables_unit_id_number_key") {
            AppError::Conflict(format!("Mesa '{}' já existe nesta unidade", number))
        } else if err_msg.contains("tables_qr_code_hash_key") {
            AppError::Conflict("Erro ao gerar QR code. Tente novamente.".to_string())
        } else {
            AppError::Database(e)
        }
    })?;

    Ok(table)
}

/// Busca mesa por ID
pub async fn find_by_id(pool: &PgPool, id: Uuid) -> AppResult<Option<Table>> {
    let table = sqlx::query_as::<_, Table>("SELECT * FROM tables WHERE id = $1")
        .bind(id)
        .fetch_optional(pool)
        .await?;

    Ok(table)
}

/// Busca mesa por ID com validação de tenant
pub async fn find_by_id_and_tenant(
    pool: &PgPool,
    id: Uuid,
    tenant_id: Uuid,
) -> AppResult<Option<Table>> {
    let table = sqlx::query_as::<_, Table>("SELECT * FROM tables WHERE id = $1 AND tenant_id = $2")
        .bind(id)
        .bind(tenant_id)
        .fetch_optional(pool)
        .await?;

    Ok(table)
}

/// Busca mesa por QR code hash
pub async fn find_by_qr_hash(pool: &PgPool, qr_hash: &str) -> AppResult<Option<Table>> {
    let table = sqlx::query_as::<_, Table>(
        "SELECT * FROM tables WHERE qr_code_hash = $1 AND is_active = true",
    )
    .bind(qr_hash)
    .fetch_optional(pool)
    .await?;

    Ok(table)
}

/// Busca mesa por número na unit
pub async fn find_by_number_and_unit(
    pool: &PgPool,
    unit_id: Uuid,
    number: &str,
) -> AppResult<Option<Table>> {
    let table =
        sqlx::query_as::<_, Table>("SELECT * FROM tables WHERE unit_id = $1 AND number = $2")
            .bind(unit_id)
            .bind(number)
            .fetch_optional(pool)
            .await?;

    Ok(table)
}

/// Lista mesas por unit com filtros
pub async fn find_by_unit(
    pool: &PgPool,
    tenant_id: Uuid,
    unit_id: Uuid,
    filters: &TableFilters,
) -> AppResult<Vec<Table>> {
    let mut query = String::from("SELECT * FROM tables WHERE tenant_id = $1 AND unit_id = $2");
    let mut param_count = 2;

    if filters.status.is_some() {
        param_count += 1;
        query.push_str(&format!(" AND status = ${}", param_count));
    }

    if filters.is_active.is_some() {
        param_count += 1;
        query.push_str(&format!(" AND is_active = ${}", param_count));
    }

    if filters.location.is_some() {
        param_count += 1;
        query.push_str(&format!(" AND location ILIKE ${}", param_count));
    }

    query.push_str(" ORDER BY number ASC");

    let mut sql_query = sqlx::query_as::<_, Table>(&query)
        .bind(tenant_id)
        .bind(unit_id);

    if let Some(ref status) = filters.status {
        sql_query = sql_query.bind(status);
    }

    if let Some(is_active) = filters.is_active {
        sql_query = sql_query.bind(is_active);
    }

    if let Some(ref location) = filters.location {
        sql_query = sql_query.bind(format!("%{}%", location));
    }

    let tables = sql_query.fetch_all(pool).await?;
    Ok(tables)
}

/// Lista todas as mesas do tenant
pub async fn find_by_tenant(pool: &PgPool, tenant_id: Uuid) -> AppResult<Vec<Table>> {
    let tables = sqlx::query_as::<_, Table>(
        "SELECT * FROM tables WHERE tenant_id = $1 ORDER BY unit_id, number ASC",
    )
    .bind(tenant_id)
    .fetch_all(pool)
    .await?;

    Ok(tables)
}

/// Conta mesas por unit
pub async fn count_by_unit(pool: &PgPool, unit_id: Uuid) -> AppResult<i64> {
    let (count,): (i64,) =
        sqlx::query_as("SELECT COUNT(*) FROM tables WHERE unit_id = $1 AND is_active = true")
            .bind(unit_id)
            .fetch_one(pool)
            .await?;

    Ok(count)
}

/// Atualiza mesa
pub async fn update(
    pool: &PgPool,
    id: Uuid,
    tenant_id: Uuid,
    number: Option<&str>,
    display_name: Option<&str>,
    capacity: Option<i32>,
    location: Option<&str>,
) -> AppResult<Table> {
    let table = sqlx::query_as::<_, Table>(
        r#"
        UPDATE tables
        SET
            number = COALESCE($3, number),
            display_name = COALESCE($4, display_name),
            capacity = COALESCE($5, capacity),
            location = COALESCE($6, location),
            updated_at = NOW()
        WHERE id = $1 AND tenant_id = $2
        RETURNING *
        "#,
    )
    .bind(id)
    .bind(tenant_id)
    .bind(number)
    .bind(display_name)
    .bind(capacity)
    .bind(location)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Mesa não encontrada".to_string()))?;

    Ok(table)
}

/// Atualiza status da mesa
pub async fn update_status(
    pool: &PgPool,
    id: Uuid,
    tenant_id: Uuid,
    status: &str,
) -> AppResult<Table> {
    let table = sqlx::query_as::<_, Table>(
        r#"
        UPDATE tables
        SET status = $3, updated_at = NOW()
        WHERE id = $1 AND tenant_id = $2
        RETURNING *
        "#,
    )
    .bind(id)
    .bind(tenant_id)
    .bind(status)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Mesa não encontrada".to_string()))?;

    Ok(table)
}

/// Ativa/desativa mesa
pub async fn set_active(
    pool: &PgPool,
    id: Uuid,
    tenant_id: Uuid,
    is_active: bool,
) -> AppResult<Table> {
    // Se desativando, verificar se tem sessão ativa
    if !is_active {
        let (active_sessions,): (i64,) = sqlx::query_as(
            "SELECT COUNT(*) FROM table_sessions WHERE table_id = $1 AND status IN ('active', 'awaiting_payment')",
        )
        .bind(id)
        .fetch_one(pool)
        .await?;

        if active_sessions > 0 {
            return Err(AppError::Conflict(
                "Não é possível desativar mesa com sessão ativa".to_string(),
            ));
        }
    }

    let table = sqlx::query_as::<_, Table>(
        r#"
        UPDATE tables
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
    .ok_or_else(|| AppError::NotFound("Mesa não encontrada".to_string()))?;

    Ok(table)
}

/// Regenera QR code hash (invalida sessões ativas)
pub async fn regenerate_qr_hash(
    pool: &PgPool,
    id: Uuid,
    tenant_id: Uuid,
    new_hash: &str,
) -> AppResult<Table> {
    // Fechar sessões ativas antes de regenerar
    sqlx::query(
        r#"
        UPDATE table_sessions
        SET status = 'closed', ended_at = NOW(), updated_at = NOW()
        WHERE table_id = $1 AND status IN ('active', 'awaiting_payment')
        "#,
    )
    .bind(id)
    .execute(pool)
    .await?;

    let table = sqlx::query_as::<_, Table>(
        r#"
        UPDATE tables
        SET qr_code_hash = $3, updated_at = NOW()
        WHERE id = $1 AND tenant_id = $2
        RETURNING *
        "#,
    )
    .bind(id)
    .bind(tenant_id)
    .bind(new_hash)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Mesa não encontrada".to_string()))?;

    Ok(table)
}

/// Verifica se número já existe na unit (excluindo um ID)
pub async fn number_exists_in_unit(
    pool: &PgPool,
    unit_id: Uuid,
    number: &str,
    exclude_id: Option<Uuid>,
) -> AppResult<bool> {
    let exists = match exclude_id {
        Some(id) => {
            let (count,): (i64,) = sqlx::query_as(
                "SELECT COUNT(*) FROM tables WHERE unit_id = $1 AND number = $2 AND id != $3",
            )
            .bind(unit_id)
            .bind(number)
            .bind(id)
            .fetch_one(pool)
            .await?;
            count > 0
        }
        None => {
            let (count,): (i64,) =
                sqlx::query_as("SELECT COUNT(*) FROM tables WHERE unit_id = $1 AND number = $2")
                    .bind(unit_id)
                    .bind(number)
                    .fetch_one(pool)
                    .await?;
            count > 0
        }
    };

    Ok(exists)
}

/// Deleta mesa (apenas se não tiver histórico)
/// Prefira usar set_active(false) para manter histórico
pub async fn delete(pool: &PgPool, id: Uuid, tenant_id: Uuid) -> AppResult<()> {
    // Verificar se tem sessões (ativas ou histórico)
    let (session_count,): (i64,) =
        sqlx::query_as("SELECT COUNT(*) FROM table_sessions WHERE table_id = $1")
            .bind(id)
            .fetch_one(pool)
            .await?;

    if session_count > 0 {
        return Err(AppError::Conflict(
            "Não é possível deletar mesa com histórico de sessões. Use desativar.".to_string(),
        ));
    }

    let result = sqlx::query("DELETE FROM tables WHERE id = $1 AND tenant_id = $2")
        .bind(id)
        .bind(tenant_id)
        .execute(pool)
        .await?;

    if result.rows_affected() == 0 {
        return Err(AppError::NotFound("Mesa não encontrada".to_string()));
    }

    Ok(())
}
