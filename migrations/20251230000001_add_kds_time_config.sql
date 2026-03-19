-- Add KDS time configuration to units and tenants
-- Cascade priority: unit > tenant (unit setting takes precedence when set)

-- Add KDS time config to units (NULL = inherit from tenant)
ALTER TABLE units ADD COLUMN kds_warning_minutes INT DEFAULT NULL;
ALTER TABLE units ADD COLUMN kds_critical_minutes INT DEFAULT NULL;

-- Add KDS time config to tenants (with sensible defaults)
ALTER TABLE tenants ADD COLUMN kds_warning_minutes INT DEFAULT 15;
ALTER TABLE tenants ADD COLUMN kds_critical_minutes INT DEFAULT 25;

-- Add comments for documentation
COMMENT ON COLUMN units.kds_warning_minutes IS 'Minutes until order shows warning (yellow). NULL = inherit from tenant';
COMMENT ON COLUMN units.kds_critical_minutes IS 'Minutes until order shows critical (red). NULL = inherit from tenant';
COMMENT ON COLUMN tenants.kds_warning_minutes IS 'Default minutes until order shows warning (yellow)';
COMMENT ON COLUMN tenants.kds_critical_minutes IS 'Default minutes until order shows critical (red)';
