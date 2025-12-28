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
    id, tenant_id, unit_id, table_id,
    session_token, status,
    guests_count, customer_name,
    started_at, created_at, updated_at
)
VALUES (
    'eeee1111-1111-1111-1111-000000000001',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'aabb1111-1111-1111-1111-000000000001',
    'active_session_token_abc123def456',
    'active',
    2,
    'João Silva',
    NOW() - INTERVAL '30 minutes',
    NOW() - INTERVAL '30 minutes',
    NOW() - INTERVAL '30 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    tenant_id = EXCLUDED.tenant_id,
    unit_id = EXCLUDED.unit_id,
    table_id = EXCLUDED.table_id,
    session_token = EXCLUDED.session_token,
    status = EXCLUDED.status,
    guests_count = EXCLUDED.guests_count,
    customer_name = EXCLUDED.customer_name,
    started_at = EXCLUDED.started_at,
    updated_at = NOW();

-- Atualizar Mesa 01 para occupied (upsert via UPDATE não precisa de ON CONFLICT)
UPDATE tables SET status = 'occupied', updated_at = NOW()
WHERE id = 'aabb1111-1111-1111-1111-000000000001';

-- Sessão AGUARDANDO PAGAMENTO na Mesa 02 (cliente NÃO pode fazer pedidos)
INSERT INTO table_sessions (
    id, tenant_id, unit_id, table_id,
    session_token, status,
    guests_count, customer_name,
    started_at, created_at, updated_at
)
VALUES (
    'eeee1111-1111-1111-1111-000000000002',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'aabb1111-1111-1111-1111-000000000002',
    'awaiting_session_token_ghi789jkl012',
    'awaiting_payment',
    4,
    'Maria Santos',
    NOW() - INTERVAL '2 hours',
    NOW() - INTERVAL '2 hours',
    NOW() - INTERVAL '10 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    tenant_id = EXCLUDED.tenant_id,
    unit_id = EXCLUDED.unit_id,
    table_id = EXCLUDED.table_id,
    session_token = EXCLUDED.session_token,
    status = EXCLUDED.status,
    guests_count = EXCLUDED.guests_count,
    customer_name = EXCLUDED.customer_name,
    started_at = EXCLUDED.started_at,
    updated_at = NOW();

-- Atualizar Mesa 02 para occupied
UPDATE tables SET status = 'occupied', updated_at = NOW()
WHERE id = 'aabb1111-1111-1111-1111-000000000002';

-- Sessão FECHADA na Mesa 03 (histórico - mesa livre agora)
INSERT INTO table_sessions (
    id, tenant_id, unit_id, table_id,
    session_token, status,
    guests_count, customer_name,
    started_at, ended_at, created_at, updated_at
)
VALUES (
    'eeee1111-1111-1111-1111-000000000003',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'aabb1111-1111-1111-1111-000000000003',
    'closed_session_token_mno345pqr678',
    'closed',
    2,
    'Pedro Oliveira',
    NOW() - INTERVAL '5 hours',
    NOW() - INTERVAL '3 hours',
    NOW() - INTERVAL '5 hours',
    NOW() - INTERVAL '3 hours'
)
ON CONFLICT (id) DO UPDATE SET
    tenant_id = EXCLUDED.tenant_id,
    unit_id = EXCLUDED.unit_id,
    table_id = EXCLUDED.table_id,
    session_token = EXCLUDED.session_token,
    status = EXCLUDED.status,
    guests_count = EXCLUDED.guests_count,
    customer_name = EXCLUDED.customer_name,
    started_at = EXCLUDED.started_at,
    ended_at = EXCLUDED.ended_at,
    updated_at = NOW();

-- Mesa 03 permanece available (padrão da fixture 006)

-- Sessão ANTIGA FECHADA na Mesa 01 (token antigo - NÃO pode ser usado)
-- Isso testa que mesmo com token válido de sessão anterior, não funciona
INSERT INTO table_sessions (
    id, tenant_id, unit_id, table_id,
    session_token, status,
    guests_count, customer_name,
    started_at, ended_at, created_at, updated_at
)
VALUES (
    'eeee1111-1111-1111-1111-000000000004',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'aabb1111-1111-1111-1111-000000000001',
    'old_session_token_expired_xyz999',
    'closed',
    3,
    'Cliente Anterior',
    NOW() - INTERVAL '1 day',
    NOW() - INTERVAL '23 hours',
    NOW() - INTERVAL '1 day',
    NOW() - INTERVAL '23 hours'
)
ON CONFLICT (id) DO UPDATE SET
    tenant_id = EXCLUDED.tenant_id,
    unit_id = EXCLUDED.unit_id,
    table_id = EXCLUDED.table_id,
    session_token = EXCLUDED.session_token,
    status = EXCLUDED.status,
    guests_count = EXCLUDED.guests_count,
    customer_name = EXCLUDED.customer_name,
    started_at = EXCLUDED.started_at,
    ended_at = EXCLUDED.ended_at,
    updated_at = NOW();

-- Sessão ATIVA na Mesa 04 (sem nome do cliente - anônimo)
INSERT INTO table_sessions (
    id, tenant_id, unit_id, table_id,
    session_token, status,
    guests_count, customer_name,
    started_at, created_at, updated_at
)
VALUES (
    'eeee1111-1111-1111-1111-000000000005',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'aabb1111-1111-1111-1111-000000000004',
    'anonymous_session_token_abc999xyz',
    'active',
    1,
    NULL,
    NOW() - INTERVAL '15 minutes',
    NOW() - INTERVAL '15 minutes',
    NOW() - INTERVAL '15 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    tenant_id = EXCLUDED.tenant_id,
    unit_id = EXCLUDED.unit_id,
    table_id = EXCLUDED.table_id,
    session_token = EXCLUDED.session_token,
    status = EXCLUDED.status,
    guests_count = EXCLUDED.guests_count,
    customer_name = EXCLUDED.customer_name,
    started_at = EXCLUDED.started_at,
    updated_at = NOW();

-- Atualizar Mesa 04 para occupied
UPDATE tables SET status = 'occupied', updated_at = NOW()
WHERE id = 'aabb1111-1111-1111-1111-000000000004';
