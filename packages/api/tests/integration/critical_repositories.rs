//! Integration tests for Critical Repositories (T0.6)
//!
//! Tests the database layer for:
//! - TabRepository
//! - OrderRepository
//! - MenuItemRepository
//! - TableSessionRepository (table_session_repository)
//!
//! Run: cargo test -p api --test integration_tests integration::critical_repositories

use api::models::{OrderFilter, TabFilter, TabStatus, TabType};
use api::models::table_session::SessionFilters;
use api::repositories::{
    menu_item_repository, order_repository, tab_repository, table_session_repository,
};
use api::repositories::order_repository::CreateOrderParams;
use api::repositories::tab_repository::CreateTabParams;
use rust_decimal::Decimal;
use sqlx::PgPool;
use uuid::Uuid;

use crate::common::create_test_pool;

// ============================================================================
// Fixture IDs
// ============================================================================

const TENANT: &str = "11111111-1111-1111-1111-111111111111";
const OTHER_TENANT: &str = "22222222-2222-2222-2222-222222222222";
const UNIT: &str = "aaaa1111-1111-1111-1111-111111111111";

// Tabs
const TAB_OPEN_JOAO: &str = "ffff1111-1111-1111-1111-000000000001"; // open, session
const TAB_AWAITING: &str = "ffff1111-1111-1111-1111-000000000003"; // awaiting_payment
const TAB_PAID: &str = "ffff1111-1111-1111-1111-000000000004"; // paid (terminal)

// Sessions
const SESSION_ACTIVE: &str = "eeee1111-1111-1111-1111-000000000001"; // active, Mesa 01
const SESSION_CLOSED: &str = "eeee1111-1111-1111-1111-000000000003"; // closed

// Tables
const TABLE_01: &str = "bbbb1111-1111-1111-1111-000000000001";
const TABLE_02: &str = "bbbb1111-1111-1111-1111-000000000002";

// Menu items
const ITEM_BOLINHO: &str = "1a111111-1111-1111-1111-000000000001"; // Bolinho de Bacalhau, available
const ITEM_FILE_MIGNON: &str = "1a111111-1111-1111-1111-000000000004"; // File Mignon, available

// Categories
const CAT_ENTRADAS: &str = "ca111111-1111-1111-1111-000000000001";

// Orders
const ORDER_CONFIRMED: &str = "0a111111-1111-1111-1111-000000000001"; // confirmed, TAB_OPEN_JOAO

fn tenant() -> Uuid { Uuid::parse_str(TENANT).unwrap() }
fn other_tenant() -> Uuid { Uuid::parse_str(OTHER_TENANT).unwrap() }
fn unit() -> Uuid { Uuid::parse_str(UNIT).unwrap() }
fn tab_open_joao() -> Uuid { Uuid::parse_str(TAB_OPEN_JOAO).unwrap() }
fn tab_awaiting() -> Uuid { Uuid::parse_str(TAB_AWAITING).unwrap() }
fn tab_paid() -> Uuid { Uuid::parse_str(TAB_PAID).unwrap() }
fn session_active() -> Uuid { Uuid::parse_str(SESSION_ACTIVE).unwrap() }
fn session_closed() -> Uuid { Uuid::parse_str(SESSION_CLOSED).unwrap() }
fn table_01() -> Uuid { Uuid::parse_str(TABLE_01).unwrap() }
fn table_02() -> Uuid { Uuid::parse_str(TABLE_02).unwrap() }
fn item_bolinho() -> Uuid { Uuid::parse_str(ITEM_BOLINHO).unwrap() }
fn item_file_mignon() -> Uuid { Uuid::parse_str(ITEM_FILE_MIGNON).unwrap() }
fn cat_entradas() -> Uuid { Uuid::parse_str(CAT_ENTRADAS).unwrap() }
fn order_confirmed() -> Uuid { Uuid::parse_str(ORDER_CONFIRMED).unwrap() }

// ============================================================================
// Helpers
// ============================================================================

async fn create_temp_tab(pool: &PgPool, tenant_id: Uuid, unit_id: Uuid) -> Uuid {
    let params = CreateTabParams {
        tenant_id,
        unit_id,
        session_id: None,
        tab_number: format!("TMP-{}", Uuid::new_v4()),
        tab_type: TabType::Standalone,
        customer_name: "Temp Cliente".to_string(),
        customer_phone: None,
        customer_document: None,
        current_table_id: None,
        current_area_id: None,
        minimum_consumption: Decimal::ZERO,
    };
    tab_repository::TabRepository::create(pool, params)
        .await
        .expect("create_temp_tab failed")
        .id
}

async fn delete_tab(pool: &PgPool, id: Uuid) {
    sqlx::query("DELETE FROM tabs WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await
        .expect("delete_tab failed");
}

async fn create_temp_order(pool: &PgPool, tenant_id: Uuid, unit_id: Uuid, tab_id: Uuid) -> Uuid {
    let params = CreateOrderParams {
        tenant_id,
        unit_id,
        tab_id: Some(tab_id),
        table_id: None,
        area_id: None,
        customer_name: None,
        customer_phone: None,
        notes: None,
        subtotal: Decimal::from(10),
        total: Decimal::from(10),
        attendant_id: None,
    };
    order_repository::OrderRepository::create(pool, params)
        .await
        .expect("create_temp_order failed")
        .id
}

async fn delete_order(pool: &PgPool, id: Uuid) {
    sqlx::query("DELETE FROM orders WHERE id = $1")
        .bind(id)
        .execute(pool)
        .await
        .expect("delete_order failed");
}

// ============================================================================
// TAB REPOSITORY TESTS
// ============================================================================

#[tokio::test]
async fn test_tab_create() {
    let pool = create_test_pool().await;
    let tab_id = create_temp_tab(&pool, tenant(), unit()).await;

    let tab = tab_repository::TabRepository::find_by_id(&pool, tab_id)
        .await
        .expect("find failed")
        .expect("tab not found");

    assert_eq!(tab.id, tab_id);
    assert_eq!(tab.tenant_id, tenant());
    assert_eq!(tab.status, "open");

    delete_tab(&pool, tab_id).await;
}

#[tokio::test]
async fn test_tab_find_by_id_and_tenant_success() {
    let pool = create_test_pool().await;

    let tab = tab_repository::TabRepository::find_by_id_and_tenant(&pool, tab_open_joao(), tenant())
        .await
        .expect("query failed")
        .expect("tab not found");

    assert_eq!(tab.id, tab_open_joao());
    assert_eq!(tab.tenant_id, tenant());
}

#[tokio::test]
async fn test_tab_find_by_id_wrong_tenant_returns_none() {
    let pool = create_test_pool().await;

    let result = tab_repository::TabRepository::find_by_id_and_tenant(
        &pool,
        tab_open_joao(),
        other_tenant(),
    )
    .await
    .expect("query failed");

    assert!(result.is_none(), "Should return None for wrong tenant");
}

#[tokio::test]
async fn test_tab_find_open_by_session() {
    let pool = create_test_pool().await;

    let tabs = tab_repository::TabRepository::find_open_by_session(&pool, session_active())
        .await
        .expect("query failed");

    // SESSION_ACTIVE tem pelo menos 2 tabs abertas (TAB_OPEN_JOAO e TAB_OPEN_MARIA)
    assert!(tabs.len() >= 2, "Expected at least 2 open tabs for active session");
    assert!(tabs.iter().all(|t| t.status == "open"));
}

#[tokio::test]
async fn test_tab_find_open_by_closed_session_returns_empty() {
    let pool = create_test_pool().await;

    let tabs = tab_repository::TabRepository::find_open_by_session(&pool, session_closed())
        .await
        .expect("query failed");

    // Sessão fechada não deve ter tabs abertas
    let open_tabs: Vec<_> = tabs.iter().filter(|t| t.status == "open").collect();
    assert!(open_tabs.is_empty(), "Closed session should have no open tabs");
}

#[tokio::test]
async fn test_tab_list_by_unit() {
    let pool = create_test_pool().await;

    let filter = TabFilter::default();
    let tabs = tab_repository::TabRepository::list_by_unit(&pool, unit(), tenant(), &filter)
        .await
        .expect("list failed");

    assert!(!tabs.is_empty(), "Unit should have tabs");
    assert!(tabs.iter().all(|t| t.unit_id == unit() && t.tenant_id == tenant()));
}

#[tokio::test]
async fn test_tab_list_open_by_unit() {
    let pool = create_test_pool().await;

    let filter = TabFilter::default();
    let tabs = tab_repository::TabRepository::list_open_by_unit(&pool, unit(), tenant(), &filter)
        .await
        .expect("list failed");

    assert!(tabs.iter().all(|t| t.status == "open"));
}

#[tokio::test]
async fn test_tab_count_by_unit() {
    let pool = create_test_pool().await;

    let filter = TabFilter::default();
    let count = tab_repository::TabRepository::count_by_unit(&pool, unit(), tenant(), &filter)
        .await
        .expect("count failed");

    assert!(count > 0, "Unit should have tabs");
}

#[tokio::test]
async fn test_tab_update_status_open_to_awaiting() {
    let pool = create_test_pool().await;

    let tab_id = create_temp_tab(&pool, tenant(), unit()).await;

    let updated = tab_repository::TabRepository::update_status(&pool, tab_id, TabStatus::AwaitingPayment)
        .await
        .expect("update_status failed");

    assert_eq!(updated.status, "awaiting_payment");
    assert!(updated.closed_at.is_none(), "awaiting_payment should not set closed_at");

    delete_tab(&pool, tab_id).await;
}

#[tokio::test]
async fn test_tab_update_status_to_paid_sets_closed_at() {
    let pool = create_test_pool().await;

    let tab_id = create_temp_tab(&pool, tenant(), unit()).await;

    let updated = tab_repository::TabRepository::update_status(&pool, tab_id, TabStatus::Paid)
        .await
        .expect("update_status failed");

    assert_eq!(updated.status, "paid");
    assert!(updated.closed_at.is_some(), "Paid status should set closed_at");

    delete_tab(&pool, tab_id).await;
}

#[tokio::test]
async fn test_tab_update_fees() {
    let pool = create_test_pool().await;

    let tab_id = create_temp_tab(&pool, tenant(), unit()).await;

    let updated = tab_repository::TabRepository::update_fees(
        &pool,
        tab_id,
        Some(true),
        Some(Decimal::from(10)),
        Some(false),
        None,
        Some(Decimal::from(5)),
    )
    .await
    .expect("update_fees failed");

    assert_eq!(updated.service_fee_pct, Decimal::from(10));
    assert_eq!(updated.discount, Decimal::from(5));

    delete_tab(&pool, tab_id).await;
}

#[tokio::test]
async fn test_tab_mark_as_merged() {
    let pool = create_test_pool().await;

    let tab_id = create_temp_tab(&pool, tenant(), unit()).await;
    let target_id = create_temp_tab(&pool, tenant(), unit()).await;

    let merged = tab_repository::TabRepository::mark_as_merged(&pool, tab_id, target_id)
        .await
        .expect("mark_as_merged failed");

    assert_eq!(merged.status, "merged");
    assert_eq!(merged.merged_into_tab_id, Some(target_id));

    delete_tab(&pool, tab_id).await;
    delete_tab(&pool, target_id).await;
}

#[tokio::test]
async fn test_tab_location_history() {
    let pool = create_test_pool().await;

    let tab_id = create_temp_tab(&pool, tenant(), unit()).await;

    // Obtém qualquer usuário do tenant para moved_by
    let (user_id,): (Uuid,) = sqlx::query_as(
        "SELECT id FROM users WHERE tenant_id = $1 LIMIT 1",
    )
    .bind(tenant())
    .fetch_one(&pool)
    .await
    .expect("get user failed");

    tab_repository::TabRepository::create_location_history(
        &pool,
        tab_id,
        Some(table_01()),
        None,
        user_id,
    )
    .await
    .expect("create_location_history failed");

    let history = tab_repository::TabRepository::get_location_history(&pool, tab_id)
        .await
        .expect("get_location_history failed");

    assert_eq!(history.len(), 1);
    assert_eq!(history[0].tab_id, tab_id);
    assert_eq!(history[0].table_id, Some(table_01()));

    delete_tab(&pool, tab_id).await;
}

// ============================================================================
// ORDER REPOSITORY TESTS
// ============================================================================

#[tokio::test]
async fn test_order_create() {
    let pool = create_test_pool().await;

    let tab_id = create_temp_tab(&pool, tenant(), unit()).await;
    let order_id = create_temp_order(&pool, tenant(), unit(), tab_id).await;

    let order = order_repository::OrderRepository::find_by_id(&pool, order_id)
        .await
        .expect("find failed")
        .expect("order not found");

    assert_eq!(order.id, order_id);
    assert_eq!(order.tenant_id, tenant());
    assert_eq!(order.status, "pending");

    delete_order(&pool, order_id).await;
    delete_tab(&pool, tab_id).await;
}

#[tokio::test]
async fn test_order_find_by_id_and_tenant_success() {
    let pool = create_test_pool().await;

    let result = order_repository::OrderRepository::find_by_id_and_tenant(
        &pool,
        order_confirmed(),
        tenant(),
    )
    .await
    .expect("query failed");

    assert!(result.is_some());
    let order = result.unwrap();
    assert_eq!(order.id, order_confirmed());
    assert_eq!(order.status, "confirmed");
}

#[tokio::test]
async fn test_order_find_by_id_wrong_tenant_returns_none() {
    let pool = create_test_pool().await;

    let result = order_repository::OrderRepository::find_by_id_and_tenant(
        &pool,
        order_confirmed(),
        other_tenant(),
    )
    .await
    .expect("query failed");

    assert!(result.is_none(), "Should return None for wrong tenant");
}

#[tokio::test]
async fn test_order_list_by_tab() {
    let pool = create_test_pool().await;

    let filter = OrderFilter::default();
    let orders = order_repository::OrderRepository::list_by_tab(
        &pool,
        tab_open_joao(),
        tenant(),
        &filter,
    )
    .await
    .expect("list failed");

    assert!(!orders.is_empty(), "TAB_OPEN_JOAO should have orders");
    assert!(orders.iter().all(|o| o.tab_id == Some(tab_open_joao())));
}

#[tokio::test]
async fn test_order_list_by_unit() {
    let pool = create_test_pool().await;

    let filter = OrderFilter::default();
    let orders = order_repository::OrderRepository::list_by_unit(&pool, unit(), tenant(), &filter)
        .await
        .expect("list failed");

    assert!(!orders.is_empty(), "Unit should have orders");
}

#[tokio::test]
async fn test_order_count_by_tab() {
    let pool = create_test_pool().await;

    let filter = OrderFilter::default();
    let count = order_repository::OrderRepository::count_by_tab(
        &pool,
        tab_open_joao(),
        tenant(),
        &filter,
    )
    .await
    .expect("count failed");

    assert!(count > 0, "TAB_OPEN_JOAO should have orders");
}

#[tokio::test]
async fn test_order_update_status_to_preparing() {
    let pool = create_test_pool().await;

    let tab_id = create_temp_tab(&pool, tenant(), unit()).await;
    let order_id = create_temp_order(&pool, tenant(), unit(), tab_id).await;

    let updated = order_repository::OrderRepository::update_status(&pool, order_id, "preparing")
        .await
        .expect("update_status failed");

    assert_eq!(updated.status, "preparing");
    assert!(updated.prep_started_at.is_some());

    delete_order(&pool, order_id).await;
    delete_tab(&pool, tab_id).await;
}

#[tokio::test]
async fn test_order_update_status_to_ready() {
    let pool = create_test_pool().await;

    let tab_id = create_temp_tab(&pool, tenant(), unit()).await;
    let order_id = create_temp_order(&pool, tenant(), unit(), tab_id).await;

    let updated = order_repository::OrderRepository::update_status(&pool, order_id, "ready")
        .await
        .expect("update_status failed");

    assert_eq!(updated.status, "ready");
    assert!(updated.ready_at.is_some());

    delete_order(&pool, order_id).await;
    delete_tab(&pool, tab_id).await;
}

#[tokio::test]
async fn test_order_cancel() {
    let pool = create_test_pool().await;

    let tab_id = create_temp_tab(&pool, tenant(), unit()).await;
    let order_id = create_temp_order(&pool, tenant(), unit(), tab_id).await;

    let cancelled = order_repository::OrderRepository::cancel(
        &pool,
        order_id,
        Some("Cliente desistiu"),
    )
    .await
    .expect("cancel failed");

    assert_eq!(cancelled.status, "cancelled");
    assert_eq!(
        cancelled.cancellation_reason.as_deref(),
        Some("Cliente desistiu")
    );

    delete_order(&pool, order_id).await;
    delete_tab(&pool, tab_id).await;
}

#[tokio::test]
async fn test_order_count_pending_by_tab() {
    let pool = create_test_pool().await;

    let tab_id = create_temp_tab(&pool, tenant(), unit()).await;
    let order_id = create_temp_order(&pool, tenant(), unit(), tab_id).await;

    let count = order_repository::OrderRepository::count_pending_by_tab(&pool, tab_id, tenant())
        .await
        .expect("count failed");

    assert_eq!(count, 1, "Should have exactly 1 pending order");

    delete_order(&pool, order_id).await;
    delete_tab(&pool, tab_id).await;
}

// ============================================================================
// MENU ITEM REPOSITORY TESTS
// ============================================================================

#[tokio::test]
async fn test_menu_item_find_by_id() {
    let pool = create_test_pool().await;

    let item = menu_item_repository::find_by_id(&pool, item_bolinho())
        .await
        .expect("find failed")
        .expect("item not found");

    assert_eq!(item.id, item_bolinho());
    assert_eq!(item.name_pt, "Bolinho de Bacalhau");
}

#[tokio::test]
async fn test_menu_item_find_by_id_and_tenant_success() {
    let pool = create_test_pool().await;

    let item = menu_item_repository::find_by_id_and_tenant(&pool, item_bolinho(), tenant())
        .await
        .expect("find failed")
        .expect("item not found");

    assert_eq!(item.id, item_bolinho());
    assert_eq!(item.tenant_id, tenant());
}

#[tokio::test]
async fn test_menu_item_find_by_id_wrong_tenant_returns_none() {
    let pool = create_test_pool().await;

    let result = menu_item_repository::find_by_id_and_tenant(&pool, item_bolinho(), other_tenant())
        .await
        .expect("query failed");

    assert!(result.is_none(), "Should return None for wrong tenant");
}

#[tokio::test]
async fn test_menu_item_find_by_category() {
    let pool = create_test_pool().await;

    let items = menu_item_repository::find_by_category(&pool, tenant(), cat_entradas())
        .await
        .expect("find failed");

    assert!(!items.is_empty(), "Entradas should have menu items");
    assert!(items.iter().all(|i| i.category_id == cat_entradas()));
}

#[tokio::test]
async fn test_menu_item_find_available_by_category() {
    let pool = create_test_pool().await;

    let items = menu_item_repository::find_available_by_category(&pool, tenant(), cat_entradas())
        .await
        .expect("find failed");

    assert!(items.iter().all(|i| i.is_available));
}

#[tokio::test]
async fn test_menu_item_find_by_tenant() {
    let pool = create_test_pool().await;

    use api::models::menu_item::MenuItemQuery;
    let items = menu_item_repository::find_by_tenant(&pool, tenant(), &MenuItemQuery::default())
        .await
        .expect("find failed");

    assert!(!items.is_empty());
    assert!(items.iter().all(|i| i.tenant_id == tenant()));
}

#[tokio::test]
async fn test_menu_item_update_availability() {
    let pool = create_test_pool().await;

    // Desativa o item
    let updated = menu_item_repository::update_availability(&pool, item_file_mignon(), tenant(), false)
        .await
        .expect("update_availability failed");
    assert!(!updated.is_available);

    // Reativa o item
    let restored = menu_item_repository::update_availability(&pool, item_file_mignon(), tenant(), true)
        .await
        .expect("restore availability failed");
    assert!(restored.is_available);
}

#[tokio::test]
async fn test_menu_item_count_by_tenant() {
    let pool = create_test_pool().await;

    use api::models::menu_item::MenuItemQuery;
    let count = menu_item_repository::count_by_tenant(&pool, tenant(), &MenuItemQuery::default())
        .await
        .expect("count failed");

    assert!(count > 0, "Tenant should have menu items");
}

#[tokio::test]
async fn test_menu_item_count_by_category() {
    let pool = create_test_pool().await;

    let count = menu_item_repository::count_by_category(&pool, cat_entradas())
        .await
        .expect("count failed");

    assert!(count > 0, "Entradas category should have items");
}

// ============================================================================
// TABLE SESSION REPOSITORY TESTS
// ============================================================================

#[tokio::test]
async fn test_session_find_by_id() {
    let pool = create_test_pool().await;

    let session = table_session_repository::find_by_id(&pool, session_active())
        .await
        .expect("find failed")
        .expect("session not found");

    assert_eq!(session.id, session_active());
}

#[tokio::test]
async fn test_session_find_by_id_and_tenant_success() {
    let pool = create_test_pool().await;

    let session = table_session_repository::find_by_id_and_tenant(
        &pool,
        session_active(),
        tenant(),
    )
    .await
    .expect("find failed")
    .expect("session not found");

    assert_eq!(session.tenant_id, tenant());
}

#[tokio::test]
async fn test_session_find_by_id_wrong_tenant_returns_none() {
    let pool = create_test_pool().await;

    let result = table_session_repository::find_by_id_and_tenant(
        &pool,
        session_active(),
        other_tenant(),
    )
    .await
    .expect("query failed");

    assert!(result.is_none(), "Should return None for wrong tenant");
}

#[tokio::test]
async fn test_session_find_active_by_table() {
    let pool = create_test_pool().await;

    let session = table_session_repository::find_active_by_table(&pool, table_01())
        .await
        .expect("find failed");

    // TABLE_01 tem sessão ativa (SESSION_ACTIVE)
    assert!(session.is_some(), "TABLE_01 should have an active session");
    let s = session.unwrap();
    assert_eq!(s.table_id, table_01());
}

#[tokio::test]
async fn test_session_find_active_by_table_and_tenant() {
    let pool = create_test_pool().await;

    let session = table_session_repository::find_active_by_table_and_tenant(
        &pool,
        table_01(),
        tenant(),
    )
    .await
    .expect("find failed");

    assert!(session.is_some());
    let s = session.unwrap();
    assert_eq!(s.tenant_id, tenant());
}

#[tokio::test]
async fn test_session_find_by_unit() {
    let pool = create_test_pool().await;

    let filters = SessionFilters::default();
    let sessions = table_session_repository::find_by_unit(&pool, tenant(), unit(), &filters)
        .await
        .expect("find failed");

    assert!(!sessions.is_empty());
    assert!(sessions.iter().all(|s| s.unit_id == unit() && s.tenant_id == tenant()));
}

#[tokio::test]
async fn test_session_count_by_unit() {
    let pool = create_test_pool().await;

    let filters = SessionFilters::default();
    let count = table_session_repository::count_by_unit(&pool, tenant(), unit(), &filters)
        .await
        .expect("count failed");

    assert!(count > 0);
}

#[tokio::test]
async fn test_session_count_active_by_unit() {
    let pool = create_test_pool().await;

    let count = table_session_repository::count_active_by_unit(&pool, unit())
        .await
        .expect("count failed");

    assert!(count > 0, "Unit should have active sessions");
}

#[tokio::test]
async fn test_session_table_has_active_session() {
    let pool = create_test_pool().await;

    let has_active = table_session_repository::table_has_active_session(&pool, table_01())
        .await
        .expect("check failed");

    assert!(has_active, "TABLE_01 should have active session");
}

#[tokio::test]
async fn test_session_table_without_session_returns_false() {
    let pool = create_test_pool().await;

    // Usa um UUID aleatório que não é uma mesa real
    let fake_table_id = Uuid::new_v4();
    let has_active = table_session_repository::table_has_active_session(&pool, fake_table_id)
        .await
        .expect("check failed");

    assert!(!has_active);
}
