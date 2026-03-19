-- Fixture: Tabs (Comandas)
--
-- Cenários de teste:
-- 1. Tab de sessão (restaurante) - vinculada a TableSession
-- 2. Tab standalone (bar/pub) - vinculada a cliente
-- 3. Tab aberta, aguardando pagamento, paga, cancelada, mesclada
-- 4. Histórico de localizações e transferências

-- ============================================================================
-- TABS DE SESSÃO (Restaurante Bom Sabor)
-- ============================================================================

-- Tab ABERTA na sessão ativa (Mesa 01) - cliente João
INSERT INTO tabs (
    id, tenant_id, unit_id, session_id, current_table_id,
    tab_number, type, customer_name, customer_phone,
    status, subtotal, service_fee, service_fee_pct, include_service_fee, total,
    opened_at, created_at, updated_at
)
VALUES (
    'ffff1111-1111-1111-1111-000000000001',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'eeee1111-1111-1111-1111-000000000001',  -- SESSION_ACTIVE
    'aabb1111-1111-1111-1111-000000000001',  -- TABLE_01
    '01-A',
    'session',
    'João Silva',
    '11999999999',
    'open',
    100.00,  -- subtotal
    10.00,   -- service_fee (10%)
    10.00,   -- service_fee_pct
    true,
    110.00,  -- total
    NOW() - INTERVAL '30 minutes',
    NOW() - INTERVAL '30 minutes',
    NOW() - INTERVAL '30 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    tenant_id = EXCLUDED.tenant_id,
    unit_id = EXCLUDED.unit_id,
    session_id = EXCLUDED.session_id,
    current_table_id = EXCLUDED.current_table_id,
    tab_number = EXCLUDED.tab_number,
    type = EXCLUDED.type,
    customer_name = EXCLUDED.customer_name,
    status = EXCLUDED.status,
    subtotal = EXCLUDED.subtotal,
    service_fee = EXCLUDED.service_fee,
    total = EXCLUDED.total,
    updated_at = NOW();

-- Tab ABERTA na sessão ativa (Mesa 01) - cliente Maria (split)
INSERT INTO tabs (
    id, tenant_id, unit_id, session_id, current_table_id,
    tab_number, type, customer_name,
    status, subtotal, service_fee, service_fee_pct, include_service_fee, total,
    opened_at, created_at, updated_at
)
VALUES (
    'ffff1111-1111-1111-1111-000000000002',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'eeee1111-1111-1111-1111-000000000001',  -- SESSION_ACTIVE
    'aabb1111-1111-1111-1111-000000000001',  -- TABLE_01
    '01-B',
    'session',
    'Maria Santos',
    'open',
    50.00,
    5.00,
    10.00,
    true,
    55.00,
    NOW() - INTERVAL '25 minutes',
    NOW() - INTERVAL '25 minutes',
    NOW() - INTERVAL '25 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    tenant_id = EXCLUDED.tenant_id,
    unit_id = EXCLUDED.unit_id,
    session_id = EXCLUDED.session_id,
    current_table_id = EXCLUDED.current_table_id,
    tab_number = EXCLUDED.tab_number,
    type = EXCLUDED.type,
    customer_name = EXCLUDED.customer_name,
    status = EXCLUDED.status,
    subtotal = EXCLUDED.subtotal,
    service_fee = EXCLUDED.service_fee,
    total = EXCLUDED.total,
    updated_at = NOW();

-- Tab AGUARDANDO PAGAMENTO na sessão awaiting (Mesa 02)
INSERT INTO tabs (
    id, tenant_id, unit_id, session_id, current_table_id,
    tab_number, type, customer_name,
    status, subtotal, service_fee, service_fee_pct, include_service_fee, total,
    opened_at, created_at, updated_at
)
VALUES (
    'ffff1111-1111-1111-1111-000000000003',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'eeee1111-1111-1111-1111-000000000002',  -- SESSION_AWAITING
    'aabb1111-1111-1111-1111-000000000002',  -- TABLE_02
    '02-A',
    'session',
    'Pedro Oliveira',
    'awaiting_payment',
    200.00,
    20.00,
    10.00,
    true,
    220.00,
    NOW() - INTERVAL '2 hours',
    NOW() - INTERVAL '2 hours',
    NOW() - INTERVAL '10 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    tenant_id = EXCLUDED.tenant_id,
    unit_id = EXCLUDED.unit_id,
    session_id = EXCLUDED.session_id,
    current_table_id = EXCLUDED.current_table_id,
    tab_number = EXCLUDED.tab_number,
    type = EXCLUDED.type,
    customer_name = EXCLUDED.customer_name,
    status = EXCLUDED.status,
    subtotal = EXCLUDED.subtotal,
    service_fee = EXCLUDED.service_fee,
    total = EXCLUDED.total,
    updated_at = NOW();

-- Tab PAGA (histórico)
INSERT INTO tabs (
    id, tenant_id, unit_id, session_id, current_table_id,
    tab_number, type, customer_name,
    status, subtotal, service_fee, service_fee_pct, include_service_fee, total,
    opened_at, closed_at, created_at, updated_at
)
VALUES (
    'ffff1111-1111-1111-1111-000000000004',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'eeee1111-1111-1111-1111-000000000003',  -- SESSION_CLOSED
    'aabb1111-1111-1111-1111-000000000003',  -- TABLE_03
    '03-A',
    'session',
    'Ana Costa',
    'paid',
    150.00,
    15.00,
    10.00,
    true,
    165.00,
    NOW() - INTERVAL '5 hours',
    NOW() - INTERVAL '3 hours',
    NOW() - INTERVAL '5 hours',
    NOW() - INTERVAL '3 hours'
)
ON CONFLICT (id) DO UPDATE SET
    tenant_id = EXCLUDED.tenant_id,
    unit_id = EXCLUDED.unit_id,
    session_id = EXCLUDED.session_id,
    current_table_id = EXCLUDED.current_table_id,
    tab_number = EXCLUDED.tab_number,
    type = EXCLUDED.type,
    customer_name = EXCLUDED.customer_name,
    status = EXCLUDED.status,
    subtotal = EXCLUDED.subtotal,
    service_fee = EXCLUDED.service_fee,
    total = EXCLUDED.total,
    closed_at = EXCLUDED.closed_at,
    updated_at = NOW();

-- ============================================================================
-- TABS STANDALONE (Pub Irlandês)
-- ============================================================================

-- Tab ABERTA standalone no Pub
INSERT INTO tabs (
    id, tenant_id, unit_id, session_id, current_table_id, current_area_id,
    tab_number, type, customer_name, customer_document,
    status, minimum_consumption, subtotal, service_fee, service_fee_pct, include_service_fee, total,
    opened_at, created_at, updated_at
)
VALUES (
    'ffff2222-2222-2222-2222-000000000001',
    '22222222-2222-2222-2222-222222222222',
    'bbbb1111-1111-1111-1111-111111111111',
    NULL,  -- standalone
    'aabb2222-2222-2222-2222-000000000001',  -- TABLE_PUB_01
    NULL,
    '0001',
    'standalone',
    'Patrick Murphy',
    '123.456.789-00',
    'open',
    50.00,  -- minimum_consumption
    80.00,
    8.00,
    10.00,
    true,
    88.00,
    NOW() - INTERVAL '1 hour',
    NOW() - INTERVAL '1 hour',
    NOW() - INTERVAL '30 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    tenant_id = EXCLUDED.tenant_id,
    unit_id = EXCLUDED.unit_id,
    current_table_id = EXCLUDED.current_table_id,
    tab_number = EXCLUDED.tab_number,
    type = EXCLUDED.type,
    customer_name = EXCLUDED.customer_name,
    customer_document = EXCLUDED.customer_document,
    status = EXCLUDED.status,
    minimum_consumption = EXCLUDED.minimum_consumption,
    subtotal = EXCLUDED.subtotal,
    service_fee = EXCLUDED.service_fee,
    total = EXCLUDED.total,
    updated_at = NOW();

-- Tab ABERTA standalone no Pub - área Bar
INSERT INTO tabs (
    id, tenant_id, unit_id, session_id, current_table_id, current_area_id,
    tab_number, type, customer_name, customer_document,
    status, minimum_consumption, subtotal, service_fee, service_fee_pct, include_service_fee, total,
    opened_at, created_at, updated_at
)
VALUES (
    'ffff2222-2222-2222-2222-000000000002',
    '22222222-2222-2222-2222-222222222222',
    'bbbb1111-1111-1111-1111-111111111111',
    NULL,
    NULL,
    'ccdd2222-2222-2222-2222-000000000001',  -- AREA_BAR
    '0002',
    'standalone',
    'Seamus O''Brien',
    '987.654.321-00',
    'open',
    0.00,
    45.00,
    4.50,
    10.00,
    true,
    49.50,
    NOW() - INTERVAL '45 minutes',
    NOW() - INTERVAL '45 minutes',
    NOW() - INTERVAL '45 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    tenant_id = EXCLUDED.tenant_id,
    unit_id = EXCLUDED.unit_id,
    current_area_id = EXCLUDED.current_area_id,
    tab_number = EXCLUDED.tab_number,
    type = EXCLUDED.type,
    customer_name = EXCLUDED.customer_name,
    customer_document = EXCLUDED.customer_document,
    status = EXCLUDED.status,
    subtotal = EXCLUDED.subtotal,
    service_fee = EXCLUDED.service_fee,
    total = EXCLUDED.total,
    updated_at = NOW();

-- ============================================================================
-- TABS DEDICADAS PARA TESTES DE STATUS E MERGE
-- ============================================================================

-- Tab para teste de UPDATE STATUS (sessão VIP1)
INSERT INTO tabs (
    id, tenant_id, unit_id, session_id, current_table_id,
    tab_number, type, customer_name,
    status, subtotal, service_fee, service_fee_pct, include_service_fee, total,
    opened_at, created_at, updated_at
)
VALUES (
    'ffff1111-1111-1111-1111-000000000010',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'eeee1111-1111-1111-1111-000000000011',  -- SESSION_FOR_STATUS (VIP1)
    'aabb1111-1111-1111-1111-000000000008',  -- TABLE_VIP1
    'VIP1-A',
    'session',
    'Cliente Status Test',
    'open',
    300.00,
    30.00,
    10.00,
    true,
    330.00,
    NOW() - INTERVAL '15 minutes',
    NOW() - INTERVAL '15 minutes',
    NOW() - INTERVAL '15 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    tenant_id = EXCLUDED.tenant_id,
    unit_id = EXCLUDED.unit_id,
    session_id = EXCLUDED.session_id,
    current_table_id = EXCLUDED.current_table_id,
    tab_number = EXCLUDED.tab_number,
    type = EXCLUDED.type,
    customer_name = EXCLUDED.customer_name,
    status = EXCLUDED.status,
    subtotal = EXCLUDED.subtotal,
    service_fee = EXCLUDED.service_fee,
    total = EXCLUDED.total,
    updated_at = NOW();

-- Tabs para teste de MERGE (sessão V2 - transfer)
INSERT INTO tabs (
    id, tenant_id, unit_id, session_id, current_table_id,
    tab_number, type, customer_name,
    status, subtotal, service_fee, service_fee_pct, include_service_fee, total,
    opened_at, created_at, updated_at
)
VALUES (
    'ffff1111-1111-1111-1111-000000000011',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'eeee1111-1111-1111-1111-000000000010',  -- SESSION_FOR_TRANSFER (V2)
    'aabb1111-1111-1111-1111-000000000007',  -- TABLE_V2
    'V2-A',
    'session',
    'Cliente Merge Target',
    'open',
    120.00,
    12.00,
    10.00,
    true,
    132.00,
    NOW() - INTERVAL '20 minutes',
    NOW() - INTERVAL '20 minutes',
    NOW() - INTERVAL '20 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    tenant_id = EXCLUDED.tenant_id,
    unit_id = EXCLUDED.unit_id,
    session_id = EXCLUDED.session_id,
    current_table_id = EXCLUDED.current_table_id,
    tab_number = EXCLUDED.tab_number,
    type = EXCLUDED.type,
    customer_name = EXCLUDED.customer_name,
    status = EXCLUDED.status,
    subtotal = EXCLUDED.subtotal,
    service_fee = EXCLUDED.service_fee,
    total = EXCLUDED.total,
    updated_at = NOW();

-- Tab para ser mesclada (merge source)
INSERT INTO tabs (
    id, tenant_id, unit_id, session_id, current_table_id,
    tab_number, type, customer_name,
    status, subtotal, service_fee, service_fee_pct, include_service_fee, total,
    opened_at, created_at, updated_at
)
VALUES (
    'ffff1111-1111-1111-1111-000000000012',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'eeee1111-1111-1111-1111-000000000010',  -- SESSION_FOR_TRANSFER (V2)
    'aabb1111-1111-1111-1111-000000000007',  -- TABLE_V2
    'V2-B',
    'session',
    'Cliente Merge Source',
    'open',
    80.00,
    8.00,
    10.00,
    true,
    88.00,
    NOW() - INTERVAL '18 minutes',
    NOW() - INTERVAL '18 minutes',
    NOW() - INTERVAL '18 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    tenant_id = EXCLUDED.tenant_id,
    unit_id = EXCLUDED.unit_id,
    session_id = EXCLUDED.session_id,
    current_table_id = EXCLUDED.current_table_id,
    tab_number = EXCLUDED.tab_number,
    type = EXCLUDED.type,
    customer_name = EXCLUDED.customer_name,
    status = EXCLUDED.status,
    subtotal = EXCLUDED.subtotal,
    service_fee = EXCLUDED.service_fee,
    total = EXCLUDED.total,
    updated_at = NOW();

-- ============================================================================
-- TABS DEDICADAS PARA TESTE DE MERGE (isolamento total)
-- Usadas APENAS pelo teste de merge para evitar conflitos com outros testes
-- ============================================================================

-- Tab TARGET para teste de MERGE (sessão VIP1 - dedicada)
INSERT INTO tabs (
    id, tenant_id, unit_id, session_id, current_table_id,
    tab_number, type, customer_name,
    status, subtotal, service_fee, service_fee_pct, include_service_fee, total,
    opened_at, created_at, updated_at
)
VALUES (
    'ffff1111-1111-1111-1111-000000000020',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'eeee1111-1111-1111-1111-000000000011',  -- SESSION_FOR_STATUS (VIP1)
    'aabb1111-1111-1111-1111-000000000008',  -- TABLE_VIP1
    'VIP1-MERGE-A',
    'session',
    'Cliente Merge Target Dedicado',
    'open',
    150.00,
    15.00,
    10.00,
    true,
    165.00,
    NOW() - INTERVAL '25 minutes',
    NOW() - INTERVAL '25 minutes',
    NOW() - INTERVAL '25 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    tenant_id = EXCLUDED.tenant_id,
    unit_id = EXCLUDED.unit_id,
    session_id = EXCLUDED.session_id,
    current_table_id = EXCLUDED.current_table_id,
    tab_number = EXCLUDED.tab_number,
    type = EXCLUDED.type,
    customer_name = EXCLUDED.customer_name,
    status = EXCLUDED.status,
    subtotal = EXCLUDED.subtotal,
    service_fee = EXCLUDED.service_fee,
    total = EXCLUDED.total,
    updated_at = NOW();

-- Tab SOURCE para teste de MERGE (mesma sessão VIP1)
INSERT INTO tabs (
    id, tenant_id, unit_id, session_id, current_table_id,
    tab_number, type, customer_name,
    status, subtotal, service_fee, service_fee_pct, include_service_fee, total,
    opened_at, created_at, updated_at
)
VALUES (
    'ffff1111-1111-1111-1111-000000000021',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'eeee1111-1111-1111-1111-000000000011',  -- SESSION_FOR_STATUS (VIP1) - MESMA SESSÃO
    'aabb1111-1111-1111-1111-000000000008',  -- TABLE_VIP1
    'VIP1-MERGE-B',
    'session',
    'Cliente Merge Source Dedicado',
    'open',
    75.00,
    7.50,
    10.00,
    true,
    82.50,
    NOW() - INTERVAL '22 minutes',
    NOW() - INTERVAL '22 minutes',
    NOW() - INTERVAL '22 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    tenant_id = EXCLUDED.tenant_id,
    unit_id = EXCLUDED.unit_id,
    session_id = EXCLUDED.session_id,
    current_table_id = EXCLUDED.current_table_id,
    tab_number = EXCLUDED.tab_number,
    type = EXCLUDED.type,
    customer_name = EXCLUDED.customer_name,
    status = EXCLUDED.status,
    subtotal = EXCLUDED.subtotal,
    service_fee = EXCLUDED.service_fee,
    total = EXCLUDED.total,
    updated_at = NOW();

-- ============================================================================
-- TABS DO GASTROBAR CENTRAL (Híbrido - tenant 33333...)
-- Demonstra AMBOS os modelos: session tabs (restaurante) + standalone (bar)
-- ============================================================================

-- Tab de SESSÃO no GastroBar - Mesa G01 (modo restaurante - almoço)
INSERT INTO tabs (
    id, tenant_id, unit_id, session_id, current_table_id,
    tab_number, type, customer_name, customer_phone,
    status, subtotal, service_fee, service_fee_pct, include_service_fee, total,
    opened_at, created_at, updated_at
)
VALUES (
    'ffff3333-3333-3333-3333-000000000001',
    '33333333-3333-3333-3333-333333333333',
    'cccc1111-1111-1111-1111-111111111111',
    'eeee3333-3333-3333-3333-000000000001',  -- SESSION_GASTRO_G01
    'aabb3333-3333-3333-3333-000000000001',  -- TABLE_G01
    'G01-A',
    'session',
    'Carlos Gourmet',
    '11988887777',
    'open',
    180.00,  -- almoço mais elaborado
    21.60,   -- 12% service fee (hybrid tem 12%)
    12.00,
    true,
    201.60,
    NOW() - INTERVAL '45 minutes',
    NOW() - INTERVAL '45 minutes',
    NOW() - INTERVAL '30 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    tenant_id = EXCLUDED.tenant_id,
    unit_id = EXCLUDED.unit_id,
    session_id = EXCLUDED.session_id,
    current_table_id = EXCLUDED.current_table_id,
    tab_number = EXCLUDED.tab_number,
    type = EXCLUDED.type,
    customer_name = EXCLUDED.customer_name,
    status = EXCLUDED.status,
    subtotal = EXCLUDED.subtotal,
    service_fee = EXCLUDED.service_fee,
    total = EXCLUDED.total,
    updated_at = NOW();

-- Tab de SESSÃO no GastroBar - Mesa G02 (awaiting_payment)
INSERT INTO tabs (
    id, tenant_id, unit_id, session_id, current_table_id,
    tab_number, type, customer_name,
    status, subtotal, service_fee, service_fee_pct, include_service_fee, total,
    opened_at, created_at, updated_at
)
VALUES (
    'ffff3333-3333-3333-3333-000000000002',
    '33333333-3333-3333-3333-333333333333',
    'cccc1111-1111-1111-1111-111111111111',
    'eeee3333-3333-3333-3333-000000000002',  -- SESSION_GASTRO_G02
    'aabb3333-3333-3333-3333-000000000002',  -- TABLE_G02
    'G02-A',
    'session',
    'Família Souza',
    'awaiting_payment',
    350.00,  -- almoço família
    42.00,   -- 12%
    12.00,
    true,
    392.00,
    NOW() - INTERVAL '2 hours',
    NOW() - INTERVAL '2 hours',
    NOW() - INTERVAL '15 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    tenant_id = EXCLUDED.tenant_id,
    unit_id = EXCLUDED.unit_id,
    session_id = EXCLUDED.session_id,
    current_table_id = EXCLUDED.current_table_id,
    tab_number = EXCLUDED.tab_number,
    type = EXCLUDED.type,
    customer_name = EXCLUDED.customer_name,
    status = EXCLUDED.status,
    subtotal = EXCLUDED.subtotal,
    service_fee = EXCLUDED.service_fee,
    total = EXCLUDED.total,
    updated_at = NOW();

-- Tab de SESSÃO no GastroBar - Mesa B01 (modo bar - happy hour)
INSERT INTO tabs (
    id, tenant_id, unit_id, session_id, current_table_id,
    tab_number, type, customer_name,
    status, subtotal, service_fee, service_fee_pct, include_service_fee, total,
    opened_at, created_at, updated_at
)
VALUES (
    'ffff3333-3333-3333-3333-000000000003',
    '33333333-3333-3333-3333-333333333333',
    'cccc1111-1111-1111-1111-111111111111',
    'eeee3333-3333-3333-3333-000000000003',  -- SESSION_GASTRO_B01
    'aabb3333-3333-3333-3333-000000000005',  -- TABLE_B01
    'B01-A',
    'session',
    'Turma Happy Hour',
    'open',
    240.00,
    28.80,
    12.00,
    true,
    268.80,
    NOW() - INTERVAL '1 hour',
    NOW() - INTERVAL '1 hour',
    NOW() - INTERVAL '30 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    tenant_id = EXCLUDED.tenant_id,
    unit_id = EXCLUDED.unit_id,
    session_id = EXCLUDED.session_id,
    current_table_id = EXCLUDED.current_table_id,
    tab_number = EXCLUDED.tab_number,
    type = EXCLUDED.type,
    customer_name = EXCLUDED.customer_name,
    status = EXCLUDED.status,
    subtotal = EXCLUDED.subtotal,
    service_fee = EXCLUDED.service_fee,
    total = EXCLUDED.total,
    updated_at = NOW();

-- Tab STANDALONE no GastroBar - Área Lounge (cliente CPF à noite)
INSERT INTO tabs (
    id, tenant_id, unit_id, session_id, current_table_id, current_area_id,
    tab_number, type, customer_name, customer_document,
    status, minimum_consumption, subtotal, service_fee, service_fee_pct, include_service_fee, total,
    opened_at, created_at, updated_at
)
VALUES (
    'ffff3333-3333-3333-3333-000000000004',
    '33333333-3333-3333-3333-333333333333',
    'cccc1111-1111-1111-1111-111111111111',
    NULL,  -- standalone - sem sessão
    NULL,  -- sem mesa fixa
    'ccdd3333-3333-3333-3333-000000000002',  -- AREA_LOUNGE
    '0001',
    'standalone',
    'Ricardo Nightlife',
    '111.222.333-44',
    'open',
    80.00,  -- minimum consumption do hybrid
    120.00,
    14.40,
    12.00,
    true,
    134.40,
    NOW() - INTERVAL '2 hours',
    NOW() - INTERVAL '2 hours',
    NOW() - INTERVAL '1 hour'
)
ON CONFLICT (id) DO UPDATE SET
    tenant_id = EXCLUDED.tenant_id,
    unit_id = EXCLUDED.unit_id,
    current_area_id = EXCLUDED.current_area_id,
    tab_number = EXCLUDED.tab_number,
    type = EXCLUDED.type,
    customer_name = EXCLUDED.customer_name,
    customer_document = EXCLUDED.customer_document,
    status = EXCLUDED.status,
    minimum_consumption = EXCLUDED.minimum_consumption,
    subtotal = EXCLUDED.subtotal,
    service_fee = EXCLUDED.service_fee,
    total = EXCLUDED.total,
    updated_at = NOW();

-- Tab STANDALONE no GastroBar - Área Bar (cliente CPF)
INSERT INTO tabs (
    id, tenant_id, unit_id, session_id, current_table_id, current_area_id,
    tab_number, type, customer_name, customer_document,
    status, minimum_consumption, subtotal, service_fee, service_fee_pct, include_service_fee, total,
    opened_at, created_at, updated_at
)
VALUES (
    'ffff3333-3333-3333-3333-000000000005',
    '33333333-3333-3333-3333-333333333333',
    'cccc1111-1111-1111-1111-111111111111',
    NULL,
    NULL,
    'ccdd3333-3333-3333-3333-000000000001',  -- AREA_BAR
    '0002',
    'standalone',
    'Amanda Bartender',
    '555.666.777-88',
    'open',
    80.00,
    95.00,
    11.40,
    12.00,
    true,
    106.40,
    NOW() - INTERVAL '1 hour 30 minutes',
    NOW() - INTERVAL '1 hour 30 minutes',
    NOW() - INTERVAL '45 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    tenant_id = EXCLUDED.tenant_id,
    unit_id = EXCLUDED.unit_id,
    current_area_id = EXCLUDED.current_area_id,
    tab_number = EXCLUDED.tab_number,
    type = EXCLUDED.type,
    customer_name = EXCLUDED.customer_name,
    customer_document = EXCLUDED.customer_document,
    status = EXCLUDED.status,
    minimum_consumption = EXCLUDED.minimum_consumption,
    subtotal = EXCLUDED.subtotal,
    service_fee = EXCLUDED.service_fee,
    total = EXCLUDED.total,
    updated_at = NOW();

-- Tab STANDALONE PAGA no GastroBar (histórico)
INSERT INTO tabs (
    id, tenant_id, unit_id, session_id, current_table_id, current_area_id,
    tab_number, type, customer_name, customer_document,
    status, minimum_consumption, subtotal, service_fee, service_fee_pct, include_service_fee, total,
    opened_at, closed_at, created_at, updated_at
)
VALUES (
    'ffff3333-3333-3333-3333-000000000006',
    '33333333-3333-3333-3333-333333333333',
    'cccc1111-1111-1111-1111-111111111111',
    NULL,
    NULL,
    'ccdd3333-3333-3333-3333-000000000003',  -- AREA_TERRACO
    '0099',
    'standalone',
    'Cliente Histórico',
    '999.888.777-66',
    'paid',
    80.00,
    200.00,
    24.00,
    12.00,
    true,
    224.00,
    NOW() - INTERVAL '1 day',
    NOW() - INTERVAL '22 hours',
    NOW() - INTERVAL '1 day',
    NOW() - INTERVAL '22 hours'
)
ON CONFLICT (id) DO UPDATE SET
    tenant_id = EXCLUDED.tenant_id,
    unit_id = EXCLUDED.unit_id,
    current_area_id = EXCLUDED.current_area_id,
    tab_number = EXCLUDED.tab_number,
    type = EXCLUDED.type,
    customer_name = EXCLUDED.customer_name,
    customer_document = EXCLUDED.customer_document,
    status = EXCLUDED.status,
    subtotal = EXCLUDED.subtotal,
    service_fee = EXCLUDED.service_fee,
    total = EXCLUDED.total,
    closed_at = EXCLUDED.closed_at,
    updated_at = NOW();

-- ============================================================================
-- TABS DEDICADAS PARA TESTES DE TRANSFER-ITEMS E SPLIT-ITEM
-- Isolamento total para evitar conflitos com outros testes
-- ============================================================================

-- Tab SOURCE para teste de TRANSFER-ITEMS
INSERT INTO tabs (
    id, tenant_id, unit_id, session_id, current_table_id,
    tab_number, type, customer_name,
    status, subtotal, service_fee, service_fee_pct, include_service_fee, total,
    opened_at, created_at, updated_at
)
VALUES (
    'ffff1111-1111-1111-1111-000000000030',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'eeee1111-1111-1111-1111-000000000030',  -- SESSION_FOR_TRANSFER
    'aabb1111-1111-1111-1111-000000000006',  -- TABLE_V1
    'V1-TRANSFER-A',
    'session',
    'Cliente Transfer Source',
    'open',
    200.00,
    20.00,
    10.00,
    true,
    220.00,
    NOW() - INTERVAL '30 minutes',
    NOW() - INTERVAL '30 minutes',
    NOW() - INTERVAL '30 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    status = 'open',
    subtotal = 200.00,
    service_fee = 20.00,
    total = 220.00,
    updated_at = NOW();

-- Tab TARGET para teste de TRANSFER-ITEMS
INSERT INTO tabs (
    id, tenant_id, unit_id, session_id, current_table_id,
    tab_number, type, customer_name,
    status, subtotal, service_fee, service_fee_pct, include_service_fee, total,
    opened_at, created_at, updated_at
)
VALUES (
    'ffff1111-1111-1111-1111-000000000031',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'eeee1111-1111-1111-1111-000000000030',  -- SESSION_FOR_TRANSFER (mesma sessão)
    'aabb1111-1111-1111-1111-000000000006',  -- TABLE_V1
    'V1-TRANSFER-B',
    'session',
    'Cliente Transfer Target',
    'open',
    50.00,
    5.00,
    10.00,
    true,
    55.00,
    NOW() - INTERVAL '25 minutes',
    NOW() - INTERVAL '25 minutes',
    NOW() - INTERVAL '25 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    status = 'open',
    subtotal = 50.00,
    service_fee = 5.00,
    total = 55.00,
    updated_at = NOW();

-- Tab para teste de SPLIT-ITEM (tem item com quantidade > 1)
INSERT INTO tabs (
    id, tenant_id, unit_id, session_id, current_table_id,
    tab_number, type, customer_name,
    status, subtotal, service_fee, service_fee_pct, include_service_fee, total,
    opened_at, created_at, updated_at
)
VALUES (
    'ffff1111-1111-1111-1111-000000000032',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'eeee1111-1111-1111-1111-000000000030',  -- SESSION_FOR_TRANSFER (mesma sessão)
    'aabb1111-1111-1111-1111-000000000006',  -- TABLE_V1
    'V1-SPLIT-A',
    'session',
    'Cliente Split Item',
    'open',
    179.80,  -- 2 x file mignon
    17.98,
    10.00,
    true,
    197.78,
    NOW() - INTERVAL '20 minutes',
    NOW() - INTERVAL '20 minutes',
    NOW() - INTERVAL '20 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    status = 'open',
    subtotal = 179.80,
    service_fee = 17.98,
    total = 197.78,
    updated_at = NOW();
