//! Bar/Pub Flow Integration Tests
//!
//! Testa o fluxo completo de um bar/pub com pulseiras QR:
//! 1. Criação e ativação de QR code (pulseira)
//! 2. Vinculação do cliente (bind) → cria Tab standalone automaticamente
//! 3. Lançamento de pedido
//! 4. Mudança de localização do cliente
//! 5. Fechamento da comanda
//! 6. Desvinculação do QR (ready para reutilização)
//!
//! Requer banco com fixtures carregadas.
//!
//! Run: cargo test -p api --test integration_tests integration::bar_pub_flow --features server

#[cfg(feature = "server")]
mod tests {
    use api::models::order::{CreateOrderItemInput, CreateOrderRequest};
    use api::models::qr_code::{
        ActivateQrCodesByIdsRequest, ActivateQrCodesRequest, BindQrCodeRequest,
        CreateQrCodeRequest,
    };
    use api::models::tab::{UpdateTabLocationRequest, UpdateTabStatusRequest};
    use api::repositories::tab_repository::TabRepository;
    use api::services::order_service::OrderService;
    use api::services::qr_code_service;
    use api::services::tab_service::TabService;
    use sqlx::PgPool;
    use uuid::Uuid;

    use crate::common::{create_test_pool, ensure_table_available};

    // ============================================================================
    // IDs de fixture — Pub Irlandês
    // ============================================================================

    const TENANT_PUB: &str = "22222222-2222-2222-2222-222222222222";
    const UNIT_PUB: &str = "bbbb1111-1111-1111-1111-111111111111";
    const TABLE_PUB_01: &str = "aabb2222-2222-2222-2222-000000000001";

    fn tenant() -> Uuid { Uuid::parse_str(TENANT_PUB).unwrap() }
    fn unit() -> Uuid { Uuid::parse_str(UNIT_PUB).unwrap() }
    fn table_pub_01() -> Uuid { Uuid::parse_str(TABLE_PUB_01).unwrap() }

    // ============================================================================
    // Helpers
    // ============================================================================

    async fn get_reception_user_id(pool: &PgPool) -> Uuid {
        let (id,): (Uuid,) = sqlx::query_as(
            "SELECT id FROM users WHERE email = 'recepcao@pubirlandes.com' AND is_active = true",
        )
        .fetch_one(pool)
        .await
        .expect("Usuário recepcao@pubirlandes.com deve existir nas fixtures");
        id
    }

    async fn get_pub_menu_item(pool: &PgPool) -> Uuid {
        let (id,): (Uuid,) = sqlx::query_as(
            "SELECT id FROM menu_items WHERE tenant_id = $1 AND is_available = true LIMIT 1",
        )
        .bind(tenant())
        .fetch_one(pool)
        .await
        .expect("Deve haver item disponível no menu do pub");
        id
    }

    async fn cleanup_qr(pool: &PgPool, qr_id: Uuid) {
        // First, get the QR code hash to find any tabs with this QR
        let qr_hash: Option<(String,)> = sqlx::query_as(
            "SELECT qr_hash FROM qr_codes WHERE id = $1",
        )
        .bind(qr_id)
        .fetch_optional(pool)
        .await
        .ok()
        .flatten();

        // Delete tabs using this QR hash (from previous failed runs)
        if let Some((hash,)) = qr_hash {
            sqlx::query("DELETE FROM order_items WHERE order_id IN (SELECT o.id FROM orders o JOIN tabs t ON o.tab_id = t.id WHERE t.qr_code_hash = $1)")
                .bind(&hash).execute(pool).await.ok();
            sqlx::query("DELETE FROM orders WHERE tab_id IN (SELECT id FROM tabs WHERE qr_code_hash = $1)")
                .bind(&hash).execute(pool).await.ok();
            sqlx::query("DELETE FROM tabs WHERE qr_code_hash = $1")
                .bind(&hash).execute(pool).await.ok();
        }

        // Delete usage logs
        sqlx::query("DELETE FROM qr_code_usage_logs WHERE qr_code_id = $1")
            .bind(qr_id)
            .execute(pool)
            .await
            .ok();

        // Delete QR code
        sqlx::query("DELETE FROM qr_codes WHERE id = $1")
            .bind(qr_id)
            .execute(pool)
            .await
            .ok();
    }

    // ============================================================================
    // Testes
    // ============================================================================

    /// Fluxo completo: criar pulseira → vincular cliente → pedido → pagar → desvincular
    #[tokio::test]
    async fn test_bar_pub_flow_single_customer() {
        let pool = create_test_pool().await;
        let user_id = get_reception_user_id(&pool).await;
        let menu_item_id = get_pub_menu_item(&pool).await;

        // 1. Criar QR code (pulseira nova)
        let created = qr_code_service::create_qr_code(
            &pool,
            tenant(),
            unit(),
            CreateQrCodeRequest {
                code: format!("PULS-TEST-{}", Uuid::new_v4()),
                qr_type: "fixed".to_string(),
                category: Some("pulseira".to_string()),
                batch: Some("test-batch".to_string()),
            },
        )
        .await
        .expect("Deve criar QR code");

        let qr_id = created.qr_code.id;
        assert_eq!(created.qr_code.status, "inactive");

        // 2. Ativar pulseira
        let activated = qr_code_service::activate_qr_codes(
            &pool,
            tenant(),
            unit(),
            user_id,
            ActivateQrCodesRequest::ByIds(ActivateQrCodesByIdsRequest {
                qr_code_ids: vec![qr_id],
            }),
        )
        .await
        .expect("Deve ativar QR code");

        assert_eq!(activated.count, 1);

        // 3. Vincular cliente à pulseira (cria Tab standalone automaticamente)
        let bound = qr_code_service::bind_qr_code(
            &pool,
            tenant(),
            qr_id,
            user_id,
            BindQrCodeRequest {
                customer_name: "Cliente Teste Bar".to_string(),
                customer_document: Some("12345678900".to_string()),
                customer_phone: Some("11999999999".to_string()),
                minimum_consumption: None,
            },
        )
        .await
        .expect("Deve vincular QR code ao cliente");

        assert_eq!(bound.qr_code.status, "in_use");
        let tab_id = bound
            .qr_code
            .current_tab_id
            .expect("QR vinculado deve ter tab_id");

        // 4. Verificar Tab standalone criada
        let tab = TabRepository::find_by_id(&pool, tab_id)
            .await
            .expect("Deve buscar tab")
            .expect("Tab deve existir");
        assert_eq!(tab.status, "open");

        // 5. Criar pedido na comanda
        let order_resp = OrderService::create_order(
            &pool,
            tab_id,
            tenant(),
            user_id,
            CreateOrderRequest {
                items: vec![CreateOrderItemInput {
                    menu_item_id,
                    quantity: 2,
                    notes: Some("Sem gelo".to_string()),
                    customizations: None,
                }],
                customer_name: Some("Cliente Teste Bar".to_string()),
                notes: None,
            },
        )
        .await
        .expect("Deve criar pedido");

        assert_eq!(order_resp.order.status, "pending");

        // 6. Cliente muda de localização (vai para uma mesa)
        TabService::update_location(
            &pool,
            tab_id,
            tenant(),
            user_id,
            UpdateTabLocationRequest {
                table_id: Some(table_pub_01()),
                area_id: None,
            },
        )
        .await
        .expect("Deve atualizar localização");

        let updated_tab = TabRepository::find_by_id(&pool, tab_id)
            .await
            .expect("Deve buscar tab")
            .expect("Tab deve existir");
        assert_eq!(
            updated_tab.current_table_id,
            Some(table_pub_01()),
            "Tab deve estar na mesa selecionada"
        );

        // 7. Fechar comanda (pagamento)
        // First transition to awaiting_payment
        let _awaiting = TabService::update_status(
            &pool,
            tab_id,
            tenant(),
            UpdateTabStatusRequest {
                status: "awaiting_payment".to_string(),
            },
        )
        .await
        .expect("Deve marcar como aguardando pagamento");
        // Then close as paid
        let closed = TabService::close_paid(&pool, tab_id, tenant())
            .await
            .expect("Deve fechar comanda");
        assert_eq!(closed.status, "paid");

        // 8. Desvincular pulseira (cliente sai, pulseira volta para ready)
        let unbound = qr_code_service::unbind_qr_code(&pool, tenant(), qr_id, user_id)
            .await
            .expect("Deve desvincular QR code");
        assert_eq!(
            unbound.qr_code.status, "ready",
            "Pulseira deve voltar para 'ready' após desvinculação"
        );

        cleanup_qr(&pool, qr_id).await;
    }

    /// Múltiplos clientes, pulseiras independentes
    #[tokio::test]
    async fn test_bar_pub_flow_multiple_customers() {
        let pool = create_test_pool().await;
        let user_id = get_reception_user_id(&pool).await;
        let menu_item_id = get_pub_menu_item(&pool).await;

        // 1. Criar e ativar 3 pulseiras
        let mut qr_ids = Vec::new();
        for i in 0..3usize {
            let created = qr_code_service::create_qr_code(
                &pool,
                tenant(),
                unit(),
                CreateQrCodeRequest {
                    code: format!("M{}-TEST-{}", i, Uuid::new_v4()),
                    qr_type: "fixed".to_string(),
                    category: Some("pulseira".to_string()),
                    batch: Some("test-multi".to_string()),
                },
            )
            .await
            .expect("Deve criar QR code");
            qr_ids.push(created.qr_code.id);
        }

        qr_code_service::activate_qr_codes(
            &pool,
            tenant(),
            unit(),
            user_id,
            ActivateQrCodesRequest::ByIds(ActivateQrCodesByIdsRequest {
                qr_code_ids: qr_ids.clone(),
            }),
        )
        .await
        .expect("Deve ativar QR codes");

        // 2. Vincular 3 clientes
        let mut tab_ids = Vec::new();
        for (i, &qr_id) in qr_ids.iter().enumerate() {
            let bound = qr_code_service::bind_qr_code(
                &pool,
                tenant(),
                qr_id,
                user_id,
                BindQrCodeRequest {
                    customer_name: format!("Cliente {}", i + 1),
                    customer_document: Some(format!("0000000000{}", i)),
                    customer_phone: None,
                    minimum_consumption: None,
                },
            )
            .await
            .expect("Deve vincular QR");

            assert_eq!(bound.qr_code.status, "in_use");
            let tab_id = bound.qr_code.current_tab_id.expect("Deve ter tab_id");
            tab_ids.push((qr_id, tab_id));
        }

        assert_eq!(tab_ids.len(), 3);

        // 3. Cada cliente faz um pedido
        for (_, tab_id) in &tab_ids {
            OrderService::create_order(
                &pool,
                *tab_id,
                tenant(),
                user_id,
                CreateOrderRequest {
                    items: vec![CreateOrderItemInput {
                        menu_item_id,
                        quantity: 1,
                        notes: None,
                        customizations: None,
                    }],
                    customer_name: None,
                    notes: None,
                },
            )
            .await
            .expect("Deve criar pedido");
        }

        // 4. Fechar todas as comandas e desvincular pulseiras
        for (qr_id, tab_id) in &tab_ids {
            // First transition to awaiting_payment
            TabService::update_status(
                &pool,
                *tab_id,
                tenant(),
                UpdateTabStatusRequest {
                    status: "awaiting_payment".to_string(),
                },
            )
            .await
            .expect("Deve marcar como aguardando pagamento");
            TabService::close_paid(&pool, *tab_id, tenant())
                .await
                .expect("Deve fechar comanda");

            let unbound = qr_code_service::unbind_qr_code(&pool, tenant(), *qr_id, user_id)
                .await
                .expect("Deve desvincular QR");
            assert_eq!(unbound.qr_code.status, "ready");

            cleanup_qr(&pool, *qr_id).await;
        }
    }
}
