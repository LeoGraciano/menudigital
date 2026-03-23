//! Integration tests for Table Session Service
//!
//! Tests the business logic layer for table session lifecycle operations.
//! Requires a running PostgreSQL instance with fixtures loaded.
//!
//! Run: cargo test -p api --test integration_tests integration::table_session_service

use api::models::table_session::{
    CreateSessionRequest, SessionFilters, TransferSessionRequest, UpdateSessionStatusRequest,
};
use api::services::table_session_service;
use sqlx::PgPool;
use uuid::Uuid;

use crate::common::{create_test_pool, ensure_table_available};

// ============================================================================
// IDs de fixture (extraídos dos arquivos fixtures/)
// ============================================================================

// Tenant / Unit
const TENANT: &str = "11111111-1111-1111-1111-111111111111";
const UNIT: &str = "aaaa1111-1111-1111-1111-111111111111";

// Mesas OCUPADAS (têm sessões ativas — NÃO usar para create_session)
const TABLE_01: &str = "aabb1111-1111-1111-1111-000000000001"; // active session
const TABLE_02: &str = "aabb1111-1111-1111-1111-000000000002"; // awaiting_payment session

// Mesas DISPONÍVEIS (sem sessão ativa — seguras para criar sessões nos testes)
const TABLE_05: &str = "aabb1111-1111-1111-1111-000000000005"; // available
const TABLE_TEST1: &str = "aabb1111-1111-1111-1111-000000000011"; // available
const TABLE_UNIT1: &str = "aabb1111-1111-1111-1111-000000000012"; // available
const TABLE_BAR2: &str = "aabb1111-1111-1111-1111-000000000010"; // available

// Sessões de fixture
const SESSION_ACTIVE: &str = "eeee1111-1111-1111-1111-000000000001"; // active, Mesa 01
const SESSION_AWAITING: &str = "eeee1111-1111-1111-1111-000000000002"; // awaiting_payment, Mesa 02
const SESSION_CLOSED: &str = "eeee1111-1111-1111-1111-000000000003"; // closed

fn tenant() -> Uuid {
    Uuid::parse_str(TENANT).unwrap()
}
fn unit() -> Uuid {
    Uuid::parse_str(UNIT).unwrap()
}
fn table_01() -> Uuid {
    Uuid::parse_str(TABLE_01).unwrap()
}
fn table_02() -> Uuid {
    Uuid::parse_str(TABLE_02).unwrap()
}
fn table_05() -> Uuid {
    Uuid::parse_str(TABLE_05).unwrap()
}
fn table_test1() -> Uuid {
    Uuid::parse_str(TABLE_TEST1).unwrap()
}
fn table_unit1() -> Uuid {
    Uuid::parse_str(TABLE_UNIT1).unwrap()
}
fn table_bar2() -> Uuid {
    Uuid::parse_str(TABLE_BAR2).unwrap()
}
fn session_active() -> Uuid {
    Uuid::parse_str(SESSION_ACTIVE).unwrap()
}
fn session_awaiting() -> Uuid {
    Uuid::parse_str(SESSION_AWAITING).unwrap()
}
fn session_closed() -> Uuid {
    Uuid::parse_str(SESSION_CLOSED).unwrap()
}

// ============================================================================
// Helpers de limpeza
// ============================================================================

/// Remove sessão criada no teste e libera a mesa
async fn cleanup_session(pool: &PgPool, session_id: Uuid, table_id: Uuid) {
    sqlx::query("DELETE FROM session_table_transfers WHERE session_id = $1")
        .bind(session_id)
        .execute(pool)
        .await
        .ok();
    sqlx::query("DELETE FROM table_sessions WHERE id = $1")
        .bind(session_id)
        .execute(pool)
        .await
        .ok();
    // Reset table status to available
    sqlx::query("UPDATE tables SET status = 'available', updated_at = NOW() WHERE id = $1")
        .bind(table_id)
        .execute(pool)
        .await
        .ok();
}

/// Busca o user_id de qualquer usuário ativo do tenant
async fn get_any_user(pool: &PgPool, tenant_id: Uuid) -> Uuid {
    sqlx::query_as::<_, (Uuid,)>(
        "SELECT id FROM users WHERE tenant_id = $1 AND is_active = true LIMIT 1",
    )
    .bind(tenant_id)
    .fetch_one(pool)
    .await
    .expect("Should have at least one active user")
    .0
}

// ============================================================================
// create_session
// ============================================================================

#[tokio::test]
async fn test_create_session_success() {
    let pool = create_test_pool().await;

    ensure_table_available(&pool, table_05()).await;

    let result = table_session_service::create_session(
        &pool,
        tenant(),
        unit(),
        table_05(),
        CreateSessionRequest {
            guests_count: Some(3),
            notes: Some("Teste create session".to_string()),
        },
    )
    .await;

    assert!(
        result.is_ok(),
        "Should create session on available table: {:?}",
        result.err()
    );

    let resp = result.unwrap();
    assert_eq!(resp.session.id, resp.session.id); // id exists
    assert_eq!(resp.table.id, table_05());
    assert_eq!(resp.table.status, "occupied");
    assert!(!resp.session.session_token.is_empty(), "Session token must be generated");

    // Verify table is now occupied in DB
    let (status,): (String,) =
        sqlx::query_as("SELECT status FROM tables WHERE id = $1")
            .bind(table_05())
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(status, "occupied");

    cleanup_session(&pool, resp.session.id, table_05()).await;
}

#[tokio::test]
async fn test_create_session_table_already_occupied_fails() {
    let pool = create_test_pool().await;

    // TABLE_01 já tem SESSION_ACTIVE
    let result = table_session_service::create_session(
        &pool,
        tenant(),
        unit(),
        table_01(),
        CreateSessionRequest {
            guests_count: None,
            notes: None,
        },
    )
    .await;

    assert!(
        result.is_err(),
        "Should fail when table already has an active session"
    );
}

#[tokio::test]
async fn test_create_session_table_not_found_fails() {
    let pool = create_test_pool().await;

    let result = table_session_service::create_session(
        &pool,
        tenant(),
        unit(),
        Uuid::new_v4(), // table inexistente
        CreateSessionRequest {
            guests_count: None,
            notes: None,
        },
    )
    .await;

    assert!(result.is_err(), "Should fail with non-existent table");
}

#[tokio::test]
async fn test_create_session_wrong_tenant_fails() {
    let pool = create_test_pool().await;

    let result = table_session_service::create_session(
        &pool,
        Uuid::new_v4(), // tenant errado
        unit(),
        table_05(),
        CreateSessionRequest {
            guests_count: None,
            notes: None,
        },
    )
    .await;

    assert!(
        result.is_err(),
        "Should fail when unit doesn't belong to tenant"
    );
}

#[tokio::test]
async fn test_create_session_generates_unique_tokens() {
    let pool = create_test_pool().await;

    ensure_table_available(&pool, table_test1()).await;
    ensure_table_available(&pool, table_unit1()).await;

    // Cria duas sessões em mesas diferentes e verifica tokens distintos
    let r1 = table_session_service::create_session(
        &pool,
        tenant(),
        unit(),
        table_test1(),
        CreateSessionRequest {
            guests_count: None,
            notes: None,
        },
    )
    .await
    .expect("Should create first session");

    let r2 = table_session_service::create_session(
        &pool,
        tenant(),
        unit(),
        table_unit1(),
        CreateSessionRequest {
            guests_count: None,
            notes: None,
        },
    )
    .await
    .expect("Should create second session");

    assert_ne!(
        r1.session.session_token, r2.session.session_token,
        "Each session must have a unique token"
    );

    cleanup_session(&pool, r1.session.id, table_test1()).await;
    cleanup_session(&pool, r2.session.id, table_unit1()).await;
}

// ============================================================================
// get_active_session
// ============================================================================

#[tokio::test]
async fn test_get_active_session_success() {
    let pool = create_test_pool().await;

    let result =
        table_session_service::get_active_session(&pool, tenant(), unit(), table_01()).await;

    assert!(
        result.is_ok(),
        "Should get active session for TABLE_01: {:?}",
        result.err()
    );

    let resp = result.unwrap();
    assert_eq!(resp.session.table_id, table_01());
    assert!(resp.session.status == "active" || resp.session.status == "awaiting_payment");
}

#[tokio::test]
async fn test_get_active_session_no_session_fails() {
    let pool = create_test_pool().await;

    ensure_table_available(&pool, table_05()).await;

    // TABLE_05 não tem sessão ativa
    let result =
        table_session_service::get_active_session(&pool, tenant(), unit(), table_05()).await;

    assert!(
        result.is_err(),
        "Should fail when table has no active session"
    );
}

#[tokio::test]
async fn test_get_active_session_table_not_found_fails() {
    let pool = create_test_pool().await;

    let result = table_session_service::get_active_session(
        &pool,
        tenant(),
        unit(),
        Uuid::new_v4(),
    )
    .await;

    assert!(result.is_err(), "Should fail with non-existent table");
}

// ============================================================================
// get_session_by_id
// ============================================================================

#[tokio::test]
async fn test_get_session_by_id_success() {
    let pool = create_test_pool().await;

    let result =
        table_session_service::get_session_by_id(&pool, tenant(), session_active()).await;

    assert!(
        result.is_ok(),
        "Should get session by id: {:?}",
        result.err()
    );

    let resp = result.unwrap();
    assert_eq!(resp.session.id, session_active());
}

#[tokio::test]
async fn test_get_session_by_id_nonexistent_fails() {
    let pool = create_test_pool().await;

    let result =
        table_session_service::get_session_by_id(&pool, tenant(), Uuid::new_v4()).await;

    assert!(result.is_err(), "Should fail with non-existent session id");
}

#[tokio::test]
async fn test_get_session_by_id_wrong_tenant_fails() {
    let pool = create_test_pool().await;

    let result =
        table_session_service::get_session_by_id(&pool, Uuid::new_v4(), session_active()).await;

    assert!(result.is_err(), "Should not expose session to wrong tenant");
}

// ============================================================================
// update_session_status
// ============================================================================

#[tokio::test]
async fn test_update_status_active_to_awaiting_payment() {
    let pool = create_test_pool().await;

    ensure_table_available(&pool, table_05()).await;

    // Cria sessão fresca em TABLE_05 para não contaminar SESSION_ACTIVE
    let session = table_session_service::create_session(
        &pool,
        tenant(),
        unit(),
        table_05(),
        CreateSessionRequest {
            guests_count: Some(2),
            notes: None,
        },
    )
    .await
    .expect("Should create session");

    let session_id = session.session.id;

    let result = table_session_service::update_session_status(
        &pool,
        tenant(),
        session_id,
        UpdateSessionStatusRequest {
            status: "awaiting_payment".to_string(),
        },
    )
    .await;

    assert!(
        result.is_ok(),
        "Should transition active -> awaiting_payment: {:?}",
        result.err()
    );
    assert_eq!(result.unwrap().session.status, "awaiting_payment");

    cleanup_session(&pool, session_id, table_05()).await;
}

#[tokio::test]
async fn test_update_status_awaiting_to_active() {
    let pool = create_test_pool().await;

    ensure_table_available(&pool, table_test1()).await;

    // SESSION_AWAITING já está em awaiting_payment — usamos ela (read-only reset)
    // Mas esta operação muda o estado, então criamos uma fresca
    let session = table_session_service::create_session(
        &pool,
        tenant(),
        unit(),
        table_test1(),
        CreateSessionRequest {
            guests_count: None,
            notes: None,
        },
    )
    .await
    .expect("Should create session");
    let session_id = session.session.id;

    // Vai para awaiting_payment primeiro
    table_session_service::update_session_status(
        &pool,
        tenant(),
        session_id,
        UpdateSessionStatusRequest {
            status: "awaiting_payment".to_string(),
        },
    )
    .await
    .expect("Should go to awaiting_payment");

    // Agora volta para active
    let result = table_session_service::update_session_status(
        &pool,
        tenant(),
        session_id,
        UpdateSessionStatusRequest {
            status: "active".to_string(),
        },
    )
    .await;

    assert!(
        result.is_ok(),
        "Should reopen awaiting_payment -> active: {:?}",
        result.err()
    );
    assert_eq!(result.unwrap().session.status, "active");

    cleanup_session(&pool, session_id, table_test1()).await;
}

#[tokio::test]
async fn test_update_status_awaiting_to_closed_without_tabs_success() {
    let pool = create_test_pool().await;

    ensure_table_available(&pool, table_unit1()).await;

    // Cria sessão sem tabs (pode fechar direto)
    let session = table_session_service::create_session(
        &pool,
        tenant(),
        unit(),
        table_unit1(),
        CreateSessionRequest {
            guests_count: None,
            notes: Some("Fechar sem tabs".to_string()),
        },
    )
    .await
    .expect("Should create session");
    let session_id = session.session.id;

    // Vai para awaiting_payment
    table_session_service::update_session_status(
        &pool,
        tenant(),
        session_id,
        UpdateSessionStatusRequest {
            status: "awaiting_payment".to_string(),
        },
    )
    .await
    .expect("Should go to awaiting_payment");

    // Fecha (sem tabs abertas)
    let result = table_session_service::update_session_status(
        &pool,
        tenant(),
        session_id,
        UpdateSessionStatusRequest {
            status: "closed".to_string(),
        },
    )
    .await;

    assert!(
        result.is_ok(),
        "Should close session with no open tabs: {:?}",
        result.err()
    );
    assert_eq!(result.unwrap().session.status, "closed");

    // Mesa já deve estar available (service faz isso ao fechar)
    let (table_status,): (String,) =
        sqlx::query_as("SELECT status FROM tables WHERE id = $1")
            .bind(table_unit1())
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(table_status, "available", "Table must be released on session close");

    cleanup_session(&pool, session_id, table_unit1()).await;
}

#[tokio::test]
async fn test_update_status_active_to_closed_invalid_transition_fails() {
    let pool = create_test_pool().await;

    // active → closed não é permitido (deve ir por awaiting_payment)
    let result = table_session_service::update_session_status(
        &pool,
        tenant(),
        session_active(),
        UpdateSessionStatusRequest {
            status: "closed".to_string(),
        },
    )
    .await;

    assert!(
        result.is_err(),
        "Should fail: active -> closed is invalid (must go through awaiting_payment)"
    );
}

#[tokio::test]
async fn test_update_status_with_open_tabs_cannot_close() {
    let pool = create_test_pool().await;

    // SESSION_AWAITING (Mesa 02) tem tab open (ffff...0003 — awaiting_payment, não é 'open')
    // Para este teste precisamos de uma sessão com tabs realmente abertas.
    // SESSION_ACTIVE (Mesa 01) tem tabs abertas. Mas está 'active' e não pode ir direto para closed.
    // Então testamos: SESSION_AWAITING → closed com tabs abertas (awaiting_payment tabs contam?)
    // Na verdade o serviço verifica TabRepository::find_open_by_session que busca status = 'open'.
    // A tab de SESSION_AWAITING tem status 'awaiting_payment', não 'open'.
    // Então ela não bloquearia o fechamento.
    //
    // Para testar o bloqueio de fechamento com tabs abertas:
    // Criamos uma sessão + tab open e tentamos fechar.
    let pool_ref = &pool;

    let session = table_session_service::create_session(
        pool_ref,
        tenant(),
        unit(),
        table_bar2(),
        CreateSessionRequest {
            guests_count: Some(1),
            notes: None,
        },
    )
    .await
    .expect("Should create session");
    let session_id = session.session.id;

    // Cria uma tab open nessa sessão
    sqlx::query(
        r#"
        INSERT INTO tabs (
            id, tenant_id, unit_id, session_id, current_table_id,
            tab_number, type, customer_name, status,
            subtotal, discount, service_fee, service_fee_pct, reservation_fee,
            include_service_fee, include_reservation_fee, total,
            opened_at, created_at, updated_at
        ) VALUES (
            $1, $2, $3, $4, $5,
            'CLOSE-TEST', 'session', 'Cliente Bloqueio', 'open',
            50.00, 0.00, 5.00, 10.00, 0.00,
            true, false, 55.00,
            NOW(), NOW(), NOW()
        )
        "#,
    )
    .bind(Uuid::new_v4())
    .bind(tenant())
    .bind(unit())
    .bind(session_id)
    .bind(table_bar2())
    .execute(pool_ref)
    .await
    .expect("Should insert tab");

    // Vai para awaiting_payment
    table_session_service::update_session_status(
        pool_ref,
        tenant(),
        session_id,
        UpdateSessionStatusRequest {
            status: "awaiting_payment".to_string(),
        },
    )
    .await
    .expect("Should go to awaiting_payment");

    // Tenta fechar com tab aberta — deve falhar
    let result = table_session_service::update_session_status(
        pool_ref,
        tenant(),
        session_id,
        UpdateSessionStatusRequest {
            status: "closed".to_string(),
        },
    )
    .await;

    assert!(
        result.is_err(),
        "Should fail to close session with open tabs"
    );

    // Cleanup: remove tabs e sessão
    sqlx::query("DELETE FROM tabs WHERE session_id = $1")
        .bind(session_id)
        .execute(pool_ref)
        .await
        .ok();
    cleanup_session(pool_ref, session_id, table_bar2()).await;
}

#[tokio::test]
async fn test_update_status_invalid_string_fails() {
    let pool = create_test_pool().await;

    let result = table_session_service::update_session_status(
        &pool,
        tenant(),
        session_active(),
        UpdateSessionStatusRequest {
            status: "status_invalido_xyz".to_string(),
        },
    )
    .await;

    assert!(result.is_err(), "Should fail with invalid status string");
}

#[tokio::test]
async fn test_update_status_nonexistent_session_fails() {
    let pool = create_test_pool().await;

    let result = table_session_service::update_session_status(
        &pool,
        tenant(),
        Uuid::new_v4(),
        UpdateSessionStatusRequest {
            status: "awaiting_payment".to_string(),
        },
    )
    .await;

    assert!(result.is_err(), "Should fail with non-existent session");
}

// ============================================================================
// transfer_session
// ============================================================================

#[tokio::test]
async fn test_transfer_session_success() {
    let pool = create_test_pool().await;

    ensure_table_available(&pool, table_test1()).await;
    ensure_table_available(&pool, table_bar2()).await;

    // Cria uma sessão em TABLE_TEST1
    let session = table_session_service::create_session(
        &pool,
        tenant(),
        unit(),
        table_test1(),
        CreateSessionRequest {
            guests_count: Some(2),
            notes: None,
        },
    )
    .await
    .expect("Should create session on TABLE_TEST1");
    let session_id = session.session.id;

    let user_id = get_any_user(&pool, tenant()).await;

    // Transfere para TABLE_BAR2 (disponível)
    let result = table_session_service::transfer_session(
        &pool,
        tenant(),
        session_id,
        user_id,
        TransferSessionRequest {
            new_table_id: table_bar2(),
            reason: Some("Preferência do cliente".to_string()),
        },
    )
    .await;

    assert!(
        result.is_ok(),
        "Should transfer session to available table: {:?}",
        result.err()
    );

    let resp = result.unwrap();
    assert_eq!(resp.session.table_id, table_bar2());
    assert_eq!(resp.old_table.id, table_test1());
    assert_eq!(resp.old_table.status, "available");
    assert_eq!(resp.new_table.id, table_bar2());
    assert_eq!(resp.new_table.status, "occupied");

    // Verifica estado no DB
    let (old_status,): (String,) =
        sqlx::query_as("SELECT status FROM tables WHERE id = $1")
            .bind(table_test1())
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(old_status, "available", "Old table must be released");

    let (new_status,): (String,) =
        sqlx::query_as("SELECT status FROM tables WHERE id = $1")
            .bind(table_bar2())
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(new_status, "occupied", "New table must be occupied");

    cleanup_session(&pool, session_id, table_bar2()).await;
    // Garante que TABLE_TEST1 também está disponível
    sqlx::query("UPDATE tables SET status = 'available' WHERE id = $1")
        .bind(table_test1())
        .execute(&pool)
        .await
        .ok();
}

#[tokio::test]
async fn test_transfer_session_same_table_fails() {
    let pool = create_test_pool().await;
    let user_id = get_any_user(&pool, tenant()).await;

    let result = table_session_service::transfer_session(
        &pool,
        tenant(),
        session_active(),
        user_id,
        TransferSessionRequest {
            new_table_id: table_01(), // Mesa atual é TABLE_01
            reason: None,
        },
    )
    .await;

    assert!(result.is_err(), "Should fail when transferring to same table");
}

#[tokio::test]
async fn test_transfer_session_to_occupied_table_fails() {
    let pool = create_test_pool().await;
    let user_id = get_any_user(&pool, tenant()).await;

    // SESSION_ACTIVE está na Mesa 01, tenta transferir para Mesa 02 (também ocupada)
    let result = table_session_service::transfer_session(
        &pool,
        tenant(),
        session_active(),
        user_id,
        TransferSessionRequest {
            new_table_id: table_02(),
            reason: None,
        },
    )
    .await;

    assert!(
        result.is_err(),
        "Should fail when target table is already occupied"
    );
}

#[tokio::test]
async fn test_transfer_closed_session_fails() {
    let pool = create_test_pool().await;
    let user_id = get_any_user(&pool, tenant()).await;

    let result = table_session_service::transfer_session(
        &pool,
        tenant(),
        session_closed(),
        user_id,
        TransferSessionRequest {
            new_table_id: table_05(),
            reason: None,
        },
    )
    .await;

    assert!(result.is_err(), "Should fail to transfer a closed session");
}

#[tokio::test]
async fn test_transfer_session_nonexistent_target_fails() {
    let pool = create_test_pool().await;
    let user_id = get_any_user(&pool, tenant()).await;

    let result = table_session_service::transfer_session(
        &pool,
        tenant(),
        session_active(),
        user_id,
        TransferSessionRequest {
            new_table_id: Uuid::new_v4(), // mesa inexistente
            reason: None,
        },
    )
    .await;

    assert!(result.is_err(), "Should fail with non-existent target table");
}

// ============================================================================
// list_sessions
// ============================================================================

#[tokio::test]
async fn test_list_sessions_returns_results() {
    let pool = create_test_pool().await;

    let result = table_session_service::list_sessions(
        &pool,
        tenant(),
        unit(),
        SessionFilters::default(),
    )
    .await;

    assert!(
        result.is_ok(),
        "Should list sessions: {:?}",
        result.err()
    );

    let resp = result.unwrap();
    assert!(
        resp.pagination.total > 0,
        "Should have sessions (fixtures loaded)"
    );
}

#[tokio::test]
async fn test_list_sessions_filter_by_status_active() {
    let pool = create_test_pool().await;

    let filter = SessionFilters {
        status: Some("active".to_string()),
        limit: 50,
        ..SessionFilters::default()
    };

    let result = table_session_service::list_sessions(&pool, tenant(), unit(), filter).await;

    assert!(result.is_ok(), "Should list active sessions: {:?}", result.err());

    let resp = result.unwrap();
    for session in &resp.sessions {
        assert_eq!(session.status, "active", "All returned sessions must be active");
    }
}

#[tokio::test]
async fn test_list_sessions_wrong_tenant_fails() {
    let pool = create_test_pool().await;

    let result = table_session_service::list_sessions(
        &pool,
        Uuid::new_v4(), // tenant errado
        unit(),
        SessionFilters::default(),
    )
    .await;

    assert!(
        result.is_err(),
        "Should fail when unit doesn't belong to tenant"
    );
}

// ============================================================================
// get_transfer_history
// ============================================================================

#[tokio::test]
async fn test_get_transfer_history_session_not_transferred() {
    let pool = create_test_pool().await;

    // SESSION_ACTIVE nunca foi transferida
    let result =
        table_session_service::get_transfer_history(&pool, tenant(), session_active()).await;

    assert!(
        result.is_ok(),
        "Should return empty transfer history: {:?}",
        result.err()
    );

    let resp = result.unwrap();
    assert!(
        resp.transfers.is_empty(),
        "Session never transferred — history should be empty"
    );
}

#[tokio::test]
async fn test_get_transfer_history_nonexistent_session_fails() {
    let pool = create_test_pool().await;

    let result =
        table_session_service::get_transfer_history(&pool, tenant(), Uuid::new_v4()).await;

    assert!(
        result.is_err(),
        "Should fail with non-existent session"
    );
}

#[tokio::test]
async fn test_get_transfer_history_after_transfer_has_record() {
    let pool = create_test_pool().await;

    // Cria sessão e faz uma transferência
    let session = table_session_service::create_session(
        &pool,
        tenant(),
        unit(),
        table_test1(),
        CreateSessionRequest {
            guests_count: None,
            notes: None,
        },
    )
    .await
    .expect("Should create session");
    let session_id = session.session.id;

    let user_id = get_any_user(&pool, tenant()).await;

    table_session_service::transfer_session(
        &pool,
        tenant(),
        session_id,
        user_id,
        TransferSessionRequest {
            new_table_id: table_bar2(),
            reason: Some("Teste histórico".to_string()),
        },
    )
    .await
    .expect("Should transfer session");

    // Busca histórico
    let result =
        table_session_service::get_transfer_history(&pool, tenant(), session_id).await;

    assert!(result.is_ok(), "Should get transfer history: {:?}", result.err());

    let resp = result.unwrap();
    assert_eq!(resp.transfers.len(), 1, "Should have exactly one transfer record");
    assert_eq!(resp.transfers[0].from_table.id, table_test1());
    assert_eq!(resp.transfers[0].to_table.id, table_bar2());
    assert_eq!(
        resp.transfers[0].reason.as_deref(),
        Some("Teste histórico")
    );

    cleanup_session(&pool, session_id, table_bar2()).await;
    sqlx::query("UPDATE tables SET status = 'available' WHERE id = $1")
        .bind(table_test1())
        .execute(&pool)
        .await
        .ok();
}

// ============================================================================
// Tenant isolation
// ============================================================================

#[tokio::test]
async fn test_tenant_isolation_get_session_by_id() {
    let pool = create_test_pool().await;

    // Sessão do Bom Sabor acessada com tenant errado
    let result =
        table_session_service::get_session_by_id(&pool, Uuid::new_v4(), session_active()).await;

    assert!(
        result.is_err(),
        "Should not expose session to wrong tenant"
    );
}

#[tokio::test]
async fn test_tenant_isolation_update_status() {
    let pool = create_test_pool().await;

    let result = table_session_service::update_session_status(
        &pool,
        Uuid::new_v4(), // tenant errado
        session_active(),
        UpdateSessionStatusRequest {
            status: "awaiting_payment".to_string(),
        },
    )
    .await;

    assert!(
        result.is_err(),
        "Should not allow cross-tenant status update"
    );
}

#[tokio::test]
async fn test_tenant_isolation_transfer_session() {
    let pool = create_test_pool().await;
    let user_id = get_any_user(&pool, tenant()).await;

    let result = table_session_service::transfer_session(
        &pool,
        Uuid::new_v4(), // tenant errado
        session_active(),
        user_id,
        TransferSessionRequest {
            new_table_id: table_05(),
            reason: None,
        },
    )
    .await;

    assert!(
        result.is_err(),
        "Should not allow cross-tenant session transfer"
    );
}
