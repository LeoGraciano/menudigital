-- Update tabs table to match API documentation
-- Adds session support, location tracking, merge support, and financial fields

-- Add new columns
ALTER TABLE tabs ADD COLUMN session_id UUID REFERENCES table_sessions(id) ON DELETE SET NULL;
ALTER TABLE tabs ADD COLUMN current_table_id UUID REFERENCES tables(id) ON DELETE SET NULL;
ALTER TABLE tabs ADD COLUMN current_area_id UUID REFERENCES areas(id) ON DELETE SET NULL;
ALTER TABLE tabs ADD COLUMN type VARCHAR(20) NOT NULL DEFAULT 'standalone' CHECK (type IN ('session', 'standalone'));
ALTER TABLE tabs ADD COLUMN merged_into_tab_id UUID REFERENCES tabs(id) ON DELETE SET NULL;
ALTER TABLE tabs ADD COLUMN closed_unpaid_by UUID REFERENCES users(id) ON DELETE SET NULL;
ALTER TABLE tabs ADD COLUMN closed_unpaid_reason VARCHAR(500);
ALTER TABLE tabs ADD COLUMN subtotal DECIMAL(10, 2) NOT NULL DEFAULT 0;
ALTER TABLE tabs ADD COLUMN discount DECIMAL(10, 2) NOT NULL DEFAULT 0;
ALTER TABLE tabs ADD COLUMN service_fee DECIMAL(10, 2) NOT NULL DEFAULT 0;
ALTER TABLE tabs ADD COLUMN service_fee_pct DECIMAL(5, 2) NOT NULL DEFAULT 10.00;
ALTER TABLE tabs ADD COLUMN reservation_fee DECIMAL(10, 2) NOT NULL DEFAULT 0;
ALTER TABLE tabs ADD COLUMN include_service_fee BOOLEAN NOT NULL DEFAULT true;
ALTER TABLE tabs ADD COLUMN include_reservation_fee BOOLEAN NOT NULL DEFAULT false;
ALTER TABLE tabs ADD COLUMN total DECIMAL(10, 2) NOT NULL DEFAULT 0;

-- Rename columns to match API
ALTER TABLE tabs RENAME COLUMN entry_at TO opened_at;
ALTER TABLE tabs RENAME COLUMN exit_at TO closed_at;
ALTER TABLE tabs RENAME COLUMN tab_code TO tab_number;
ALTER TABLE tabs RENAME COLUMN photo_url TO customer_photo_url;

-- Update status enum to match API
ALTER TABLE tabs DROP CONSTRAINT IF EXISTS tabs_status_check;
ALTER TABLE tabs ADD CONSTRAINT tabs_status_check
    CHECK (status IN ('open', 'awaiting_payment', 'paid', 'cancelled', 'merged', 'closed_unpaid'));

-- Update existing data: 'active' -> 'open', 'closed' -> 'paid'
UPDATE tabs SET status = 'open' WHERE status = 'active';
UPDATE tabs SET status = 'paid' WHERE status = 'closed';

-- Make qr_code_hash optional (not all tabs need QR)
ALTER TABLE tabs ALTER COLUMN qr_code_hash DROP NOT NULL;

-- Add indexes for new columns
CREATE INDEX idx_tabs_session_id ON tabs(session_id);
CREATE INDEX idx_tabs_current_table_id ON tabs(current_table_id);
CREATE INDEX idx_tabs_current_area_id ON tabs(current_area_id);
CREATE INDEX idx_tabs_type ON tabs(type);
CREATE INDEX idx_tabs_merged_into_tab_id ON tabs(merged_into_tab_id);

-- Update unique index for tab_number
DROP INDEX IF EXISTS idx_tabs_unit_code_date;
CREATE UNIQUE INDEX idx_tabs_unit_number_date ON tabs(unit_id, tab_number, (timezone('UTC', opened_at)::DATE));
