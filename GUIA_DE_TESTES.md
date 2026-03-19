# 🧪 Guia de Testes - Menu Digital
**Data:** 13/01/2026  
**Ambiente:** Desenvolvimento com Fixtures  
**Status:** Pronto para execução após build completar

---

## 🎯 Objetivo

Validar funcionalmente o Menu Digital após o build completar, testando os principais fluxos de acordo com o PRD.md.

---

## ✅ Pré-requisitos

### 1. Verificar que a aplicação está rodando

```bash
# Verificar containers
docker ps

# Deve mostrar:
# - menudigital-postgres-dev (postgres:18-alpine)
# - menudigital-app-dev (porta 8080)

# Verificar logs
docker logs menudigital-app-dev

# Verificar saúde
curl http://localhost:8080/api/health
```

### 2. Acessar a aplicação

```
URL: http://localhost:8080
```

### 3. Usuários de Teste (Fixtures)

| Role | Email | Senha | Tenant |
|------|-------|-------|--------|
| Super Admin | admin@menudigital.com | Test@123 | Platform |
| Tenant Admin | joao@bomsabor.com | Test@123 | Restaurante Bom Sabor |
| Tenant Admin | patrick@pubirlandes.com | Test@123 | Pub Irlandês |

---

## 🧪 Testes Funcionais

### TESTE 1: Autenticação ✅

#### 1.1 Login Super Admin

```
1. Acessar http://localhost:8080/login
2. Email: admin@menudigital.com
3. Senha: Test@123
4. Clicar "Entrar"
```

**Resultado esperado:**
- ✅ Redirecionamento para /dashboard
- ✅ Nome do usuário visível no header
- ✅ Opção de logout disponível

#### 1.2 Verificar Roles e Permissões

```
1. Com Super Admin logado
2. Verificar menu lateral
3. Deve ter acesso a TODAS as seções:
   - Dashboard
   - Mesas (Tables)
   - Pedidos (Orders)
   - KDS
   - Caixa (Cashier)
   - Admin (Categorias, Menu, Usuários, Configurações)
```

**Resultado esperado:**
- ✅ Todas as opções visíveis
- ✅ Sem erros de permissão

#### 1.3 Logout

```
1. Clicar no nome do usuário no header
2. Clicar "Sair"
```

**Resultado esperado:**
- ✅ Redirecionamento para /login
- ✅ Sessão encerrada

---

### TESTE 2: Cardápio Público (SSR) ✅

#### 2.1 Acessar Menu Público do Restaurante

```
1. Acessar http://localhost:8080/menu/bom-sabor
   (sem login)
```

**Resultado esperado:**
- ✅ Página carrega sem login
- ✅ Lista de categorias visível
- ✅ Itens do menu exibidos
- ✅ Preços formatados corretamente
- ✅ Imagens (se houver) carregam
- ✅ Busca funcional

#### 2.2 Verificar SEO

```
1. Inspecionar o código fonte (View Page Source)
2. Verificar meta tags
```

**Resultado esperado:**
- ✅ Meta tags de SEO presentes
- ✅ Conteúdo renderizado no HTML (SSR funcionando)
- ✅ Não é apenas JavaScript client-side

---

### TESTE 3: Painel do Garçom ✅

#### 3.1 Login como Garçom

```
1. Login: joao@bomsabor.com / Test@123
2. Acessar /tables
```

**Resultado esperado:**
- ✅ Lista de mesas carregada
- ✅ Status das mesas visível (disponível, ocupada)
- ✅ Áreas organizadas

#### 3.2 Abrir Sessão de Mesa

```
1. Selecionar uma mesa disponível (ex: Mesa 01)
2. Clicar "Abrir Mesa"
3. Preencher:
   - Número de pessoas: 4
   - Nome do cliente: "João Silva"
4. Confirmar
```

**Resultado esperado:**
- ✅ Sessão criada com sucesso
- ✅ Mesa muda status para "ocupada"
- ✅ Toast de confirmação

#### 3.3 Criar Comanda

```
1. Clicar na mesa aberta (Mesa 01)
2. Clicar "Nova Comanda"
3. Preencher:
   - Nome: "João Silva"
   - Tipo: Sessão (vinculada à mesa)
4. Confirmar
```

**Resultado esperado:**
- ✅ Comanda criada (ex: "01-A")
- ✅ Status: Aberta
- ✅ Total: R$ 0,00

#### 3.4 Fazer Pedido

```
1. Na comanda criada, clicar "Novo Pedido"
2. Selecionar itens do menu:
   - 2x Hambúrguer Artesanal (R$ 35,00 cada)
   - 1x Batata Frita (R$ 15,00)
3. Adicionar observação: "Sem cebola"
4. Confirmar pedido
```

**Resultado esperado:**
- ✅ Pedido criado com sucesso
- ✅ Subtotal: R$ 85,00
- ✅ Status do pedido: "Pendente"
- ✅ Observação salva
- ✅ Pedido aparece na comanda

---

### TESTE 4: Painel KDS (Kitchen Display System) ✅

#### 4.1 Acessar KDS Cozinha

```
1. Login com usuário de cozinha (ou admin)
2. Acessar /kds
```

**Resultado esperado:**
- ✅ Pedidos pendentes visíveis
- ✅ Agrupados por mesa
- ✅ Informações: Mesa, Comanda, Itens, Tempo
- ✅ Cores indicando urgência:
   - Verde: < 15 min (ok)
   - Amarelo: 15-25 min (warning)
   - Vermelho: > 25 min (critical)

#### 4.2 Processar Pedido

```
1. Selecionar o pedido da Mesa 01
2. Clicar "Iniciar Preparo"
```

**Resultado esperado:**
- ✅ Status muda para "Em Preparo"
- ✅ Cronômetro inicia
- ✅ Cor do card muda

#### 4.3 Marcar como Pronto

```
1. Após alguns segundos, clicar "Marcar Pronto"
```

**Resultado esperado:**
- ✅ Status muda para "Pronto"
- ✅ Pedido move para seção "Prontos"
- ✅ Notificação visual

#### 4.4 Verificar Real-time (se possível)

```
1. Em outra aba/janela, fazer novo pedido
2. Verificar se aparece automaticamente no KDS
```

**Resultado esperado:**
- ✅ Novo pedido aparece sem refresh
- ✅ Broadcast funcionando

---

### TESTE 5: Painel do Caixa ✅

#### 5.1 Acessar Caixa

```
1. Login como caixa (ou admin)
2. Acessar /cashier
```

**Resultado esperado:**
- ✅ Lista de comandas carregada
- ✅ Filtros disponíveis:
   - Abertas
   - Aguardando Pagamento
   - Pagas
- ✅ Informações visíveis: Mesa, Cliente, Total

#### 5.2 Testar Modo Conferência

```
1. Verificar configuração da unidade (modo conferência ou completo)
2. Selecionar comanda da Mesa 01
3. Ver detalhes:
   - Itens pedidos
   - Subtotal
   - Taxa de serviço (se houver)
   - Total
```

**Se MODO CONFERÊNCIA:**
```
4. Clicar "Confirmar Pagamento"
5. Selecionar forma (PIX, Dinheiro, Cartão, etc)
6. Confirmar
```

**Resultado esperado:**
- ✅ Comanda muda para "Paga"
- ✅ Mesa libera automaticamente (se última comanda)
- ✅ Toast de confirmação

**Se MODO COMPLETO:**
```
4. Clicar "Processar Pagamento"
5. Selecionar forma: Dinheiro
6. Valor pago: R$ 100,00
7. Sistema calcula troco: R$ 15,00
8. Confirmar
```

**Resultado esperado:**
- ✅ Pagamento registrado
- ✅ Troco calculado corretamente
- ✅ Comanda muda para "Paga"
- ✅ Mesa libera automaticamente

#### 5.3 Reabrir Comanda (Modo Conferência)

```
1. Selecionar comanda recém-fechada (< 30 min)
2. Clicar "Reabrir"
3. Confirmar
```

**Resultado esperado:**
- ✅ Comanda volta para "Aguardando Pagamento"
- ✅ Funciona apenas em janela de 30 minutos

---

### TESTE 6: Painel Admin ✅

#### 6.1 Gerenciar Categorias

```
1. Login como admin
2. Acessar /admin/categories
3. Clicar "Nova Categoria"
4. Preencher:
   - Nome: "Sobremesas"
   - Descrição: "Doces e sobremesas"
   - Ordem: 10
5. Salvar
```

**Resultado esperado:**
- ✅ Categoria criada
- ✅ Aparece na lista
- ✅ Toast de sucesso

```
6. Editar a categoria criada
7. Mudar nome para "Sobremesas Especiais"
8. Salvar
```

**Resultado esperado:**
- ✅ Categoria atualizada
- ✅ Mudança refletida na lista

```
9. Excluir a categoria (se não tiver itens)
10. Confirmar exclusão
```

**Resultado esperado:**
- ✅ Categoria removida
- ✅ Não aparece mais na lista

#### 6.2 Gerenciar Menu Items

```
1. Acessar /admin/menu
2. Clicar "Novo Item"
3. Preencher:
   - Nome: "Pudim de Leite"
   - Descrição: "Pudim caseiro"
   - Categoria: Sobremesas
   - Preço: R$ 12,00
   - Disponível: Sim
4. Salvar
```

**Resultado esperado:**
- ✅ Item criado
- ✅ Aparece na lista de itens
- ✅ Visível no cardápio público

#### 6.3 Gerenciar Usuários

```
1. Acessar /admin/users
2. Ver lista de usuários
3. Verificar roles e permissões
```

**Resultado esperado:**
- ✅ Lista de usuários carregada
- ✅ Roles visíveis
- ✅ Opções de editar/desativar

#### 6.4 Configurações da Unidade

```
1. Acessar /admin/settings
2. Ver configurações:
   - Aba Geral: Nome, telefone, endereço
   - Aba Caixa: Modo (conferência/completo), taxa serviço
   - Aba Horários: Funcionamento por dia
```

**Resultado esperado:**
- ✅ Todas as abas funcionais
- ✅ Dados carregados
- ✅ Possível editar e salvar

---

## 🔍 Testes de Regras de Negócio (PRD)

### TESTE 7: Estados das Entidades

#### 7.1 Tab Status

Verificar transições de status de comandas:

```
Open → Awaiting Payment → Paid ✅
Open → Cancelled ✅
Open → Merged (absorvida por outra) ✅
```

#### 7.2 Order Status

Verificar transições de status de pedidos:

```
Pending → Confirmed → Preparing → Ready → Delivered ✅
Pending → Cancelled ✅
```

---

## ⚠️ Testes de Funcionalidades Faltantes (Gaps)

### TESTE 8: Operações Avançadas (Esperado Falhar)

#### 8.1 Split de Comanda ❌
```
1. Tentar dividir uma comanda
2. Verificar se existe função "Dividir Comanda"
```

**Resultado esperado:**
- ❌ Funcionalidade não disponível (gap identificado)
- ✅ Service existe, só falta Server Function

#### 8.2 Merge de Comandas ❌
```
1. Tentar juntar duas comandas
2. Verificar se existe função "Juntar Comandas"
```

**Resultado esperado:**
- ❌ Funcionalidade não disponível (gap identificado)
- ✅ Service existe, só falta Server Function

#### 8.3 Transferir Mesa ❌
```
1. Tentar transferir cliente de uma mesa para outra
2. Verificar se existe função "Transferir Mesa"
```

**Resultado esperado:**
- ❌ Funcionalidade não disponível (gap identificado)
- ✅ Service existe, só falta Server Function

---

## 📊 Checklist de Validação

### Autenticação e Segurança
- [ ] Login funciona com todos os usuários de teste
- [ ] Logout funciona corretamente
- [ ] Roles e permissões são respeitadas
- [ ] Usuários sem permissão não acessam áreas restritas
- [ ] Token JWT expira corretamente

### Cardápio Público
- [ ] SSR funciona (view source mostra conteúdo)
- [ ] Categorias carregam
- [ ] Itens do menu exibidos
- [ ] Busca funciona
- [ ] Funciona sem login

### Painel Garçom
- [ ] Lista de mesas carrega
- [ ] Abrir sessão de mesa funciona
- [ ] Criar comanda funciona
- [ ] Fazer pedido funciona
- [ ] Observações são salvas
- [ ] Totais calculados corretamente

### Painel KDS
- [ ] Pedidos aparecem em tempo real
- [ ] Agrupamento por mesa funciona
- [ ] Cores de urgência funcionam
- [ ] Mudar status funciona
- [ ] Broadcast funciona (se possível testar)

### Painel Caixa
- [ ] Lista de comandas carrega
- [ ] Filtros funcionam
- [ ] Modo Conferência funciona
- [ ] Modo Completo funciona (se habilitado)
- [ ] Cálculo de troco correto
- [ ] Reabrir comanda funciona (< 30 min)
- [ ] Mesa libera automaticamente

### Painel Admin
- [ ] CRUD de categorias funciona
- [ ] CRUD de menu items funciona
- [ ] Lista de usuários funciona
- [ ] Configurações carregam e salvam

### Multi-Tenant
- [ ] Dados de um tenant não aparecem para outro
- [ ] Isolamento funciona corretamente

---

## 🐛 Reportar Problemas

Se encontrar problemas durante os testes:

### 1. Verificar Logs

```bash
# Logs da aplicação
docker logs menudigital-app-dev

# Logs do PostgreSQL
docker logs menudigital-postgres-dev

# Logs do script
./scripts/start-dev.sh --logs
```

### 2. Verificar Saúde

```bash
# Health check
curl http://localhost:8080/api/health

# Readiness check
curl http://localhost:8080/api/ready

# Métricas Prometheus
curl http://localhost:8080/api/metrics
```

### 3. Verificar Database

```bash
# Conectar ao PostgreSQL
psql postgres://menudigital:menudigital@localhost:5432/menudigital

# Ver tabelas
\dt

# Ver dados de teste
SELECT * FROM tenants;
SELECT * FROM users;
SELECT * FROM tables;
```

---

## ✅ Resultado Esperado

Após executar todos os testes:

### ✅ Deve Funcionar (85%)
- Autenticação e autorização
- Cardápio público (SSR)
- Gestão de mesas e sessões
- Criação de comandas e pedidos
- KDS com real-time
- Caixa (2 modos)
- Admin (CRUD completo)

### ❌ Não Deve Funcionar (15% - Gaps)
- Split de comanda
- Merge de comandas
- Transferir mesa
- Transferir itens entre comandas
- Self-service (cliente fazer pedido)

---

## 📝 Próximas Ações

Após completar os testes:

1. **Documentar resultados** em arquivo TESTES_EXECUTADOS.md
2. **Implementar gaps** conforme NEXT_ACTIONS.md
3. **Re-testar** funcionalidades implementadas

---

**Criado em:** 13/01/2026  
**Status:** Pronto para execução  
**Tempo estimado:** 30-45 minutos de testes  
**Pré-requisito:** Build completar e aplicação rodando
