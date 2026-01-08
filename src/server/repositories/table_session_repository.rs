//! Table Session Repository
//!
//! Operações de banco de dados para sessões de mesa.
//!
//! Regras:
//! - Apenas uma sessão ativa ou awaiting_payment por mesa
//! - session_token é único globalmente
//! - Soft delete não aplicado (sessões fechadas são histórico)

use chrono::{NaiveDate, Utc};
use rust_decimal::Decimal;
use sqlx::PgPool;
use uuid::Uuid;

use crate::server::error::{AppError, AppResult};
use crate::server::models::table_session::{SessionFilters, SessionTableTransfer, TableSession};

// ============================================================================
// Session CRUD
// ============================================================================

/// Cria uma nova sessão para a mesa
pub async fn create(
    pool: &PgPool,
    tenant_id: Uuid,
    unit_id: Uuid,
    table_id: Uuid,
    session_token: &str,
    guests_count: Option<i32>,
    notes: Option<&str>,
) -> AppResult<TableSession> {
    // Verificar se já existe sessão ativa para esta mesa
    let existing = find_active_by_table(pool, table_id).await?;
    if existing.is_some() {
        return Err(AppError::Conflict("Mesa já tem sessão ativa".to_string()));
    }

    let session = sqlx::query_as::<_, TableSession>(
        r#"
        INSERT INTO table_sessions (
            tenant_id, unit_id, table_id, original_table_id,
            session_token, status, guests_count, notes, started_at
        )
        VALUES ($1, $2, $3, $3, $4, 'active', $5, $6, NOW())
        RETURNING *
        "#,
    )
    .bind(tenant_id)
    .bind(unit_id)
    .bind(table_id)
    .bind(session_token)
    .bind(guests_count)
    .bind(notes)
    .fetch_one(pool)
    .await
    .map_err(|e| {
        let err_msg = e.to_string();
        if err_msg.contains("table_sessions_session_token_key") {
            AppError::Conflict("Erro ao gerar token. Tente novamente.".to_string())
        } else {
            AppError::Database(e)
        }
    })?;

    Ok(session)
}

/// Busca sessão por ID
pub async fn find_by_id(pool: &PgPool, id: Uuid) -> AppResult<Option<TableSession>> {
    let session = sqlx::query_as::<_, TableSession>("SELECT * FROM table_sessions WHERE id = $1")
        .bind(id)
        .fetch_optional(pool)
        .await?;

    Ok(session)
}

/// Busca sessão por ID com validação de tenant
pub async fn find_by_id_and_tenant(
    pool: &PgPool,
    id: Uuid,
    tenant_id: Uuid,
) -> AppResult<Option<TableSession>> {
    let session = sqlx::query_as::<_, TableSession>(
        "SELECT * FROM table_sessions WHERE id = $1 AND tenant_id = $2",
    )
    .bind(id)
    .bind(tenant_id)
    .fetch_optional(pool)
    .await?;

    Ok(session)
}

/// Busca sessão por token
pub async fn find_by_token(pool: &PgPool, token: &str) -> AppResult<Option<TableSession>> {
    let session =
        sqlx::query_as::<_, TableSession>("SELECT * FROM table_sessions WHERE session_token = $1")
            .bind(token)
            .fetch_optional(pool)
            .await?;

    Ok(session)
}

/// Busca sessão ativa ou awaiting_payment de uma mesa
pub async fn find_active_by_table(
    pool: &PgPool,
    table_id: Uuid,
) -> AppResult<Option<TableSession>> {
    let session = sqlx::query_as::<_, TableSession>(
        r#"
        SELECT * FROM table_sessions
        WHERE table_id = $1 AND status IN ('active', 'awaiting_payment')
        ORDER BY started_at DESC
        LIMIT 1
        "#,
    )
    .bind(table_id)
    .fetch_optional(pool)
    .await?;

    Ok(session)
}

/// Busca sessão ativa por mesa e tenant
pub async fn find_active_by_table_and_tenant(
    pool: &PgPool,
    table_id: Uuid,
    tenant_id: Uuid,
) -> AppResult<Option<TableSession>> {
    let session = sqlx::query_as::<_, TableSession>(
        r#"
        SELECT * FROM table_sessions
        WHERE table_id = $1 AND tenant_id = $2 AND status IN ('active', 'awaiting_payment')
        ORDER BY started_at DESC
        LIMIT 1
        "#,
    )
    .bind(table_id)
    .bind(tenant_id)
    .fetch_optional(pool)
    .await?;

    Ok(session)
}

/// Lista sessões de uma unidade com filtros
pub async fn find_by_unit(
    pool: &PgPool,
    tenant_id: Uuid,
    unit_id: Uuid,
    filters: &SessionFilters,
) -> AppResult<Vec<TableSession>> {
    let mut query =
        String::from("SELECT * FROM table_sessions WHERE tenant_id = $1 AND unit_id = $2");
    let mut param_count = 2;

    // Filtro por status
    if filters.status.is_some() {
        param_count += 1;
        query.push_str(&format!(" AND status = ${}", param_count));
    }

    // Filtro por data
    if filters.date.is_some() {
        param_count += 1;
        query.push_str(&format!(" AND DATE(started_at) = ${}", param_count));
    }

    query.push_str(" ORDER BY started_at DESC");
    query.push_str(&format!(
        " LIMIT ${} OFFSET ${}",
        param_count + 1,
        param_count + 2
    ));

    let mut sql_query = sqlx::query_as::<_, TableSession>(&query)
        .bind(tenant_id)
        .bind(unit_id);

    if let Some(ref status) = filters.status {
        sql_query = sql_query.bind(status);
    }

    if let Some(ref date) = filters.date {
        let parsed_date = NaiveDate::parse_from_str(date, "%Y-%m-%d").map_err(|_| {
            AppError::Validation("Formato de data inválido. Use YYYY-MM-DD".to_string())
        })?;
        sql_query = sql_query.bind(parsed_date);
    }

    sql_query = sql_query.bind(filters.limit).bind(filters.offset);

    let sessions = sql_query.fetch_all(pool).await?;
    Ok(sessions)
}

/// Conta sessões de uma unidade com filtros
pub async fn count_by_unit(
    pool: &PgPool,
    tenant_id: Uuid,
    unit_id: Uuid,
    filters: &SessionFilters,
) -> AppResult<i64> {
    let mut query =
        String::from("SELECT COUNT(*) FROM table_sessions WHERE tenant_id = $1 AND unit_id = $2");
    let mut param_count = 2;

    if filters.status.is_some() {
        param_count += 1;
        query.push_str(&format!(" AND status = ${}", param_count));
    }

    if filters.date.is_some() {
        param_count += 1;
        query.push_str(&format!(" AND DATE(started_at) = ${}", param_count));
    }

    let mut sql_query = sqlx::query_as::<_, (i64,)>(&query)
        .bind(tenant_id)
        .bind(unit_id);

    if let Some(ref status) = filters.status {
        sql_query = sql_query.bind(status);
    }

    if let Some(ref date) = filters.date {
        let parsed_date = NaiveDate::parse_from_str(date, "%Y-%m-%d").map_err(|_| {
            AppError::Validation("Formato de data inválido. Use YYYY-MM-DD".to_string())
        })?;
        sql_query = sql_query.bind(parsed_date);
    }

    let (count,) = sql_query.fetch_one(pool).await?;
    Ok(count)
}

/// Atualiza status da sessão
pub async fn update_status(
    pool: &PgPool,
    id: Uuid,
    tenant_id: Uuid,
    status: &str,
) -> AppResult<TableSession> {
    let ended_at = if status == "closed" {
        Some(Utc::now())
    } else {
        None
    };

    let session = sqlx::query_as::<_, TableSession>(
        r#"
        UPDATE table_sessions
        SET status = $3, ended_at = COALESCE($4, ended_at), updated_at = NOW()
        WHERE id = $1 AND tenant_id = $2
        RETURNING *
        "#,
    )
    .bind(id)
    .bind(tenant_id)
    .bind(status)
    .bind(ended_at)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Sessão não encontrada".to_string()))?;

    Ok(session)
}

/// Transfere sessão para outra mesa
pub async fn transfer_to_table(
    pool: &PgPool,
    id: Uuid,
    tenant_id: Uuid,
    new_table_id: Uuid,
) -> AppResult<TableSession> {
    let session = sqlx::query_as::<_, TableSession>(
        r#"
        UPDATE table_sessions
        SET table_id = $3, updated_at = NOW()
        WHERE id = $1 AND tenant_id = $2
        RETURNING *
        "#,
    )
    .bind(id)
    .bind(tenant_id)
    .bind(new_table_id)
    .fetch_optional(pool)
    .await?
    .ok_or_else(|| AppError::NotFound("Sessão não encontrada".to_string()))?;

    Ok(session)
}

/// Fecha sessão (status = closed)
pub async fn close(pool: &PgPool, id: Uuid, tenant_id: Uuid) -> AppResult<TableSession> {
    update_status(pool, id, tenant_id, "closed").await
}

// ============================================================================
// Transfer History
// ============================================================================

/// Cria registro de transferência
pub async fn create_transfer(
    pool: &PgPool,
    session_id: Uuid,
    from_table_id: Uuid,
    to_table_id: Uuid,
    transferred_by: Uuid,
    reason: Option<&str>,
) -> AppResult<SessionTableTransfer> {
    let transfer = sqlx::query_as::<_, SessionTableTransfer>(
        r#"
        INSERT INTO session_table_transfers (
            session_id, from_table_id, to_table_id, transferred_by, reason
        )
        VALUES ($1, $2, $3, $4, $5)
        RETURNING *
        "#,
    )
    .bind(session_id)
    .bind(from_table_id)
    .bind(to_table_id)
    .bind(transferred_by)
    .bind(reason)
    .fetch_one(pool)
    .await?;

    Ok(transfer)
}

/// Lista transferências de uma sessão
pub async fn find_transfers_by_session(
    pool: &PgPool,
    session_id: Uuid,
) -> AppResult<Vec<SessionTableTransfer>> {
    let transfers = sqlx::query_as::<_, SessionTableTransfer>(
        r#"
        SELECT * FROM session_table_transfers
        WHERE session_id = $1
        ORDER BY transferred_at ASC
        "#,
    )
    .bind(session_id)
    .fetch_all(pool)
    .await?;

    Ok(transfers)
}

// ============================================================================
// Stats and Counts (para responses)
// ============================================================================

/// Estrutura para contagem de tabs por sessão
#[derive(Debug, sqlx::FromRow)]
pub struct SessionTabStats {
    pub session_id: Uuid,
    pub tabs_count: i64,
    pub total: Decimal,
}

/// Conta tabs e total por sessão
pub async fn get_session_tab_stats(_pool: &PgPool, session_id: Uuid) -> AppResult<SessionTabStats> {
    // Por enquanto retorna zeros até implementar Tabs
    Ok(SessionTabStats {
        session_id,
        tabs_count: 0,
        total: Decimal::ZERO,
    })
}

/// Conta tabs e totais para múltiplas sessões
pub async fn get_sessions_tab_stats(
    _pool: &PgPool,
    session_ids: &[Uuid],
) -> AppResult<Vec<SessionTabStats>> {
    if session_ids.is_empty() {
        return Ok(vec![]);
    }

    // Por enquanto retorna zeros até implementar Tabs
    Ok(session_ids
        .iter()
        .map(|id| SessionTabStats {
            session_id: *id,
            tabs_count: 0,
            total: Decimal::ZERO,
        })
        .collect())
}

/// Conta sessões ativas de uma unidade
pub async fn count_active_by_unit(pool: &PgPool, unit_id: Uuid) -> AppResult<i64> {
    let (count,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM table_sessions WHERE unit_id = $1 AND status = 'active'",
    )
    .bind(unit_id)
    .fetch_one(pool)
    .await?;

    Ok(count)
}

/// Verifica se mesa tem sessão ativa
pub async fn table_has_active_session(pool: &PgPool, table_id: Uuid) -> AppResult<bool> {
    let (count,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM table_sessions WHERE table_id = $1 AND status IN ('active', 'awaiting_payment')",
    )
    .bind(table_id)
    .fetch_one(pool)
    .await?;

    Ok(count > 0)
}
