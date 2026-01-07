//! Table Session Service
//!
//! Lógica de negócio para sessões de mesa.
//!
//! Responsabilidades:
//! - Criar sessão com token único
//! - Validar transições de status
//! - Transferir sessão entre mesas
//! - Fechar sessão automaticamente quando tabs pagas
//!
//! Regras:
//! - Apenas uma sessão ativa/awaiting_payment por mesa
//! - Não pode fechar sessão com tabs abertas
//! - Transferência atualiza status das mesas

use std::str::FromStr;

use rust_decimal::Decimal;
use sqlx::PgPool;
use uuid::Uuid;

use crate::server::error::{AppError, AppResult};
use crate::server::models::table::Table;
use crate::server::models::table_session::{
    ActiveSessionResponse, CreateSessionRequest, CreateSessionResponse, PaginationInfo,
    SessionDetailInfo, SessionDetailResponse, SessionFilters, SessionListItem, SessionResponse,
    SessionStatus, SessionStatusInfo, SessionSummary, SessionsListResponse, TabDetailInfo, TabInfo,
    TableInfo, TableInfoWithArea, TransferHistoryItem, TransferHistoryResponse, TransferRecordInfo,
    TransferSessionRequest, TransferSessionResponse, TransferredSessionInfo,
    UpdateSessionStatusRequest, UpdateSessionStatusResponse, UserInfo,
};
use crate::server::repositories::{table_repository, table_session_repository, tab_repository::TabRepository, user_repository};
use crate::server::services::validate_unit_belongs_to_tenant;

/// Gera token único para sessão
fn generate_session_token() -> String {
    use sha2::{Digest, Sha256};

    let unique_id = Uuid::new_v4().to_string();
    let timestamp = chrono::Utc::now().timestamp_nanos_opt().unwrap_or(0);
    let input = format!("session:{}:{}", unique_id, timestamp);

    let mut hasher = Sha256::new();
    hasher.update(input.as_bytes());
    let result = hasher.finalize();

    // 64 caracteres hex
    hex::encode(result)
}

/// Abre uma nova sessão na mesa
pub async fn create_session(
    pool: &PgPool,
    tenant_id: Uuid,
    unit_id: Uuid,
    table_id: Uuid,
    request: CreateSessionRequest,
) -> AppResult<CreateSessionResponse> {
    // CRITICAL: Validar se unit pertence ao tenant
    validate_unit_belongs_to_tenant(pool, unit_id, tenant_id).await?;

    // Buscar mesa e validar
    let table = table_repository::find_by_id_and_tenant(pool, table_id, tenant_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Mesa não encontrada".to_string()))?;

    // Verificar se mesa pertence à unit
    if table.unit_id != unit_id {
        return Err(AppError::NotFound(
            "Mesa não encontrada nesta unidade".to_string(),
        ));
    }

    // Verificar se mesa está disponível
    if !table.is_active {
        return Err(AppError::Conflict("Mesa está inativa".to_string()));
    }

    // Verificar se já tem sessão ativa
    if table_session_repository::table_has_active_session(pool, table_id).await? {
        return Err(AppError::Conflict("Mesa já tem sessão ativa".to_string()));
    }

    // Gerar token
    let session_token = generate_session_token();

    // Criar sessão
    let session = table_session_repository::create(
        pool,
        tenant_id,
        unit_id,
        table_id,
        &session_token,
        request.guests_count,
        request.notes.as_deref(),
    )
    .await?;

    // Atualizar status da mesa para occupied
    table_repository::update_status(pool, table_id, tenant_id, "occupied").await?;

    // Montar response
    let session_response = SessionResponse::from_session(session, vec![]);

    let table_info = TableInfo {
        id: table.id,
        number: table.number,
        status: "occupied".to_string(),
    };

    Ok(CreateSessionResponse {
        message: "Session created successfully".to_string(),
        session: session_response,
        table: table_info,
    })
}

/// Busca sessão ativa de uma mesa
pub async fn get_active_session(
    pool: &PgPool,
    tenant_id: Uuid,
    unit_id: Uuid,
    table_id: Uuid,
) -> AppResult<ActiveSessionResponse> {
    // CRITICAL: Validar se unit pertence ao tenant
    validate_unit_belongs_to_tenant(pool, unit_id, tenant_id).await?;

    // Buscar mesa para validar
    let table = table_repository::find_by_id_and_tenant(pool, table_id, tenant_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Mesa não encontrada".to_string()))?;

    if table.unit_id != unit_id {
        return Err(AppError::NotFound(
            "Mesa não encontrada nesta unidade".to_string(),
        ));
    }

    // Buscar sessão ativa
    let session =
        table_session_repository::find_active_by_table_and_tenant(pool, table_id, tenant_id)
            .await?
            .ok_or_else(|| AppError::NotFound("No active session for this table".to_string()))?;

    // Por enquanto, tabs vazio (será implementado depois)
    let tabs: Vec<TabInfo> = vec![];

    let session_response = SessionResponse::from_session(session, tabs);

    Ok(ActiveSessionResponse {
        session: session_response,
    })
}

/// Busca sessão por ID com detalhes
pub async fn get_session_by_id(
    pool: &PgPool,
    tenant_id: Uuid,
    session_id: Uuid,
) -> AppResult<SessionDetailResponse> {
    // Buscar sessão
    let session = table_session_repository::find_by_id_and_tenant(pool, session_id, tenant_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Sessão não encontrada".to_string()))?;

    // Buscar mesa
    let table = table_repository::find_by_id(pool, session.table_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Mesa não encontrada".to_string()))?;

    // Por enquanto, tabs vazio (será implementado depois)
    let tabs: Vec<TabDetailInfo> = vec![];

    let summary = SessionSummary {
        total_tabs: 0,
        open_tabs: 0,
        paid_tabs: 0,
        subtotal: Decimal::ZERO,
        total_with_fees: Decimal::ZERO,
    };

    Ok(SessionDetailResponse {
        session: SessionDetailInfo::from(session),
        table: TableInfoWithArea {
            id: table.id,
            number: table.number,
            area: table.location,
        },
        tabs,
        summary,
    })
}

/// Atualiza status da sessão
pub async fn update_session_status(
    pool: &PgPool,
    tenant_id: Uuid,
    session_id: Uuid,
    request: UpdateSessionStatusRequest,
) -> AppResult<UpdateSessionStatusResponse> {
    // Buscar sessão atual
    let session = table_session_repository::find_by_id_and_tenant(pool, session_id, tenant_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Sessão não encontrada".to_string()))?;

    // Validar novo status
    let new_status = SessionStatus::from_str(&request.status).ok_or_else(|| {
        AppError::Validation(format!(
            "Status inválido. Valores permitidos: active, awaiting_payment, closed"
        ))
    })?;

    let current_status = session
        .get_status()
        .ok_or_else(|| AppError::Internal("Status da sessão inválido".to_string()))?;

    // Validar transição
    if !current_status.can_transition_to(&new_status) {
        return Err(AppError::Conflict(format!(
            "Transição de status inválida: {} -> {}",
            current_status.as_str(),
            new_status.as_str()
        )));
    }

    // Se fechando, verificar se tem tabs abertas
    if new_status == SessionStatus::Closed {
        let open_tabs = TabRepository::find_open_by_session(pool, session_id).await?;

        if !open_tabs.is_empty() {
            return Err(AppError::Conflict(
                "Não pode fechar sessão com comandas abertas. Feche todas as comandas primeiro.".to_string()
            ));
        }

        // Liberar mesa
        table_repository::update_status(pool, session.table_id, tenant_id, "available").await?;
    }

    // Atualizar status
    let updated =
        table_session_repository::update_status(pool, session_id, tenant_id, new_status.as_str())
            .await?;

    Ok(UpdateSessionStatusResponse {
        message: "Session status updated".to_string(),
        session: SessionStatusInfo {
            id: updated.id,
            status: updated.status,
        },
    })
}

/// Transfere sessão para outra mesa
pub async fn transfer_session(
    pool: &PgPool,
    tenant_id: Uuid,
    session_id: Uuid,
    user_id: Uuid,
    request: TransferSessionRequest,
) -> AppResult<TransferSessionResponse> {
    // Buscar sessão
    let session = table_session_repository::find_by_id_and_tenant(pool, session_id, tenant_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Sessão não encontrada".to_string()))?;

    // Validar que sessão está ativa
    if session.status == "closed" {
        return Err(AppError::Conflict(
            "Não pode transferir sessão fechada".to_string(),
        ));
    }

    // Validar que não é a mesma mesa
    if session.table_id == request.new_table_id {
        return Err(AppError::Validation(
            "Nova mesa é a mesma da atual".to_string(),
        ));
    }

    // Buscar mesa antiga
    let old_table = table_repository::find_by_id(pool, session.table_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Mesa atual não encontrada".to_string()))?;

    // Buscar nova mesa
    let new_table = table_repository::find_by_id_and_tenant(pool, request.new_table_id, tenant_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Nova mesa não encontrada".to_string()))?;

    // Validar que nova mesa está disponível
    if !new_table.is_active {
        return Err(AppError::Conflict("Nova mesa está inativa".to_string()));
    }

    if table_session_repository::table_has_active_session(pool, request.new_table_id).await? {
        return Err(AppError::Conflict(
            "Nova mesa já tem sessão ativa".to_string(),
        ));
    }

    // Validar que nova mesa está na mesma unit
    if new_table.unit_id != session.unit_id {
        return Err(AppError::Validation(
            "Nova mesa deve estar na mesma unidade".to_string(),
        ));
    }

    // Criar registro de transferência
    let transfer = table_session_repository::create_transfer(
        pool,
        session_id,
        session.table_id,
        request.new_table_id,
        user_id,
        request.reason.as_deref(),
    )
    .await?;

    // Atualizar sessão
    let updated_session = table_session_repository::transfer_to_table(
        pool,
        session_id,
        tenant_id,
        request.new_table_id,
    )
    .await?;

    // Atualizar status das mesas
    table_repository::update_status(pool, session.table_id, tenant_id, "available").await?;
    table_repository::update_status(pool, request.new_table_id, tenant_id, "occupied").await?;

    Ok(TransferSessionResponse {
        message: "Session transferred successfully".to_string(),
        session: TransferredSessionInfo {
            id: updated_session.id,
            table_id: updated_session.table_id,
            original_table_id: updated_session.original_table_id,
        },
        old_table: TableInfo {
            id: old_table.id,
            number: old_table.number,
            status: "available".to_string(),
        },
        new_table: TableInfo {
            id: new_table.id,
            number: new_table.number,
            status: "occupied".to_string(),
        },
        transfer_record: TransferRecordInfo {
            id: transfer.id,
            from_table_id: transfer.from_table_id,
            to_table_id: transfer.to_table_id,
            transferred_at: transfer.transferred_at,
            transferred_by: transfer.transferred_by,
            reason: transfer.reason,
        },
    })
}

/// Lista sessões de uma unidade
pub async fn list_sessions(
    pool: &PgPool,
    tenant_id: Uuid,
    unit_id: Uuid,
    filters: SessionFilters,
) -> AppResult<SessionsListResponse> {
    // CRITICAL: Validar se unit pertence ao tenant
    validate_unit_belongs_to_tenant(pool, unit_id, tenant_id).await?;

    // Buscar sessões
    let sessions =
        table_session_repository::find_by_unit(pool, tenant_id, unit_id, &filters).await?;
    let total = table_session_repository::count_by_unit(pool, tenant_id, unit_id, &filters).await?;

    // Buscar mesas para cada sessão
    let mut items: Vec<SessionListItem> = vec![];

    for session in sessions {
        let table = table_repository::find_by_id(pool, session.table_id).await?;
        let stats = table_session_repository::get_session_tab_stats(pool, session.id).await?;

        items.push(SessionListItem {
            id: session.id,
            table: TableInfo {
                id: session.table_id,
                number: table.map(|t| t.number).unwrap_or_else(|| "?".to_string()),
                status: session.status.clone(),
            },
            status: session.status,
            guests_count: session.guests_count,
            started_at: session.started_at,
            tabs_count: stats.tabs_count as i32,
            total: stats.total,
        });
    }

    Ok(SessionsListResponse {
        sessions: items,
        pagination: PaginationInfo {
            total,
            limit: filters.limit,
            offset: filters.offset,
        },
    })
}

/// Lista histórico de transferências de uma sessão
pub async fn get_transfer_history(
    pool: &PgPool,
    tenant_id: Uuid,
    session_id: Uuid,
) -> AppResult<TransferHistoryResponse> {
    // Validar que sessão existe e pertence ao tenant
    let session = table_session_repository::find_by_id_and_tenant(pool, session_id, tenant_id)
        .await?
        .ok_or_else(|| AppError::NotFound("Sessão não encontrada".to_string()))?;

    // Buscar transferências
    let transfers = table_session_repository::find_transfers_by_session(pool, session_id).await?;

    // Montar response com detalhes das mesas e usuários
    let mut items: Vec<TransferHistoryItem> = vec![];

    for transfer in transfers {
        let from_table = table_repository::find_by_id(pool, transfer.from_table_id).await?;
        let to_table = table_repository::find_by_id(pool, transfer.to_table_id).await?;

        // Buscar nome do usuário
        let user_name = user_repository::find_by_id(pool, transfer.transferred_by)
            .await
            .ok()
            .flatten()
            .map(|u| u.name)
            .unwrap_or_else(|| "Staff".to_string());

        items.push(TransferHistoryItem {
            id: transfer.id,
            from_table: TableInfo {
                id: transfer.from_table_id,
                number: from_table
                    .map(|t| t.number)
                    .unwrap_or_else(|| "?".to_string()),
                status: "available".to_string(),
            },
            to_table: TableInfo {
                id: transfer.to_table_id,
                number: to_table
                    .map(|t| t.number)
                    .unwrap_or_else(|| "?".to_string()),
                status: "occupied".to_string(),
            },
            transferred_at: transfer.transferred_at,
            transferred_by: UserInfo {
                id: transfer.transferred_by,
                name: user_name,
            },
            reason: transfer.reason,
        });
    }

    Ok(TransferHistoryResponse {
        session_id: session.id,
        transfers: items,
    })
}
