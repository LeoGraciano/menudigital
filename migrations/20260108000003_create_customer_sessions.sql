-- ============================================================
-- TABELA: customer_sessions (sessões de clientes via QR Code)
-- ============================================================
-- IMPORTANTE: A sessão segue o CLIENTE, não a mesa!
-- Cliente pode mudar de mesa, a sessão acompanha.
--
-- Esta tabela armazena sessões de clientes que escanearam QR Code:
-- - Vincula cliente à sua table_session (pedidos/conta)
-- - Permite mudança de mesa sem perder a sessão
-- - Controla rate limiting e segurança

CREATE TABLE IF NOT EXISTS customer_sessions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    unit_id UUID NOT NULL REFERENCES units(id) ON DELETE CASCADE,

    -- Mesa INICIAL (onde escaneou QR) - apenas referência histórica
    initial_table_id UUID NOT NULL REFERENCES tables(id),
    -- Mesa ATUAL (pode mudar se cliente trocar de mesa)
    current_table_id UUID NOT NULL REFERENCES tables(id),

    -- Sessão de atendimento (vincula pedidos e conta)
    table_session_id UUID NOT NULL REFERENCES table_sessions(id) ON DELETE CASCADE,

    -- Hash do token (nunca armazene tokens em texto plano!)
    token_hash VARCHAR(64) NOT NULL,

    -- Informações de segurança
    ip_address INET,
    user_agent TEXT,
    device_fingerprint VARCHAR(64),
    initial_geolocation JSONB,  -- {lat, long, accuracy, timestamp}

    -- Controle de tempo
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    expires_at TIMESTAMPTZ NOT NULL,
    last_activity_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    -- Rate limiting
    orders_count INT NOT NULL DEFAULT 0,
    last_order_at TIMESTAMPTZ,

    -- Status
    is_active BOOLEAN NOT NULL DEFAULT TRUE
);

-- Índices para busca rápida
CREATE INDEX idx_customer_sessions_tenant ON customer_sessions(tenant_id);
CREATE INDEX idx_customer_sessions_unit ON customer_sessions(unit_id);
CREATE INDEX idx_customer_sessions_table_session ON customer_sessions(table_session_id);
CREATE INDEX idx_customer_sessions_token ON customer_sessions(token_hash);
CREATE INDEX idx_customer_sessions_current_table ON customer_sessions(current_table_id);
CREATE INDEX idx_customer_sessions_active ON customer_sessions(table_session_id) WHERE is_active = TRUE;

COMMENT ON TABLE customer_sessions IS 'Sessões de clientes que escanearam QR Code - sessão segue o CLIENTE, não a mesa';
COMMENT ON COLUMN customer_sessions.initial_table_id IS 'Mesa onde o cliente escaneou o QR (referência histórica)';
COMMENT ON COLUMN customer_sessions.current_table_id IS 'Mesa atual do cliente (pode mudar durante a visita)';
COMMENT ON COLUMN customer_sessions.table_session_id IS 'Sessão de atendimento que vincula pedidos e conta';
COMMENT ON COLUMN customer_sessions.token_hash IS 'SHA-256 do customer token JWT';
COMMENT ON COLUMN customer_sessions.initial_geolocation IS 'Localização capturada ao escanear QR (se permitido)';
COMMENT ON COLUMN customer_sessions.orders_count IS 'Contador para rate limiting de pedidos';
