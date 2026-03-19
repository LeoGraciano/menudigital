-- Fixture: Payments (Pagamentos)
--
-- Cenários de teste para o módulo Caixa (Cashier):
-- 1. Pagamentos aprovados (cash, pix, credit, debit, voucher)
-- 2. Pagamentos pendentes
-- 3. Pagamentos rejeitados
-- 4. Pagamentos cancelados/estornados
-- 5. Pagamentos parciais (split payment)
-- 6. Confirmações externas (modo conferência)
--
-- PADRÃO DE UUIDs (usando hex válido):
-- Payments Restaurant: aaaa1111-0000-4000-8000-{sequencial}
-- Payments Pub:        bbbb2222-0000-4000-8000-{sequencial}
-- Payments Hybrid:     cccc3333-0000-4000-8000-{sequencial}

-- ============================================================================
-- RESTAURANT PAYMENTS (tenant 11111111-...)
-- ============================================================================

-- Payment 1: Pagamento APPROVED em dinheiro (com troco)
-- Tab: ffff1111-1111-1111-1111-000000000004 (Ana Costa - paid)
INSERT INTO payments (
    id, tenant_id, unit_id, tab_id,
    amount, method, status,
    change_amount, operator_id,
    is_external_confirmation,
    created_at, updated_at
)
VALUES (
    'aaaa1111-0000-4000-8000-000000000001',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'ffff1111-1111-1111-1111-000000000004',  -- Tab Ana Costa (paid)
    165.00,      -- amount = tab total
    'cash',      -- dinheiro
    'approved',
    35.00,       -- Troco de R$200
    '11111111-0000-0000-0000-000000000002',  -- Maria Santos (manager)
    false,
    NOW() - INTERVAL '3 hours',
    NOW() - INTERVAL '3 hours'
)
ON CONFLICT (id) DO UPDATE SET
    amount = EXCLUDED.amount,
    method = EXCLUDED.method,
    status = EXCLUDED.status,
    change_amount = EXCLUDED.change_amount,
    updated_at = NOW();

-- Payment 2: Pagamento APPROVED em PIX
-- Tab hipotética paga (para histórico)
INSERT INTO payments (
    id, tenant_id, unit_id, tab_id,
    amount, method, status,
    operator_id, is_external_confirmation,
    created_at, updated_at
)
VALUES (
    'aaaa1111-0000-4000-8000-000000000002',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'ffff1111-1111-1111-1111-000000000004',  -- Tab Ana Costa (reutilizando)
    165.00,
    'pix',
    'approved',
    '11111111-0000-0000-0000-000000000002',  -- Maria Santos
    false,
    NOW() - INTERVAL '4 hours',
    NOW() - INTERVAL '4 hours'
)
ON CONFLICT (id) DO UPDATE SET
    amount = EXCLUDED.amount,
    method = EXCLUDED.method,
    status = EXCLUDED.status,
    updated_at = NOW();

-- Payment 3: Pagamento APPROVED em crédito parcelado
INSERT INTO payments (
    id, tenant_id, unit_id, tab_id,
    amount, method, status,
    installments, card_brand,
    operator_id, is_external_confirmation,
    created_at, updated_at
)
VALUES (
    'aaaa1111-0000-4000-8000-000000000003',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'ffff1111-1111-1111-1111-000000000004',
    165.00,
    'credit',
    'approved',
    3,           -- 3 parcelas
    'Visa',
    '11111111-0000-0000-0000-000000000002',
    false,
    NOW() - INTERVAL '5 hours',
    NOW() - INTERVAL '5 hours'
)
ON CONFLICT (id) DO UPDATE SET
    amount = EXCLUDED.amount,
    method = EXCLUDED.method,
    status = EXCLUDED.status,
    installments = EXCLUDED.installments,
    card_brand = EXCLUDED.card_brand,
    updated_at = NOW();

-- Payment 4: Pagamento APPROVED em débito
INSERT INTO payments (
    id, tenant_id, unit_id, tab_id,
    amount, method, status,
    card_brand,
    operator_id, is_external_confirmation,
    created_at, updated_at
)
VALUES (
    'aaaa1111-0000-4000-8000-000000000004',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'ffff1111-1111-1111-1111-000000000004',
    165.00,
    'debit',
    'approved',
    'Mastercard',
    '11111111-0000-0000-0000-000000000002',
    false,
    NOW() - INTERVAL '6 hours',
    NOW() - INTERVAL '6 hours'
)
ON CONFLICT (id) DO UPDATE SET
    amount = EXCLUDED.amount,
    method = EXCLUDED.method,
    status = EXCLUDED.status,
    card_brand = EXCLUDED.card_brand,
    updated_at = NOW();

-- Payment 5: Pagamento REJECTED (cartão recusado)
-- Tab: ffff1111-1111-1111-1111-000000000003 (Pedro - awaiting_payment)
INSERT INTO payments (
    id, tenant_id, unit_id, tab_id,
    amount, method, status,
    card_brand, notes,
    operator_id, is_external_confirmation,
    created_at, updated_at
)
VALUES (
    'aaaa1111-0000-4000-8000-000000000005',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'ffff1111-1111-1111-1111-000000000003',  -- Tab Pedro (awaiting_payment)
    220.00,
    'credit',
    'rejected',
    'Mastercard',
    'Cartão recusado - saldo insuficiente',
    '11111111-0000-0000-0000-000000000002',
    false,
    NOW() - INTERVAL '15 minutes',
    NOW() - INTERVAL '15 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    amount = EXCLUDED.amount,
    method = EXCLUDED.method,
    status = EXCLUDED.status,
    notes = EXCLUDED.notes,
    updated_at = NOW();

-- Payment 6: Pagamento CANCELLED (estornado)
INSERT INTO payments (
    id, tenant_id, unit_id, tab_id,
    amount, method, status,
    notes,
    operator_id, is_external_confirmation,
    created_at, updated_at
)
VALUES (
    'aaaa1111-0000-4000-8000-000000000006',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'ffff1111-1111-1111-1111-000000000004',
    50.00,
    'pix',
    'cancelled',
    'Cancelado: Cliente desistiu do pedido',
    '11111111-0000-0000-0000-000000000002',
    false,
    NOW() - INTERVAL '7 hours',
    NOW() - INTERVAL '1 hour'  -- updated when cancelled
)
ON CONFLICT (id) DO UPDATE SET
    amount = EXCLUDED.amount,
    method = EXCLUDED.method,
    status = EXCLUDED.status,
    notes = EXCLUDED.notes,
    updated_at = NOW();

-- ============================================================================
-- PUB PAYMENTS (tenant 22222222-...) - MODO CONFERÊNCIA
-- ============================================================================

-- Payment 7: Confirmação externa (modo conferência) - PIX
-- Tab: ffff2222-2222-2222-2222-000000000001 (Patrick Murphy)
INSERT INTO payments (
    id, tenant_id, unit_id, tab_id,
    amount, method, status,
    operator_id, is_external_confirmation,
    notes,
    created_at, updated_at
)
VALUES (
    'bbbb2222-0000-4000-8000-000000000001',
    '22222222-2222-2222-2222-222222222222',
    'bbbb1111-1111-1111-1111-111111111111',
    'ffff2222-2222-2222-2222-000000000001',  -- Tab Patrick
    88.00,      -- tab total
    'pix',
    'approved',
    '22222222-0000-0000-0000-000000000002',  -- Siobhan (manager pub)
    true,       -- CONFIRMAÇÃO EXTERNA
    'Pagamento confirmado via maquininha externa',
    NOW() - INTERVAL '45 minutes',
    NOW() - INTERVAL '45 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    amount = EXCLUDED.amount,
    method = EXCLUDED.method,
    status = EXCLUDED.status,
    is_external_confirmation = EXCLUDED.is_external_confirmation,
    notes = EXCLUDED.notes,
    updated_at = NOW();

-- Payment 8: Confirmação externa - Cartão (sem detalhes)
INSERT INTO payments (
    id, tenant_id, unit_id, tab_id,
    amount, method, status,
    operator_id, is_external_confirmation,
    notes,
    created_at, updated_at
)
VALUES (
    'bbbb2222-0000-4000-8000-000000000002',
    '22222222-2222-2222-2222-222222222222',
    'bbbb1111-1111-1111-1111-111111111111',
    'ffff2222-2222-2222-2222-000000000002',  -- Tab Seamus
    49.50,
    'credit',   -- informado como hint, não processado internamente
    'approved',
    '22222222-0000-0000-0000-000000000002',
    true,       -- CONFIRMAÇÃO EXTERNA
    'Cliente pagou na maquininha do balcão',
    NOW() - INTERVAL '30 minutes',
    NOW() - INTERVAL '30 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    amount = EXCLUDED.amount,
    method = EXCLUDED.method,
    status = EXCLUDED.status,
    is_external_confirmation = EXCLUDED.is_external_confirmation,
    notes = EXCLUDED.notes,
    updated_at = NOW();

-- Payment 9: Pagamento em dinheiro sem troco (valor exato)
INSERT INTO payments (
    id, tenant_id, unit_id, tab_id,
    amount, method, status,
    change_amount,
    operator_id, is_external_confirmation,
    created_at, updated_at
)
VALUES (
    'bbbb2222-0000-4000-8000-000000000003',
    '22222222-2222-2222-2222-222222222222',
    'bbbb1111-1111-1111-1111-111111111111',
    'ffff2222-2222-2222-2222-000000000001',
    88.00,
    'cash',
    'approved',
    0.00,       -- Sem troco (pagou exato)
    '22222222-0000-0000-0000-000000000002',
    false,
    NOW() - INTERVAL '20 minutes',
    NOW() - INTERVAL '20 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    amount = EXCLUDED.amount,
    method = EXCLUDED.method,
    status = EXCLUDED.status,
    change_amount = EXCLUDED.change_amount,
    updated_at = NOW();

-- ============================================================================
-- HYBRID PAYMENTS (tenant 33333333-...) - GASTROBAR
-- ============================================================================

-- Payment 10: Pagamento voucher/vale refeição
-- Tab: ffff3333-3333-3333-3333-000000000006 (Cliente Histórico - paid)
INSERT INTO payments (
    id, tenant_id, unit_id, tab_id,
    amount, method, status,
    notes,
    operator_id, is_external_confirmation,
    created_at, updated_at
)
VALUES (
    'cccc3333-0000-4000-8000-000000000001',
    '33333333-3333-3333-3333-333333333333',
    'cccc1111-1111-1111-1111-111111111111',
    'ffff3333-3333-3333-3333-000000000006',  -- Tab Histórico (paid)
    224.00,     -- tab total
    'voucher',
    'approved',
    'Vale refeição Alelo',
    '33333333-0000-0000-0000-000000000001',  -- Roberto (Admin GastroBar)
    false,
    NOW() - INTERVAL '22 hours',
    NOW() - INTERVAL '22 hours'
)
ON CONFLICT (id) DO UPDATE SET
    amount = EXCLUDED.amount,
    method = EXCLUDED.method,
    status = EXCLUDED.status,
    notes = EXCLUDED.notes,
    updated_at = NOW();

-- Payment 11: Pagamento parcial (split payment - parte 1)
-- Tab: ffff3333-3333-3333-3333-000000000002 (Família Souza - awaiting_payment)
-- Total: 392.00, este pagamento: 200.00
INSERT INTO payments (
    id, tenant_id, unit_id, tab_id,
    amount, method, status,
    operator_id, is_external_confirmation,
    notes,
    created_at, updated_at
)
VALUES (
    'cccc3333-0000-4000-8000-000000000002',
    '33333333-3333-3333-3333-333333333333',
    'cccc1111-1111-1111-1111-111111111111',
    'ffff3333-3333-3333-3333-000000000002',  -- Tab Família Souza (awaiting)
    200.00,     -- pagamento parcial
    'pix',
    'approved',
    '33333333-0000-0000-0000-000000000001',
    false,
    'Pagamento parcial - parte 1 de 2',
    NOW() - INTERVAL '10 minutes',
    NOW() - INTERVAL '10 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    amount = EXCLUDED.amount,
    method = EXCLUDED.method,
    status = EXCLUDED.status,
    notes = EXCLUDED.notes,
    updated_at = NOW();

-- Payment 12: Pagamento parcial (split payment - parte 2)
-- Restante: 192.00
INSERT INTO payments (
    id, tenant_id, unit_id, tab_id,
    amount, method, status,
    change_amount,
    operator_id, is_external_confirmation,
    notes,
    created_at, updated_at
)
VALUES (
    'cccc3333-0000-4000-8000-000000000003',
    '33333333-3333-3333-3333-333333333333',
    'cccc1111-1111-1111-1111-111111111111',
    'ffff3333-3333-3333-3333-000000000002',  -- mesma tab
    192.00,     -- restante
    'cash',
    'approved',
    8.00,       -- troco de R$200
    '33333333-0000-0000-0000-000000000001',
    false,
    'Pagamento parcial - parte 2 de 2',
    NOW() - INTERVAL '5 minutes',
    NOW() - INTERVAL '5 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    amount = EXCLUDED.amount,
    method = EXCLUDED.method,
    status = EXCLUDED.status,
    change_amount = EXCLUDED.change_amount,
    notes = EXCLUDED.notes,
    updated_at = NOW();

-- Payment 13: Pagamento cortesia (courtesy)
INSERT INTO payments (
    id, tenant_id, unit_id, tab_id,
    amount, method, status,
    notes,
    operator_id, is_external_confirmation,
    created_at, updated_at
)
VALUES (
    'cccc3333-0000-4000-8000-000000000004',
    '33333333-3333-3333-3333-333333333333',
    'cccc1111-1111-1111-1111-111111111111',
    'ffff3333-3333-3333-3333-000000000006',
    50.00,
    'courtesy',
    'approved',
    'Cortesia do gerente - cliente VIP',
    '33333333-0000-0000-0000-000000000001',  -- Admin GastroBar
    false,
    NOW() - INTERVAL '1 day',
    NOW() - INTERVAL '1 day'
)
ON CONFLICT (id) DO UPDATE SET
    amount = EXCLUDED.amount,
    method = EXCLUDED.method,
    status = EXCLUDED.status,
    notes = EXCLUDED.notes,
    updated_at = NOW();

-- Payment 14: Pagamento PENDING (aguardando confirmação do gateway)
INSERT INTO payments (
    id, tenant_id, unit_id, tab_id,
    amount, method, status,
    card_brand,
    operator_id, is_external_confirmation,
    notes,
    created_at, updated_at
)
VALUES (
    'cccc3333-0000-4000-8000-000000000005',
    '33333333-3333-3333-3333-333333333333',
    'cccc1111-1111-1111-1111-111111111111',
    'ffff3333-3333-3333-3333-000000000001',  -- Tab Carlos Gourmet (open)
    201.60,
    'credit',
    'pending',
    'Elo',
    '33333333-0000-0000-0000-000000000001',
    false,
    'Aguardando confirmação da operadora',
    NOW() - INTERVAL '2 minutes',
    NOW() - INTERVAL '2 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    amount = EXCLUDED.amount,
    method = EXCLUDED.method,
    status = EXCLUDED.status,
    notes = EXCLUDED.notes,
    updated_at = NOW();

-- Payment 15: Pagamento REFUNDED (estorno total)
INSERT INTO payments (
    id, tenant_id, unit_id, tab_id,
    amount, method, status,
    notes,
    operator_id, is_external_confirmation,
    created_at, updated_at
)
VALUES (
    'cccc3333-0000-4000-8000-000000000006',
    '33333333-3333-3333-3333-333333333333',
    'cccc1111-1111-1111-1111-111111111111',
    'ffff3333-3333-3333-3333-000000000006',
    100.00,
    'credit',
    'refunded',
    'Estorno total - pedido com problema',
    '33333333-0000-0000-0000-000000000001',
    false,
    NOW() - INTERVAL '2 days',
    NOW() - INTERVAL '1 day'
)
ON CONFLICT (id) DO UPDATE SET
    amount = EXCLUDED.amount,
    method = EXCLUDED.method,
    status = EXCLUDED.status,
    notes = EXCLUDED.notes,
    updated_at = NOW();

-- ============================================================================
-- CENÁRIOS DE TESTE ESPECÍFICOS
-- ============================================================================

-- Payment para teste de cálculo de taxa de serviço
-- Subtotal: 100.00, Taxa 10%: 10.00, Total: 110.00
INSERT INTO payments (
    id, tenant_id, unit_id, tab_id,
    amount, method, status,
    operator_id, is_external_confirmation,
    notes,
    created_at, updated_at
)
VALUES (
    'aaaa1111-0000-4000-8000-000000000010',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'ffff1111-1111-1111-1111-000000000001',  -- Tab João (open) - subtotal 100, taxa 10%
    110.00,     -- total com taxa
    'pix',
    'approved',
    '11111111-0000-0000-0000-000000000002',
    false,
    'Teste: pagamento com taxa de serviço 10%',
    NOW() - INTERVAL '1 hour',
    NOW() - INTERVAL '1 hour'
)
ON CONFLICT (id) DO UPDATE SET
    amount = EXCLUDED.amount,
    method = EXCLUDED.method,
    status = EXCLUDED.status,
    notes = EXCLUDED.notes,
    updated_at = NOW();

-- Payment para teste de arredondamento (banker's rounding)
-- Valor com centavos que requer arredondamento
INSERT INTO payments (
    id, tenant_id, unit_id, tab_id,
    amount, method, status,
    change_amount,
    operator_id, is_external_confirmation,
    notes,
    created_at, updated_at
)
VALUES (
    'aaaa1111-0000-4000-8000-000000000011',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'ffff1111-1111-1111-1111-000000000002',  -- Tab Maria (open)
    55.00,
    'cash',
    'approved',
    5.00,       -- Troco de R$60
    '11111111-0000-0000-0000-000000000002',
    false,
    'Teste: arredondamento banker''s rounding',
    NOW() - INTERVAL '50 minutes',
    NOW() - INTERVAL '50 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    amount = EXCLUDED.amount,
    method = EXCLUDED.method,
    status = EXCLUDED.status,
    change_amount = EXCLUDED.change_amount,
    notes = EXCLUDED.notes,
    updated_at = NOW();

-- Payment para teste de crédito parcelado (12x máximo)
INSERT INTO payments (
    id, tenant_id, unit_id, tab_id,
    amount, method, status,
    installments, card_brand,
    operator_id, is_external_confirmation,
    notes,
    created_at, updated_at
)
VALUES (
    'aaaa1111-0000-4000-8000-000000000012',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'ffff1111-1111-1111-1111-000000000010',  -- Tab Cliente Status Test
    330.00,
    'credit',
    'approved',
    12,         -- máximo de parcelas
    'Visa',
    '11111111-0000-0000-0000-000000000002',
    false,
    'Teste: parcelamento máximo 12x',
    NOW() - INTERVAL '40 minutes',
    NOW() - INTERVAL '40 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    amount = EXCLUDED.amount,
    method = EXCLUDED.method,
    status = EXCLUDED.status,
    installments = EXCLUDED.installments,
    card_brand = EXCLUDED.card_brand,
    notes = EXCLUDED.notes,
    updated_at = NOW();
