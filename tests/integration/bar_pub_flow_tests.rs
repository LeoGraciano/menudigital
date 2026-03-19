//! Testes de Integração - Fluxo de Bar/Pub
//!
//! Testa o caso de uso completo de um bar/pub:
//! 1. Ativação de QR codes
//! 2. Entrada do cliente e vinculação
//! 3. Lançamento de pedido
//! 4. Mudança de localização
//! 5. Fechamento e pagamento
//! 6. Desvinculação do QR code
//!
//! Seguindo padrão Dioxus 0.7 com feature flags.

#[cfg(feature = "server")]
mod server_tests {
    use crate::common::server_helpers::create_test_pool;
    use menudigital::server::functions::auth::LoginResponse;
    use menudigital::server::functions::auth::login;
    use menudigital::server::repositories::tab_repository;
    use menudigital::server::services::qr_code_service;
    use dioxus::prelude::*;
    use sqlx::PgPool;
    use uuid::Uuid;

    /// Teste: Fluxo completo de bar/pub - Cliente com pulseira
    #[tokio::test]
    async fn test_bar_pub_flow_with_qr_code() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");

        // 1. Login como admin do pub
        let login_result: LoginResponse = login(
            "patrick@pubirlandes.com".to_string(),
            "Test@123".to_string(),
        )
        .await
        .expect("Admin should login");

        let access_token = login_result.access_token;
        let user_id = login_result.user.id;
        let tenant_id =
            Uuid::parse_str("22222222-2222-2222-2222-222222222222").expect("Valid tenant ID");
        let unit_id =
            Uuid::parse_str("bbbb2222-2222-2222-2222-222222222222").expect("Valid unit ID");

        // 2. Ativar QR codes (simula ativação em lote antes de abrir)
        use menudigital::server::repositories::qr_code_repository;
        let (qr_codes, _) = menudigital::server::repositories::qr_code_repository::find_by_unit(&pool, tenant_id, unit_id, &menudigital::server::models::qr_code::QrCodeFilters::default())
            .await
            .expect("Should find QR codes");

        let qr_to_activate = qr_codes
            .iter()
            .find(|qr| qr.status == "inactive")
            .expect("Should have inactive QR code");

        let activated = qr_code_service::activate_qr_codes(
            &pool,
            tenant_id,
            unit_id,
            user_id,
            menudigital::server::models::qr_code::ActivateQrCodesRequest::ByIds(
                menudigital::server::models::qr_code::ActivateQrCodesByIdsRequest {
                    qr_code_ids: vec![qr_to_activate.id],
                },
            ),
        )
        .await
        .expect("Should activate QR code");

        assert_eq!(activated.count, 1);
        assert_eq!(activated.activated_ids.len(), 1);

        // 3. Cliente chega - vincular QR code
        let bind_result = qr_code_service::bind_qr_code(
            &pool,
            tenant_id,
            qr_to_activate.id,
            user_id,
            menudigital::server::models::qr_code::BindQrCodeRequest {
                customer_name: Some("Cliente Teste".to_string()),
                customer_phone: Some("11999999999".to_string()),
                customer_document: Some("12345678900".to_string()),
            },
        )
        .await
        .expect("Should bind QR code");

        assert_eq!(bind_result.qr_code.status, "in_use");
        assert!(bind_result.qr_code.current_tab_id.is_some());

        let tab_id = bind_result.qr_code.current_tab_id.expect("Should have tab");

        // 4. Verificar que Tab standalone foi criada
        let tab = menudigital::server::repositories::tab_repository::TabRepository::find_by_id(&pool, tab_id)
            .await
            .expect("Should find tab")
            .expect("Tab should exist");

        assert_eq!(tab.tab_type, "standalone");
        assert_eq!(tab.status, "open");

        // 5. Buscar item do menu
        let menu_items = menudigital::server::repositories::menu_item_repository::find_by_tenant(
            &pool, tenant_id, None,
        )
        .await
        .expect("Should find menu items");

        let menu_item = menu_items
            .first()
            .expect("Should have at least one menu item");

        // 6. Criar pedido na Tab
        let order = menudigital::server::functions::orders::create_order(
            access_token.clone(),
            tab_id.to_string(),
            menudigital::shared::models::order::CreateOrderRequest {
                tab_id: tab_id.to_string(),
                items: vec![menudigital::shared::models::order::CreateOrderItemRequest {
                    menu_item_id: menu_item.id.to_string(),
                    quantity: 2,
                    notes: Some("Sem gelo".to_string()),
                }],
                notes: None,
            },
        )
        .await
        .expect("Should create order");

        assert_eq!(
            order.status,
            menudigital::shared::models::order::OrderStatus::Pending
        );

        // 7. Cliente muda de lugar (do balcão para mesa)
        use menudigital::server::repositories::table_repository;
        let tables = table_repository::find_by_unit(
            &pool,
            tenant_id,
            unit_id,
            &menudigital::server::models::table::TableFilters::default(),
        )
        .await
        .expect("Should find tables");

        let new_table = tables
            .iter()
            .find(|t| t.status == "available")
            .expect("Should have available table");

        use menudigital::server::services::tab_service::TabService;
        TabService::update_location(
            &pool,
            tab_id,
            tenant_id,
            user_id,
            menudigital::server::models::tab::UpdateTabLocationRequest {
                table_id: Some(new_table.id),
                area_id: None,
            },
        )
        .await
        .expect("Should update location");

        // 8. Verificar que localização foi atualizada
        let updated_tab = menudigital::server::repositories::tab_repository::TabRepository::find_by_id(&pool, tab_id)
            .await
            .expect("Should find tab")
            .expect("Tab should exist");

        assert_eq!(
            updated_tab.current_table_id,
            Some(new_table.id),
            "Tab should be at new table"
        );

        // 9. Fechar Tab (cliente vai ao caixa)
        let payment = menudigital::server::functions::cashier::process_payment(
            access_token.clone(),
            tab_id.to_string(),
            menudigital::shared::models::cashier::CreatePaymentInput {
                method: menudigital::shared::models::cashier::PaymentMethod::Cash,
                amount: updated_tab.subtotal,
                installments: None,
                notes: None,
            },
        )
        .await
        .expect("Should process payment");

        assert!(payment.success);

        // 10. Desvincular QR code
        let unbound = qr_code_service::unbind_qr_code(&pool, tenant_id, qr_to_activate.id, user_id)
            .await
            .expect("Should unbind QR code");

        assert_eq!(
            unbound.qr_code.status, "ready",
            "QR should be ready for reuse"
        );

        // 11. Verificar que Tab foi fechada
        let closed_tab = menudigital::server::repositories::tab_repository::TabRepository::find_by_id(&pool, tab_id)
            .await
            .expect("Should find tab")
            .expect("Tab should exist");

        assert_eq!(closed_tab.status, "paid", "Tab should be paid");
    }

    /// Teste: Fluxo de bar/pub - Múltiplos clientes, múltiplas pulseiras
    #[tokio::test]
    async fn test_bar_pub_flow_multiple_customers() {
        let pool = create_test_pool()
            .await
            .expect("Should connect to database");

        // 1. Login
        let login_result: LoginResponse = login(
            "patrick@pubirlandes.com".to_string(),
            "Test@123".to_string(),
        )
        .await
        .expect("Should login");

        let user_id = login_result.user.id;
        let tenant_id =
            Uuid::parse_str("22222222-2222-2222-2222-222222222222").expect("Valid tenant ID");
        let unit_id =
            Uuid::parse_str("bbbb2222-2222-2222-2222-222222222222").expect("Valid unit ID");

        // 2. Ativar múltiplos QR codes
        let (qr_codes, _) = menudigital::server::repositories::qr_code_repository::find_by_unit(&pool, tenant_id, unit_id, &menudigital::server::models::qr_code::QrCodeFilters::default())
            .await
            .expect("Should find QR codes");

        let inactive_qrs: Vec<_> = qr_codes
            .iter()
            .filter(|qr| qr.status == "inactive")
            .take(3)
            .collect();

        assert!(
            inactive_qrs.len() >= 3,
            "Should have at least 3 inactive QR codes"
        );

        let qr_ids: Vec<Uuid> = inactive_qrs.iter().map(|qr| qr.id).collect();

        let activated = qr_code_service::activate_qr_codes(
            &pool,
            tenant_id,
            unit_id,
            user_id,
            menudigital::server::models::qr_code::ActivateQrCodesRequest::ByIds(
                menudigital::server::models::qr_code::ActivateQrCodesByIdsRequest {
                    qr_code_ids: qr_ids.clone(),
                },
            ),
        )
        .await
        .expect("Should activate QR codes");

        assert_eq!(activated.count, 3);

        // 3. Vincular 3 clientes
        let mut tab_ids = Vec::new();

        for (i, qr_id) in qr_ids.iter().enumerate() {
            let bind_result = qr_code_service::bind_qr_code(
                &pool,
                tenant_id,
                *qr_id,
                user_id,
                menudigital::server::models::qr_code::BindQrCodeRequest {
                    customer_name: Some(format!("Cliente {}", i + 1)),
                    customer_phone: Some(format!("1199999999{}", i)),
                    customer_document: Some(format!("1234567890{}", i)),
                },
            )
            .await
            .expect("Should bind QR code");

            let tab_id = bind_result.qr_code.current_tab_id.expect("Should have tab");
            tab_ids.push((*qr_id, tab_id));
        }

        // 4. Verificar que cada cliente tem sua Tab
        assert_eq!(tab_ids.len(), 3);

        for (qr_id, tab_id) in &tab_ids {
            let qr = menudigital::server::repositories::qr_code_repository::find_by_id(&pool, *qr_id)
                .await
                .expect("Should find QR")
                .expect("QR should exist");

            assert_eq!(qr.status, "in_use");
            assert_eq!(qr.current_tab_id, Some(*tab_id));

            let tab = menudigital::server::repositories::tab_repository::TabRepository::find_by_id(&pool, *tab_id)
                .await
                .expect("Should find tab")
                .expect("Tab should exist");

            assert_eq!(tab.status, "open");
        }

        // 5. Fechar todas as tabs
        for (qr_id, tab_id) in &tab_ids {
            let tab = menudigital::server::repositories::tab_repository::TabRepository::find_by_id(&pool, *tab_id)
                .await
                .expect("Should find tab")
                .expect("Tab should exist");

            // Simular pagamento - usar process_payment ou close_tab
            use menudigital::server::services::tab_service::TabService;
            // Primeiro fechar a tab
            TabService::close_tab(&pool, *tab_id, tenant_id, user_id)
                .await
                .expect("Should close tab");

            // Desvincular
            qr_code_service::unbind_qr_code(&pool, tenant_id, *qr_id, user_id)
                .await
                .expect("Should unbind QR");

            // Verificar que QR voltou para ready
            let qr = menudigital::server::repositories::qr_code_repository::find_by_id(&pool, *qr_id)
                .await
                .expect("Should find QR")
                .expect("QR should exist");

            assert_eq!(qr.status, "ready", "QR should be ready for reuse");
        }
    }
}
