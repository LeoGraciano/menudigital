-- Create table_sessions
-- Controla sessoes de mesa para seguranca de acesso
--
-- Fluxo:
-- 1. Cliente escaneia QR -> cria sessao ou retorna ativa
-- 2. Pedidos vinculados a session_id
-- 3. Funcionario fecha conta -> status = awaiting_payment
-- 4. Apos pagamento -> status = closed, mesa liberada
--
-- Seguranca:
-- - Apenas sessao 'active' aceita novos pedidos
-- - session_token muda a cada nova sessao
-- - Cliente antigo com token antigo nao consegue pedir

CREATE TABLE table_sessions (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    unit_id UUID NOT NULL REFERENCES units(id) ON DELETE CASCADE,
    table_id UUID NOT NULL REFERENCES tables(id) ON DELETE CASCADE,

    -- Token unico da sessao (cliente envia em cada pedido)
    session_token VARCHAR(64) UNIQUE NOT NULL,

    -- Status: active, awaiting_payment, closed
    status VARCHAR(20) DEFAULT 'active' CHECK (status IN ('active', 'awaiting_payment', 'closed')),

    -- Informacoes opcionais
    guests_count INT,
    customer_name VARCHAR(255),
    customer_phone VARCHAR(20),

    -- Timestamps
    started_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    ended_at TIMESTAMPTZ,

    created_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW()
);

-- Indexes
CREATE INDEX idx_table_sessions_tenant_id ON table_sessions(tenant_id);
CREATE INDEX idx_table_sessions_unit_id ON table_sessions(unit_id);
CREATE INDEX idx_table_sessions_table_id ON table_sessions(table_id);
CREATE INDEX idx_table_sessions_status ON table_sessions(status);
CREATE INDEX idx_table_sessions_token ON table_sessions(session_token);

-- Index para buscar sessao ativa de uma mesa (unica por vez)
CREATE INDEX idx_table_sessions_active ON table_sessions(table_id, status)
    WHERE status IN ('active', 'awaiting_payment');

-- Comentarios
COMMENT ON TABLE table_sessions IS 'Sessoes de mesa para controle de acesso de clientes';
COMMENT ON COLUMN table_sessions.session_token IS 'Token unico enviado ao cliente, muda a cada sessao';
COMMENT ON COLUMN table_sessions.status IS 'active=pode pedir, awaiting_payment=conta solicitada, closed=encerrada';
