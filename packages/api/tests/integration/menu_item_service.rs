//! Integration tests for Menu Item Service
//!
//! Tests the business logic layer for menu item operations.
//! Requires a running PostgreSQL instance with fixtures loaded.
//!
//! Run: cargo test -p api --test integration_tests integration::menu_item_service

use api::models::menu_item::{
    CreateMenuItemRequest, MenuItemQuery, UpdateMenuItemRequest,
};
use api::services::menu_item_service as menu_item_svc;
use rust_decimal::Decimal;
use sqlx::PgPool;
use uuid::Uuid;

use crate::common::{create_test_pool, get_test_tenant_id};

// ============================================================================
// Test Data Helpers
// ============================================================================

async fn get_category_id(pool: &PgPool, tenant_id: Uuid) -> Uuid {
    let row: (Uuid,) = sqlx::query_as(
        "SELECT id FROM categories WHERE tenant_id = $1 AND is_active = true LIMIT 1",
    )
    .bind(tenant_id)
    .fetch_one(pool)
    .await
    .expect("Should have category");
    row.0
}

async fn get_existing_menu_item_id(pool: &PgPool, tenant_id: Uuid) -> Uuid {
    let row: (Uuid,) = sqlx::query_as(
        "SELECT id FROM menu_items WHERE tenant_id = $1 LIMIT 1",
    )
    .bind(tenant_id)
    .fetch_one(pool)
    .await
    .expect("Should have menu item");
    row.0
}

// ============================================================================
// Create Menu Item Tests
// ============================================================================

#[tokio::test]
async fn test_create_menu_item_success() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;
    let category_id = get_category_id(&pool, tenant_id).await;

    let req = CreateMenuItemRequest {
        category_id,
        internal_code: Some(format!("TEST{:03}", Uuid::new_v4().as_u128() % 1000)),
        name_pt: "Test Item".to_string(),
        name_en: Some("Test Item EN".to_string()),
        description_pt: Some("A test item description".to_string()),
        description_en: None,
        short_description_pt: None,
        short_description_en: None,
        price: Decimal::new(1990, 2),
        promotional_price: None,
        image_url: None,
        additional_images: None,
        prep_time_minutes: Some(15),
        calories: Some(500),
        nutritional_info: None,
        allergens: None,
        is_featured: Some(false),
        is_available: Some(true),
        display_order: None,
        destination: Some("kitchen".to_string()),
        tags: None,
    };

    let result = menu_item_svc::create_menu_item(&pool, tenant_id, req).await;

    assert!(
        result.is_ok(),
        "Should create menu item: {:?}",
        result.err()
    );

    let (item, _tags) = result.unwrap();
    assert_eq!(item.name_pt, "Test Item");
    assert_eq!(item.price, Decimal::new(1990, 2));
    assert_eq!(item.destination, "kitchen");
}

#[tokio::test]
async fn test_create_menu_item_with_promotional_price() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;
    let category_id = get_category_id(&pool, tenant_id).await;

    let req = CreateMenuItemRequest {
        category_id,
        internal_code: Some(format!("TEST{:03}", Uuid::new_v4().as_u128() % 1000)),
        name_pt: "Item with Promo".to_string(),
        name_en: None,
        description_pt: None,
        description_en: None,
        short_description_pt: None,
        short_description_en: None,
        price: Decimal::new(2990, 2),
        promotional_price: Some(Decimal::new(1990, 2)),
        image_url: None,
        additional_images: None,
        prep_time_minutes: None,
        calories: None,
        nutritional_info: None,
        allergens: None,
        is_featured: None,
        is_available: None,
        display_order: None,
        destination: Some("bar".to_string()),
        tags: None,
    };

    let result = menu_item_svc::create_menu_item(&pool, tenant_id, req).await;

    assert!(
        result.is_ok(),
        "Should create menu item with promo: {:?}",
        result.err()
    );

    let (item, _) = result.unwrap();
    assert!(item.promotional_price.is_some());
    assert!(item.promotional_price.unwrap() < item.price);
}

#[tokio::test]
async fn test_create_menu_item_empty_name_fails() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;
    let category_id = get_category_id(&pool, tenant_id).await;

    let req = CreateMenuItemRequest {
        category_id,
        internal_code: None,
        name_pt: "   ".to_string(),
        name_en: None,
        description_pt: None,
        description_en: None,
        short_description_pt: None,
        short_description_en: None,
        price: Decimal::new(1990, 2),
        promotional_price: None,
        image_url: None,
        additional_images: None,
        prep_time_minutes: None,
        calories: None,
        nutritional_info: None,
        allergens: None,
        is_featured: None,
        is_available: None,
        display_order: None,
        destination: None,
        tags: None,
    };

    let result = menu_item_svc::create_menu_item(&pool, tenant_id, req).await;

    assert!(result.is_err(), "Should fail with empty name");
}

#[tokio::test]
async fn test_create_menu_item_zero_price_fails() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;
    let category_id = get_category_id(&pool, tenant_id).await;

    let req = CreateMenuItemRequest {
        category_id,
        internal_code: None,
        name_pt: "Test Item".to_string(),
        name_en: None,
        description_pt: None,
        description_en: None,
        short_description_pt: None,
        short_description_en: None,
        price: Decimal::ZERO,
        promotional_price: None,
        image_url: None,
        additional_images: None,
        prep_time_minutes: None,
        calories: None,
        nutritional_info: None,
        allergens: None,
        is_featured: None,
        is_available: None,
        display_order: None,
        destination: None,
        tags: None,
    };

    let result = menu_item_svc::create_menu_item(&pool, tenant_id, req).await;

    assert!(result.is_err(), "Should fail with zero price");
}

#[tokio::test]
async fn test_create_menu_item_negative_price_fails() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;
    let category_id = get_category_id(&pool, tenant_id).await;

    let req = CreateMenuItemRequest {
        category_id,
        internal_code: None,
        name_pt: "Test Item".to_string(),
        name_en: None,
        description_pt: None,
        description_en: None,
        short_description_pt: None,
        short_description_en: None,
        price: Decimal::new(-100, 2),
        promotional_price: None,
        image_url: None,
        additional_images: None,
        prep_time_minutes: None,
        calories: None,
        nutritional_info: None,
        allergens: None,
        is_featured: None,
        is_available: None,
        display_order: None,
        destination: None,
        tags: None,
    };

    let result = menu_item_svc::create_menu_item(&pool, tenant_id, req).await;

    assert!(result.is_err(), "Should fail with negative price");
}

#[tokio::test]
async fn test_create_menu_item_promo_higher_than_price_fails() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;
    let category_id = get_category_id(&pool, tenant_id).await;

    let req = CreateMenuItemRequest {
        category_id,
        internal_code: None,
        name_pt: "Test Item".to_string(),
        name_en: None,
        description_pt: None,
        description_en: None,
        short_description_pt: None,
        short_description_en: None,
        price: Decimal::new(1990, 2),
        promotional_price: Some(Decimal::new(2990, 2)),
        image_url: None,
        additional_images: None,
        prep_time_minutes: None,
        calories: None,
        nutritional_info: None,
        allergens: None,
        is_featured: None,
        is_available: None,
        display_order: None,
        destination: None,
        tags: None,
    };

    let result = menu_item_svc::create_menu_item(&pool, tenant_id, req).await;

    assert!(
        result.is_err(),
        "Should fail when promo price is higher than regular price"
    );
}

#[tokio::test]
async fn test_create_menu_item_invalid_destination_fails() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;
    let category_id = get_category_id(&pool, tenant_id).await;

    let req = CreateMenuItemRequest {
        category_id,
        internal_code: None,
        name_pt: "Test Item".to_string(),
        name_en: None,
        description_pt: None,
        description_en: None,
        short_description_pt: None,
        short_description_en: None,
        price: Decimal::new(1990, 2),
        promotional_price: None,
        image_url: None,
        additional_images: None,
        prep_time_minutes: None,
        calories: None,
        nutritional_info: None,
        allergens: None,
        is_featured: None,
        is_available: None,
        display_order: None,
        destination: Some("invalid_destination".to_string()),
        tags: None,
    };

    let result = menu_item_svc::create_menu_item(&pool, tenant_id, req).await;

    assert!(result.is_err(), "Should fail with invalid destination");
}

#[tokio::test]
async fn test_create_menu_item_nonexistent_category_fails() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;

    let req = CreateMenuItemRequest {
        category_id: Uuid::new_v4(),
        internal_code: None,
        name_pt: "Test Item".to_string(),
        name_en: None,
        description_pt: None,
        description_en: None,
        short_description_pt: None,
        short_description_en: None,
        price: Decimal::new(1990, 2),
        promotional_price: None,
        image_url: None,
        additional_images: None,
        prep_time_minutes: None,
        calories: None,
        nutritional_info: None,
        allergens: None,
        is_featured: None,
        is_available: None,
        display_order: None,
        destination: None,
        tags: None,
    };

    let result = menu_item_svc::create_menu_item(&pool, tenant_id, req).await;

    assert!(result.is_err(), "Should fail with non-existent category");
}

#[tokio::test]
async fn test_create_menu_item_duplicate_internal_code_fails() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;
    let category_id = get_category_id(&pool, tenant_id).await;

    let existing_code: Option<String> = sqlx::query_scalar(
        "SELECT internal_code FROM menu_items WHERE tenant_id = $1 AND internal_code IS NOT NULL LIMIT 1",
    )
    .bind(tenant_id)
    .fetch_optional(&pool)
    .await
    .expect("Should query menu items");

    if let Some(code) = existing_code {
        let req = CreateMenuItemRequest {
            category_id,
            internal_code: Some(code),
            name_pt: "Duplicate Code Test".to_string(),
            name_en: None,
            description_pt: None,
            description_en: None,
            short_description_pt: None,
            short_description_en: None,
            price: Decimal::new(1990, 2),
            promotional_price: None,
            image_url: None,
            additional_images: None,
            prep_time_minutes: None,
            calories: None,
            nutritional_info: None,
            allergens: None,
            is_featured: None,
            is_available: None,
            display_order: None,
            destination: None,
            tags: None,
        };

        let result = menu_item_svc::create_menu_item(&pool, tenant_id, req).await;

        assert!(result.is_err(), "Should fail with duplicate internal code");
    } else {
        println!("No internal codes in fixtures - skipping test");
    }
}

// ============================================================================
// Get Menu Item Tests
// ============================================================================

#[tokio::test]
async fn test_get_menu_item_success() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;
    let item_id = get_existing_menu_item_id(&pool, tenant_id).await;

    let result = menu_item_svc::get_menu_item(&pool, item_id, tenant_id).await;

    assert!(result.is_ok(), "Should get menu item: {:?}", result.err());

    let item = result.unwrap();
    assert_eq!(item.id, item_id);
}

#[tokio::test]
async fn test_get_menu_item_nonexistent_fails() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;

    let result = menu_item_svc::get_menu_item(&pool, Uuid::new_v4(), tenant_id).await;

    assert!(result.is_err(), "Should fail with non-existent item");
}

#[tokio::test]
async fn test_get_menu_item_wrong_tenant_fails() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;
    let item_id = get_existing_menu_item_id(&pool, tenant_id).await;

    let result = menu_item_svc::get_menu_item(&pool, item_id, Uuid::new_v4()).await;

    assert!(result.is_err(), "Should fail with wrong tenant");
}

// ============================================================================
// List Menu Items Tests
// ============================================================================

#[tokio::test]
async fn test_list_menu_items_success() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;

    let query = MenuItemQuery::default();
    let result = menu_item_svc::list_menu_items(&pool, tenant_id, query).await;

    assert!(result.is_ok(), "Should list menu items: {:?}", result.err());

    let response = result.unwrap();
    assert!(response.total >= 0);
    assert!(response.items.len() <= 100);
}

#[tokio::test]
async fn test_list_menu_items_with_pagination() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;

    let query = MenuItemQuery {
        limit: Some(5),
        offset: Some(0),
        ..Default::default()
    };
    let result = menu_item_svc::list_menu_items(&pool, tenant_id, query).await;

    assert!(
        result.is_ok(),
        "Should list with pagination: {:?}",
        result.err()
    );

    let response = result.unwrap();
    assert!(response.items.len() <= 5);
    assert_eq!(response.limit, 5);
}

#[tokio::test]
async fn test_list_menu_items_by_category() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;
    let category_id = get_category_id(&pool, tenant_id).await;

    let result = menu_item_svc::list_menu_items_by_category(
        &pool,
        tenant_id,
        category_id,
        false,
    )
    .await;

    assert!(
        result.is_ok(),
        "Should list by category: {:?}",
        result.err()
    );

    let items = result.unwrap();
    for item in &items {
        assert_eq!(item.category_id, category_id);
    }
}

#[tokio::test]
async fn test_list_menu_items_available_only() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;
    let category_id = get_category_id(&pool, tenant_id).await;

    let result = menu_item_svc::list_menu_items_by_category(
        &pool,
        tenant_id,
        category_id,
        true,
    )
    .await;

    assert!(
        result.is_ok(),
        "Should list available only: {:?}",
        result.err()
    );

    let items = result.unwrap();
    for item in &items {
        assert!(item.is_available, "All items should be available");
    }
}

#[tokio::test]
async fn test_list_featured_items() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;

    let result = menu_item_svc::list_featured_items(&pool, tenant_id).await;

    assert!(
        result.is_ok(),
        "Should list featured items: {:?}",
        result.err()
    );

    let items = result.unwrap();
    for item in &items {
        assert!(item.is_featured, "All items should be featured");
    }
}

// ============================================================================
// Search Menu Items Tests
// ============================================================================

#[tokio::test]
async fn test_search_menu_items_success() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;

    let item_name: Option<String> = sqlx::query_scalar(
        "SELECT name_pt FROM menu_items WHERE tenant_id = $1 LIMIT 1",
    )
    .bind(tenant_id)
    .fetch_optional(&pool)
    .await
    .expect("Should query menu items");

    if let Some(name) = item_name {
        let search_term = &name[..name.len().min(3)];
        let result = menu_item_svc::search_menu_items(&pool, tenant_id, search_term, 10).await;

        assert!(
            result.is_ok(),
            "Should search menu items: {:?}",
            result.err()
        );
    } else {
        println!("No menu items in fixtures - skipping test");
    }
}

#[tokio::test]
async fn test_search_menu_items_empty_term_fails() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;

    let result = menu_item_svc::search_menu_items(&pool, tenant_id, "   ", 10).await;

    assert!(result.is_err(), "Should fail with empty search term");
}

// ============================================================================
// Update Menu Item Tests
// ============================================================================

#[tokio::test]
async fn test_update_menu_item_name() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;
    let item_id = get_existing_menu_item_id(&pool, tenant_id).await;

    let req = UpdateMenuItemRequest {
        category_id: None,
        internal_code: None,
        name_pt: Some("Updated Name".to_string()),
        name_en: None,
        description_pt: None,
        description_en: None,
        short_description_pt: None,
        short_description_en: None,
        price: None,
        promotional_price: None,
        image_url: None,
        additional_images: None,
        prep_time_minutes: None,
        calories: None,
        nutritional_info: None,
        allergens: None,
        is_featured: None,
        display_order: None,
        destination: None,
        tags: None,
    };

    let result = menu_item_svc::update_menu_item(&pool, item_id, tenant_id, req).await;

    assert!(
        result.is_ok(),
        "Should update menu item: {:?}",
        result.err()
    );

    let (item, _) = result.unwrap();
    assert_eq!(item.name_pt, "Updated Name");
}

#[tokio::test]
async fn test_update_menu_item_price() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;
    let item_id = get_existing_menu_item_id(&pool, tenant_id).await;

    let req = UpdateMenuItemRequest {
        category_id: None,
        internal_code: None,
        name_pt: None,
        name_en: None,
        description_pt: None,
        description_en: None,
        short_description_pt: None,
        short_description_en: None,
        price: Some(Decimal::new(3990, 2)),
        promotional_price: None,
        image_url: None,
        additional_images: None,
        prep_time_minutes: None,
        calories: None,
        nutritional_info: None,
        allergens: None,
        is_featured: None,
        display_order: None,
        destination: None,
        tags: None,
    };

    let result = menu_item_svc::update_menu_item(&pool, item_id, tenant_id, req).await;

    assert!(result.is_ok(), "Should update price: {:?}", result.err());

    let (item, _) = result.unwrap();
    assert_eq!(item.price, Decimal::new(3990, 2));
}

#[tokio::test]
async fn test_update_menu_item_empty_name_fails() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;
    let item_id = get_existing_menu_item_id(&pool, tenant_id).await;

    let req = UpdateMenuItemRequest {
        category_id: None,
        internal_code: None,
        name_pt: Some("   ".to_string()),
        name_en: None,
        description_pt: None,
        description_en: None,
        short_description_pt: None,
        short_description_en: None,
        price: None,
        promotional_price: None,
        image_url: None,
        additional_images: None,
        prep_time_minutes: None,
        calories: None,
        nutritional_info: None,
        allergens: None,
        is_featured: None,
        display_order: None,
        destination: None,
        tags: None,
    };

    let result = menu_item_svc::update_menu_item(&pool, item_id, tenant_id, req).await;

    assert!(result.is_err(), "Should fail with empty name");
}

#[tokio::test]
async fn test_update_menu_item_zero_price_fails() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;
    let item_id = get_existing_menu_item_id(&pool, tenant_id).await;

    let req = UpdateMenuItemRequest {
        category_id: None,
        internal_code: None,
        name_pt: None,
        name_en: None,
        description_pt: None,
        description_en: None,
        short_description_pt: None,
        short_description_en: None,
        price: Some(Decimal::ZERO),
        promotional_price: None,
        image_url: None,
        additional_images: None,
        prep_time_minutes: None,
        calories: None,
        nutritional_info: None,
        allergens: None,
        is_featured: None,
        display_order: None,
        destination: None,
        tags: None,
    };

    let result = menu_item_svc::update_menu_item(&pool, item_id, tenant_id, req).await;

    assert!(result.is_err(), "Should fail with zero price");
}

// ============================================================================
// Availability Tests
// ============================================================================

#[tokio::test]
async fn test_set_availability_true() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;
    let item_id = get_existing_menu_item_id(&pool, tenant_id).await;

    let result = menu_item_svc::set_availability(&pool, item_id, tenant_id, true).await;

    assert!(result.is_ok(), "Should set availability: {:?}", result.err());

    let item = result.unwrap();
    assert!(item.is_available);
}

#[tokio::test]
async fn test_set_availability_false() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;
    let item_id = get_existing_menu_item_id(&pool, tenant_id).await;

    let result = menu_item_svc::set_availability(&pool, item_id, tenant_id, false).await;

    assert!(result.is_ok(), "Should set availability: {:?}", result.err());

    let item = result.unwrap();
    assert!(!item.is_available);
}

// ============================================================================
// Featured Tests
// ============================================================================

#[tokio::test]
async fn test_set_featured_true() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;
    let item_id = get_existing_menu_item_id(&pool, tenant_id).await;

    let result = menu_item_svc::set_featured(&pool, item_id, tenant_id, true).await;

    assert!(result.is_ok(), "Should set featured: {:?}", result.err());

    let item = result.unwrap();
    assert!(item.is_featured);
}

// ============================================================================
// Stats Tests
// ============================================================================

#[tokio::test]
async fn test_get_menu_item_stats() {
    let pool = create_test_pool().await;
    let tenant_id = get_test_tenant_id(&pool).await;

    let result = menu_item_svc::get_menu_item_stats(&pool, tenant_id).await;

    assert!(result.is_ok(), "Should get stats: {:?}", result.err());

    let stats = result.unwrap();
    assert_eq!(
        stats.total,
        stats.available + stats.unavailable,
        "Total should equal available + unavailable"
    );
}

// ============================================================================
// Tenant Isolation Tests
// ============================================================================

#[tokio::test]
async fn test_tenant_isolation_menu_items() {
    let pool = create_test_pool().await;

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

    let item_a: Option<Uuid> = sqlx::query_as(
        "SELECT id FROM menu_items WHERE tenant_id = $1 LIMIT 1",
    )
    .bind(tenant_a)
    .fetch_optional(&pool)
    .await
    .expect("Should query menu items")
    .map(|(id,)| id);

    if let Some(item_id) = item_a {
        let result = menu_item_svc::get_menu_item(&pool, item_id, tenant_b).await;

        assert!(
            result.is_err(),
            "Tenant B should not see Tenant A's menu items"
        );
    } else {
        println!("No menu items for tenant A - skipping test");
    }
}
