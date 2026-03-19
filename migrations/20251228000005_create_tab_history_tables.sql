-- Create auxiliary tables for tab operations history

-- Tab Location History - tracks where customer moved (bar/pub)
CREATE TABLE tab_location_history (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tab_id UUID NOT NULL REFERENCES tabs(id) ON DELETE CASCADE,
    table_id UUID REFERENCES tables(id) ON DELETE SET NULL,
    area_id UUID REFERENCES areas(id) ON DELETE SET NULL,
    moved_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    moved_by UUID NOT NULL REFERENCES users(id),
    created_at TIMESTAMPTZ DEFAULT NOW()
);

CREATE INDEX idx_tab_location_history_tab_id ON tab_location_history(tab_id);
CREATE INDEX idx_tab_location_history_moved_at ON tab_location_history(moved_at);

-- Tab Merge History - tracks when tabs are merged together
CREATE TABLE tab_merge_history (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    source_tab_id UUID NOT NULL REFERENCES tabs(id) ON DELETE CASCADE,
    target_tab_id UUID NOT NULL REFERENCES tabs(id) ON DELETE CASCADE,
    merged_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    merged_by UUID NOT NULL REFERENCES users(id),
    reason VARCHAR(500),
    created_at TIMESTAMPTZ DEFAULT NOW()
);

CREATE INDEX idx_tab_merge_history_source_tab_id ON tab_merge_history(source_tab_id);
CREATE INDEX idx_tab_merge_history_target_tab_id ON tab_merge_history(target_tab_id);
CREATE INDEX idx_tab_merge_history_merged_at ON tab_merge_history(merged_at);

-- Tab Item Transfer - tracks items moved between tabs
-- Note: order_item_id will reference order_items table once Orders are implemented
CREATE TABLE tab_item_transfers (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    order_item_id UUID NOT NULL, -- Will add FK after order_items table exists
    from_tab_id UUID NOT NULL REFERENCES tabs(id) ON DELETE CASCADE,
    to_tab_id UUID NOT NULL REFERENCES tabs(id) ON DELETE CASCADE,
    quantity INTEGER NOT NULL CHECK (quantity > 0),
    transferred_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    transferred_by UUID NOT NULL REFERENCES users(id),
    reason VARCHAR(500),
    created_at TIMESTAMPTZ DEFAULT NOW()
);

CREATE INDEX idx_tab_item_transfers_from_tab_id ON tab_item_transfers(from_tab_id);
CREATE INDEX idx_tab_item_transfers_to_tab_id ON tab_item_transfers(to_tab_id);
CREATE INDEX idx_tab_item_transfers_order_item_id ON tab_item_transfers(order_item_id);
CREATE INDEX idx_tab_item_transfers_transferred_at ON tab_item_transfers(transferred_at);
