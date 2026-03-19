-- Add soft delete support to qr_codes table
-- QR Codes geram logs de uso, portanto precisam de soft delete para manter historico

-- Adicionar campo deleted_at para soft delete
ALTER TABLE qr_codes ADD COLUMN deleted_at TIMESTAMPTZ;

-- Adicionar acao 'deleted' aos logs
ALTER TABLE qr_code_usage_logs DROP CONSTRAINT qr_code_usage_logs_action_check;
ALTER TABLE qr_code_usage_logs ADD CONSTRAINT qr_code_usage_logs_action_check
    CHECK (action IN ('activated', 'deactivated', 'bound', 'unbound', 'marked_lost', 'marked_damaged', 'retired', 'deleted'));

-- Atualizar indice unico para permitir codigos "deletados" serem reutilizados
-- Um codigo pode existir novamente se o anterior foi soft deleted
DROP INDEX idx_qr_codes_unit_code;
CREATE UNIQUE INDEX idx_qr_codes_unit_code ON qr_codes(unit_id, code) WHERE deleted_at IS NULL;

-- Indice para queries de soft delete
CREATE INDEX idx_qr_codes_deleted_at ON qr_codes(deleted_at) WHERE deleted_at IS NULL;

COMMENT ON COLUMN qr_codes.deleted_at IS 'Soft delete timestamp - NULL significa ativo';
