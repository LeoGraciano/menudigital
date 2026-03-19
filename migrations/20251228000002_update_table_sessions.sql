-- Update table_sessions to add missing columns from API documentation
--
-- Adds:
-- - original_table_id: Track the original table when session is transferred
-- - notes: Optional notes about the session

-- Add original_table_id column (references original table for transfer tracking)
ALTER TABLE table_sessions
    ADD COLUMN original_table_id UUID REFERENCES tables(id);

-- Add notes column
ALTER TABLE table_sessions
    ADD COLUMN notes VARCHAR(500);

-- Update existing rows to set original_table_id = table_id
UPDATE table_sessions SET original_table_id = table_id WHERE original_table_id IS NULL;

-- Make original_table_id NOT NULL after update
ALTER TABLE table_sessions
    ALTER COLUMN original_table_id SET NOT NULL;

-- Comments
COMMENT ON COLUMN table_sessions.original_table_id IS 'Original table when session started (before any transfers)';
COMMENT ON COLUMN table_sessions.notes IS 'Optional notes about the session';
