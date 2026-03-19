# Credenciais de Acesso - Fixtures

**Data:** 14/01/2026  
**Status:** ✅ Documentado

---

## 🔐 Senha Padrão

**TODOS os usuários dos fixtures usam a mesma senha:**

```
Senha: Test@123
```

---

## 👤 Usuários Administradores

### 1. Super Admin (Recomendado para Verificação Completa)

**Acesso total à plataforma - pode ver tudo:**

- **Email:** `admin@menudigital.com`
- **Senha:** `Test@123`
- **Role:** `super_admin`
- **Tenant:** Nenhum (nível plataforma)
- **Acesso:** Todos os tenants, todas as unidades, todas as funcionalidades

**Use este para verificar tudo!**

---

### 2. Staff Admin

- **Email:** `staff@menudigital.com`
- **Senha:** `Test@123`
- **Role:** `staff_admin`
- **Tenant:** Nenhum (nível plataforma)

---

## 🏢 Administradores de Tenant

### Restaurante Bom Sabor

- **Email:** `joao@bomsabor.com`
- **Senha:** `Test@123`
- **Role:** `tenant_admin`
- **Tenant:** Bom Sabor
- **Acesso:** Todas as unidades do Bom Sabor

### Pub Irlandês

- **Email:** `patrick@pubirlandes.com`
- **Senha:** `Test@123`
- **Role:** `tenant_admin`
- **Tenant:** Pub Irlandês
- **Acesso:** Todas as unidades do Pub

### GastroBar (Híbrido)

- **Email:** `roberto@gastrobar.com`
- **Senha:** `Test@123`
- **Role:** `tenant_admin`
- **Tenant:** GastroBar

---

## 👥 Outros Usuários Úteis

### Gerentes

- **Maria Santos** (Bom Sabor - Centro)
  - Email: `maria@bomsabor.com`
  - Senha: `Test@123`
  - Role: `manager`

- **Lucia Martins** (Bom Sabor - Shopping)
  - Email: `lucia@bomsabor.com`
  - Senha: `Test@123`
  - Role: `manager`

### Funcionários

- **Pedro Oliveira** (Garçom - Bom Sabor)
  - Email: `pedro@bomsabor.com`
  - Senha: `Test@123`
  - Role: `employee` (persona: waiter)

- **Ana Costa** (Cozinha - Bom Sabor)
  - Email: `cozinha@bomsabor.com`
  - Senha: `Test@123`
  - Role: `employee` (persona: kitchen)

- **Carlos Ferreira** (Caixa - Bom Sabor)
  - Email: `caixa@bomsabor.com`
  - Senha: `Test@123`
  - Role: `employee` (persona: cashier)

---

## 🎯 Para Verificar Tudo

**Use o Super Admin:**

```
Email: admin@menudigital.com
Senha: Test@123
```

Este usuário tem acesso a:
- ✅ Todos os tenants
- ✅ Todas as unidades
- ✅ Todas as funcionalidades
- ✅ Relatórios globais
- ✅ Gestão de usuários
- ✅ Configurações da plataforma

---

## 📋 Checklist de Verificação

Após fazer login com `admin@menudigital.com`:

- [ ] Dashboard carrega dados reais
- [ ] Pode ver todos os tenants
- [ ] Pode acessar todas as unidades
- [ ] Menu público funciona
- [ ] Gestão de mesas funciona
- [ ] Pedidos aparecem
- [ ] KDS funciona
- [ ] Caixa funciona
- [ ] Relatórios carregam

---

**Última atualização:** 14/01/2026
