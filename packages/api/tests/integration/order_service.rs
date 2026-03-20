//! Integration tests for Order Service
//!
//! Tests the business logic layer for order operations.
//! Requires a running PostgreSQL instance with fixtures loaded.
//!
//! Run: cargo test -p api --test integration_tests integration::order_service

use api::models::{
    CancelOrderRequest, CreateOrderItemInput, CreateOrderRequest, OrderFilter,
    UpdateOrderItemRequest, UpdateOrderStatusRequest,
};
use api::services::order_service::OrderService;
use rust_decimal::Decimal;
use sqlx::{PgPool, Postgres};
use uuid::Uuid;

use crate::common::{create_test_pool, get_test_tenant_id};

// ============================================================================
// Test Data Helpers
// ============================================================================

async fn get_test_user_id(pool: &PgPool, tenant_id: Uuid) -> Uuid {
    let row: (Uuid,) = sqlx::query_as(
        "SELECT id FROM users WHERE tenant_id = $1 AND is_active = true LIMIT 1",
    )
    .bind(tenant_id)
    .fetch_one(pool)
    .await
    .expect("Should have test user");
    row.0
}

async fn get_open_tab_id(pool: &PgPool, tenant_id: Uuid) -> Uuid {
    let row: (Uuid,) = sqlx::query_as(
        "SELECT id FROM tabs WHERE tenant_id = $1 AND status = 'open' LIMIT 1",
    )
    .bind(tenant_id)
    .fetch_one(pool)
    .await
    .expect("Should have open tab");
    row.0
}

async fn get_available_menu_item_id(pool: &PgPool, tenant_id: Uuid) -> Uuid {
    let row: (Uuid,) = sqlx::query_as(
        "SELECT id FROM menu_items WHERE tenant_id = $1 AND is_available = true LIMIT 1",
    )
    .bind(tenant_id)
    .fetch_one(pool)
    .await
    .expect("Should have available menu item");
    row.0
}

async fn get_available_menu_item_for_destination(
    pool: &PgPool,
    tenant_id: Uuid,
    destination: &str,
) -> Uuid {
    let row: (Uuid,) = sqlx::query_as(
        "SELECT id FROM menu_items WHERE tenant_id = $1 AND is_available = true AND destination = $2 LIMIT 1",
    )
    .bind(tenant_id)
    .bind(destination)
    .fetch_one(pool)
    .await
    .expect("Should have available menu item for destination");
    row.0
}

// ============================================================================
// Create Order Tests
// ============================================================================

#[tokio::test]
async fn test_create_order_success() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;
    let user_id = get_test_user_id(&pool, tenant_id).await;
    let tab_id = get_open_tab_id(&pool, tenant_id).await;
    let menu_item_id = get_available_menu_item_id(&pool, tenant_id).await;

    let req = CreateOrderRequest {
        items: vec![CreateOrderItemInput {
            menu_item_id,
            quantity: 2,
            notes: Some("Well done".to_string()),
            customizations: None,
        }],
        customer_name: Some("Test Customer".to_string()),
        notes: Some("Table for 4".to_string()),
    };

    let result = OrderService::create_order(&pool, tab_id, tenant_id, user_id, req).await;

    assert!(
        result.is_ok(),
        "Should create order successfully: {:?}",
        result.err()
    );

    let order_response = result.unwrap();
    assert_eq!(order_response.order.tab_id, Some(tab_id));
    assert_eq!(order_response.items.len(), 1);
    assert_eq!(order_response.items[0].quantity, 2);
}

#[tokio::test]
async fn test_create_order_empty_items_fails() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;
    let user_id = get_test_user_id(&pool, tenant_id).await;
    let tab_id = get_open_tab_id(&pool, tenant_id).await;

    let req = CreateOrderRequest {
        items: vec![],
        customer_name: None,
        notes: None,
    };

    let result = OrderService::create_order(&pool, tab_id, tenant_id, user_id, req).await;

    assert!(
        result.is_err(),
        "Should fail with empty items"
    );
}

#[tokio::test]
async fn test_create_order_invalid_quantity_fails() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;
    let user_id = get_test_user_id(&pool, tenant_id).await;
    let tab_id = get_open_tab_id(&pool, tenant_id).await;
    let menu_item_id = get_available_menu_item_id(&pool, tenant_id).await;

    let req = CreateOrderRequest {
        items: vec![CreateOrderItemInput {
            menu_item_id,
            quantity: 0,
            notes: None,
            customizations: None,
        }],
        customer_name: None,
        notes: None,
    };

    let result = OrderService::create_order(&pool, tab_id, tenant_id, user_id, req).await;

    assert!(
        result.is_err(),
        "Should fail with zero quantity"
    );
}

#[tokio::test]
async fn test_create_order_nonexistent_tab_fails() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;
    let user_id = get_test_user_id(&pool, tenant_id).await;
    let menu_item_id = get_available_menu_item_id(&pool, tenant_id).await;

    let req = CreateOrderRequest {
        items: vec![CreateOrderItemInput {
            menu_item_id,
            quantity: 1,
            notes: None,
            customizations: None,
        }],
        customer_name: None,
        notes: None,
    };

    let result = OrderService::create_order(
        &pool,
        Uuid::new_v4(), // Non-existent tab
        tenant_id,
        user_id,
        req,
    )
    .await;

    assert!(
        result.is_err(),
        "Should fail with non-existent tab"
    );
}

#[tokio::test]
async fn test_create_order_unavailable_menu_item_fails() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;
    let user_id = get_test_user_id(&pool, tenant_id).await;
    let tab_id = get_open_tab_id(&pool, tenant_id).await;

    // Get an unavailable menu item
    let unavailable_item: Option<Uuid> = sqlx::query_as(
        "SELECT id FROM menu_items WHERE tenant_id = $1 AND is_available = false LIMIT 1",
    )
    .bind(tenant_id)
    .fetch_optional(&pool)
    .await
    .expect("Should query menu items")
    .map(|(id,)| id);

    if let Some(menu_item_id) = unavailable_item {
        let req = CreateOrderRequest {
            items: vec![CreateOrderItemInput {
                menu_item_id,
                quantity: 1,
                notes: None,
                customizations: None,
            }],
            customer_name: None,
            notes: None,
        };

        let result =
            OrderService::create_order(&pool, tab_id, tenant_id, user_id, req).await;

        assert!(
            result.is_err(),
            "Should fail with unavailable menu item"
        );
    } else {
        println!("No unavailable menu items in fixtures - skipping test");
    }
}

#[tokio::test]
async fn test_create_order_multiple_items() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;
    let user_id = get_test_user_id(&pool, tenant_id).await;
    let tab_id = get_open_tab_id(&pool, tenant_id).await;

    let kitchen_item = get_available_menu_item_for_destination(&pool, tenant_id, "kitchen").await;
    let bar_item = get_available_menu_item_for_destination(&pool, tenant_id, "bar").await;

    let req = CreateOrderRequest {
        items: vec![
            CreateOrderItemInput {
                menu_item_id: kitchen_item,
                quantity: 1,
                notes: Some("For kitchen".to_string()),
                customizations: None,
            },
            CreateOrderItemInput {
                menu_item_id: bar_item,
                quantity: 3,
                notes: Some("For bar".to_string()),
                customizations: None,
            },
        ],
        customer_name: None,
        notes: None,
    };

    let result = OrderService::create_order(&pool, tab_id, tenant_id, user_id, req).await;

    assert!(
        result.is_ok(),
        "Should create order with multiple items: {:?}",
        result.err()
    );

    let order_response = result.unwrap();
    assert_eq!(order_response.items.len(), 2);
}

#[tokio::test]
async fn test_create_order_updates_tab_subtotal() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;
    let user_id = get_test_user_id(&pool, tenant_id).await;
    let tab_id = get_open_tab_id(&pool, tenant_id).await;
    let menu_item_id = get_available_menu_item_id(&pool, tenant_id).await;

    // Get initial tab subtotal
    let initial: (Decimal,) = sqlx::query_as(
        "SELECT subtotal FROM tabs WHERE id = $1",
    )
    .bind(tab_id)
    .fetch_one(&pool)
    .await
    .expect("Should get initial tab");

    let req = CreateOrderRequest {
        items: vec![CreateOrderItemInput {
            menu_item_id,
            quantity: 1,
            notes: None,
            customizations: None,
        }],
        customer_name: None,
        notes: None,
    };

    OrderService::create_order(&pool, tab_id, tenant_id, user_id, req)
        .await
        .expect("Should create order");

    // Verify tab subtotal was updated
    let final_tab: (Decimal,) = sqlx::query_as(
        "SELECT subtotal FROM tabs WHERE id = $1",
    )
    .bind(tab_id)
    .fetch_one(&pool)
    .await
    .expect("Should get final tab");

    assert_ne!(
        initial.0, final_tab.0,
        "Tab subtotal should be updated after order"
    );
}

// ============================================================================
// Get Order Tests
// ============================================================================

#[tokio::test]
async fn test_get_order_success() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;

    // Get an existing order from fixtures
    let existing_order: Option<(Uuid,)> = sqlx::query_as(
        "SELECT id FROM orders WHERE tenant_id = $1 LIMIT 1",
    )
    .bind(tenant_id)
    .fetch_optional(&pool)
    .await
    .expect("Should query orders");

    if let Some((order_id,)) = existing_order {
        let result = OrderService::get_order(&pool, order_id, tenant_id).await;

        assert!(
            result.is_ok(),
            "Should get order: {:?}",
            result.err()
        );

        let order_response = result.unwrap();
        assert_eq!(order_response.order.id, order_id);
    } else {
        println!("No orders in fixtures - skipping test");
    }
}

#[tokio::test]
async fn test_get_order_nonexistent_fails() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;

    let result = OrderService::get_order(&pool, Uuid::new_v4(), tenant_id).await;

    assert!(
        result.is_err(),
        "Should fail with non-existent order"
    );
}

#[tokio::test]
async fn test_get_order_wrong_tenant_fails() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;

    // Get an existing order
    let existing_order: Option<(Uuid,)> = sqlx::query_as(
        "SELECT id FROM orders WHERE tenant_id = $1 LIMIT 1",
    )
    .bind(tenant_id)
    .fetch_optional(&pool)
    .await
    .expect("Should query orders");

    if let Some((order_id,)) = existing_order {
        // Try to get with different tenant
        let result = OrderService::get_order(&pool, order_id, Uuid::new_v4()).await;

        assert!(
            result.is_err(),
            "Should fail with wrong tenant"
        );
    } else {
        println!("No orders in fixtures - skipping test");
    }
}

// ============================================================================
// List Orders by Tab Tests
// ============================================================================

#[tokio::test]
async fn test_list_by_tab_success() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;
    let tab_id = get_open_tab_id(&pool, tenant_id).await;

    let result = OrderService::list_by_tab(
        &pool,
        tab_id,
        tenant_id,
        OrderFilter::default(),
    )
    .await;

    assert!(
        result.is_ok(),
        "Should list orders by tab: {:?}",
        result.err()
    );

    let list_response = result.unwrap();
    assert!(list_response.pagination.total >= 0);
}

#[tokio::test]
async fn test_list_by_tab_with_pagination() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;
    let tab_id = get_open_tab_id(&pool, tenant_id).await;

    let filter = OrderFilter {
        limit: Some(5),
        offset: Some(0),
        status: None,
        destination: None,
    };

    let result = OrderService::list_by_tab(&pool, tab_id, tenant_id, filter).await;

    assert!(
        result.is_ok(),
        "Should list orders with pagination: {:?}",
        result.err()
    );

    let list_response = result.unwrap();
    assert!(list_response.orders.len() <= 5);
    assert_eq!(list_response.pagination.limit, 5);
}

// ============================================================================
// Update Order Status Tests
// ============================================================================

#[tokio::test]
async fn test_update_status_pending_to_confirmed() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;

    // Find a pending order or create one
    let pending_order: Option<Uuid> = sqlx::query_as(
        "SELECT id FROM orders WHERE tenant_id = $1 AND status = 'pending' LIMIT 1",
    )
    .bind(tenant_id)
    .fetch_optional(&pool)
    .await
    .expect("Should query orders")
    .map(|(id,)| id);

    if let Some(order_id) = pending_order {
        let result = OrderService::update_status(
            &pool,
            order_id,
            tenant_id,
            "waiter",
            UpdateOrderStatusRequest {
                status: "confirmed".to_string(),
            },
        )
        .await;

        assert!(
            result.is_ok(),
            "Should update status from pending to confirmed: {:?}",
            result.err()
        );

        let updated = result.unwrap();
        assert_eq!(updated.status, "confirmed");
    } else {
        println!("No pending orders in fixtures - skipping test");
    }
}

#[tokio::test]
async fn test_update_status_confirmed_to_preparing() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;

    // Find a confirmed order
    let confirmed_order: Option<Uuid> = sqlx::query_as(
        "SELECT id FROM orders WHERE tenant_id = $1 AND status = 'confirmed' LIMIT 1",
    )
    .bind(tenant_id)
    .fetch_optional(&pool)
    .await
    .expect("Should query orders")
    .map(|(id,)| id);

    if let Some(order_id) = confirmed_order {
        let result = OrderService::update_status(
            &pool,
            order_id,
            tenant_id,
            "kitchen",
            UpdateOrderStatusRequest {
                status: "preparing".to_string(),
            },
        )
        .await;

        assert!(
            result.is_ok(),
            "Should update status from confirmed to preparing: {:?}",
            result.err()
        );
    } else {
        println!("No confirmed orders in fixtures - skipping test");
    }
}

#[tokio::test]
async fn test_update_status_invalid_transition_fails() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;

    // Find a confirmed order (more stable state than pending)
    let confirmed_order: Option<Uuid> = sqlx::query_as(
        "SELECT id FROM orders WHERE tenant_id = $1 AND status = 'confirmed' LIMIT 1",
    )
    .bind(tenant_id)
    .fetch_optional(&pool)
    .await
    .expect("Should query orders")
    .map(|(id,)| id);

    if let Some(order_id) = confirmed_order {
        // Try invalid transition: confirmed -> delivered (must go through preparing and ready first)
        let result = OrderService::update_status(
            &pool,
            order_id,
            tenant_id,
            "waiter",
            UpdateOrderStatusRequest {
                status: "delivered".to_string(),
            },
        )
        .await;

        assert!(
            result.is_err(),
            "Should fail with invalid transition confirmed -> delivered"
        );
    } else {
        println!("No confirmed orders in fixtures - skipping test");
    }
}

#[tokio::test]
async fn test_update_status_wrong_role_fails() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;

    // Find a confirmed order
    let confirmed_order: Option<Uuid> = sqlx::query_as(
        "SELECT id FROM orders WHERE tenant_id = $1 AND status = 'confirmed' LIMIT 1",
    )
    .bind(tenant_id)
    .fetch_optional(&pool)
    .await
    .expect("Should query orders")
    .map(|(id,)| id);

    if let Some(order_id) = confirmed_order {
        // Try to update status with wrong role (cashier can't confirm orders)
        let result = OrderService::update_status(
            &pool,
            order_id,
            tenant_id,
            "cashier",
            UpdateOrderStatusRequest {
                status: "preparing".to_string(),
            },
        )
        .await;

        assert!(
            result.is_err(),
            "Should fail with wrong role"
        );
    } else {
        println!("No confirmed orders in fixtures - skipping test");
    }
}

#[tokio::test]
async fn test_update_status_confirmed_to_ready() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;

    // Find a pending order (to ensure we control the initial state)
    let pending_order: Option<Uuid> = sqlx::query_as(
        "SELECT id FROM orders WHERE tenant_id = $1 AND status = 'pending' LIMIT 1",
    )
    .bind(tenant_id)
    .fetch_optional(&pool)
    .await
    .expect("Should query orders")
    .map(|(id,)| id);

    if let Some(order_id) = pending_order {
        // First confirm it
        let result = OrderService::update_status(
            &pool,
            order_id,
            tenant_id,
            "waiter",
            UpdateOrderStatusRequest {
                status: "confirmed".to_string(),
            },
        )
        .await;
        
        assert!(result.is_ok(), "Should confirm order first");
        let confirmed = result.unwrap();
        assert_eq!(confirmed.status, "confirmed");

        // Then try to go directly to ready (should fail - must go through preparing)
        let result = OrderService::update_status(
            &pool,
            order_id,
            tenant_id,
            "kitchen",
            UpdateOrderStatusRequest {
                status: "ready".to_string(),
            },
        )
        .await;

        assert!(
            result.is_err(),
            "Should fail - cannot skip preparing status"
        );
    } else {
        println!("No pending orders in fixtures - skipping test");
    }
}

// ============================================================================
// Cancel Order Tests
// ============================================================================

#[tokio::test]
async fn test_cancel_order_success() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;

    // Find a pending order
    let pending_order: Option<Uuid> = sqlx::query_as(
        "SELECT id FROM orders WHERE tenant_id = $1 AND status = 'pending' LIMIT 1",
    )
    .bind(tenant_id)
    .fetch_optional(&pool)
    .await
    .expect("Should query orders")
    .map(|(id,)| id);

    if let Some(order_id) = pending_order {
        let result = OrderService::cancel_order(
            &pool,
            order_id,
            tenant_id,
            "manager",
            CancelOrderRequest {
                reason: Some("Customer changed mind".to_string()),
            },
        )
        .await;

        assert!(
            result.is_ok(),
            "Should cancel order: {:?}",
            result.err()
        );

        let cancelled = result.unwrap();
        assert_eq!(cancelled.status, "cancelled");
    } else {
        println!("No pending orders in fixtures - skipping test");
    }
}

#[tokio::test]
async fn test_cancel_order_wrong_role_fails() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;

    // Find a pending order
    let pending_order: Option<Uuid> = sqlx::query_as(
        "SELECT id FROM orders WHERE tenant_id = $1 AND status = 'pending' LIMIT 1",
    )
    .bind(tenant_id)
    .fetch_optional(&pool)
    .await
    .expect("Should query orders")
    .map(|(id,)| id);

    if let Some(order_id) = pending_order {
        // Try to cancel with waiter role (should fail - need manager)
        let result = OrderService::cancel_order(
            &pool,
            order_id,
            tenant_id,
            "waiter",
            CancelOrderRequest {
                reason: Some("Test".to_string()),
            },
        )
        .await;

        assert!(
            result.is_err(),
            "Should fail with waiter role"
        );
    } else {
        println!("No pending orders in fixtures - skipping test");
    }
}

#[tokio::test]
async fn test_cancel_delivered_order_fails() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;

    // Find a delivered order
    let delivered_order: Option<Uuid> = sqlx::query_as(
        "SELECT id FROM orders WHERE tenant_id = $1 AND status = 'delivered' LIMIT 1",
    )
    .bind(tenant_id)
    .fetch_optional(&pool)
    .await
    .expect("Should query orders")
    .map(|(id,)| id);

    if let Some(order_id) = delivered_order {
        let result = OrderService::cancel_order(
            &pool,
            order_id,
            tenant_id,
            "tenant_admin",
            CancelOrderRequest {
                reason: Some("Test".to_string()),
            },
        )
        .await;

        assert!(
            result.is_err(),
            "Should fail to cancel delivered order"
        );
    } else {
        println!("No delivered orders in fixtures - skipping test");
    }
}

// ============================================================================
// Update Order Item Tests
// ============================================================================

#[tokio::test]
async fn test_update_item_quantity() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;

    // Find a pending order with items
    let order_with_items: Option<(Uuid, Uuid)> = sqlx::query_as(
        r#"
        SELECT o.id, oi.id
        FROM orders o
        JOIN order_items oi ON oi.order_id = o.id
        WHERE o.tenant_id = $1 AND o.status = 'pending' AND oi.status = 'pending'
        LIMIT 1
        "#,
    )
    .bind(tenant_id)
    .fetch_optional(&pool)
    .await
    .expect("Should query order items")
    .map(|(o, i)| (o, i));

    if let Some((order_id, item_id)) = order_with_items {
        let result = OrderService::update_item(
            &pool,
            order_id,
            item_id,
            tenant_id,
            UpdateOrderItemRequest {
                quantity: Some(5),
                notes: None,
            },
        )
        .await;

        assert!(
            result.is_ok(),
            "Should update item quantity: {:?}",
            result.err()
        );

        let updated = result.unwrap();
        assert_eq!(updated.quantity, 5);
    } else {
        println!("No pending order items in fixtures - skipping test");
    }
}

#[tokio::test]
async fn test_update_item_zero_quantity_fails() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;

    // Find a pending order with items
    let order_with_items: Option<(Uuid, Uuid)> = sqlx::query_as(
        r#"
        SELECT o.id, oi.id
        FROM orders o
        JOIN order_items oi ON oi.order_id = o.id
        WHERE o.tenant_id = $1 AND o.status = 'pending' AND oi.status = 'pending'
        LIMIT 1
        "#,
    )
    .bind(tenant_id)
    .fetch_optional(&pool)
    .await
    .expect("Should query order items")
    .map(|(o, i)| (o, i));

    if let Some((order_id, item_id)) = order_with_items {
        let result = OrderService::update_item(
            &pool,
            order_id,
            item_id,
            tenant_id,
            UpdateOrderItemRequest {
                quantity: Some(0),
                notes: None,
            },
        )
        .await;

        assert!(
            result.is_err(),
            "Should fail with zero quantity"
        );
    } else {
        println!("No pending order items in fixtures - skipping test");
    }
}

#[tokio::test]
async fn test_update_preparing_item_fails() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;

    // Find an order item that is being prepared
    let preparing_item: Option<(Uuid, Uuid)> = sqlx::query_as(
        r#"
        SELECT o.id, oi.id
        FROM orders o
        JOIN order_items oi ON oi.order_id = o.id
        WHERE o.tenant_id = $1 AND oi.status = 'preparing'
        LIMIT 1
        "#,
    )
    .bind(tenant_id)
    .fetch_optional(&pool)
    .await
    .expect("Should query order items")
    .map(|(o, i)| (o, i));

    if let Some((order_id, item_id)) = preparing_item {
        let result = OrderService::update_item(
            &pool,
            order_id,
            item_id,
            tenant_id,
            UpdateOrderItemRequest {
                quantity: Some(3),
                notes: None,
            },
        )
        .await;

        assert!(
            result.is_err(),
            "Should fail when updating preparing item"
        );
    } else {
        println!("No preparing order items in fixtures - skipping test");
    }
}

// ============================================================================
// Cancel Order Item Tests
// ============================================================================

#[tokio::test]
async fn test_cancel_item_success() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;

    // Find a pending order with items
    let order_with_items: Option<(Uuid, Uuid)> = sqlx::query_as(
        r#"
        SELECT o.id, oi.id
        FROM orders o
        JOIN order_items oi ON oi.order_id = o.id
        WHERE o.tenant_id = $1 AND o.status = 'pending' AND oi.status = 'pending'
        LIMIT 1
        "#,
    )
    .bind(tenant_id)
    .fetch_optional(&pool)
    .await
    .expect("Should query order items")
    .map(|(o, i)| (o, i));

    if let Some((order_id, item_id)) = order_with_items {
        let result = OrderService::cancel_item(&pool, order_id, item_id, tenant_id, "manager").await;

        assert!(
            result.is_ok(),
            "Should cancel item: {:?}",
            result.err()
        );

        let cancelled = result.unwrap();
        assert_eq!(cancelled.status, "cancelled");
    } else {
        println!("No pending order items in fixtures - skipping test");
    }
}

#[tokio::test]
async fn test_cancel_item_wrong_role_fails() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;

    // Find a pending order with items
    let order_with_items: Option<(Uuid, Uuid)> = sqlx::query_as(
        r#"
        SELECT o.id, oi.id
        FROM orders o
        JOIN order_items oi ON oi.order_id = o.id
        WHERE o.tenant_id = $1 AND o.status = 'pending' AND oi.status = 'pending'
        LIMIT 1
        "#,
    )
    .bind(tenant_id)
    .fetch_optional(&pool)
    .await
    .expect("Should query order items")
    .map(|(o, i)| (o, i));

    if let Some((order_id, item_id)) = order_with_items {
        let result = OrderService::cancel_item(&pool, order_id, item_id, tenant_id, "waiter").await;

        assert!(
            result.is_err(),
            "Should fail with waiter role"
        );
    } else {
        println!("No pending order items in fixtures - skipping test");
    }
}

#[tokio::test]
async fn test_cancel_delivered_item_fails() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;

    // Find a delivered item
    let delivered_item: Option<(Uuid, Uuid)> = sqlx::query_as(
        r#"
        SELECT o.id, oi.id
        FROM orders o
        JOIN order_items oi ON oi.order_id = o.id
        WHERE o.tenant_id = $1 AND oi.status = 'delivered'
        LIMIT 1
        "#,
    )
    .bind(tenant_id)
    .fetch_optional(&pool)
    .await
    .expect("Should query order items")
    .map(|(o, i)| (o, i));

    if let Some((order_id, item_id)) = delivered_item {
        let result = OrderService::cancel_item(&pool, order_id, item_id, tenant_id, "manager").await;

        assert!(
            result.is_err(),
            "Should fail to cancel delivered item"
        );
    } else {
        println!("No delivered order items in fixtures - skipping test");
    }
}

// ============================================================================
// Tenant Isolation Tests
// ============================================================================

#[tokio::test]
async fn test_tenant_isolation_orders() {
    let pool = create_test_pool().await;

    // Get two different tenants
    let tenants: Vec<(Uuid,)> =
        sqlx::query_as("SELECT id FROM tenants ORDER BY created_at LIMIT 2")
            .fetch_all(&pool)
            .await
            .expect("Should list tenants");

    if tenants.len() < 2 {
        println!("Need at least 2 tenants to test isolation - skipping");
        return;
    }

    let tenant_a = tenants[0].0;
    let tenant_b = tenants[1].0;

    // Get an order from tenant A
    let order_a: Option<Uuid> = sqlx::query_as(
        "SELECT id FROM orders WHERE tenant_id = $1 LIMIT 1",
    )
    .bind(tenant_a)
    .fetch_optional(&pool)
    .await
    .expect("Should query orders")
    .map(|(id,)| id);

    if let Some(order_id) = order_a {
        // Try to get tenant A's order with tenant B's ID
        let result = OrderService::get_order(&pool, order_id, tenant_b).await;

        assert!(
            result.is_err(),
            "Tenant B should not see Tenant A's orders"
        );
    } else {
        println!("No orders for tenant A - skipping test");
    }
}
