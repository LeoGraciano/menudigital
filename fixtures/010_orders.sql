-- Fixture: Orders (Pedidos)
--
-- Cenários de teste:
-- 1. Orders com diferentes status (pending, confirmed, preparing, ready, delivered, cancelled)
-- 2. Orders vinculados a Tabs (tab_id) - SEM table_id (constraint order_context)
-- 3. Multi-tenant: orders separados por tenant
--
-- IMPORTANTE:
-- - A tabela orders tem constraint order_context que exige:
--   (table_id IS NOT NULL AND tab_id IS NULL) OR (table_id IS NULL AND tab_id IS NOT NULL)
-- - Existe unique index idx_orders_unit_number_date(unit_id, date, order_number)
--   Usamos order_numbers altos (900+) para evitar conflitos

-- ============================================================================
-- ORDERS DO RESTAURANTE BOM SABOR (tenant 11111...)
-- ============================================================================

-- Order CONFIRMED na tab do João - pedido em preparação
INSERT INTO orders (
    id, tenant_id, unit_id, tab_id,
    order_number, status,
    attendant_id, notes,
    subtotal, discount, service_fee, total,
    created_at, confirmed_at, updated_at
)
VALUES (
    '0a111111-1111-1111-1111-000000000001',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'ffff1111-1111-1111-1111-000000000001',  -- TAB_OPEN_JOAO
    901,
    'confirmed',
    '11111111-0000-0000-0000-000000000003',  -- USER_RESTAURANT_WAITER
    'Sem cebola no file mignon',
    122.80,
    0.00,
    12.28,
    135.08,
    NOW() - INTERVAL '20 minutes',
    NOW() - INTERVAL '18 minutes',
    NOW() - INTERVAL '18 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    status = EXCLUDED.status,
    subtotal = EXCLUDED.subtotal,
    total = EXCLUDED.total,
    updated_at = NOW();

-- Order PREPARING na tab do João - segundo pedido
INSERT INTO orders (
    id, tenant_id, unit_id, tab_id,
    order_number, status,
    attendant_id,
    subtotal, discount, service_fee, total,
    created_at, confirmed_at, prep_started_at, updated_at
)
VALUES (
    '0a111111-1111-1111-1111-000000000002',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'ffff1111-1111-1111-1111-000000000001',  -- TAB_OPEN_JOAO
    902,
    'preparing',
    '11111111-0000-0000-0000-000000000003',
    27.80,
    0.00,
    2.78,
    30.58,
    NOW() - INTERVAL '15 minutes',
    NOW() - INTERVAL '14 minutes',
    NOW() - INTERVAL '12 minutes',
    NOW() - INTERVAL '12 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    status = EXCLUDED.status,
    subtotal = EXCLUDED.subtotal,
    total = EXCLUDED.total,
    updated_at = NOW();

-- Order READY na tab da Maria - pronto para entrega
INSERT INTO orders (
    id, tenant_id, unit_id, tab_id,
    order_number, status,
    attendant_id,
    subtotal, discount, service_fee, total,
    created_at, confirmed_at, prep_started_at, ready_at, updated_at
)
VALUES (
    '0a111111-1111-1111-1111-000000000003',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'ffff1111-1111-1111-1111-000000000002',  -- TAB_OPEN_MARIA
    903,
    'ready',
    '11111111-0000-0000-0000-000000000003',
    79.90,
    0.00,
    7.99,
    87.89,
    NOW() - INTERVAL '25 minutes',
    NOW() - INTERVAL '24 minutes',
    NOW() - INTERVAL '22 minutes',
    NOW() - INTERVAL '5 minutes',
    NOW() - INTERVAL '5 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    status = EXCLUDED.status,
    subtotal = EXCLUDED.subtotal,
    total = EXCLUDED.total,
    updated_at = NOW();

-- Order DELIVERED na tab awaiting payment
INSERT INTO orders (
    id, tenant_id, unit_id, tab_id,
    order_number, status,
    attendant_id,
    subtotal, discount, service_fee, total,
    created_at, confirmed_at, prep_started_at, ready_at, delivered_at, updated_at
)
VALUES (
    '0a111111-1111-1111-1111-000000000004',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'ffff1111-1111-1111-1111-000000000003',  -- TAB_AWAITING
    904,
    'delivered',
    '11111111-0000-0000-0000-000000000003',
    200.00,
    0.00,
    20.00,
    220.00,
    NOW() - INTERVAL '2 hours',
    NOW() - INTERVAL '1 hour 55 minutes',
    NOW() - INTERVAL '1 hour 50 minutes',
    NOW() - INTERVAL '1 hour 30 minutes',
    NOW() - INTERVAL '1 hour 25 minutes',
    NOW() - INTERVAL '1 hour 25 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    status = EXCLUDED.status,
    subtotal = EXCLUDED.subtotal,
    total = EXCLUDED.total,
    updated_at = NOW();

-- Order CANCELLED - para histórico
INSERT INTO orders (
    id, tenant_id, unit_id, tab_id,
    order_number, status,
    attendant_id, cancellation_reason,
    subtotal, discount, service_fee, total,
    created_at, updated_at
)
VALUES (
    '0a111111-1111-1111-1111-000000000005',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'ffff1111-1111-1111-1111-000000000001',  -- TAB_OPEN_JOAO
    905,
    'cancelled',
    '11111111-0000-0000-0000-000000000003',
    'Cliente desistiu do pedido',
    45.90,
    0.00,
    4.59,
    50.49,
    NOW() - INTERVAL '10 minutes',
    NOW() - INTERVAL '8 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    status = EXCLUDED.status,
    cancellation_reason = EXCLUDED.cancellation_reason,
    updated_at = NOW();

-- Order PENDING (recém criado, aguardando confirmação)
INSERT INTO orders (
    id, tenant_id, unit_id, tab_id,
    order_number, status,
    attendant_id,
    subtotal, discount, service_fee, total,
    created_at, updated_at
)
VALUES (
    '0a111111-1111-1111-1111-000000000006',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'ffff1111-1111-1111-1111-000000000001',  -- TAB_OPEN_JOAO
    906,
    'pending',
    '11111111-0000-0000-0000-000000000003',
    32.90,
    0.00,
    3.29,
    36.19,
    NOW() - INTERVAL '2 minutes',
    NOW() - INTERVAL '2 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    status = EXCLUDED.status,
    subtotal = EXCLUDED.subtotal,
    total = EXCLUDED.total,
    updated_at = NOW();

-- ============================================================================
-- ORDERS DO PUB IRLANDÊS (tenant 22222...)
-- ============================================================================

-- Order CONFIRMED no Pub (standalone tab)
INSERT INTO orders (
    id, tenant_id, unit_id, tab_id,
    order_number, status,
    attendant_id,
    subtotal, discount, service_fee, total,
    created_at, confirmed_at, updated_at
)
VALUES (
    '0a222222-2222-2222-2222-000000000001',
    '22222222-2222-2222-2222-222222222222',
    'bbbb1111-1111-1111-1111-111111111111',
    'ffff2222-2222-2222-2222-000000000001',  -- TAB_PUB_PATRICK
    901,
    'confirmed',
    '22222222-0000-0000-0000-000000000003',  -- USER_PUB_WAITER
    85.80,
    0.00,
    8.58,
    94.38,
    NOW() - INTERVAL '30 minutes',
    NOW() - INTERVAL '28 minutes',
    NOW() - INTERVAL '28 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    status = EXCLUDED.status,
    subtotal = EXCLUDED.subtotal,
    total = EXCLUDED.total,
    updated_at = NOW();

-- Order PREPARING no Pub
INSERT INTO orders (
    id, tenant_id, unit_id, tab_id,
    order_number, status,
    attendant_id,
    subtotal, discount, service_fee, total,
    created_at, confirmed_at, prep_started_at, updated_at
)
VALUES (
    '0a222222-2222-2222-2222-000000000002',
    '22222222-2222-2222-2222-222222222222',
    'bbbb1111-1111-1111-1111-111111111111',
    'ffff2222-2222-2222-2222-000000000002',  -- TAB_PUB_SEAMUS
    902,
    'preparing',
    '22222222-0000-0000-0000-000000000003',
    62.70,
    0.00,
    6.27,
    68.97,
    NOW() - INTERVAL '15 minutes',
    NOW() - INTERVAL '14 minutes',
    NOW() - INTERVAL '12 minutes',
    NOW() - INTERVAL '12 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    status = EXCLUDED.status,
    subtotal = EXCLUDED.subtotal,
    total = EXCLUDED.total,
    updated_at = NOW();

-- ============================================================================
-- ORDERS DO GASTROBAR (tenant 33333... - hybrid)
-- ============================================================================

-- Order na sessão do GastroBar (modo restaurante)
INSERT INTO orders (
    id, tenant_id, unit_id, tab_id,
    order_number, status,
    attendant_id,
    subtotal, discount, service_fee, total,
    created_at, confirmed_at, updated_at
)
VALUES (
    '0a333333-3333-3333-3333-000000000001',
    '33333333-3333-3333-3333-333333333333',
    'cccc1111-1111-1111-1111-111111111111',
    'ffff3333-3333-3333-3333-000000000001',  -- TAB_GASTRO_SESSION_G01
    901,
    'confirmed',
    '33333333-0000-0000-0000-000000000001',  -- USER_HYBRID_ADMIN
    180.00,
    0.00,
    21.60,
    201.60,
    NOW() - INTERVAL '40 minutes',
    NOW() - INTERVAL '38 minutes',
    NOW() - INTERVAL '38 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    status = EXCLUDED.status,
    subtotal = EXCLUDED.subtotal,
    total = EXCLUDED.total,
    updated_at = NOW();

-- Order standalone no GastroBar (modo bar/noite)
INSERT INTO orders (
    id, tenant_id, unit_id, tab_id,
    order_number, status,
    attendant_id,
    subtotal, discount, service_fee, total,
    created_at, confirmed_at, updated_at
)
VALUES (
    '0a333333-3333-3333-3333-000000000002',
    '33333333-3333-3333-3333-333333333333',
    'cccc1111-1111-1111-1111-111111111111',
    'ffff3333-3333-3333-3333-000000000004',  -- TAB_GASTRO_STANDALONE_LOUNGE
    902,
    'confirmed',
    '33333333-0000-0000-0000-000000000001',
    120.00,
    0.00,
    14.40,
    134.40,
    NOW() - INTERVAL '1 hour',
    NOW() - INTERVAL '58 minutes',
    NOW() - INTERVAL '58 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    status = EXCLUDED.status,
    subtotal = EXCLUDED.subtotal,
    total = EXCLUDED.total,
    updated_at = NOW();

-- ============================================================================
-- ORDERS DEDICADOS PARA TESTES ESPECÍFICOS
-- ============================================================================

-- Order para teste de UPDATE STATUS (isolado)
INSERT INTO orders (
    id, tenant_id, unit_id, tab_id,
    order_number, status,
    attendant_id,
    subtotal, discount, service_fee, total,
    created_at, confirmed_at, updated_at
)
VALUES (
    '0a111111-1111-1111-1111-000000000010',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'ffff1111-1111-1111-1111-000000000010',  -- TAB_FOR_STATUS
    910,
    'confirmed',
    '11111111-0000-0000-0000-000000000003',
    100.00,
    0.00,
    10.00,
    110.00,
    NOW() - INTERVAL '10 minutes',
    NOW() - INTERVAL '8 minutes',
    NOW() - INTERVAL '8 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    status = EXCLUDED.status,
    subtotal = EXCLUDED.subtotal,
    total = EXCLUDED.total,
    updated_at = NOW();

-- Order para teste de CANCEL (isolado)
INSERT INTO orders (
    id, tenant_id, unit_id, tab_id,
    order_number, status,
    attendant_id,
    subtotal, discount, service_fee, total,
    created_at, updated_at
)
VALUES (
    '0a111111-1111-1111-1111-000000000011',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'ffff1111-1111-1111-1111-000000000010',  -- TAB_FOR_STATUS
    911,
    'pending',
    '11111111-0000-0000-0000-000000000003',
    50.00,
    0.00,
    5.00,
    55.00,
    NOW() - INTERVAL '5 minutes',
    NOW() - INTERVAL '5 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    status = EXCLUDED.status,
    subtotal = EXCLUDED.subtotal,
    total = EXCLUDED.total,
    updated_at = NOW();

-- ============================================================================
-- ORDERS DEDICADOS PARA TESTES DE TRANSFER-ITEMS E SPLIT-ITEM
-- ============================================================================

-- Order na TAB_FOR_TRANSFER_SOURCE (para teste de transfer-items)
INSERT INTO orders (
    id, tenant_id, unit_id, tab_id,
    order_number, status,
    attendant_id,
    subtotal, discount, service_fee, total,
    created_at, confirmed_at, updated_at
)
VALUES (
    '0a111111-1111-1111-1111-000000000030',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'ffff1111-1111-1111-1111-000000000030',  -- TAB_FOR_TRANSFER_SOURCE
    930,
    'confirmed',
    '11111111-0000-0000-0000-000000000003',
    89.90,
    0.00,
    8.99,
    98.89,
    NOW() - INTERVAL '25 minutes',
    NOW() - INTERVAL '23 minutes',
    NOW() - INTERVAL '23 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    status = EXCLUDED.status,
    subtotal = EXCLUDED.subtotal,
    total = EXCLUDED.total,
    updated_at = NOW();

-- Order na TAB_FOR_SPLIT_ITEM (para teste de split-item - item com qty > 1)
INSERT INTO orders (
    id, tenant_id, unit_id, tab_id,
    order_number, status,
    attendant_id,
    subtotal, discount, service_fee, total,
    created_at, confirmed_at, updated_at
)
VALUES (
    '0a111111-1111-1111-1111-000000000031',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'ffff1111-1111-1111-1111-000000000032',  -- TAB_FOR_SPLIT_ITEM
    931,
    'confirmed',
    '11111111-0000-0000-0000-000000000003',
    179.80,  -- 2 x file mignon (89.90 each)
    0.00,
    17.98,
    197.78,
    NOW() - INTERVAL '18 minutes',
    NOW() - INTERVAL '16 minutes',
    NOW() - INTERVAL '16 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    status = EXCLUDED.status,
    subtotal = EXCLUDED.subtotal,
    total = EXCLUDED.total,
    updated_at = NOW();
