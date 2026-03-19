-- Criar sistema de modulos de persona
--
-- Modulos sao funcionalidades fixas do sistema (kitchen, reception, waiter, etc)
-- Cada persona do tenant pode ter MULTIPLOS modulos atribuidos
-- Ex: "Recepcionista Magico" pode ter modulos: reception + cashier

-- 1. Criar tabela de modulos do sistema (fixos, somente leitura)
CREATE TABLE persona_modules (
    id VARCHAR(50) PRIMARY KEY,
    name_pt VARCHAR(100) NOT NULL,
    name_en VARCHAR(100) NOT NULL,
    description_pt TEXT,
    description_en TEXT,
    permissions JSONB DEFAULT '[]',
    icon VARCHAR(50),
    display_order INT DEFAULT 0,
    is_active BOOLEAN DEFAULT true,
    created_at TIMESTAMPTZ DEFAULT NOW()
);

-- 2. Inserir modulos padrao do sistema
INSERT INTO persona_modules (id, name_pt, name_en, description_pt, description_en, permissions, icon, display_order) VALUES
    ('waiter', 'Garcom', 'Waiter',
     'Atendimento de mesas e clientes', 'Table and customer service',
     '["orders:create", "orders:view", "tables:view", "tabs:view"]'::jsonb,
     'user', 1),

    ('kitchen', 'Cozinha', 'Kitchen',
     'Preparacao de alimentos', 'Food preparation',
     '["orders:view", "orders:update_status", "kds:view", "kds:manage"]'::jsonb,
     'chef-hat', 2),

    ('bar', 'Bar', 'Bar',
     'Preparacao de bebidas', 'Drink preparation',
     '["orders:view", "orders:update_status", "kds:view"]'::jsonb,
     'glass', 3),

    ('cashier', 'Caixa', 'Cashier',
     'Operacoes de pagamento', 'Payment operations',
     '["orders:view", "payments:create", "payments:view", "tabs:close", "reports:daily"]'::jsonb,
     'cash-register', 4),

    ('reception', 'Recepcao', 'Reception',
     'Recepcao de clientes e comandas', 'Customer reception and tabs',
     '["tabs:create", "tabs:view", "tabs:photo", "tables:view", "tables:update_status", "areas:view"]'::jsonb,
     'door-open', 5),

    ('expeditor', 'Expedidor', 'Expeditor',
     'Controle de saida de pedidos', 'Order dispatch control',
     '["orders:view", "orders:update_status", "kds:view"]'::jsonb,
     'package', 6),

    ('delivery', 'Entregador', 'Delivery',
     'Entrega de pedidos', 'Order delivery',
     '["orders:view", "orders:update_status", "delivery:manage"]'::jsonb,
     'truck', 7),

    ('host', 'Hostess', 'Host',
     'Gestao de filas e reservas', 'Queue and reservation management',
     '["tables:view", "tables:update_status", "reservations:manage"]'::jsonb,
     'clipboard', 8);

-- 3. Criar tabela de associacao persona <-> modulos (muitos para muitos)
CREATE TABLE tenant_persona_modules (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    persona_id UUID NOT NULL REFERENCES tenant_personas(id) ON DELETE CASCADE,
    module_id VARCHAR(50) NOT NULL REFERENCES persona_modules(id) ON DELETE CASCADE,
    created_at TIMESTAMPTZ DEFAULT NOW(),
    UNIQUE(persona_id, module_id)
);

-- 4. Migrar dados existentes (associar cada persona ao modulo correspondente pelo nome)
INSERT INTO tenant_persona_modules (persona_id, module_id)
SELECT tp.id, tp.name
FROM tenant_personas tp
WHERE tp.name IN ('waiter', 'kitchen', 'bar', 'cashier', 'reception', 'expeditor', 'delivery', 'host');

-- 5. Criar indexes
CREATE INDEX idx_tenant_persona_modules_persona ON tenant_persona_modules(persona_id);
CREATE INDEX idx_tenant_persona_modules_module ON tenant_persona_modules(module_id);
CREATE INDEX idx_persona_modules_active ON persona_modules(is_active);

-- 6. Comentarios
COMMENT ON TABLE persona_modules IS 'Modulos do sistema (fixos) que definem funcionalidades e permissoes';
COMMENT ON TABLE tenant_persona_modules IS 'Associacao entre personas do tenant e modulos do sistema (N:N)';
