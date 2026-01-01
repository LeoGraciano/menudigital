//! Tables Server Functions
//!
//! Server functions for table management (waiter panel).

use dioxus::prelude::*;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

use menudigital_shared::models::tab::{TabResponse, TabStatus, TabType};
use menudigital_shared::models::table::{
    OpenSessionRequest, TableResponse, TableSessionSummary, TableStatus,
};

/// Get all tables for a unit
#[server(GetTables)]
pub async fn get_tables(unit_id: String) -> Result<Vec<TableResponse>, ServerFnError> {
    // TODO: Replace with actual database query
    // For now, return mock data

    let tables = vec![
        TableResponse {
            id: "table-1".to_string(),
            unit_id: unit_id.clone(),
            number: 1,
            name: Some("Janela".to_string()),
            capacity: 4,
            status: TableStatus::Occupied,
            position_x: Some(0),
            position_y: Some(0),
            active_session: Some(TableSessionSummary {
                session_id: "session-1".to_string(),
                tab_id: "tab-1".to_string(),
                tab_status: TabStatus::Open,
                customer_name: Some("João Silva".to_string()),
                customer_count: 3,
                started_at: "2024-12-31T18:30:00Z".to_string(),
                total_amount: dec!(145.50),
                pending_orders: 1,
            }),
        },
        TableResponse {
            id: "table-2".to_string(),
            unit_id: unit_id.clone(),
            number: 2,
            name: None,
            capacity: 2,
            status: TableStatus::Available,
            position_x: Some(1),
            position_y: Some(0),
            active_session: None,
        },
        TableResponse {
            id: "table-3".to_string(),
            unit_id: unit_id.clone(),
            number: 3,
            name: Some("Varanda".to_string()),
            capacity: 6,
            status: TableStatus::Occupied,
            position_x: Some(2),
            position_y: Some(0),
            active_session: Some(TableSessionSummary {
                session_id: "session-2".to_string(),
                tab_id: "tab-2".to_string(),
                tab_status: TabStatus::Open,
                customer_name: None,
                customer_count: 5,
                started_at: "2024-12-31T19:00:00Z".to_string(),
                total_amount: dec!(287.00),
                pending_orders: 0,
            }),
        },
        TableResponse {
            id: "table-4".to_string(),
            unit_id: unit_id.clone(),
            number: 4,
            name: None,
            capacity: 4,
            status: TableStatus::Reserved,
            position_x: Some(0),
            position_y: Some(1),
            active_session: None,
        },
        TableResponse {
            id: "table-5".to_string(),
            unit_id: unit_id.clone(),
            number: 5,
            name: None,
            capacity: 2,
            status: TableStatus::Available,
            position_x: Some(1),
            position_y: Some(1),
            active_session: None,
        },
        TableResponse {
            id: "table-6".to_string(),
            unit_id: unit_id.clone(),
            number: 6,
            name: Some("Canto".to_string()),
            capacity: 8,
            status: TableStatus::Inactive,
            position_x: Some(2),
            position_y: Some(1),
            active_session: None,
        },
        TableResponse {
            id: "table-7".to_string(),
            unit_id: unit_id.clone(),
            number: 7,
            name: None,
            capacity: 4,
            status: TableStatus::Available,
            position_x: Some(0),
            position_y: Some(2),
            active_session: None,
        },
        TableResponse {
            id: "table-8".to_string(),
            unit_id: unit_id.clone(),
            number: 8,
            name: None,
            capacity: 4,
            status: TableStatus::Occupied,
            position_x: Some(1),
            position_y: Some(2),
            active_session: Some(TableSessionSummary {
                session_id: "session-3".to_string(),
                tab_id: "tab-3".to_string(),
                tab_status: TabStatus::AwaitingPayment,
                customer_name: Some("Maria Santos".to_string()),
                customer_count: 2,
                started_at: "2024-12-31T17:45:00Z".to_string(),
                total_amount: dec!(98.00),
                pending_orders: 0,
            }),
        },
    ];

    Ok(tables)
}

/// Get a single table by ID
#[server(GetTable)]
pub async fn get_table(table_id: String) -> Result<TableResponse, ServerFnError> {
    // TODO: Replace with actual database query
    let tables = get_tables("unit-1".to_string()).await?;

    tables
        .into_iter()
        .find(|t| t.id == table_id)
        .ok_or_else(|| ServerFnError::new("Table not found"))
}

/// Open a new session on a table
#[server(OpenTableSession)]
pub async fn open_table_session(
    table_id: String,
    request: OpenSessionRequest,
) -> Result<TableResponse, ServerFnError> {
    // TODO: Replace with actual database operation
    // This would:
    // 1. Check if table is available
    // 2. Create a new session
    // 3. Create a new tab linked to the session
    // 4. Update table status to Occupied

    // For now, return mock updated table
    Ok(TableResponse {
        id: table_id,
        unit_id: "unit-1".to_string(),
        number: 2,
        name: None,
        capacity: 2,
        status: TableStatus::Occupied,
        position_x: Some(1),
        position_y: Some(0),
        active_session: Some(TableSessionSummary {
            session_id: "session-new".to_string(),
            tab_id: "tab-new".to_string(),
            tab_status: TabStatus::Open,
            customer_name: request.customer_name,
            customer_count: request.customer_count,
            started_at: "2024-12-31T20:00:00Z".to_string(),
            total_amount: dec!(0),
            pending_orders: 0,
        }),
    })
}

/// Close a session on a table (move to payment)
#[server(CloseTableSession)]
pub async fn close_table_session(table_id: String) -> Result<TableResponse, ServerFnError> {
    // TODO: Replace with actual database operation
    // This would:
    // 1. Check if all orders are delivered
    // 2. Update tab status to AwaitingPayment
    // 3. Keep table as Occupied until payment is complete

    Ok(TableResponse {
        id: table_id,
        unit_id: "unit-1".to_string(),
        number: 1,
        name: Some("Janela".to_string()),
        capacity: 4,
        status: TableStatus::Occupied,
        position_x: Some(0),
        position_y: Some(0),
        active_session: Some(TableSessionSummary {
            session_id: "session-1".to_string(),
            tab_id: "tab-1".to_string(),
            tab_status: TabStatus::AwaitingPayment,
            customer_name: Some("João Silva".to_string()),
            customer_count: 3,
            started_at: "2024-12-31T18:30:00Z".to_string(),
            total_amount: dec!(145.50),
            pending_orders: 0,
        }),
    })
}

/// Free a table after payment
#[server(FreeTable)]
pub async fn free_table(table_id: String) -> Result<TableResponse, ServerFnError> {
    // TODO: Replace with actual database operation
    // This would:
    // 1. Mark tab as Paid
    // 2. Close the session
    // 3. Update table status to Available

    Ok(TableResponse {
        id: table_id,
        unit_id: "unit-1".to_string(),
        number: 1,
        name: Some("Janela".to_string()),
        capacity: 4,
        status: TableStatus::Available,
        position_x: Some(0),
        position_y: Some(0),
        active_session: None,
    })
}

/// Get tab for a table's active session
#[server(GetTableTab)]
pub async fn get_table_tab(table_id: String) -> Result<Option<TabResponse>, ServerFnError> {
    // TODO: Replace with actual database query
    let table = get_table(table_id).await?;

    if let Some(session) = table.active_session {
        Ok(Some(TabResponse {
            id: session.tab_id,
            unit_id: table.unit_id,
            tab_type: TabType::Session,
            status: session.tab_status,
            customer_name: session.customer_name,
            customer_count: session.customer_count,
            subtotal: session.total_amount,
            discount_amount: dec!(0),
            service_charge: dec!(0),
            total: session.total_amount,
            created_at: session.started_at.clone(),
            updated_at: session.started_at,
            table_id: Some(table.id),
            table_number: Some(table.number),
            table_name: table.name,
            orders_count: 3,
            pending_orders: session.pending_orders,
        }))
    } else {
        Ok(None)
    }
}

/// Get tables summary statistics
#[server(GetTablesSummary)]
pub async fn get_tables_summary(unit_id: String) -> Result<TablesSummary, ServerFnError> {
    let tables = get_tables(unit_id).await?;

    let total = tables.len() as i32;
    let available = tables
        .iter()
        .filter(|t| t.status == TableStatus::Available)
        .count() as i32;
    let occupied = tables
        .iter()
        .filter(|t| t.status == TableStatus::Occupied)
        .count() as i32;
    let reserved = tables
        .iter()
        .filter(|t| t.status == TableStatus::Reserved)
        .count() as i32;
    let inactive = tables
        .iter()
        .filter(|t| t.status == TableStatus::Inactive)
        .count() as i32;

    let awaiting_payment = tables
        .iter()
        .filter(|t| {
            t.active_session
                .as_ref()
                .map(|s| s.tab_status == TabStatus::AwaitingPayment)
                .unwrap_or(false)
        })
        .count() as i32;

    let with_pending_orders = tables
        .iter()
        .filter(|t| {
            t.active_session
                .as_ref()
                .map(|s| s.pending_orders > 0)
                .unwrap_or(false)
        })
        .count() as i32;

    let total_revenue: Decimal = tables
        .iter()
        .filter_map(|t| t.active_session.as_ref())
        .map(|s| s.total_amount)
        .sum();

    Ok(TablesSummary {
        total,
        available,
        occupied,
        reserved,
        inactive,
        awaiting_payment,
        with_pending_orders,
        total_revenue,
    })
}

/// Summary statistics for tables
#[derive(Debug, Clone, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct TablesSummary {
    pub total: i32,
    pub available: i32,
    pub occupied: i32,
    pub reserved: i32,
    pub inactive: i32,
    pub awaiting_payment: i32,
    pub with_pending_orders: i32,
    pub total_revenue: Decimal,
}
