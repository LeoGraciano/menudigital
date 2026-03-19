-- Create order_items table
CREATE TABLE order_items (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    order_id UUID NOT NULL REFERENCES orders(id) ON DELETE CASCADE,
    menu_item_id UUID NOT NULL REFERENCES menu_items(id),

    quantity INT NOT NULL DEFAULT 1,
    unit_price DECIMAL(10, 2) NOT NULL,
    total_price DECIMAL(10, 2) NOT NULL,

    notes TEXT,

    status VARCHAR(20) DEFAULT 'pending' CHECK (status IN (
        'pending', 'preparing', 'ready', 'delivered', 'cancelled'
    )),

    destination VARCHAR(20) DEFAULT 'kitchen' CHECK (destination IN ('kitchen', 'bar', 'both')),

    created_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW()
);

-- Create order_item_customizations table
CREATE TABLE order_item_customizations (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    order_item_id UUID NOT NULL REFERENCES order_items(id) ON DELETE CASCADE,
    customization_option_id UUID NOT NULL REFERENCES customization_options(id),
    option_name VARCHAR(100) NOT NULL,
    additional_price DECIMAL(10, 2) DEFAULT 0,
    created_at TIMESTAMPTZ DEFAULT NOW()
);

-- Create indexes
CREATE INDEX idx_order_items_order_id ON order_items(order_id);
CREATE INDEX idx_order_items_menu_item_id ON order_items(menu_item_id);
CREATE INDEX idx_order_items_status ON order_items(status);
CREATE INDEX idx_order_items_destination ON order_items(destination);

CREATE INDEX idx_order_item_customizations_order_item_id ON order_item_customizations(order_item_id);
