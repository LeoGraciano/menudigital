-- Fixture: Sessões de Mesa (Table Sessions)
--
-- Cenários de teste:
-- 1. Sessão ativa (cliente pode fazer pedidos)
-- 2. Sessão aguardando pagamento (cliente NÃO pode fazer pedidos)
-- 3. Sessão fechada (histórico)
-- 4. Mesa sem sessão ativa (disponível)
--
-- IMPORTANTE: Estas fixtures testam a segurança do sistema
-- - Cliente com token antigo NÃO pode fazer pedidos
-- - Cliente com sessão fechada NÃO pode fazer pedidos
-- - Apenas sessão 'active' permite novos pedidos

-- Sessão ATIVA na Mesa 01 (cliente pode fazer pedidos)
INSERT INTO table_sessions (
    id, tenant_id, unit_id, table_id, original_table_id,
    session_token, status,
    guests_count, customer_name, notes,
    started_at, created_at, updated_at
)
VALUES (
    'eeee1111-1111-1111-1111-000000000001',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'aabb1111-1111-1111-1111-000000000001',
    'aabb1111-1111-1111-1111-000000000001',
    'active_session_token_abc123def456',
    'active',
    2,
    'João Silva',
    NULL,
    NOW() - INTERVAL '30 minutes',
    NOW() - INTERVAL '30 minutes',
    NOW() - INTERVAL '30 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    tenant_id = EXCLUDED.tenant_id,
    unit_id = EXCLUDED.unit_id,
    table_id = EXCLUDED.table_id,
    original_table_id = EXCLUDED.original_table_id,
    session_token = EXCLUDED.session_token,
    status = EXCLUDED.status,
    guests_count = EXCLUDED.guests_count,
    customer_name = EXCLUDED.customer_name,
    notes = EXCLUDED.notes,
    started_at = EXCLUDED.started_at,
    updated_at = NOW();

-- Atualizar Mesa 01 para occupied (upsert via UPDATE não precisa de ON CONFLICT)
UPDATE tables SET status = 'occupied', updated_at = NOW()
WHERE id = 'aabb1111-1111-1111-1111-000000000001';

-- Sessão AGUARDANDO PAGAMENTO na Mesa 02 (cliente NÃO pode fazer pedidos)
INSERT INTO table_sessions (
    id, tenant_id, unit_id, table_id, original_table_id,
    session_token, status,
    guests_count, customer_name, notes,
    started_at, created_at, updated_at
)
VALUES (
    'eeee1111-1111-1111-1111-000000000002',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'aabb1111-1111-1111-1111-000000000002',
    'aabb1111-1111-1111-1111-000000000002',
    'awaiting_session_token_ghi789jkl012',
    'awaiting_payment',
    4,
    'Maria Santos',
    'Aniversário',
    NOW() - INTERVAL '2 hours',
    NOW() - INTERVAL '2 hours',
    NOW() - INTERVAL '10 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    tenant_id = EXCLUDED.tenant_id,
    unit_id = EXCLUDED.unit_id,
    table_id = EXCLUDED.table_id,
    original_table_id = EXCLUDED.original_table_id,
    session_token = EXCLUDED.session_token,
    status = EXCLUDED.status,
    guests_count = EXCLUDED.guests_count,
    customer_name = EXCLUDED.customer_name,
    notes = EXCLUDED.notes,
    started_at = EXCLUDED.started_at,
    updated_at = NOW();

-- Atualizar Mesa 02 para occupied
UPDATE tables SET status = 'occupied', updated_at = NOW()
WHERE id = 'aabb1111-1111-1111-1111-000000000002';

-- Sessão FECHADA na Mesa 03 (histórico - mesa livre agora)
INSERT INTO table_sessions (
    id, tenant_id, unit_id, table_id, original_table_id,
    session_token, status,
    guests_count, customer_name, notes,
    started_at, ended_at, created_at, updated_at
)
VALUES (
    'eeee1111-1111-1111-1111-000000000003',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'aabb1111-1111-1111-1111-000000000003',
    'aabb1111-1111-1111-1111-000000000003',
    'closed_session_token_mno345pqr678',
    'closed',
    2,
    'Pedro Oliveira',
    NULL,
    NOW() - INTERVAL '5 hours',
    NOW() - INTERVAL '3 hours',
    NOW() - INTERVAL '5 hours',
    NOW() - INTERVAL '3 hours'
)
ON CONFLICT (id) DO UPDATE SET
    tenant_id = EXCLUDED.tenant_id,
    unit_id = EXCLUDED.unit_id,
    table_id = EXCLUDED.table_id,
    original_table_id = EXCLUDED.original_table_id,
    session_token = EXCLUDED.session_token,
    status = EXCLUDED.status,
    guests_count = EXCLUDED.guests_count,
    customer_name = EXCLUDED.customer_name,
    notes = EXCLUDED.notes,
    started_at = EXCLUDED.started_at,
    ended_at = EXCLUDED.ended_at,
    updated_at = NOW();

-- Mesa 03 permanece available (padrão da fixture 006)

-- Sessão ANTIGA FECHADA na Mesa 01 (token antigo - NÃO pode ser usado)
-- Isso testa que mesmo com token válido de sessão anterior, não funciona
INSERT INTO table_sessions (
    id, tenant_id, unit_id, table_id, original_table_id,
    session_token, status,
    guests_count, customer_name, notes,
    started_at, ended_at, created_at, updated_at
)
VALUES (
    'eeee1111-1111-1111-1111-000000000004',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'aabb1111-1111-1111-1111-000000000001',
    'aabb1111-1111-1111-1111-000000000001',
    'old_session_token_expired_xyz999',
    'closed',
    3,
    'Cliente Anterior',
    NULL,
    NOW() - INTERVAL '1 day',
    NOW() - INTERVAL '23 hours',
    NOW() - INTERVAL '1 day',
    NOW() - INTERVAL '23 hours'
)
ON CONFLICT (id) DO UPDATE SET
    tenant_id = EXCLUDED.tenant_id,
    unit_id = EXCLUDED.unit_id,
    table_id = EXCLUDED.table_id,
    original_table_id = EXCLUDED.original_table_id,
    session_token = EXCLUDED.session_token,
    status = EXCLUDED.status,
    guests_count = EXCLUDED.guests_count,
    customer_name = EXCLUDED.customer_name,
    notes = EXCLUDED.notes,
    started_at = EXCLUDED.started_at,
    ended_at = EXCLUDED.ended_at,
    updated_at = NOW();

-- Sessão ATIVA na Mesa 04 (sem nome do cliente - anônimo)
INSERT INTO table_sessions (
    id, tenant_id, unit_id, table_id, original_table_id,
    session_token, status,
    guests_count, customer_name, notes,
    started_at, created_at, updated_at
)
VALUES (
    'eeee1111-1111-1111-1111-000000000005',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'aabb1111-1111-1111-1111-000000000004',
    'aabb1111-1111-1111-1111-000000000004',
    'anonymous_session_token_abc999xyz',
    'active',
    1,
    NULL,
    NULL,
    NOW() - INTERVAL '15 minutes',
    NOW() - INTERVAL '15 minutes',
    NOW() - INTERVAL '15 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    tenant_id = EXCLUDED.tenant_id,
    unit_id = EXCLUDED.unit_id,
    table_id = EXCLUDED.table_id,
    original_table_id = EXCLUDED.original_table_id,
    session_token = EXCLUDED.session_token,
    status = EXCLUDED.status,
    guests_count = EXCLUDED.guests_count,
    customer_name = EXCLUDED.customer_name,
    notes = EXCLUDED.notes,
    started_at = EXCLUDED.started_at,
    updated_at = NOW();

-- Atualizar Mesa 04 para occupied
UPDATE tables SET status = 'occupied', updated_at = NOW()
WHERE id = 'aabb1111-1111-1111-1111-000000000004';

-- ============================================================================
-- SESSÕES DEDICADAS PARA TESTES (isolamento entre testes paralelos)
-- ============================================================================

-- Sessão ATIVA na Mesa V2 (dedicada para teste de TRANSFER)
INSERT INTO table_sessions (
    id, tenant_id, unit_id, table_id, original_table_id,
    session_token, status,
    guests_count, customer_name, notes,
    started_at, created_at, updated_at
)
VALUES (
    'eeee1111-1111-1111-1111-000000000010',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'aabb1111-1111-1111-1111-000000000007',  -- V2
    'aabb1111-1111-1111-1111-000000000007',
    'transfer_test_session_token_v2abc',
    'active',
    2,
    'Cliente Transfer Test',
    NULL,
    NOW() - INTERVAL '20 minutes',
    NOW() - INTERVAL '20 minutes',
    NOW() - INTERVAL '20 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    tenant_id = EXCLUDED.tenant_id,
    unit_id = EXCLUDED.unit_id,
    table_id = EXCLUDED.table_id,
    original_table_id = EXCLUDED.original_table_id,
    session_token = EXCLUDED.session_token,
    status = EXCLUDED.status,
    guests_count = EXCLUDED.guests_count,
    customer_name = EXCLUDED.customer_name,
    notes = EXCLUDED.notes,
    started_at = EXCLUDED.started_at,
    updated_at = NOW();

-- Atualizar Mesa V2 para occupied
UPDATE tables SET status = 'occupied', updated_at = NOW()
WHERE id = 'aabb1111-1111-1111-1111-000000000007';

-- Sessão ATIVA na Mesa VIP1 (dedicada para teste de STATUS TRANSITION)
INSERT INTO table_sessions (
    id, tenant_id, unit_id, table_id, original_table_id,
    session_token, status,
    guests_count, customer_name, notes,
    started_at, created_at, updated_at
)
VALUES (
    'eeee1111-1111-1111-1111-000000000011',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'aabb1111-1111-1111-1111-000000000008',  -- VIP1
    'aabb1111-1111-1111-1111-000000000008',
    'status_test_session_token_vip1ab',
    'active',
    6,
    'Cliente Status Test',
    'VIP - Status Transition Test',
    NOW() - INTERVAL '10 minutes',
    NOW() - INTERVAL '10 minutes',
    NOW() - INTERVAL '10 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    tenant_id = EXCLUDED.tenant_id,
    unit_id = EXCLUDED.unit_id,
    table_id = EXCLUDED.table_id,
    original_table_id = EXCLUDED.original_table_id,
    session_token = EXCLUDED.session_token,
    status = EXCLUDED.status,
    guests_count = EXCLUDED.guests_count,
    customer_name = EXCLUDED.customer_name,
    notes = EXCLUDED.notes,
    started_at = EXCLUDED.started_at,
    updated_at = NOW();

-- Atualizar Mesa VIP1 para occupied
UPDATE tables SET status = 'occupied', updated_at = NOW()
WHERE id = 'aabb1111-1111-1111-1111-000000000008';

-- ============================================================================
-- SESSÕES DO GASTROBAR CENTRAL (Híbrido - tenant 33333...)
-- Testa o modelo híbrido: Restaurante + Bar
-- ============================================================================

-- Sessão ATIVA no GastroBar - Mesa G01 (modo restaurante durante almoço)
INSERT INTO table_sessions (
    id, tenant_id, unit_id, table_id, original_table_id,
    session_token, status,
    guests_count, customer_name, notes,
    started_at, created_at, updated_at
)
VALUES (
    'eeee3333-3333-3333-3333-000000000001',
    '33333333-3333-3333-3333-333333333333',
    'cccc1111-1111-1111-1111-111111111111',
    'aabb3333-3333-3333-3333-000000000001',  -- G01
    'aabb3333-3333-3333-3333-000000000001',
    'gastro_session_token_g01_abc123',
    'active',
    2,
    'Carlos Gourmet',
    'Cliente frequente',
    NOW() - INTERVAL '45 minutes',
    NOW() - INTERVAL '45 minutes',
    NOW() - INTERVAL '45 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    tenant_id = EXCLUDED.tenant_id,
    unit_id = EXCLUDED.unit_id,
    table_id = EXCLUDED.table_id,
    original_table_id = EXCLUDED.original_table_id,
    session_token = EXCLUDED.session_token,
    status = EXCLUDED.status,
    guests_count = EXCLUDED.guests_count,
    customer_name = EXCLUDED.customer_name,
    notes = EXCLUDED.notes,
    started_at = EXCLUDED.started_at,
    updated_at = NOW();

-- Atualizar Mesa G01 para occupied
UPDATE tables SET status = 'occupied', updated_at = NOW()
WHERE id = 'aabb3333-3333-3333-3333-000000000001';

-- Sessão AWAITING_PAYMENT no GastroBar - Mesa G02
INSERT INTO table_sessions (
    id, tenant_id, unit_id, table_id, original_table_id,
    session_token, status,
    guests_count, customer_name, notes,
    started_at, created_at, updated_at
)
VALUES (
    'eeee3333-3333-3333-3333-000000000002',
    '33333333-3333-3333-3333-333333333333',
    'cccc1111-1111-1111-1111-111111111111',
    'aabb3333-3333-3333-3333-000000000002',  -- G02
    'aabb3333-3333-3333-3333-000000000002',
    'gastro_session_token_g02_def456',
    'awaiting_payment',
    4,
    'Família Souza',
    'Almoço de domingo',
    NOW() - INTERVAL '2 hours',
    NOW() - INTERVAL '2 hours',
    NOW() - INTERVAL '15 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    tenant_id = EXCLUDED.tenant_id,
    unit_id = EXCLUDED.unit_id,
    table_id = EXCLUDED.table_id,
    original_table_id = EXCLUDED.original_table_id,
    session_token = EXCLUDED.session_token,
    status = EXCLUDED.status,
    guests_count = EXCLUDED.guests_count,
    customer_name = EXCLUDED.customer_name,
    notes = EXCLUDED.notes,
    started_at = EXCLUDED.started_at,
    updated_at = NOW();

-- Atualizar Mesa G02 para occupied
UPDATE tables SET status = 'occupied', updated_at = NOW()
WHERE id = 'aabb3333-3333-3333-3333-000000000002';

-- Sessão ATIVA no GastroBar - Mesa Bar B01 (modo bar à noite)
INSERT INTO table_sessions (
    id, tenant_id, unit_id, table_id, original_table_id,
    session_token, status,
    guests_count, customer_name, notes,
    started_at, created_at, updated_at
)
VALUES (
    'eeee3333-3333-3333-3333-000000000003',
    '33333333-3333-3333-3333-333333333333',
    'cccc1111-1111-1111-1111-111111111111',
    'aabb3333-3333-3333-3333-000000000005',  -- B01
    'aabb3333-3333-3333-3333-000000000005',
    'gastro_session_token_b01_ghi789',
    'active',
    4,
    'Turma do Happy Hour',
    NULL,
    NOW() - INTERVAL '1 hour',
    NOW() - INTERVAL '1 hour',
    NOW() - INTERVAL '30 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    tenant_id = EXCLUDED.tenant_id,
    unit_id = EXCLUDED.unit_id,
    table_id = EXCLUDED.table_id,
    original_table_id = EXCLUDED.original_table_id,
    session_token = EXCLUDED.session_token,
    status = EXCLUDED.status,
    guests_count = EXCLUDED.guests_count,
    customer_name = EXCLUDED.customer_name,
    notes = EXCLUDED.notes,
    started_at = EXCLUDED.started_at,
    updated_at = NOW();

-- Atualizar Mesa B01 para occupied
UPDATE tables SET status = 'occupied', updated_at = NOW()
WHERE id = 'aabb3333-3333-3333-3333-000000000005';

-- ============================================================================
-- SESSÕES DEDICADAS PARA TESTES DE UNIDADE (table_session_tests.rs)
-- Estas sessões NÃO devem ser modificadas por testes HTTP
-- ============================================================================

-- Sessão AWAITING_PAYMENT dedicada para testes de unidade (TABLE_UNIT_LIFECYCLE)
INSERT INTO table_sessions (
    id, tenant_id, unit_id, table_id, original_table_id,
    session_token, status,
    guests_count, customer_name, notes,
    started_at, created_at, updated_at
)
VALUES (
    'eeee1111-1111-1111-1111-000000000020',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'aabb1111-1111-1111-1111-000000000013',  -- TABLE_UNIT_LIFECYCLE
    'aabb1111-1111-1111-1111-000000000013',
    'unit_test_awaiting_token_xyz789',
    'awaiting_payment',
    2,
    'Unit Test Awaiting',
    'Sessão dedicada para testes de unidade',
    NOW() - INTERVAL '1 hour',
    NOW() - INTERVAL '1 hour',
    NOW() - INTERVAL '5 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    tenant_id = EXCLUDED.tenant_id,
    unit_id = EXCLUDED.unit_id,
    table_id = EXCLUDED.table_id,
    original_table_id = EXCLUDED.original_table_id,
    session_token = EXCLUDED.session_token,
    status = EXCLUDED.status,
    guests_count = EXCLUDED.guests_count,
    customer_name = EXCLUDED.customer_name,
    notes = EXCLUDED.notes,
    started_at = EXCLUDED.started_at,
    updated_at = NOW();

-- Atualizar TABLE_UNIT_LIFECYCLE para occupied
UPDATE tables SET status = 'occupied', updated_at = NOW()
WHERE id = 'aabb1111-1111-1111-1111-000000000013';

-- Sessão ATIVA dedicada para testes de unidade (TABLE_UNIT_ACTIVE_SESSION)
-- Esta sessão NÃO deve ser modificada por testes HTTP
INSERT INTO table_sessions (
    id, tenant_id, unit_id, table_id, original_table_id,
    session_token, status,
    guests_count, customer_name, notes,
    started_at, created_at, updated_at
)
VALUES (
    'eeee1111-1111-1111-1111-000000000021',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'aabb1111-1111-1111-1111-000000000014',  -- TABLE_UNIT_ACTIVE_SESSION
    'aabb1111-1111-1111-1111-000000000014',
    'unit_test_active_token_abc123xyz',
    'active',
    2,
    'Unit Test Active Session',
    'Sessão dedicada para testes de unidade - NÃO MODIFICAR',
    NOW() - INTERVAL '30 minutes',
    NOW() - INTERVAL '30 minutes',
    NOW() - INTERVAL '30 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    tenant_id = EXCLUDED.tenant_id,
    unit_id = EXCLUDED.unit_id,
    table_id = EXCLUDED.table_id,
    original_table_id = EXCLUDED.original_table_id,
    session_token = EXCLUDED.session_token,
    status = EXCLUDED.status,
    guests_count = EXCLUDED.guests_count,
    customer_name = EXCLUDED.customer_name,
    notes = EXCLUDED.notes,
    started_at = EXCLUDED.started_at,
    updated_at = NOW();

-- Atualizar TABLE_UNIT_ACTIVE_SESSION para occupied
UPDATE tables SET status = 'occupied', updated_at = NOW()
WHERE id = 'aabb1111-1111-1111-1111-000000000014';

-- ============================================================================
-- SESSÃO DEDICADA PARA TESTE DE CRIAÇÃO DE TAB POR WAITER
-- Esta sessão NÃO tem tabs para evitar conflito de tab_number
-- ============================================================================

-- Sessão ATIVA dedicada para teste de waiter criar tab (Mesa BAR1)
INSERT INTO table_sessions (
    id, tenant_id, unit_id, table_id, original_table_id,
    session_token, status,
    guests_count, customer_name, notes,
    started_at, created_at, updated_at
)
VALUES (
    'eeee1111-1111-1111-1111-000000000012',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'aabb1111-1111-1111-1111-000000000009',  -- TABLE_BAR1
    'aabb1111-1111-1111-1111-000000000009',
    'waiter_tab_test_session_token_bar1',
    'active',
    2,
    'Cliente Waiter Tab Test',
    'Sessão dedicada para teste de criação de tab por waiter',
    NOW() - INTERVAL '5 minutes',
    NOW() - INTERVAL '5 minutes',
    NOW() - INTERVAL '5 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    tenant_id = EXCLUDED.tenant_id,
    unit_id = EXCLUDED.unit_id,
    table_id = EXCLUDED.table_id,
    original_table_id = EXCLUDED.original_table_id,
    session_token = EXCLUDED.session_token,
    status = EXCLUDED.status,
    guests_count = EXCLUDED.guests_count,
    customer_name = EXCLUDED.customer_name,
    notes = EXCLUDED.notes,
    started_at = EXCLUDED.started_at,
    updated_at = NOW();

-- Atualizar TABLE_BAR1 para occupied
UPDATE tables SET status = 'occupied', updated_at = NOW()
WHERE id = 'aabb1111-1111-1111-1111-000000000009';

-- ============================================================================
-- SESSÃO DEDICADA PARA TESTES DE TRANSFER-ITEMS E SPLIT-ITEM
-- ============================================================================

-- Sessão ATIVA dedicada para teste de transfer-items e split-item (Mesa V1)
INSERT INTO table_sessions (
    id, tenant_id, unit_id, table_id, original_table_id,
    session_token, status,
    guests_count, customer_name, notes,
    started_at, created_at, updated_at
)
VALUES (
    'eeee1111-1111-1111-1111-000000000030',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'aabb1111-1111-1111-1111-000000000006',  -- TABLE_V1
    'aabb1111-1111-1111-1111-000000000006',
    'transfer_split_test_session_token',
    'active',
    4,
    'Grupo Transfer/Split Test',
    'Sessão dedicada para testes de transfer-items e split-item',
    NOW() - INTERVAL '30 minutes',
    NOW() - INTERVAL '30 minutes',
    NOW() - INTERVAL '30 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    tenant_id = EXCLUDED.tenant_id,
    unit_id = EXCLUDED.unit_id,
    table_id = EXCLUDED.table_id,
    original_table_id = EXCLUDED.original_table_id,
    session_token = EXCLUDED.session_token,
    status = EXCLUDED.status,
    guests_count = EXCLUDED.guests_count,
    customer_name = EXCLUDED.customer_name,
    notes = EXCLUDED.notes,
    started_at = EXCLUDED.started_at,
    updated_at = NOW();

-- Atualizar TABLE_V1 para occupied
UPDATE tables SET status = 'occupied', updated_at = NOW()
WHERE id = 'aabb1111-1111-1111-1111-000000000006';
