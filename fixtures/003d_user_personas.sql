-- Fixture: Associacao usuario-persona
-- Uso: Associacoes para desenvolvimento e testes
-- Nota: Usa INSERT ... ON CONFLICT para permitir execucao multipla
--
-- Nota: Employees podem ter multiplas personas

-- ============================================================================
-- Associacoes usuario-persona (Restaurante)
-- ============================================================================

-- Pedro (waiter)
INSERT INTO user_personas (user_id, persona_id)
VALUES ('11111111-0000-0000-0000-000000000003', 'dddd1111-1111-1111-1111-000000000001')
ON CONFLICT (user_id, persona_id) DO NOTHING;

-- Ana (kitchen)
INSERT INTO user_personas (user_id, persona_id)
VALUES ('11111111-0000-0000-0000-000000000004', 'dddd1111-1111-1111-1111-000000000002')
ON CONFLICT (user_id, persona_id) DO NOTHING;

-- Carlos (cashier)
INSERT INTO user_personas (user_id, persona_id)
VALUES ('11111111-0000-0000-0000-000000000005', 'dddd1111-1111-1111-1111-000000000004')
ON CONFLICT (user_id, persona_id) DO NOTHING;

-- ============================================================================
-- Associacoes usuario-persona (Pub)
-- ============================================================================

-- Carla (reception)
INSERT INTO user_personas (user_id, persona_id)
VALUES ('22222222-0000-0000-0000-000000000002', 'dddd2222-2222-2222-2222-000000000004')
ON CONFLICT (user_id, persona_id) DO NOTHING;

-- Bruno (waiter)
INSERT INTO user_personas (user_id, persona_id)
VALUES ('22222222-0000-0000-0000-000000000003', 'dddd2222-2222-2222-2222-000000000001')
ON CONFLICT (user_id, persona_id) DO NOTHING;

-- Fernanda (cashier)
INSERT INTO user_personas (user_id, persona_id)
VALUES ('22222222-0000-0000-0000-000000000004', 'dddd2222-2222-2222-2222-000000000003')
ON CONFLICT (user_id, persona_id) DO NOTHING;
