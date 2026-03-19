-- Fixture: Convites de usuario
-- Uso: Convites para desenvolvimento e testes
-- Nota: Usa INSERT ... ON CONFLICT para permitir execucao multipla
--
-- UUIDs fixos para referencia nos testes:
-- - INVITE_PENDING: ffff1111-1111-1111-1111-000000000001
-- - INVITE_ACCEPTED: ffff1111-1111-1111-1111-000000000002
-- - INVITE_EXPIRED: ffff1111-1111-1111-1111-000000000003

-- ============================================================================
-- Convites do Restaurante Bom Sabor
-- ============================================================================

-- Convite pendente (valido)
INSERT INTO user_invites (id, tenant_id, unit_id, email, role, token, expires_at, invited_by)
VALUES (
    'ffff1111-1111-1111-1111-000000000001',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'newemployee@bomsabor.com',
    'employee',
    'pending_invite_token_abc123def456ghi789',
    NOW() + INTERVAL '7 days',
    '11111111-0000-0000-0000-000000000001'
)
ON CONFLICT (id) DO UPDATE SET
    email = EXCLUDED.email,
    role = EXCLUDED.role,
    token = EXCLUDED.token,
    expires_at = EXCLUDED.expires_at;

-- Convite aceito
INSERT INTO user_invites (id, tenant_id, unit_id, email, role, token, expires_at, accepted_at, invited_by)
VALUES (
    'ffff1111-1111-1111-1111-000000000002',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'accepted@bomsabor.com',
    'employee',
    'accepted_invite_token_jkl012mno345pqr678',
    NOW() + INTERVAL '7 days',
    NOW() - INTERVAL '1 day',
    '11111111-0000-0000-0000-000000000001'
)
ON CONFLICT (id) DO UPDATE SET
    email = EXCLUDED.email,
    role = EXCLUDED.role,
    token = EXCLUDED.token,
    expires_at = EXCLUDED.expires_at,
    accepted_at = EXCLUDED.accepted_at;

-- Convite expirado
INSERT INTO user_invites (id, tenant_id, unit_id, email, role, token, expires_at, invited_by)
VALUES (
    'ffff1111-1111-1111-1111-000000000003',
    '11111111-1111-1111-1111-111111111111',
    'aaaa1111-1111-1111-1111-111111111111',
    'expired@bomsabor.com',
    'employee',
    'expired_invite_token_stu901vwx234yz5678',
    NOW() - INTERVAL '1 day',
    '11111111-0000-0000-0000-000000000001'
)
ON CONFLICT (id) DO UPDATE SET
    email = EXCLUDED.email,
    role = EXCLUDED.role,
    token = EXCLUDED.token,
    expires_at = EXCLUDED.expires_at;

-- Convite para manager
INSERT INTO user_invites (id, tenant_id, unit_id, email, role, token, expires_at, invited_by)
VALUES (
    'ffff1111-1111-1111-1111-000000000004',
    '11111111-1111-1111-1111-111111111111',
    'aaaa2222-2222-2222-2222-222222222222',
    'newmanager@bomsabor.com',
    'manager',
    'manager_invite_token_xyz789abc012def345',
    NOW() + INTERVAL '7 days',
    '11111111-0000-0000-0000-000000000001'
)
ON CONFLICT (id) DO UPDATE SET
    email = EXCLUDED.email,
    role = EXCLUDED.role,
    token = EXCLUDED.token,
    expires_at = EXCLUDED.expires_at;

-- ============================================================================
-- Convites do Pub Irlandes
-- ============================================================================

-- Convite pendente no Pub
INSERT INTO user_invites (id, tenant_id, unit_id, email, role, token, expires_at, invited_by)
VALUES (
    'ffff2222-2222-2222-2222-000000000001',
    '22222222-2222-2222-2222-222222222222',
    'bbbb1111-1111-1111-1111-111111111111',
    'newstaff@pubirlandes.com',
    'employee',
    'pub_invite_token_aaa111bbb222ccc333',
    NOW() + INTERVAL '7 days',
    '22222222-0000-0000-0000-000000000001'
)
ON CONFLICT (id) DO UPDATE SET
    email = EXCLUDED.email,
    role = EXCLUDED.role,
    token = EXCLUDED.token,
    expires_at = EXCLUDED.expires_at;
