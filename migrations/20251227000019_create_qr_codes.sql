-- Create qr_codes table
-- Gerencia identificadores fisicos (pulseiras, cartoes, QR de mesa)
--
-- Tipos:
-- - fixed: Pulseira/cartao reutilizavel (bar/pub)
-- - session: QR fixo da mesa (restaurante)
-- - dynamic: Gerado dinamicamente
--
-- Status:
-- - inactive: Cadastrado mas nao ativado
-- - ready: Ativado, pronto para vincular
-- - in_use: Vinculado a uma Tab ativa
-- - lost: Perdido/extraviado
-- - damaged: Danificado
-- - retired: Aposentado/descartado

CREATE TABLE qr_codes (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    unit_id UUID NOT NULL REFERENCES units(id) ON DELETE CASCADE,

    -- Codigo visivel (numero da pulseira, ex: "1037")
    code VARCHAR(50) NOT NULL,
    -- Hash para QR code (gerado automaticamente)
    qr_hash VARCHAR(64) UNIQUE NOT NULL,

    -- Tipo: fixed, session, dynamic
    type VARCHAR(20) NOT NULL CHECK (type IN ('fixed', 'session', 'dynamic')),
    -- Categoria: pulseira, cartao, mesa, etc
    category VARCHAR(50),
    -- Lote de origem
    batch VARCHAR(100),

    -- Status do QR code
    status VARCHAR(20) DEFAULT 'inactive' CHECK (status IN ('inactive', 'ready', 'in_use', 'lost', 'damaged', 'retired')),

    -- Vinculacoes
    current_tab_id UUID REFERENCES tabs(id) ON DELETE SET NULL,
    table_id UUID REFERENCES tables(id) ON DELETE SET NULL,

    -- Timestamps de ativacao
    activated_at TIMESTAMPTZ,
    deactivated_at TIMESTAMPTZ,

    -- Notas (para marcar como lost/damaged)
    notes TEXT,

    created_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW()
);

-- Unique constraint: code unico por unit
CREATE UNIQUE INDEX idx_qr_codes_unit_code ON qr_codes(unit_id, code);

-- Indexes
CREATE INDEX idx_qr_codes_tenant_id ON qr_codes(tenant_id);
CREATE INDEX idx_qr_codes_unit_id ON qr_codes(unit_id);
CREATE INDEX idx_qr_codes_status ON qr_codes(status);
CREATE INDEX idx_qr_codes_type ON qr_codes(type);
CREATE INDEX idx_qr_codes_batch ON qr_codes(batch);
CREATE INDEX idx_qr_codes_current_tab_id ON qr_codes(current_tab_id);
CREATE INDEX idx_qr_codes_table_id ON qr_codes(table_id);

-- Comentarios
COMMENT ON TABLE qr_codes IS 'QR Codes fisicos (pulseiras, cartoes, QR de mesa)';
COMMENT ON COLUMN qr_codes.code IS 'Codigo visivel impresso no QR/pulseira';
COMMENT ON COLUMN qr_codes.qr_hash IS 'Hash unico para identificacao via scan';
COMMENT ON COLUMN qr_codes.type IS 'fixed=reutilizavel, session=mesa, dynamic=temporario';
COMMENT ON COLUMN qr_codes.status IS 'inactive, ready, in_use, lost, damaged, retired';

-- Tabela de historico de uso
CREATE TABLE qr_code_usage_logs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    qr_code_id UUID NOT NULL REFERENCES qr_codes(id) ON DELETE CASCADE,
    tab_id UUID REFERENCES tabs(id) ON DELETE SET NULL,

    -- Acao realizada
    action VARCHAR(30) NOT NULL CHECK (action IN ('activated', 'deactivated', 'bound', 'unbound', 'marked_lost', 'marked_damaged', 'retired')),

    -- Quem realizou
    performed_by UUID NOT NULL REFERENCES users(id) ON DELETE SET NULL,
    performed_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),

    -- Dados adicionais
    customer_document VARCHAR(20),
    notes TEXT
);

-- Indexes para logs
CREATE INDEX idx_qr_code_usage_logs_qr_code_id ON qr_code_usage_logs(qr_code_id);
CREATE INDEX idx_qr_code_usage_logs_tab_id ON qr_code_usage_logs(tab_id);
CREATE INDEX idx_qr_code_usage_logs_performed_at ON qr_code_usage_logs(performed_at);

COMMENT ON TABLE qr_code_usage_logs IS 'Historico de uso dos QR Codes';
