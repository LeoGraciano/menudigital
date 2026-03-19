-- Create session_table_transfers table
--
-- Tracks history of table transfers for a session.
-- When a session is moved from one table to another, a record is created here.

CREATE TABLE session_table_transfers (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    session_id UUID NOT NULL REFERENCES table_sessions(id) ON DELETE CASCADE,
    from_table_id UUID NOT NULL REFERENCES tables(id),
    to_table_id UUID NOT NULL REFERENCES tables(id),
    transferred_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    transferred_by UUID NOT NULL REFERENCES users(id),
    reason VARCHAR(500),

    created_at TIMESTAMPTZ DEFAULT NOW()
);

-- Indexes
CREATE INDEX idx_session_table_transfers_session_id ON session_table_transfers(session_id);
CREATE INDEX idx_session_table_transfers_from_table ON session_table_transfers(from_table_id);
CREATE INDEX idx_session_table_transfers_to_table ON session_table_transfers(to_table_id);
CREATE INDEX idx_session_table_transfers_transferred_at ON session_table_transfers(transferred_at);

-- Comments
COMMENT ON TABLE session_table_transfers IS 'History of table transfers for sessions';
COMMENT ON COLUMN session_table_transfers.from_table_id IS 'Table the session was moved from';
COMMENT ON COLUMN session_table_transfers.to_table_id IS 'Table the session was moved to';
COMMENT ON COLUMN session_table_transfers.transferred_by IS 'User who performed the transfer';
COMMENT ON COLUMN session_table_transfers.reason IS 'Optional reason for the transfer';
