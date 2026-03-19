-- Refatorar sistema de roles e adicionar personas
--
-- Estrutura de roles:
-- Platform level: platform_admin
-- Tenant level: tenant_admin, manager, employee
-- Employees have personas: waiter, kitchen, bar, cashier, reception, expeditor

-- 1. Criar tabela de personas disponíveis por tenant
CREATE TABLE tenant_personas (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID NOT NULL REFERENCES tenants(id) ON DELETE CASCADE,
    name VARCHAR(50) NOT NULL,
    display_name VARCHAR(100) NOT NULL,
    description TEXT,
    permissions JSONB DEFAULT '[]',
    is_active BOOLEAN DEFAULT true,
    created_at TIMESTAMPTZ DEFAULT NOW(),
    updated_at TIMESTAMPTZ DEFAULT NOW(),
    UNIQUE(tenant_id, name)
);

-- 2. Criar tabela de convites
CREATE TABLE user_invites (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    tenant_id UUID REFERENCES tenants(id) ON DELETE CASCADE,
    email VARCHAR(255) NOT NULL,
    role VARCHAR(50) NOT NULL CHECK (role IN ('platform_admin', 'tenant_admin', 'manager', 'employee')),
    unit_id UUID REFERENCES units(id) ON DELETE SET NULL,
    persona_ids UUID[] DEFAULT '{}',
    invited_by UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    token VARCHAR(64) UNIQUE NOT NULL,
    expires_at TIMESTAMPTZ NOT NULL,
    accepted_at TIMESTAMPTZ,
    created_at TIMESTAMPTZ DEFAULT NOW()
);

-- 3. Criar tabela de associação user <-> personas
CREATE TABLE user_personas (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    user_id UUID NOT NULL REFERENCES users(id) ON DELETE CASCADE,
    persona_id UUID NOT NULL REFERENCES tenant_personas(id) ON DELETE CASCADE,
    created_at TIMESTAMPTZ DEFAULT NOW(),
    UNIQUE(user_id, persona_id)
);

-- 4. Alterar tabela users
-- Primeiro remover o constraint antigo de role
ALTER TABLE users DROP CONSTRAINT IF EXISTS users_role_check;

-- Adicionar novo constraint com roles atualizadas
ALTER TABLE users ADD CONSTRAINT users_role_check
    CHECK (role IN ('platform_admin', 'tenant_admin', 'manager', 'employee'));

-- Adicionar coluna created_by
ALTER TABLE users ADD COLUMN created_by UUID REFERENCES users(id) ON DELETE SET NULL;

-- Adicionar coluna invite_id para rastreabilidade
ALTER TABLE users ADD COLUMN invite_id UUID REFERENCES user_invites(id) ON DELETE SET NULL;

-- 5. Criar indexes
CREATE INDEX idx_tenant_personas_tenant_id ON tenant_personas(tenant_id);
CREATE INDEX idx_tenant_personas_is_active ON tenant_personas(is_active);
CREATE INDEX idx_user_invites_tenant_id ON user_invites(tenant_id);
CREATE INDEX idx_user_invites_email ON user_invites(email);
CREATE INDEX idx_user_invites_token ON user_invites(token);
CREATE INDEX idx_user_invites_invited_by ON user_invites(invited_by);
CREATE INDEX idx_user_personas_user_id ON user_personas(user_id);
CREATE INDEX idx_user_personas_persona_id ON user_personas(persona_id);
CREATE INDEX idx_users_created_by ON users(created_by);

-- 6. Migrar roles antigas para novas
-- waiter, kitchen, cashier, reception -> employee
-- super_admin -> platform_admin (super_admin foi removido do sistema)
UPDATE users SET role = 'employee' WHERE role IN ('waiter', 'kitchen', 'cashier', 'reception');
UPDATE users SET role = 'platform_admin' WHERE role = 'super_admin';

-- Nota: Personas padrao devem ser criadas pelo TenantService quando um tenant e criado,
-- nao pela migration. Isso permite IDs fixos em fixtures de teste.
