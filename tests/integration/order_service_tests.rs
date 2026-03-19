//! Testes de Integração - Order Service
//!
//! Testa a lógica de negócio do OrderService:
//! 1. Criação de pedidos
//! 2. Validações de negócio
//! 3. Transições de status
//! 4. Cancelamento
//!
//! Seguindo padrão Dioxus 0.7 com feature flags.

#[cfg(feature = "server")]
mod server_tests {
    use crate::common::server_helpers::create_test_pool;
    use menudigital::server::functions::auth::LoginResponse;
    use menudigital::server::functions::auth::login;
    use menudigital::server::models::order::UpdateOrderStatusRequest;
    use menudigital::server::repositories::tab_repository::{CreateTabParams, TabRepository};
    use menudigital::server::services::order_service::OrderService;
    use menudigital::shared::models::order::{CreateOrderItemRequest, CreateOrderRequest, OrderStatus};
    use menudigital::shared::models::tab::TabType;
    use dioxus::prelude::*;
    use sqlx::PgPool;
    use uuid::Uuid;

    /// Teste: Criar pedido válido
    #[tokio::test]
    async fn test_create_order_valid() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");

        // Login
        let waiter_login: LoginResponse =
            login("pedro@bomsabor.com".to_string(), "Test@123".to_string())
                .await
                .expect("Should login");

        let tenant_id =
            Uuid::parse_str("11111111-1111-1111-1111-111111111111").expect("Valid tenant ID");
        let unit_id =
            Uuid::parse_str("aaaa1111-1111-1111-1111-111111111111").expect("Valid unit ID");

        // Criar tab
        let tab = TabRepository::create(
            &pool,
            CreateTabParams {
                tenant_id,
                unit_id,
                session_id: None,
                tab_number: "ORDER-TEST-001".to_string(),
                tab_type: TabType::Standalone,
                customer_name: "Cliente Test".to_string(),
                customer_phone: None,
                customer_document: None,
                current_table_id: None,
                current_area_id: None,
                minimum_consumption: rust_decimal::Decimal::ZERO,
            },
        )
        .await
        .expect("Should create tab");

        // Buscar item do menu
        let menu_items = menudigital::server::repositories::menu_item_repository::find_by_tenant(
            &pool, tenant_id, None,
        )
        .await
        .expect("Should find menu items");

        let menu_item = menu_items.first().expect("Should have menu item");

        // Criar pedido
        let order = OrderService::create_order(
            &pool,
            tab.id,
            tenant_id,
            waiter_login.user.id,
            CreateOrderRequest {
                tab_id: tab.id.to_string(),
                items: vec![CreateOrderItemRequest {
                    menu_item_id: menu_item.id.to_string(),
                    quantity: 2,
                    notes: Some("Sem cebola".to_string()),
                }],
                notes: Some("Urgente".to_string()),
                customer_name: None,
            },
        )
        .await
        .expect("Should create order");

        assert_eq!(order.items.len(), 1);
        assert_eq!(order.items[0].quantity, 2);
        assert_eq!(order.order.status, OrderStatus::Pending.to_string());
    }

    /// Teste: Criar pedido sem itens deve falhar
    #[tokio::test]
    async fn test_create_order_empty_items() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");

        let waiter_login: LoginResponse =
            login("pedro@bomsabor.com".to_string(), "Test@123".to_string())
                .await
                .expect("Should login");

        let tenant_id =
            Uuid::parse_str("11111111-1111-1111-1111-111111111111").expect("Valid tenant ID");
        let unit_id =
            Uuid::parse_str("aaaa1111-1111-1111-1111-111111111111").expect("Valid unit ID");

        let tab = TabRepository::create(
            &pool,
            CreateTabParams {
                tenant_id,
                unit_id,
                session_id: None,
                tab_number: "ORDER-TEST-002".to_string(),
                tab_type: TabType::Standalone,
                customer_name: "Cliente Test".to_string(),
                customer_phone: None,
                customer_document: None,
                current_table_id: None,
                current_area_id: None,
                minimum_consumption: rust_decimal::Decimal::ZERO,
            },
        )
        .await
        .expect("Should create tab");

        // Tentar criar pedido sem itens
        let result = OrderService::create_order(
            &pool,
            tab.id,
            tenant_id,
            waiter_login.user.id,
            CreateOrderRequest {
                tab_id: tab.id.to_string(),
                items: vec![],
                notes: None,
                customer_name: None,
            },
        )
        .await;

        assert!(result.is_err(), "Should fail with empty items");
    }

    /// Teste: Atualizar status de pedido
    #[tokio::test]
    async fn test_update_order_status() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");

        let waiter_login: LoginResponse =
            login("pedro@bomsabor.com".to_string(), "Test@123".to_string())
                .await
                .expect("Should login");

        let tenant_id =
            Uuid::parse_str("11111111-1111-1111-1111-111111111111").expect("Valid tenant ID");
        let unit_id =
            Uuid::parse_str("aaaa1111-1111-1111-1111-111111111111").expect("Valid unit ID");

        // Criar tab e pedido
        let tab = TabRepository::create(
            &pool,
            CreateTabParams {
                tenant_id,
                unit_id,
                session_id: None,
                tab_number: "ORDER-TEST-003".to_string(),
                tab_type: TabType::Standalone,
                customer_name: "Cliente Test".to_string(),
                customer_phone: None,
                customer_document: None,
                current_table_id: None,
                current_area_id: None,
                minimum_consumption: rust_decimal::Decimal::ZERO,
            },
        )
        .await
        .expect("Should create tab");

        let menu_items = menudigital::server::repositories::menu_item_repository::find_by_tenant(
            &pool, tenant_id, None,
        )
        .await
        .expect("Should find menu items");

        let menu_item = menu_items.first().expect("Should have menu item");

        let order = OrderService::create_order(
            &pool,
            tab.id,
            tenant_id,
            waiter_login.user.id,
            CreateOrderRequest {
                tab_id: tab.id.to_string(),
                items: vec![CreateOrderItemRequest {
                    menu_item_id: menu_item.id.to_string(),
                    quantity: 1,
                    notes: None,
                }],
                notes: None,
                customer_name: None,
            },
        )
        .await
        .expect("Should create order");

        // Confirmar pedido
        let confirmed = OrderService::update_status(
            &pool,
            order.order.id,
            tenant_id,
            "waiter",
            UpdateOrderStatusRequest {
                status: OrderStatus::Confirmed.to_string(),
            },
        )
        .await
        .expect("Should confirm order");

        assert_eq!(confirmed.status, OrderStatus::Confirmed.to_string());
    }

    /// Teste: Transição inválida de status deve falhar
    #[tokio::test]
    async fn test_invalid_status_transition() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");

        let waiter_login: LoginResponse =
            login("pedro@bomsabor.com".to_string(), "Test@123".to_string())
                .await
                .expect("Should login");

        let tenant_id =
            Uuid::parse_str("11111111-1111-1111-1111-111111111111").expect("Valid tenant ID");
        let unit_id =
            Uuid::parse_str("aaaa1111-1111-1111-1111-111111111111").expect("Valid unit ID");

        // Criar tab e pedido
        let tab = TabRepository::create(
            &pool,
            CreateTabParams {
                tenant_id,
                unit_id,
                session_id: None,
                tab_number: "ORDER-TEST-004".to_string(),
                tab_type: TabType::Standalone,
                customer_name: "Cliente Test".to_string(),
                customer_phone: None,
                customer_document: None,
                current_table_id: None,
                current_area_id: None,
                minimum_consumption: rust_decimal::Decimal::ZERO,
            },
        )
        .await
        .expect("Should create tab");

        let menu_items = menudigital::server::repositories::menu_item_repository::find_by_tenant(
            &pool, tenant_id, None,
        )
        .await
        .expect("Should find menu items");

        let menu_item = menu_items.first().expect("Should have menu item");

        let order = OrderService::create_order(
            &pool,
            tab.id,
            tenant_id,
            waiter_login.user.id,
            CreateOrderRequest {
                tab_id: tab.id.to_string(),
                items: vec![CreateOrderItemRequest {
                    menu_item_id: menu_item.id.to_string(),
                    quantity: 1,
                    notes: None,
                }],
                notes: None,
                customer_name: None,
            },
        )
        .await
        .expect("Should create order");

        // Tentar pular direto para delivered (inválido) - precisa passar por confirmed -> preparing -> ready
        let result = OrderService::update_status(
            &pool,
            order.order.id,
            tenant_id,
            "waiter",
            UpdateOrderStatusRequest {
                status: OrderStatus::Delivered.to_string(),
            },
        )
        .await;

        assert!(result.is_err(), "Should fail invalid transition");
    }
}
