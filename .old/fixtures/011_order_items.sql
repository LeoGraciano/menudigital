-- Fixture: Order Items (Itens dos Pedidos)
--
-- Cenários de teste:
-- 1. Items com diferentes status (pending, preparing, ready, delivered, cancelled)
-- 2. Items de kitchen e bar
-- 3. Items com notes
-- 4. Multi-tenant: items separados por tenant
--
-- IMPORTANTE: order_items.status CHECK: 'pending', 'preparing', 'ready', 'delivered', 'cancelled'
-- NÃO existe 'confirmed' para order_items!

-- ============================================================================
-- ORDER ITEMS DO RESTAURANTE BOM SABOR (tenant 11111...)
-- ============================================================================

-- Items do Order 1 (confirmed) - Tab João
-- Bolinho de Bacalhau (kitchen)
INSERT INTO order_items (
    id, order_id, menu_item_id,
    quantity, unit_price, total_price,
    status, destination, notes,
    created_at, updated_at
)
VALUES (
    'b1111111-1111-1111-1111-000000000001',
    '0a111111-1111-1111-1111-000000000001',
    '1a111111-1111-1111-1111-000000000001',  -- ITEM_BOLINHO_BACALHAU
    1,
    32.90,
    32.90,
    'preparing',
    'kitchen',
    NULL,
    NOW() - INTERVAL '20 minutes',
    NOW() - INTERVAL '18 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    status = EXCLUDED.status,
    updated_at = NOW();

-- Filé Mignon (kitchen) - sem cebola
INSERT INTO order_items (
    id, order_id, menu_item_id,
    quantity, unit_price, total_price,
    status, destination, notes,
    created_at, updated_at
)
VALUES (
    'b1111111-1111-1111-1111-000000000002',
    '0a111111-1111-1111-1111-000000000001',
    '1a111111-1111-1111-1111-000000000004',  -- ITEM_FILE_MIGNON
    1,
    89.90,
    89.90,
    'preparing',
    'kitchen',
    'Sem cebola',
    NOW() - INTERVAL '20 minutes',
    NOW() - INTERVAL '18 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    status = EXCLUDED.status,
    notes = EXCLUDED.notes,
    updated_at = NOW();

-- Items do Order 2 (preparing) - Tab João - bebidas
-- Água mineral (bar)
INSERT INTO order_items (
    id, order_id, menu_item_id,
    quantity, unit_price, total_price,
    status, destination, notes,
    created_at, updated_at
)
VALUES (
    'b1111111-1111-1111-1111-000000000003',
    '0a111111-1111-1111-1111-000000000002',
    '1a111111-1111-1111-1111-000000000009',  -- ITEM_AGUA
    1,
    6.90,
    6.90,
    'ready',
    'bar',
    NULL,
    NOW() - INTERVAL '15 minutes',
    NOW() - INTERVAL '10 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    status = EXCLUDED.status,
    updated_at = NOW();

-- Refrigerante (bar)
INSERT INTO order_items (
    id, order_id, menu_item_id,
    quantity, unit_price, total_price,
    status, destination, notes,
    created_at, updated_at
)
VALUES (
    'b1111111-1111-1111-1111-000000000004',
    '0a111111-1111-1111-1111-000000000002',
    '1a111111-1111-1111-1111-000000000010',  -- ITEM_REFRIGERANTE
    1,
    8.90,
    8.90,
    'ready',
    'bar',
    'Coca-Cola',
    NOW() - INTERVAL '15 minutes',
    NOW() - INTERVAL '10 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    status = EXCLUDED.status,
    updated_at = NOW();

-- Suco natural (bar)
INSERT INTO order_items (
    id, order_id, menu_item_id,
    quantity, unit_price, total_price,
    status, destination, notes,
    created_at, updated_at
)
VALUES (
    'b1111111-1111-1111-1111-000000000005',
    '0a111111-1111-1111-1111-000000000002',
    '1a111111-1111-1111-1111-000000000011',  -- ITEM_SUCO
    1,
    12.00,
    12.00,
    'preparing',
    'bar',
    'Laranja',
    NOW() - INTERVAL '15 minutes',
    NOW() - INTERVAL '12 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    status = EXCLUDED.status,
    updated_at = NOW();

-- Items do Order 3 (ready) - Tab Maria
-- Salmão grelhado (kitchen)
INSERT INTO order_items (
    id, order_id, menu_item_id,
    quantity, unit_price, total_price,
    status, destination, notes,
    created_at, updated_at
)
VALUES (
    'b1111111-1111-1111-1111-000000000006',
    '0a111111-1111-1111-1111-000000000003',
    '1a111111-1111-1111-1111-000000000005',  -- ITEM_SALMAO
    1,
    79.90,
    79.90,
    'ready',
    'kitchen',
    'Ponto médio',
    NOW() - INTERVAL '25 minutes',
    NOW() - INTERVAL '5 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    status = EXCLUDED.status,
    updated_at = NOW();

-- Items do Order 4 (delivered) - Tab Awaiting
-- Vários itens já entregues
INSERT INTO order_items (
    id, order_id, menu_item_id,
    quantity, unit_price, total_price,
    status, destination, notes,
    created_at, updated_at
)
VALUES (
    'b1111111-1111-1111-1111-000000000007',
    '0a111111-1111-1111-1111-000000000004',
    '1a111111-1111-1111-1111-000000000004',  -- ITEM_FILE_MIGNON
    2,
    89.90,
    179.80,
    'delivered',
    'kitchen',
    NULL,
    NOW() - INTERVAL '2 hours',
    NOW() - INTERVAL '1 hour 25 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    status = EXCLUDED.status,
    updated_at = NOW();

INSERT INTO order_items (
    id, order_id, menu_item_id,
    quantity, unit_price, total_price,
    status, destination, notes,
    created_at, updated_at
)
VALUES (
    'b1111111-1111-1111-1111-000000000008',
    '0a111111-1111-1111-1111-000000000004',
    '1a111111-1111-1111-1111-000000000012',  -- ITEM_CERVEJA
    1,
    18.90,
    18.90,
    'delivered',
    'bar',
    NULL,
    NOW() - INTERVAL '2 hours',
    NOW() - INTERVAL '1 hour 25 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    status = EXCLUDED.status,
    updated_at = NOW();

-- Items do Order 5 (cancelled)
INSERT INTO order_items (
    id, order_id, menu_item_id,
    quantity, unit_price, total_price,
    status, destination, notes,
    created_at, updated_at
)
VALUES (
    'b1111111-1111-1111-1111-000000000009',
    '0a111111-1111-1111-1111-000000000005',
    '1a111111-1111-1111-1111-000000000002',  -- ITEM_CARPACCIO
    1,
    45.90,
    45.90,
    'cancelled',
    'kitchen',
    NULL,
    NOW() - INTERVAL '10 minutes',
    NOW() - INTERVAL '8 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    status = EXCLUDED.status,
    updated_at = NOW();

-- Items do Order 6 (pending)
INSERT INTO order_items (
    id, order_id, menu_item_id,
    quantity, unit_price, total_price,
    status, destination, notes,
    created_at, updated_at
)
VALUES (
    'b1111111-1111-1111-1111-00000000000a',
    '0a111111-1111-1111-1111-000000000006',
    '1a111111-1111-1111-1111-000000000003',  -- ITEM_BRUSCHETTA
    1,
    32.90,
    32.90,
    'pending',
    'kitchen',
    NULL,
    NOW() - INTERVAL '2 minutes',
    NOW() - INTERVAL '2 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    status = EXCLUDED.status,
    updated_at = NOW();

-- ============================================================================
-- ORDER ITEMS DO PUB IRLANDÊS (tenant 22222...)
-- ============================================================================

-- Items do Order 1 do Pub (confirmed) - Patrick
INSERT INTO order_items (
    id, order_id, menu_item_id,
    quantity, unit_price, total_price,
    status, destination, notes,
    created_at, updated_at
)
VALUES (
    'b2222222-2222-2222-2222-000000000001',
    '0a222222-2222-2222-2222-000000000001',
    '1a222222-2222-2222-2222-000000000001',  -- ITEM_PUB_FISH_CHIPS
    1,
    52.90,
    52.90,
    'preparing',
    'kitchen',
    'Extra vinagre',
    NOW() - INTERVAL '30 minutes',
    NOW() - INTERVAL '25 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    status = EXCLUDED.status,
    updated_at = NOW();

INSERT INTO order_items (
    id, order_id, menu_item_id,
    quantity, unit_price, total_price,
    status, destination, notes,
    created_at, updated_at
)
VALUES (
    'b2222222-2222-2222-2222-000000000002',
    '0a222222-2222-2222-2222-000000000001',
    '1a222222-2222-2222-2222-000000000004',  -- ITEM_PUB_GUINNESS
    1,
    32.90,
    32.90,
    'ready',
    'bar',
    NULL,
    NOW() - INTERVAL '30 minutes',
    NOW() - INTERVAL '27 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    status = EXCLUDED.status,
    updated_at = NOW();

-- Items do Order 2 do Pub (preparing) - Seamus
INSERT INTO order_items (
    id, order_id, menu_item_id,
    quantity, unit_price, total_price,
    status, destination, notes,
    created_at, updated_at
)
VALUES (
    'b2222222-2222-2222-2222-000000000003',
    '0a222222-2222-2222-2222-000000000002',
    '1a222222-2222-2222-2222-000000000004',  -- ITEM_PUB_GUINNESS
    2,
    32.90,
    65.80,
    'preparing',
    'bar',
    NULL,
    NOW() - INTERVAL '15 minutes',
    NOW() - INTERVAL '12 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    status = EXCLUDED.status,
    updated_at = NOW();

INSERT INTO order_items (
    id, order_id, menu_item_id,
    quantity, unit_price, total_price,
    status, destination, notes,
    created_at, updated_at
)
VALUES (
    'b2222222-2222-2222-2222-000000000004',
    '0a222222-2222-2222-2222-000000000002',
    '1a222222-2222-2222-2222-000000000007',  -- ITEM_PUB_JAMESON
    1,
    28.90,
    28.90,
    'pending',
    'bar',
    'Com gelo',
    NOW() - INTERVAL '15 minutes',
    NOW() - INTERVAL '14 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    status = EXCLUDED.status,
    updated_at = NOW();

-- ============================================================================
-- ORDER ITEMS DO GASTROBAR (tenant 33333... - hybrid)
-- ============================================================================

-- Items do Order 1 GastroBar (session)
INSERT INTO order_items (
    id, order_id, menu_item_id,
    quantity, unit_price, total_price,
    status, destination, notes,
    created_at, updated_at
)
VALUES (
    'b3333333-3333-3333-3333-000000000001',
    '0a333333-3333-3333-3333-000000000001',
    '1a111111-1111-1111-1111-000000000004',  -- usando item do restaurant como exemplo
    2,
    89.90,
    179.80,
    'preparing',
    'kitchen',
    NULL,
    NOW() - INTERVAL '40 minutes',
    NOW() - INTERVAL '35 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    status = EXCLUDED.status,
    updated_at = NOW();

-- Items do Order 2 GastroBar (standalone lounge)
INSERT INTO order_items (
    id, order_id, menu_item_id,
    quantity, unit_price, total_price,
    status, destination, notes,
    created_at, updated_at
)
VALUES (
    'b3333333-3333-3333-3333-000000000002',
    '0a333333-3333-3333-3333-000000000002',
    '1a111111-1111-1111-1111-000000000012',  -- ITEM_CERVEJA
    4,
    18.90,
    75.60,
    'delivered',
    'bar',
    NULL,
    NOW() - INTERVAL '1 hour',
    NOW() - INTERVAL '55 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    status = EXCLUDED.status,
    updated_at = NOW();

INSERT INTO order_items (
    id, order_id, menu_item_id,
    quantity, unit_price, total_price,
    status, destination, notes,
    created_at, updated_at
)
VALUES (
    'b3333333-3333-3333-3333-000000000003',
    '0a333333-3333-3333-3333-000000000002',
    '1a111111-1111-1111-1111-000000000013',  -- ITEM_VINHO
    2,
    25.90,
    51.80,
    'delivered',
    'bar',
    'Tinto seco',
    NOW() - INTERVAL '1 hour',
    NOW() - INTERVAL '55 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    status = EXCLUDED.status,
    updated_at = NOW();

-- ============================================================================
-- ORDER ITEMS DEDICADOS PARA TESTES ESPECÍFICOS
-- ============================================================================

-- Items do Order 10 (para teste de status) - status 'preparing' (válido)
INSERT INTO order_items (
    id, order_id, menu_item_id,
    quantity, unit_price, total_price,
    status, destination, notes,
    created_at, updated_at
)
VALUES (
    'b1111111-1111-1111-1111-000000000010',
    '0a111111-1111-1111-1111-000000000010',
    '1a111111-1111-1111-1111-000000000004',  -- ITEM_FILE_MIGNON
    1,
    89.90,
    89.90,
    'preparing',
    'kitchen',
    NULL,
    NOW() - INTERVAL '10 minutes',
    NOW() - INTERVAL '8 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    status = EXCLUDED.status,
    updated_at = NOW();

-- Items do Order 11 (para teste de cancel)
INSERT INTO order_items (
    id, order_id, menu_item_id,
    quantity, unit_price, total_price,
    status, destination, notes,
    created_at, updated_at
)
VALUES (
    'b1111111-1111-1111-1111-000000000011',
    '0a111111-1111-1111-1111-000000000011',
    '1a111111-1111-1111-1111-000000000001',  -- ITEM_BOLINHO_BACALHAU
    1,
    32.90,
    32.90,
    'pending',
    'kitchen',
    NULL,
    NOW() - INTERVAL '5 minutes',
    NOW() - INTERVAL '5 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    status = EXCLUDED.status,
    updated_at = NOW();

-- ============================================================================
-- ORDER ITEMS DEDICADOS PARA TESTES DE TRANSFER-ITEMS E SPLIT-ITEM
-- ============================================================================

-- Item do Order 30 (para teste de transfer-items) - qty 1
INSERT INTO order_items (
    id, order_id, menu_item_id,
    quantity, unit_price, total_price,
    status, destination, notes,
    created_at, updated_at
)
VALUES (
    'b1111111-1111-1111-1111-000000000030',
    '0a111111-1111-1111-1111-000000000030',
    '1a111111-1111-1111-1111-000000000004',  -- ITEM_FILE_MIGNON
    1,
    89.90,
    89.90,
    'preparing',
    'kitchen',
    NULL,
    NOW() - INTERVAL '23 minutes',
    NOW() - INTERVAL '20 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    status = EXCLUDED.status,
    updated_at = NOW();

-- Item do Order 31 (para teste de split-item) - qty 2 (para poder dividir)
INSERT INTO order_items (
    id, order_id, menu_item_id,
    quantity, unit_price, total_price,
    status, destination, notes,
    created_at, updated_at
)
VALUES (
    'b1111111-1111-1111-1111-000000000031',
    '0a111111-1111-1111-1111-000000000031',
    '1a111111-1111-1111-1111-000000000004',  -- ITEM_FILE_MIGNON
    2,
    89.90,
    179.80,  -- 2 x 89.90
    'preparing',
    'kitchen',
    'Para dividir entre tabs',
    NOW() - INTERVAL '16 minutes',
    NOW() - INTERVAL '14 minutes'
)
ON CONFLICT (id) DO UPDATE SET
    status = EXCLUDED.status,
    updated_at = NOW();
