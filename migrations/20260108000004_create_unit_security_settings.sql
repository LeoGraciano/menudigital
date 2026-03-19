-- ============================================================
-- TABELA: unit_security_settings (configurações de segurança por unidade)
-- ============================================================
-- Cada unidade pode configurar suas próprias regras de segurança:
-- - Validação de rede (IPs permitidos)
-- - Validação de geolocalização
-- - Rate limiting
-- - Duração de tokens

CREATE TABLE IF NOT EXISTS unit_security_settings (
    unit_id UUID PRIMARY KEY REFERENCES units(id) ON DELETE CASCADE,

    -- ============================================================
    -- Validação de rede local
    -- ============================================================
    -- Lista de ranges de IP permitidos (ex: WiFi do estabelecimento)
    allowed_ip_ranges INET[],
    -- Se TRUE, pedidos de IPs fora da lista são bloqueados
    require_local_network BOOLEAN NOT NULL DEFAULT FALSE,

    -- ============================================================
    -- Validação de geolocalização
    -- ============================================================
    -- Coordenadas do estabelecimento
    location_lat DECIMAL(10, 8),
    location_long DECIMAL(11, 8),
    -- Raio permitido em metros (cliente deve estar dentro)
    location_radius_meters INT NOT NULL DEFAULT 100,
    -- Se TRUE, exige que cliente esteja dentro do raio
    require_geolocation BOOLEAN NOT NULL DEFAULT FALSE,

    -- ============================================================
    -- Rate limiting para clientes (QR Code)
    -- ============================================================
    -- Máximo de pedidos por sessão de cliente
    max_orders_per_session INT NOT NULL DEFAULT 20,
    -- Máximo de itens por pedido
    max_items_per_order INT NOT NULL DEFAULT 50,
    -- Segundos mínimos entre pedidos
    min_seconds_between_orders INT NOT NULL DEFAULT 30,

    -- ============================================================
    -- Configuração de tokens
    -- ============================================================
    -- Duração do token de cliente em horas
    customer_token_duration_hours INT NOT NULL DEFAULT 4,
    -- Duração do access token de staff em minutos
    staff_access_token_minutes INT NOT NULL DEFAULT 15,
    -- Duração do refresh token de staff em horas
    staff_refresh_token_hours INT NOT NULL DEFAULT 8,

    -- ============================================================
    -- Configurações de segurança adicionais
    -- ============================================================
    -- Exigir fingerprint do dispositivo
    require_device_fingerprint BOOLEAN NOT NULL DEFAULT FALSE,
    -- Bloquear múltiplas sessões simultâneas do mesmo dispositivo
    block_concurrent_sessions BOOLEAN NOT NULL DEFAULT FALSE,

    -- Metadata
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Trigger para atualizar updated_at
CREATE TRIGGER set_updated_at_unit_security_settings
    BEFORE UPDATE ON unit_security_settings
    FOR EACH ROW
    EXECUTE FUNCTION update_updated_at_column();

-- Inserir configuração padrão para unidades existentes
INSERT INTO unit_security_settings (unit_id)
SELECT id FROM units
ON CONFLICT (unit_id) DO NOTHING;

COMMENT ON TABLE unit_security_settings IS 'Configurações de segurança personalizáveis por unidade';
COMMENT ON COLUMN unit_security_settings.allowed_ip_ranges IS 'Lista de ranges de IP permitidos para pedidos (ex: WiFi local)';
COMMENT ON COLUMN unit_security_settings.require_local_network IS 'Se TRUE, bloqueia pedidos de IPs fora da lista';
COMMENT ON COLUMN unit_security_settings.location_lat IS 'Latitude do estabelecimento para validação de geolocalização';
COMMENT ON COLUMN unit_security_settings.location_long IS 'Longitude do estabelecimento para validação de geolocalização';
COMMENT ON COLUMN unit_security_settings.location_radius_meters IS 'Raio em metros onde cliente pode fazer pedidos';
COMMENT ON COLUMN unit_security_settings.require_geolocation IS 'Se TRUE, exige que cliente esteja dentro do raio';
COMMENT ON COLUMN unit_security_settings.customer_token_duration_hours IS 'Duração do token JWT de cliente em horas (padrão 4h)';
