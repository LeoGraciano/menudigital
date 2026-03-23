//! Integration tests for Tab Service
//!
//! Tests the business logic layer for tab (comanda) operations.
//! Requires a running PostgreSQL instance with fixtures loaded.
//!
//! Run: cargo test -p api --test integration_tests integration::tab_service

use api::models::{
    CreateSessionTabRequest, CreateStandaloneTabRequest, MergeTabsRequest, SplitTabRequest,
    TabFilter, UpdateTabFeesRequest, UpdateTabStatusRequest,
};
use api::services::tab_service::TabService;
use rust_decimal::Decimal;
use sqlx::PgPool;
use uuid::Uuid;

use crate::common::create_test_pool;

// ============================================================================
// IDs de fixture (extraídos dos arquivos fixtures/)
// ============================================================================

// Bom Sabor
const TENANT: &str = "11111111-1111-1111-1111-111111111111";
const UNIT: &str = "aaaa1111-1111-1111-1111-111111111111";

// Sessões
const SESSION_ACTIVE: &str = "eeee1111-1111-1111-1111-000000000001"; // Mesa 01, active
const SESSION_AWAITING: &str = "eeee1111-1111-1111-1111-000000000002"; // Mesa 02, awaiting_payment

// Tabs de fixtures
const TAB_OPEN_JOAO: &str = "ffff1111-1111-1111-1111-000000000001"; // open, session, Mesa 01
const TAB_OPEN_MARIA: &str = "ffff1111-1111-1111-1111-000000000002"; // open, session, Mesa 01
const TAB_AWAITING: &str = "ffff1111-1111-1111-1111-000000000003"; // awaiting_payment
const TAB_PAID: &str = "ffff1111-1111-1111-1111-000000000004"; // paid (terminal)

fn tenant() -> Uuid {
    Uuid::parse_str(TENANT).unwrap()
}
fn unit() -> Uuid {
    Uuid::parse_str(UNIT).unwrap()
}
fn tab_open_joao() -> Uuid {
    Uuid::parse_str(TAB_OPEN_JOAO).unwrap()
}
fn tab_open_maria() -> Uuid {
    Uuid::parse_str(TAB_OPEN_MARIA).unwrap()
}
fn tab_awaiting() -> Uuid {
    Uuid::parse_str(TAB_AWAITING).unwrap()
}
fn tab_paid() -> Uuid {
    Uuid::parse_str(TAB_PAID).unwrap()
}
fn session_active() -> Uuid {
    Uuid::parse_str(SESSION_ACTIVE).unwrap()
}

// ============================================================================
// Helpers
// ============================================================================

/// Insere uma tab temporária com estado controlado para testes destrutivos.
/// Retorna o id gerado.
async fn insert_temp_tab(
    pool: &PgPool,
    tenant_id: Uuid,
    unit_id: Uuid,
    session_id: Option<Uuid>,
    table_id: Option<Uuid>,
    status: &str,
    tab_number: &str,
    tab_type: &str,
) -> Uuid {
    let id = Uuid::new_v4();
    sqlx::query(
        r#"
        INSERT INTO tabs (
            id, tenant_id, unit_id, session_id, current_table_id,
            tab_number, type, customer_name, status,
            subtotal, discount, service_fee, service_fee_pct, reservation_fee,
            include_service_fee, include_reservation_fee, total,
            opened_at, created_at, updated_at
        )
        VALUES (
            $1, $2, $3, $4, $5,
            $6, $7, 'Test Cliente', $8,
            100.00, 0.00, 10.00, 10.00, 0.00,
            true, false, 110.00,
            NOW(), NOW(), NOW()
        )
        "#,
    )
    .bind(id)
    .bind(tenant_id)
    .bind(unit_id)
    .bind(session_id)
    .bind(table_id)
    .bind(tab_number)
    .bind(tab_type)
    .bind(status)
    .execute(pool)
    .await
    .expect("Should insert temp tab");
    id
}

async fn delete_tab(pool: &PgPool, id: Uuid) {
    sqlx::query("DELETE FROM tabs WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await
        .ok(); // ignore errors (FK constraints can prevent deletion)
}

// Retorna o table_id da sessão ativa
async fn get_table_for_session(pool: &PgPool, session_id: Uuid) -> Uuid {
    let (table_id,): (Uuid,) =
        sqlx::query_as("SELECT table_id FROM table_sessions WHERE id = $1")
            .bind(session_id)
            .fetch_one(pool)
            .await
            .expect("Session should exist");
    table_id
}

// ============================================================================
// create_in_session
// ============================================================================

#[tokio::test]
async fn test_create_in_session_success() {
    let pool = create_test_pool().await;
    let tenant_id = tenant();

    let result = TabService::create_in_session(
        &pool,
        tenant_id,
        session_active(),
        CreateSessionTabRequest {
            customer_name: "Test Novo Cliente".to_string(),
            customer_phone: Some("11999990000".to_string()),
            customer_document: None,
        },
    )
    .await;

    assert!(
        result.is_ok(),
        "Should create tab in active session: {:?}",
        result.err()
    );

    let tab = result.unwrap();
    assert_eq!(tab.tenant_id, tenant_id);
    assert_eq!(tab.session_id, Some(session_active()));
    assert_eq!(tab.status, "open");
    assert_eq!(tab.tab_type, "session");

    // Cleanup
    delete_tab(&pool, tab.id).await;
}

#[tokio::test]
async fn test_create_in_session_inactive_fails() {
    let pool = create_test_pool().await;

    // SESSION_AWAITING tem status awaiting_payment — deve rejeitar
    let result = TabService::create_in_session(
        &pool,
        tenant(),
        Uuid::parse_str(SESSION_AWAITING).unwrap(),
        CreateSessionTabRequest {
            customer_name: "Falha".to_string(),
            customer_phone: None,
            customer_document: None,
        },
    )
    .await;

    assert!(
        result.is_err(),
        "Should fail when session is not active"
    );
}

#[tokio::test]
async fn test_create_in_session_nonexistent_fails() {
    let pool = create_test_pool().await;

    let result = TabService::create_in_session(
        &pool,
        tenant(),
        Uuid::new_v4(), // sessão inexistente
        CreateSessionTabRequest {
            customer_name: "Falha".to_string(),
            customer_phone: None,
            customer_document: None,
        },
    )
    .await;

    assert!(result.is_err(), "Should fail with non-existent session");
}

// ============================================================================
// create_standalone
// ============================================================================

#[tokio::test]
async fn test_create_standalone_success() {
    let pool = create_test_pool().await;
    let tenant_id = tenant();
    let unit_id = unit();

    let result = TabService::create_standalone(
        &pool,
        tenant_id,
        unit_id,
        CreateStandaloneTabRequest {
            customer_name: "Standalone Test".to_string(),
            customer_document: Some("123.456.789-00".to_string()),
            customer_phone: None,
            current_table_id: None,
            current_area_id: None,
            minimum_consumption: Some(Decimal::from(50)),
        },
    )
    .await;

    assert!(
        result.is_ok(),
        "Should create standalone tab: {:?}",
        result.err()
    );

    let tab = result.unwrap();
    assert_eq!(tab.tenant_id, tenant_id);
    assert_eq!(tab.unit_id, unit_id);
    assert_eq!(tab.status, "open");
    assert_eq!(tab.tab_type, "standalone");
    assert!(tab.session_id.is_none());
    assert_eq!(tab.minimum_consumption, Decimal::from(50));

    delete_tab(&pool, tab.id).await;
}

#[tokio::test]
async fn test_create_standalone_without_minimum_consumption() {
    let pool = create_test_pool().await;

    let result = TabService::create_standalone(
        &pool,
        tenant(),
        unit(),
        CreateStandaloneTabRequest {
            customer_name: "Sem Consumo Mínimo".to_string(),
            customer_document: None,
            customer_phone: None,
            current_table_id: None,
            current_area_id: None,
            minimum_consumption: None,
        },
    )
    .await;

    assert!(result.is_ok(), "Should create tab without minimum consumption: {:?}", result.err());

    let tab = result.unwrap();
    assert_eq!(tab.minimum_consumption, Decimal::ZERO);

    delete_tab(&pool, tab.id).await;
}

// ============================================================================
// get_by_id
// ============================================================================

#[tokio::test]
async fn test_get_by_id_existing_tab() {
    let pool = create_test_pool().await;

    let result = TabService::get_by_id(&pool, tab_open_joao(), tenant()).await;

    assert!(result.is_ok(), "Should get tab: {:?}", result.err());
    let tab = result.unwrap();
    assert!(tab.is_some(), "Tab should exist");
    assert_eq!(tab.unwrap().id, tab_open_joao());
}

#[tokio::test]
async fn test_get_by_id_nonexistent_returns_none() {
    let pool = create_test_pool().await;

    let result = TabService::get_by_id(&pool, Uuid::new_v4(), tenant()).await;

    assert!(result.is_ok());
    assert!(result.unwrap().is_none(), "Non-existent tab should return None");
}

#[tokio::test]
async fn test_get_by_id_wrong_tenant_returns_none() {
    let pool = create_test_pool().await;

    // Tab do Bom Sabor acessada com outro tenant_id
    let result = TabService::get_by_id(&pool, tab_open_joao(), Uuid::new_v4()).await;

    assert!(result.is_ok());
    assert!(
        result.unwrap().is_none(),
        "Should not return tab from another tenant"
    );
}

// ============================================================================
// list_open_by_unit
// ============================================================================

#[tokio::test]
async fn test_list_open_by_unit_returns_only_open() {
    let pool = create_test_pool().await;
    let filter = TabFilter::default();

    let result = TabService::list_open_by_unit(&pool, unit(), tenant(), &filter).await;

    assert!(result.is_ok(), "Should list open tabs: {:?}", result.err());

    let (tabs, total) = result.unwrap();
    assert!(total >= 0, "Total must be non-negative");

    for tab in &tabs {
        assert_eq!(tab.status, "open", "All returned tabs must be open");
    }
}

#[tokio::test]
async fn test_list_by_unit_all_statuses() {
    let pool = create_test_pool().await;
    let filter = TabFilter::default();

    let result = TabService::list_by_unit(&pool, unit(), tenant(), &filter).await;

    assert!(result.is_ok(), "Should list all tabs: {:?}", result.err());

    let (tabs, total) = result.unwrap();
    assert_eq!(tabs.len() as i64, total);

    // Deve incluir tabs de diferentes status
    let statuses: std::collections::HashSet<&str> =
        tabs.iter().map(|t| t.status.as_str()).collect();
    assert!(statuses.len() > 1, "Should have tabs with multiple statuses");
}

// ============================================================================
// list_by_session
// ============================================================================

#[tokio::test]
async fn test_list_by_session_active() {
    let pool = create_test_pool().await;

    let result = TabService::list_by_session(&pool, session_active()).await;

    assert!(result.is_ok(), "Should list tabs by session: {:?}", result.err());

    let tabs = result.unwrap();
    assert!(
        !tabs.is_empty(),
        "Active session should have at least one tab"
    );

    for tab in &tabs {
        assert_eq!(
            tab.session_id,
            Some(session_active()),
            "All tabs should belong to the session"
        );
    }
}

// ============================================================================
// update_status
// ============================================================================

#[tokio::test]
async fn test_update_status_open_to_awaiting_payment() {
    let pool = create_test_pool().await;
    let tenant_id = tenant();
    let unit_id = unit();
    let table_id = get_table_for_session(&pool, session_active()).await;

    // Cria tab fresca para evitar contaminação
    let id = insert_temp_tab(
        &pool,
        tenant_id,
        unit_id,
        Some(session_active()),
        Some(table_id),
        "open",
        &format!("TEST-STATUS-{}", &Uuid::new_v4().to_string()[..8]),
        "session",
    )
    .await;

    let result = TabService::update_status(
        &pool,
        id,
        tenant_id,
        UpdateTabStatusRequest {
            status: "awaiting_payment".to_string(),
        },
    )
    .await;

    assert!(
        result.is_ok(),
        "Should transition open -> awaiting_payment: {:?}",
        result.err()
    );
    assert_eq!(result.unwrap().status, "awaiting_payment");

    delete_tab(&pool, id).await;
}

#[tokio::test]
async fn test_update_status_awaiting_to_open() {
    let pool = create_test_pool().await;
    let tenant_id = tenant();
    let unit_id = unit();
    let table_id = get_table_for_session(&pool, session_active()).await;

    let id = insert_temp_tab(
        &pool,
        tenant_id,
        unit_id,
        Some(session_active()),
        Some(table_id),
        "awaiting_payment",
        &format!("TEST-REOPEN-{}", &Uuid::new_v4().to_string()[..8]),
        "session",
    )
    .await;

    let result = TabService::update_status(
        &pool,
        id,
        tenant_id,
        UpdateTabStatusRequest {
            status: "open".to_string(),
        },
    )
    .await;

    assert!(
        result.is_ok(),
        "Should reopen awaiting_payment -> open: {:?}",
        result.err()
    );
    assert_eq!(result.unwrap().status, "open");

    delete_tab(&pool, id).await;
}

#[tokio::test]
async fn test_update_status_paid_to_open_fails() {
    let pool = create_test_pool().await;

    // TAB_PAID é estado terminal
    let result = TabService::update_status(
        &pool,
        tab_paid(),
        tenant(),
        UpdateTabStatusRequest {
            status: "open".to_string(),
        },
    )
    .await;

    assert!(result.is_err(), "Should fail: paid is a terminal state");
}

#[tokio::test]
async fn test_update_status_open_to_paid_fails() {
    let pool = create_test_pool().await;

    // Deve ir open -> awaiting_payment -> paid, não pular direto
    let result = TabService::update_status(
        &pool,
        tab_open_maria(),
        tenant(),
        UpdateTabStatusRequest {
            status: "paid".to_string(),
        },
    )
    .await;

    assert!(
        result.is_err(),
        "Should fail: cannot go open -> paid directly"
    );
}

#[tokio::test]
async fn test_update_status_invalid_status_string_fails() {
    let pool = create_test_pool().await;

    let result = TabService::update_status(
        &pool,
        tab_open_joao(),
        tenant(),
        UpdateTabStatusRequest {
            status: "invalid_status_xyz".to_string(),
        },
    )
    .await;

    assert!(result.is_err(), "Should fail with invalid status string");
}

// ============================================================================
// close_paid
// ============================================================================

#[tokio::test]
async fn test_close_paid_from_awaiting_success() {
    let pool = create_test_pool().await;
    let tenant_id = tenant();
    let unit_id = unit();
    let table_id = get_table_for_session(&pool, session_active()).await;

    let id = insert_temp_tab(
        &pool,
        tenant_id,
        unit_id,
        Some(session_active()),
        Some(table_id),
        "awaiting_payment",
        &format!("TEST-PAY-{}", &Uuid::new_v4().to_string()[..8]),
        "session",
    )
    .await;

    let result = TabService::close_paid(&pool, id, tenant_id).await;

    assert!(
        result.is_ok(),
        "Should close as paid from awaiting_payment: {:?}",
        result.err()
    );
    assert_eq!(result.unwrap().status, "paid");

    delete_tab(&pool, id).await;
}

#[tokio::test]
async fn test_close_paid_from_open_fails() {
    let pool = create_test_pool().await;
    let tenant_id = tenant();
    let unit_id = unit();
    let table_id = get_table_for_session(&pool, session_active()).await;

    let tab_num = format!("PAY-{}", &Uuid::new_v4().to_string()[..8]);
    eprintln!("DEBUG tab_number: '{}' (len={})", tab_num, tab_num.len());
    let id = insert_temp_tab(
        &pool,
        tenant_id,
        unit_id,
        Some(session_active()),
        Some(table_id),
        "open",
        &tab_num,
        "session",
    )
    .await;

    let result = TabService::close_paid(&pool, id, tenant_id).await;

    assert!(
        result.is_err(),
        "Should fail: must be awaiting_payment to close as paid"
    );

    delete_tab(&pool, id).await;
}

#[tokio::test]
async fn test_close_paid_nonexistent_fails() {
    let pool = create_test_pool().await;

    let result = TabService::close_paid(&pool, Uuid::new_v4(), tenant()).await;

    assert!(result.is_err(), "Should fail with non-existent tab");
}

// ============================================================================
// update_fees
// ============================================================================

#[tokio::test]
async fn test_update_fees_on_open_tab_success() {
    let pool = create_test_pool().await;
    let tenant_id = tenant();
    let unit_id = unit();
    let table_id = get_table_for_session(&pool, session_active()).await;

    let id = insert_temp_tab(
        &pool,
        tenant_id,
        unit_id,
        Some(session_active()),
        Some(table_id),
        "open",
        &format!("FEE-{}", &Uuid::new_v4().to_string()[..8]),
        "session",
    )
    .await;

    let result = TabService::update_fees(
        &pool,
        id,
        tenant_id,
        UpdateTabFeesRequest {
            include_service_fee: Some(true),
            service_fee_pct: Some(Decimal::from(12)),
            include_reservation_fee: Some(false),
            reservation_fee: None,
            discount: Some(Decimal::from(10)),
        },
    )
    .await;

    assert!(
        result.is_ok(),
        "Should update fees on open tab: {:?}",
        result.err()
    );

    let updated = result.unwrap();
    assert_eq!(updated.service_fee_pct, Decimal::from(12));
    assert_eq!(updated.discount, Decimal::from(10));

    delete_tab(&pool, id).await;
}

#[tokio::test]
async fn test_update_fees_on_awaiting_payment_success() {
    let pool = create_test_pool().await;
    let tenant_id = tenant();
    let unit_id = unit();
    let table_id = get_table_for_session(&pool, session_active()).await;

    let id = insert_temp_tab(
        &pool,
        tenant_id,
        unit_id,
        Some(session_active()),
        Some(table_id),
        "awaiting_payment",
        &format!("FAW-{}", &Uuid::new_v4().to_string()[..8]),
        "session",
    )
    .await;

    let result = TabService::update_fees(
        &pool,
        id,
        tenant_id,
        UpdateTabFeesRequest {
            include_service_fee: Some(false),
            service_fee_pct: None,
            include_reservation_fee: None,
            reservation_fee: None,
            discount: Some(Decimal::from(5)),
        },
    )
    .await;

    assert!(
        result.is_ok(),
        "Should update fees on awaiting_payment tab: {:?}",
        result.err()
    );

    delete_tab(&pool, id).await;
}

#[tokio::test]
async fn test_update_fees_on_paid_tab_fails() {
    let pool = create_test_pool().await;

    let result = TabService::update_fees(
        &pool,
        tab_paid(),
        tenant(),
        UpdateTabFeesRequest {
            include_service_fee: Some(true),
            service_fee_pct: Some(Decimal::from(10)),
            include_reservation_fee: None,
            reservation_fee: None,
            discount: None,
        },
    )
    .await;

    assert!(
        result.is_err(),
        "Should fail to update fees on paid (closed) tab"
    );
}

// ============================================================================
// split
// ============================================================================

#[tokio::test]
async fn test_split_session_tab_success() {
    let pool = create_test_pool().await;
    let tenant_id = tenant();

    let result = TabService::split(
        &pool,
        tab_open_joao(),
        tenant_id,
        SplitTabRequest {
            customer_name: "Novo Cliente Split".to_string(),
            customer_document: None,
        },
    )
    .await;

    assert!(
        result.is_ok(),
        "Should split open session tab: {:?}",
        result.err()
    );

    let (original, new_tab) = result.unwrap();
    assert_eq!(original.id, tab_open_joao());
    assert_eq!(original.status, "open", "Original tab should stay open");
    assert_eq!(new_tab.status, "open", "New tab should be open");
    assert_eq!(
        new_tab.session_id, original.session_id,
        "New tab should belong to same session"
    );
    assert_ne!(new_tab.tab_number, original.tab_number, "Tab numbers must differ");

    delete_tab(&pool, new_tab.id).await;
}

#[tokio::test]
async fn test_split_closed_tab_fails() {
    let pool = create_test_pool().await;

    let result = TabService::split(
        &pool,
        tab_awaiting(),
        tenant(),
        SplitTabRequest {
            customer_name: "Falha".to_string(),
            customer_document: None,
        },
    )
    .await;

    assert!(result.is_err(), "Should fail to split a non-open tab");
}

#[tokio::test]
async fn test_split_standalone_tab_fails() {
    let pool = create_test_pool().await;

    // Tab standalone não tem session_id — split não é permitido
    let standalone_tab: Option<Uuid> = sqlx::query_as(
        "SELECT id FROM tabs WHERE tenant_id = $1 AND type = 'standalone' AND status = 'open' LIMIT 1",
    )
    .bind(tenant())
    .fetch_optional(&pool)
    .await
    .expect("Should query")
    .map(|(id,)| id);

    if let Some(tab_id) = standalone_tab {
        let result = TabService::split(
            &pool,
            tab_id,
            tenant(),
            SplitTabRequest {
                customer_name: "Falha".to_string(),
                customer_document: None,
            },
        )
        .await;

        assert!(
            result.is_err(),
            "Should fail to split a standalone tab (no session)"
        );
    } else {
        println!("No open standalone tab available - skipping test");
    }
}

// ============================================================================
// merge
// ============================================================================

#[tokio::test]
async fn test_merge_two_open_tabs_success() {
    let pool = create_test_pool().await;
    let tenant_id = tenant();
    let unit_id = unit();
    let table_id = get_table_for_session(&pool, session_active()).await;

    // Cria tabs frescas para merge — evita contaminar as de fixture
    let target_id = insert_temp_tab(
        &pool,
        tenant_id,
        unit_id,
        Some(session_active()),
        Some(table_id),
        "open",
        &format!("MERGE-TGT-{}", &Uuid::new_v4().to_string()[..8]),
        "session",
    )
    .await;

    let source_id = insert_temp_tab(
        &pool,
        tenant_id,
        unit_id,
        Some(session_active()),
        Some(table_id),
        "open",
        &format!("MERGE-SRC-{}", &Uuid::new_v4().to_string()[..8]),
        "session",
    )
    .await;

    let user_id = sqlx::query_as::<_, (Uuid,)>(
        "SELECT id FROM users WHERE tenant_id = $1 AND is_active = true LIMIT 1",
    )
    .bind(tenant_id)
    .fetch_one(&pool)
    .await
    .expect("Should have user")
    .0;

    let result = TabService::merge(
        &pool,
        target_id,
        tenant_id,
        user_id,
        MergeTabsRequest {
            source_tab_ids: vec![source_id],
            reason: Some("Teste de merge".to_string()),
        },
    )
    .await;

    assert!(
        result.is_ok(),
        "Should merge two open tabs: {:?}",
        result.err()
    );

    let (updated_target, merged_tabs, history) = result.unwrap();
    assert_eq!(updated_target.id, target_id);
    // Target subtotal = 100 + 100 = 200 (ambas têm subtotal=100 do insert_temp_tab)
    assert_eq!(updated_target.subtotal, Decimal::from(200));
    assert_eq!(merged_tabs.len(), 1);
    assert_eq!(merged_tabs[0].status, "merged");
    assert_eq!(merged_tabs[0].id, source_id);
    assert_eq!(history.len(), 1);

    // Cleanup (source já está 'merged', não pode ser deletada por FK se houver histórico)
    delete_tab(&pool, target_id).await;
    delete_tab(&pool, source_id).await;
}

#[tokio::test]
async fn test_merge_self_fails() {
    let pool = create_test_pool().await;
    let tenant_id = tenant();

    let user_id = sqlx::query_as::<_, (Uuid,)>(
        "SELECT id FROM users WHERE tenant_id = $1 AND is_active = true LIMIT 1",
    )
    .bind(tenant_id)
    .fetch_one(&pool)
    .await
    .expect("Should have user")
    .0;

    let result = TabService::merge(
        &pool,
        tab_open_joao(),
        tenant_id,
        user_id,
        MergeTabsRequest {
            source_tab_ids: vec![tab_open_joao()],
            reason: None,
        },
    )
    .await;

    assert!(result.is_err(), "Should fail to merge tab with itself");
}

#[tokio::test]
async fn test_merge_into_closed_target_fails() {
    let pool = create_test_pool().await;
    let tenant_id = tenant();

    let user_id = sqlx::query_as::<_, (Uuid,)>(
        "SELECT id FROM users WHERE tenant_id = $1 AND is_active = true LIMIT 1",
    )
    .bind(tenant_id)
    .fetch_one(&pool)
    .await
    .expect("Should have user")
    .0;

    // Tenta usar tab awaiting_payment como target — deve falhar
    let result = TabService::merge(
        &pool,
        tab_awaiting(),
        tenant_id,
        user_id,
        MergeTabsRequest {
            source_tab_ids: vec![tab_open_joao()],
            reason: None,
        },
    )
    .await;

    assert!(
        result.is_err(),
        "Should fail to merge into non-open target tab"
    );
}

#[tokio::test]
async fn test_merge_closed_source_fails() {
    let pool = create_test_pool().await;
    let tenant_id = tenant();

    let user_id = sqlx::query_as::<_, (Uuid,)>(
        "SELECT id FROM users WHERE tenant_id = $1 AND is_active = true LIMIT 1",
    )
    .bind(tenant_id)
    .fetch_one(&pool)
    .await
    .expect("Should have user")
    .0;

    // Tenta usar tab awaiting_payment como source — deve falhar
    let result = TabService::merge(
        &pool,
        tab_open_joao(),
        tenant_id,
        user_id,
        MergeTabsRequest {
            source_tab_ids: vec![tab_awaiting()],
            reason: None,
        },
    )
    .await;

    assert!(
        result.is_err(),
        "Should fail to merge a non-open source tab"
    );
}

// ============================================================================
// Tenant isolation
// ============================================================================

#[tokio::test]
async fn test_tenant_isolation_get_by_id() {
    let pool = create_test_pool().await;

    // Tab do Bom Sabor acessada com tenant_id de outro tenant
    let wrong_tenant = Uuid::new_v4();
    let result = TabService::get_by_id(&pool, tab_open_joao(), wrong_tenant).await;

    assert!(result.is_ok());
    assert!(
        result.unwrap().is_none(),
        "Should not expose tab to wrong tenant"
    );
}

#[tokio::test]
async fn test_tenant_isolation_update_status() {
    let pool = create_test_pool().await;

    // Tenta mudar status de uma tab com tenant_id errado
    let result = TabService::update_status(
        &pool,
        tab_open_joao(),
        Uuid::new_v4(), // tenant errado
        UpdateTabStatusRequest {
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
async fn test_tenant_isolation_list_open_by_unit() {
    let pool = create_test_pool().await;

    let (tabs, total) =
        TabService::list_open_by_unit(&pool, unit(), Uuid::new_v4(), &TabFilter::default())
            .await
            .expect("Should not error");

    assert_eq!(total, 0, "Wrong tenant should see 0 tabs");
    assert!(tabs.is_empty(), "Wrong tenant should see no tabs");
}
