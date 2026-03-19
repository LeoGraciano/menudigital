-- ============================================================
-- TABELA: active_sessions (sessões de staff autenticados)
-- ============================================================
-- Esta tabela armazena sessões ativas de funcionários para:
-- - Revogação instantânea de tokens
-- - Auditoria de acessos
-- - Controle de dispositivos conectados

CREATE TABLE IF NOT EXISTS active_sessions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,

    -- Hash dos tokens (nunca armazene tokens em texto plano!)
    access_token_hash VARCHAR(64) NOT NULL,
    refresh_token_hash VARCHAR(64) NOT NULL,

    -- Informações de segurança
    ip_address INET,
    user_agent TEXT,
    device_fingerprint VARCHAR(64),

    -- Controle de tempo
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    expires_at TIMESTAMPTZ NOT NULL,
    last_activity_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    -- Revogação
    revoked_at TIMESTAMPTZ,
    revoked_reason VARCHAR(50),
    revoked_by UUID REFERENCES users(id)
);

-- Índices para busca rápida
CREATE INDEX idx_active_sessions_user ON active_sessions(user_id);
CREATE INDEX idx_active_sessions_tenant ON active_sessions(tenant_id);
CREATE INDEX idx_active_sessions_access_token ON active_sessions(access_token_hash);
CREATE INDEX idx_active_sessions_refresh_token ON active_sessions(refresh_token_hash);
CREATE INDEX idx_active_sessions_expires ON active_sessions(expires_at) WHERE revoked_at IS NULL;
CREATE INDEX idx_active_sessions_active ON active_sessions(user_id) WHERE revoked_at IS NULL;

-- Trigger para atualizar updated_at (reutiliza função existente)
-- Nota: Não usamos updated_at nesta tabela, usamos last_activity_at

COMMENT ON TABLE active_sessions IS 'Sessões ativas de funcionários (staff) para controle de acesso e revogação';
COMMENT ON COLUMN active_sessions.access_token_hash IS 'SHA-256 do access token JWT';
COMMENT ON COLUMN active_sessions.refresh_token_hash IS 'SHA-256 do refresh token JWT';
COMMENT ON COLUMN active_sessions.device_fingerprint IS 'Hash do fingerprint do dispositivo para detecção de roubo de sessão';
COMMENT ON COLUMN active_sessions.revoked_reason IS 'Motivo da revogação: logout, expired, stolen, admin_action';
