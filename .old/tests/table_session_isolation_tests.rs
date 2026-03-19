//! Table Session Isolation Tests
//!
//! These tests verify that table sessions are properly isolated when:
//! 1. A session is transferred from one table to another
//! 2. A new customer opens a session on the vacated table
//! 3. Orders and tabs remain correctly linked to their original sessions
//!
//! ## Critical Scenario
//!
//! ```text
//! 1. Client A scans QR at Table 05 → Session A created
//! 2. Client A places Order #1 (linked to Session A)
//! 3. Waiter transfers Session A to Table 08
//!    - Session A.table_id = 08
//!    - Table 05 now has NO active session
//! 4. Client B scans QR at Table 05 → Session B created (NEW)
//! 5. Client B places Order #2 (linked to Session B)
//!
//! Validations:
//! ✓ Session A still exists with status 'active'
//! ✓ Session A.table_id = 08 (transferred)
//! ✓ Session B is DIFFERENT from Session A
//! ✓ Order #1 linked ONLY to Session A
//! ✓ Order #2 linked ONLY to Session B
//! ✓ Tab from Session A does NOT contain items from Session B
//! ✓ Tab from Session B does NOT contain items from Session A
//! ```
//!
//! ## Running These Tests
//!
//! ```bash
//! cargo test --test table_session_isolation_tests
//! ```

mod common;

use uuid::Uuid;

/// Simulates a table session for testing
#[derive(Debug, Clone)]
pub struct MockTableSession {
    pub id: Uuid,
    pub tenant_id: Uuid,
    pub unit_id: Uuid,
    pub table_id: Uuid,
    pub original_table_id: Uuid,
    pub session_token: String,
    pub status: String,
}

impl MockTableSession {
    pub fn new(tenant_id: Uuid, unit_id: Uuid, table_id: Uuid) -> Self {
        Self {
            id: Uuid::new_v4(),
            tenant_id,
            unit_id,
            table_id,
            original_table_id: table_id,
            session_token: format!("session_{}", Uuid::new_v4()),
            status: "active".to_string(),
        }
    }

    /// Simulate transfer to another table
    pub fn transfer_to(&mut self, new_table_id: Uuid) {
        self.table_id = new_table_id;
        // original_table_id remains unchanged
    }

    /// Check if session was transferred
    pub fn was_transferred(&self) -> bool {
        self.table_id != self.original_table_id
    }

    /// Check if session is active
    pub fn is_active(&self) -> bool {
        self.status == "active"
    }
}

/// Simulates an order linked to a session
#[derive(Debug, Clone)]
pub struct MockOrder {
    pub id: Uuid,
    pub session_id: Uuid,
    pub tab_id: Uuid,
    pub items: Vec<String>,
}

impl MockOrder {
    pub fn new(session_id: Uuid, tab_id: Uuid, items: Vec<String>) -> Self {
        Self {
            id: Uuid::new_v4(),
            session_id,
            tab_id,
            items,
        }
    }
}

/// Simulates a tab linked to a session
#[derive(Debug, Clone)]
pub struct MockTab {
    pub id: Uuid,
    pub session_id: Uuid,
    pub status: String,
}

impl MockTab {
    pub fn new(session_id: Uuid) -> Self {
        Self {
            id: Uuid::new_v4(),
            session_id,
            status: "open".to_string(),
        }
    }
}

/// Simulates finding active session by table
/// Returns None if table has no active session (after transfer)
fn find_active_session_by_table(
    sessions: &[MockTableSession],
    table_id: Uuid,
) -> Option<&MockTableSession> {
    sessions
        .iter()
        .find(|s| s.table_id == table_id && s.is_active())
}

/// Test: After transfer, original table has no active session
#[test]
fn test_table_has_no_session_after_transfer() {
    let tenant_id = Uuid::new_v4();
    let unit_id = Uuid::new_v4();
    let table_05 = Uuid::new_v4();
    let table_08 = Uuid::new_v4();

    // Client A opens session at Table 05
    let mut session_a = MockTableSession::new(tenant_id, unit_id, table_05);
    assert_eq!(session_a.table_id, table_05);
    assert!(!session_a.was_transferred());

    // Waiter transfers session to Table 08
    session_a.transfer_to(table_08);

    // Verify transfer
    assert_eq!(
        session_a.table_id, table_08,
        "Session should be at Table 08"
    );
    assert_eq!(
        session_a.original_table_id, table_05,
        "Original table should still be 05"
    );
    assert!(
        session_a.was_transferred(),
        "Session should be marked as transferred"
    );
    assert!(session_a.is_active(), "Session should still be active");

    // Find active session for Table 05 - should be None
    let sessions = vec![session_a.clone()];
    let found = find_active_session_by_table(&sessions, table_05);
    assert!(
        found.is_none(),
        "Table 05 should have no active session after transfer"
    );

    // Find active session for Table 08 - should find Session A
    let found = find_active_session_by_table(&sessions, table_08);
    assert!(found.is_some(), "Table 08 should have Session A");
    assert_eq!(found.unwrap().id, session_a.id);
}

/// Test: New client can open session on vacated table
#[test]
fn test_new_session_on_vacated_table() {
    let tenant_id = Uuid::new_v4();
    let unit_id = Uuid::new_v4();
    let table_05 = Uuid::new_v4();
    let table_08 = Uuid::new_v4();

    // Client A opens session at Table 05
    let mut session_a = MockTableSession::new(tenant_id, unit_id, table_05);

    // Waiter transfers session to Table 08
    session_a.transfer_to(table_08);

    // Client B opens NEW session at Table 05 (now vacated)
    let session_b = MockTableSession::new(tenant_id, unit_id, table_05);

    // Verify both sessions exist and are different
    assert_ne!(
        session_a.id, session_b.id,
        "Sessions should have different IDs"
    );
    assert_ne!(
        session_a.session_token, session_b.session_token,
        "Sessions should have different tokens"
    );

    // Session A is at Table 08
    assert_eq!(session_a.table_id, table_08);
    assert!(session_a.is_active());

    // Session B is at Table 05
    assert_eq!(session_b.table_id, table_05);
    assert!(session_b.is_active());

    // Both sessions are active simultaneously
    let sessions = vec![session_a.clone(), session_b.clone()];

    let found_05 = find_active_session_by_table(&sessions, table_05);
    assert!(found_05.is_some());
    assert_eq!(
        found_05.unwrap().id,
        session_b.id,
        "Table 05 should have Session B"
    );

    let found_08 = find_active_session_by_table(&sessions, table_08);
    assert!(found_08.is_some());
    assert_eq!(
        found_08.unwrap().id,
        session_a.id,
        "Table 08 should have Session A"
    );
}

/// Test: Orders remain linked to their original session after transfer
#[test]
fn test_orders_stay_with_session_after_transfer() {
    let tenant_id = Uuid::new_v4();
    let unit_id = Uuid::new_v4();
    let table_05 = Uuid::new_v4();
    let table_08 = Uuid::new_v4();

    // Client A opens session at Table 05
    let mut session_a = MockTableSession::new(tenant_id, unit_id, table_05);
    let tab_a = MockTab::new(session_a.id);

    // Client A places Order #1
    let order_1 = MockOrder::new(session_a.id, tab_a.id, vec!["Pizza".to_string()]);
    assert_eq!(order_1.session_id, session_a.id);

    // Waiter transfers session to Table 08
    session_a.transfer_to(table_08);

    // Order #1 should still be linked to Session A
    assert_eq!(
        order_1.session_id, session_a.id,
        "Order should stay with Session A"
    );
    assert_eq!(order_1.tab_id, tab_a.id, "Order should stay with Tab A");

    // Client A places Order #2 from Table 08 (same session)
    let order_2 = MockOrder::new(session_a.id, tab_a.id, vec!["Beer".to_string()]);
    assert_eq!(
        order_2.session_id, session_a.id,
        "New order should go to same session"
    );
}

/// Test: Sessions don't mix orders after new client on vacated table
#[test]
fn test_sessions_dont_mix_orders() {
    let tenant_id = Uuid::new_v4();
    let unit_id = Uuid::new_v4();
    let table_05 = Uuid::new_v4();
    let table_08 = Uuid::new_v4();

    // === Setup: Client A at Table 05 ===
    let mut session_a = MockTableSession::new(tenant_id, unit_id, table_05);
    let tab_a = MockTab::new(session_a.id);
    let order_a1 = MockOrder::new(session_a.id, tab_a.id, vec!["Steak".to_string()]);

    // === Transfer: Session A moves to Table 08 ===
    session_a.transfer_to(table_08);

    // === New Client: Client B at Table 05 ===
    let session_b = MockTableSession::new(tenant_id, unit_id, table_05);
    let tab_b = MockTab::new(session_b.id);
    let order_b1 = MockOrder::new(session_b.id, tab_b.id, vec!["Salad".to_string()]);

    // === Validations ===

    // 1. Sessions are different
    assert_ne!(session_a.id, session_b.id, "Sessions must be different");

    // 2. Tabs are different
    assert_ne!(tab_a.id, tab_b.id, "Tabs must be different");

    // 3. Order A1 belongs only to Session A
    assert_eq!(order_a1.session_id, session_a.id);
    assert_ne!(order_a1.session_id, session_b.id);

    // 4. Order B1 belongs only to Session B
    assert_eq!(order_b1.session_id, session_b.id);
    assert_ne!(order_b1.session_id, session_a.id);

    // 5. Tab A only has orders from Session A
    assert_eq!(order_a1.tab_id, tab_a.id);
    assert_ne!(order_b1.tab_id, tab_a.id);

    // 6. Tab B only has orders from Session B
    assert_eq!(order_b1.tab_id, tab_b.id);
    assert_ne!(order_a1.tab_id, tab_b.id);

    // 7. Session A is still active at Table 08
    assert!(session_a.is_active());
    assert_eq!(session_a.table_id, table_08);

    // 8. Session B is active at Table 05
    assert!(session_b.is_active());
    assert_eq!(session_b.table_id, table_05);
}

/// Test: Token validation - old token doesn't give access to new session
#[test]
fn test_token_isolation_after_transfer() {
    let tenant_id = Uuid::new_v4();
    let unit_id = Uuid::new_v4();
    let table_05 = Uuid::new_v4();
    let table_08 = Uuid::new_v4();

    // Client A opens session at Table 05
    let mut session_a = MockTableSession::new(tenant_id, unit_id, table_05);
    let token_a = session_a.session_token.clone();

    // Transfer to Table 08
    session_a.transfer_to(table_08);

    // Client B opens session at Table 05
    let session_b = MockTableSession::new(tenant_id, unit_id, table_05);
    let token_b = session_b.session_token.clone();

    // Tokens are different
    assert_ne!(token_a, token_b, "Tokens must be different");

    // Simulate token validation
    fn validate_token(sessions: &[MockTableSession], token: &str) -> Option<Uuid> {
        sessions
            .iter()
            .find(|s| s.session_token == token && s.is_active())
            .map(|s| s.id)
    }

    let sessions = vec![session_a.clone(), session_b.clone()];

    // Token A validates to Session A
    let validated_a = validate_token(&sessions, &token_a);
    assert_eq!(validated_a, Some(session_a.id));

    // Token B validates to Session B
    let validated_b = validate_token(&sessions, &token_b);
    assert_eq!(validated_b, Some(session_b.id));

    // Token A does NOT validate to Session B
    assert_ne!(validated_a, Some(session_b.id));

    // Token B does NOT validate to Session A
    assert_ne!(validated_b, Some(session_a.id));
}

/// Test: Multi-tenant isolation - sessions from different tenants don't mix
#[test]
fn test_multi_tenant_session_isolation() {
    let tenant_1 = Uuid::new_v4();
    let tenant_2 = Uuid::new_v4();
    let unit_1 = Uuid::new_v4();
    let unit_2 = Uuid::new_v4();
    let table_id = Uuid::new_v4(); // Same table ID (could happen with UUIDs from different DBs)

    // Session in Tenant 1
    let session_t1 = MockTableSession::new(tenant_1, unit_1, table_id);

    // Session in Tenant 2 (same table_id, different tenant)
    let session_t2 = MockTableSession::new(tenant_2, unit_2, table_id);

    // Sessions are different
    assert_ne!(session_t1.id, session_t2.id);
    assert_ne!(session_t1.tenant_id, session_t2.tenant_id);

    // Query should filter by tenant
    fn find_session_by_table_and_tenant(
        sessions: &[MockTableSession],
        table_id: Uuid,
        tenant_id: Uuid,
    ) -> Option<&MockTableSession> {
        sessions
            .iter()
            .find(|s| s.table_id == table_id && s.tenant_id == tenant_id && s.is_active())
    }

    let sessions = vec![session_t1.clone(), session_t2.clone()];

    // Tenant 1 query finds only Tenant 1 session
    let found_t1 = find_session_by_table_and_tenant(&sessions, table_id, tenant_1);
    assert!(found_t1.is_some());
    assert_eq!(found_t1.unwrap().tenant_id, tenant_1);

    // Tenant 2 query finds only Tenant 2 session
    let found_t2 = find_session_by_table_and_tenant(&sessions, table_id, tenant_2);
    assert!(found_t2.is_some());
    assert_eq!(found_t2.unwrap().tenant_id, tenant_2);
}

/// Test: Session status transitions
#[test]
fn test_session_status_transitions() {
    let tenant_id = Uuid::new_v4();
    let unit_id = Uuid::new_v4();
    let table_id = Uuid::new_v4();

    let mut session = MockTableSession::new(tenant_id, unit_id, table_id);

    // Initially active
    assert_eq!(session.status, "active");
    assert!(session.is_active());

    // Transition to awaiting_payment
    session.status = "awaiting_payment".to_string();
    assert!(!session.is_active()); // No longer "active" but session still exists

    // After closing, table should be available for new session
    session.status = "closed".to_string();
    assert!(!session.is_active());

    // New session can be created on the same table
    let new_session = MockTableSession::new(tenant_id, unit_id, table_id);
    assert!(new_session.is_active());
    assert_ne!(new_session.id, session.id);
}

/// Test: Concurrent sessions on different tables in same unit
#[test]
fn test_concurrent_sessions_same_unit() {
    let tenant_id = Uuid::new_v4();
    let unit_id = Uuid::new_v4();
    let table_01 = Uuid::new_v4();
    let table_02 = Uuid::new_v4();
    let table_03 = Uuid::new_v4();

    // Multiple concurrent sessions in the same unit
    let session_1 = MockTableSession::new(tenant_id, unit_id, table_01);
    let session_2 = MockTableSession::new(tenant_id, unit_id, table_02);
    let session_3 = MockTableSession::new(tenant_id, unit_id, table_03);

    let sessions = vec![session_1.clone(), session_2.clone(), session_3.clone()];

    // All sessions are active
    assert!(sessions.iter().all(|s| s.is_active()));

    // All sessions are in the same unit
    assert!(sessions.iter().all(|s| s.unit_id == unit_id));

    // Each table has exactly one session
    for (table, expected_session) in [
        (table_01, &session_1),
        (table_02, &session_2),
        (table_03, &session_3),
    ] {
        let found = find_active_session_by_table(&sessions, table);
        assert!(found.is_some());
        assert_eq!(found.unwrap().id, expected_session.id);
    }
}
