//! Table Session Isolation Tests
//!
//! Verifica que sessões de mesa são corretamente isoladas quando:
//! 1. Uma sessão é transferida para outra mesa
//! 2. Um novo cliente abre sessão na mesa desocupada
//! 3. Pedidos e comandas permanecem vinculados às suas sessões originais
//!
//! Estes são testes de lógica pura (sem DB).
//!
//! Run: cargo test -p api --test integration_tests integration::table_session_isolation

use uuid::Uuid;

// ============================================================================
// Structs mock
// ============================================================================

#[derive(Debug, Clone)]
struct MockSession {
    id: Uuid,
    tenant_id: Uuid,
    unit_id: Uuid,
    table_id: Uuid,
    original_table_id: Uuid,
    session_token: String,
    status: String,
}

impl MockSession {
    fn new(tenant_id: Uuid, unit_id: Uuid, table_id: Uuid) -> Self {
        let id = Uuid::new_v4();
        Self {
            id,
            tenant_id,
            unit_id,
            table_id,
            original_table_id: table_id,
            session_token: format!("session_{}", id),
            status: "active".to_string(),
        }
    }

    fn transfer_to(&mut self, new_table_id: Uuid) {
        self.table_id = new_table_id;
    }

    fn was_transferred(&self) -> bool {
        self.table_id != self.original_table_id
    }

    fn is_active(&self) -> bool {
        self.status == "active"
    }
}

#[derive(Debug, Clone)]
struct MockOrder {
    id: Uuid,
    session_id: Uuid,
    tab_id: Uuid,
}

#[derive(Debug, Clone)]
struct MockTab {
    id: Uuid,
    session_id: Uuid,
}

fn find_active_by_table<'a>(sessions: &'a [MockSession], table_id: Uuid) -> Option<&'a MockSession> {
    sessions
        .iter()
        .find(|s| s.table_id == table_id && s.is_active())
}

fn find_by_table_and_tenant<'a>(
    sessions: &'a [MockSession],
    table_id: Uuid,
    tenant_id: Uuid,
) -> Option<&'a MockSession> {
    sessions
        .iter()
        .find(|s| s.table_id == table_id && s.tenant_id == tenant_id && s.is_active())
}

// ============================================================================
// Testes
// ============================================================================

#[test]
fn test_table_has_no_session_after_transfer() {
    let tenant_id = Uuid::new_v4();
    let unit_id = Uuid::new_v4();
    let table_05 = Uuid::new_v4();
    let table_08 = Uuid::new_v4();

    let mut session_a = MockSession::new(tenant_id, unit_id, table_05);
    assert!(!session_a.was_transferred());

    session_a.transfer_to(table_08);

    assert_eq!(session_a.table_id, table_08);
    assert_eq!(session_a.original_table_id, table_05);
    assert!(session_a.was_transferred());
    assert!(session_a.is_active());

    let sessions = vec![session_a.clone()];

    assert!(
        find_active_by_table(&sessions, table_05).is_none(),
        "Mesa 05 não deve ter sessão ativa após transferência"
    );
    assert_eq!(
        find_active_by_table(&sessions, table_08).map(|s| s.id),
        Some(session_a.id),
        "Mesa 08 deve ter a sessão A"
    );
}

#[test]
fn test_new_session_on_vacated_table() {
    let tenant_id = Uuid::new_v4();
    let unit_id = Uuid::new_v4();
    let table_05 = Uuid::new_v4();
    let table_08 = Uuid::new_v4();

    let mut session_a = MockSession::new(tenant_id, unit_id, table_05);
    session_a.transfer_to(table_08);

    let session_b = MockSession::new(tenant_id, unit_id, table_05);

    assert_ne!(session_a.id, session_b.id);
    assert_ne!(session_a.session_token, session_b.session_token);

    let sessions = vec![session_a.clone(), session_b.clone()];

    assert_eq!(
        find_active_by_table(&sessions, table_05).map(|s| s.id),
        Some(session_b.id),
        "Mesa 05 deve ter a sessão B"
    );
    assert_eq!(
        find_active_by_table(&sessions, table_08).map(|s| s.id),
        Some(session_a.id),
        "Mesa 08 deve ter a sessão A"
    );
}

#[test]
fn test_orders_stay_with_session_after_transfer() {
    let tenant_id = Uuid::new_v4();
    let unit_id = Uuid::new_v4();
    let table_05 = Uuid::new_v4();
    let table_08 = Uuid::new_v4();

    let mut session_a = MockSession::new(tenant_id, unit_id, table_05);
    let tab_a = MockTab { id: Uuid::new_v4(), session_id: session_a.id };
    let order_1 = MockOrder { id: Uuid::new_v4(), session_id: session_a.id, tab_id: tab_a.id };

    session_a.transfer_to(table_08);

    // Pedido permanece vinculado à sessão A, mesmo após transferência
    assert_eq!(order_1.session_id, session_a.id);
    assert_eq!(order_1.tab_id, tab_a.id);

    // Novo pedido da mesma sessão (agora na mesa 08) também vai para sessão A
    let order_2 = MockOrder { id: Uuid::new_v4(), session_id: session_a.id, tab_id: tab_a.id };
    assert_eq!(order_2.session_id, session_a.id);
}

#[test]
fn test_sessions_dont_mix_orders() {
    let tenant_id = Uuid::new_v4();
    let unit_id = Uuid::new_v4();
    let table_05 = Uuid::new_v4();
    let table_08 = Uuid::new_v4();

    let mut session_a = MockSession::new(tenant_id, unit_id, table_05);
    let tab_a = MockTab { id: Uuid::new_v4(), session_id: session_a.id };
    let order_a1 = MockOrder { id: Uuid::new_v4(), session_id: session_a.id, tab_id: tab_a.id };

    session_a.transfer_to(table_08);

    let session_b = MockSession::new(tenant_id, unit_id, table_05);
    let tab_b = MockTab { id: Uuid::new_v4(), session_id: session_b.id };
    let order_b1 = MockOrder { id: Uuid::new_v4(), session_id: session_b.id, tab_id: tab_b.id };

    // Sessões diferentes
    assert_ne!(session_a.id, session_b.id);
    assert_ne!(tab_a.id, tab_b.id);

    // Pedidos não se misturam
    assert_eq!(order_a1.session_id, session_a.id);
    assert_ne!(order_a1.session_id, session_b.id);
    assert_eq!(order_b1.session_id, session_b.id);
    assert_ne!(order_b1.session_id, session_a.id);

    // Comandas não se misturam
    assert_eq!(order_a1.tab_id, tab_a.id);
    assert_ne!(order_b1.tab_id, tab_a.id);
    assert_eq!(order_b1.tab_id, tab_b.id);
    assert_ne!(order_a1.tab_id, tab_b.id);
}

#[test]
fn test_token_isolation_after_transfer() {
    let tenant_id = Uuid::new_v4();
    let unit_id = Uuid::new_v4();
    let table_05 = Uuid::new_v4();
    let table_08 = Uuid::new_v4();

    let mut session_a = MockSession::new(tenant_id, unit_id, table_05);
    let token_a = session_a.session_token.clone();
    session_a.transfer_to(table_08);

    let session_b = MockSession::new(tenant_id, unit_id, table_05);
    let token_b = session_b.session_token.clone();

    assert_ne!(token_a, token_b);

    let sessions = vec![session_a.clone(), session_b.clone()];

    let find_by_token = |token: &str| -> Option<Uuid> {
        sessions
            .iter()
            .find(|s| s.session_token == token && s.is_active())
            .map(|s| s.id)
    };

    assert_eq!(find_by_token(&token_a), Some(session_a.id));
    assert_eq!(find_by_token(&token_b), Some(session_b.id));
    assert_ne!(find_by_token(&token_a), Some(session_b.id));
    assert_ne!(find_by_token(&token_b), Some(session_a.id));
}

#[test]
fn test_multi_tenant_session_isolation() {
    let tenant_1 = Uuid::new_v4();
    let tenant_2 = Uuid::new_v4();
    let unit_1 = Uuid::new_v4();
    let unit_2 = Uuid::new_v4();
    let table_id = Uuid::new_v4();

    let session_t1 = MockSession::new(tenant_1, unit_1, table_id);
    let session_t2 = MockSession::new(tenant_2, unit_2, table_id);

    assert_ne!(session_t1.id, session_t2.id);
    assert_ne!(session_t1.tenant_id, session_t2.tenant_id);

    let sessions = vec![session_t1.clone(), session_t2.clone()];

    let found_t1 = find_by_table_and_tenant(&sessions, table_id, tenant_1);
    assert_eq!(found_t1.map(|s| s.tenant_id), Some(tenant_1));

    let found_t2 = find_by_table_and_tenant(&sessions, table_id, tenant_2);
    assert_eq!(found_t2.map(|s| s.tenant_id), Some(tenant_2));
}

#[test]
fn test_session_status_transitions() {
    let tenant_id = Uuid::new_v4();
    let unit_id = Uuid::new_v4();
    let table_id = Uuid::new_v4();

    let mut session = MockSession::new(tenant_id, unit_id, table_id);
    assert!(session.is_active());

    session.status = "awaiting_payment".to_string();
    assert!(!session.is_active());

    session.status = "closed".to_string();
    assert!(!session.is_active());

    // Nova sessão pode ser criada na mesma mesa
    let new_session = MockSession::new(tenant_id, unit_id, table_id);
    assert!(new_session.is_active());
    assert_ne!(new_session.id, session.id);
}

#[test]
fn test_concurrent_sessions_same_unit() {
    let tenant_id = Uuid::new_v4();
    let unit_id = Uuid::new_v4();
    let tables: Vec<Uuid> = (0..3).map(|_| Uuid::new_v4()).collect();

    let sessions: Vec<MockSession> = tables
        .iter()
        .map(|&table| MockSession::new(tenant_id, unit_id, table))
        .collect();

    // Todas ativas
    assert!(sessions.iter().all(|s| s.is_active()));
    // Todas na mesma unit
    assert!(sessions.iter().all(|s| s.unit_id == unit_id));

    // Cada mesa tem exatamente uma sessão
    for (i, &table) in tables.iter().enumerate() {
        let found = find_active_by_table(&sessions, table);
        assert_eq!(found.map(|s| s.id), Some(sessions[i].id));
    }
}
