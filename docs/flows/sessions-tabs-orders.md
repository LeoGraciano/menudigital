# Fluxos de Sessoes, Comandas e Pedidos

Este documento descreve os fluxos operacionais do sistema de comandas e pedidos.

---

## 1. Visao Geral da Hierarquia

```
MODO RESTAURANTE (session-based)
================================

    TableSession (Mesa 05)
           |
           +-- Tab "Joao" -----> Order #1 ---> Items
           |                         |
           +-- Tab "Maria" ----> Order #2 ---> Items
           |
           +-- Tab "Pedro" ----> Order #3 ---> Items


MODO BAR/PUB (standalone)
=========================

    Tab "Cliente 1" (CPF: xxx) ---> Orders ---> Items
         |
         +-- current_table_id: Mesa 03 (localizacao atual)
         +-- QR Code: Pulseira #1037

    Tab "Cliente 2" (CPF: yyy) ---> Orders ---> Items
         |
         +-- current_area_id: Balcao (localizacao atual)
         +-- QR Code: Pulseira #1038
```

---

## 2. Fluxo: Restaurante Tradicional

### 2.1 Abertura de Mesa

```
Cliente chega e senta na Mesa 05
         |
         v
+------------------+
| Garcom identifica|
| mesa ocupada     |
+------------------+
         |
         v
+------------------+
| POST /tables/    |
| :id/sessions     |
+------------------+
         |
         v
+------------------+
| TableSession     |
| criada           |
| status: active   |
+------------------+
         |
         v
+------------------+
| Pergunta: conta  |
| unica ou separada|
+------------------+
         |
    +----+----+
    |         |
    v         v
+-------+  +-------+
| Unica |  |Separada|
| 1 Tab |  | N Tabs |
+-------+  +-------+
```

### 2.2 Lancamento de Pedidos

```
Cliente decide o que pedir
         |
         v
+------------------+
| Garcom seleciona |
| Tab do cliente   |
+------------------+
         |
         v
+------------------+
| POST /tabs/:id/  |
| orders           |
+------------------+
         |
         v
+------------------+
| Order criado     |
| status: pending  |
+------------------+
         |
         v
+------------------+
| Sistema envia    |
| para KDS         |
| (Server Function)|
+------------------+
         |
    +----+----+
    |         |
    v         v
+-------+  +-------+
|Kitchen|  | Bar   |
| KDS   |  | KDS   |
+-------+  +-------+
```

### 2.3 Fluxo do KDS

```
+------------------+
| Order recebido   |
| no KDS           |
+------------------+
         |
         v
+------------------+
| Cozinheiro ve    |
| pedido na tela   |
+------------------+
         |
         v
+------------------+
| Inicia preparo   |
| PATCH /kds/      |
| orders/:id/start |
+------------------+
         |
         v
+------------------+
| status:          |
| preparing        |
+------------------+
         |
         v
+------------------+
| Pedido pronto    |
| PATCH /kds/      |
| orders/:id/ready |
+------------------+
         |
         v
+------------------+
| status: ready    |
| Notifica garcom/ |
| cumim            |
+------------------+
         |
         v
+------------------+
| Cumim leva       |
| para mesa        |
+------------------+
         |
         v
+------------------+
| Marca entregue   |
| status:          |
| delivered        |
+------------------+
```

### 2.4 Fechamento de Conta

```
Cliente pede a conta
         |
         v
+------------------+
| Garcom acessa    |
| Tab do cliente   |
+------------------+
         |
         v
+------------------+
| Verifica taxas:  |
| - Servico (10%)? |
| - Desconto?      |
+------------------+
         |
         v
+------------------+
| PATCH /tabs/:id/ |
| fees             |
+------------------+
         |
         v
+------------------+
| Cliente paga     |
+------------------+
         |
         v
+------------------+
| PATCH /tabs/:id/ |
| close            |
+------------------+
         |
         v
+------------------+
| Tab status: paid |
+------------------+
         |
         v
+------------------+
| Todas Tabs pagas?|
+------------------+
         |
    +----+----+
    |         |
   Nao       Sim
    |         |
    v         v
+-------+  +------------------+
| Aguarda|  | TableSession     |
| outras |  | status: closed   |
+-------+  +------------------+
                    |
                    v
           +------------------+
           | Mesa liberada    |
           | Table status:    |
           | available        |
           +------------------+
```

---

## 3. Fluxo: Bar/Pub com Pulseiras

### 3.1 Pre-Abertura (Ativacao de QR Codes)

```
Antes de abrir o bar (17h)
         |
         v
+------------------+
| Admin acessa     |
| gestao de QRs    |
+------------------+
         |
         v
+------------------+
| Seleciona range  |
| ex: 1034 a 1050  |
+------------------+
         |
         v
+------------------+
| POST /qr-codes/  |
| activate         |
| { range: {...} } |
+------------------+
         |
         v
+------------------+
| 17 pulseiras     |
| status: ready    |
+------------------+
```

### 3.2 Entrada do Cliente

```
Cliente chega na porta
         |
         v
+------------------+
| Recepcao entrega |
| pulseira #1037   |
+------------------+
         |
         v
+------------------+
| Escaneia QR      |
| GET /qr-codes/   |
| :hash/lookup     |
+------------------+
         |
         v
+------------------+
| QR status: ready |
| (pronta pra uso) |
+------------------+
         |
         v
+------------------+
| Pede CPF do      |
| cliente          |
+------------------+
         |
         v
+------------------+
| POST /qr-codes/  |
| :id/bind         |
| { customer_...}  |
+------------------+
         |
         v
+------------------+
| Sistema:         |
| 1. QR -> in_use  |
| 2. Cria Tab      |
|    standalone    |
| 3. Vincula QR<->Tab
+------------------+
         |
         v
+------------------+
| Cliente entra    |
| no bar           |
+------------------+
```

### 3.3 Cliente Pedindo (3 Formas)

```
=== FORMA A: Garcom faz pedido ===

Cliente mostra pulseira
         |
         v
+------------------+
| Garcom escaneia  |
| GET /qr-codes/   |
| :hash/lookup     |
+------------------+
         |
         v
+------------------+
| Sistema retorna  |
| Tab do cliente   |
+------------------+
         |
         v
+------------------+
| Garcom lanca     |
| POST /tabs/:id/  |
| orders           |
+------------------+


=== FORMA B: Cliente faz pedido (self-service) ===

Cliente abre celular
         |
         v
+------------------+
| Escaneia propria |
| pulseira         |
+------------------+
         |
         v
+------------------+
| Sistema verifica |
| allow_customer_  |
| orders = true    |
+------------------+
         |
    +----+----+
    |         |
  false      true
    |         |
    v         v
+-------+  +------------------+
| Mostra|  | Mostra cardapio  |
| apenas|  | com botao PEDIR  |
| menu  |  +------------------+
+-------+           |
                    v
           +------------------+
           | Cliente faz      |
           | pedido           |
           +------------------+
                    |
                    v
           +------------------+
           | POST /tabs/:id/  |
           | orders           |
           | (customer order) |
           +------------------+


=== FORMA C: Cliente sem bateria ===

Cliente: "Meu celular descarregou"
         |
         v
+------------------+
| Garcom escaneia  |
| pulseira pelo    |
| dispositivo do   |
| estabelecimento  |
+------------------+
         |
         v
(Igual a Forma A)
```

### 3.4 Cliente Muda de Lugar

```
Cliente no Balcao vai pra Mesa 08
         |
         v
+------------------+
| Garcom ve cliente|
| em novo local    |
+------------------+
         |
         v
+------------------+
| PATCH /tabs/:id/ |
| location         |
| { table_id: ... }|
+------------------+
         |
         v
+------------------+
| Tab atualizada   |
| current_table_id |
| = Mesa 08        |
+------------------+
         |
         v
+------------------+
| Registra em      |
| TAB_LOCATION_    |
| HISTORY          |
+------------------+
```

### 3.5 Saida do Cliente

```
Cliente vai ao caixa
         |
         v
+------------------+
| Caixa escaneia   |
| pulseira         |
+------------------+
         |
         v
+------------------+
| Mostra conta     |
| do cliente       |
+------------------+
         |
         v
+------------------+
| Verifica consumo |
| minimo atingido? |
+------------------+
         |
    +----+----+
    |         |
   Nao       Sim
    |         |
    v         v
+-------+  +------------------+
| Cobra |  | Fecha Tab normal |
| difer.|  +------------------+
+-------+           |
    |               v
    +-----> +------------------+
            | PATCH /tabs/:id/ |
            | close            |
            +------------------+
                    |
                    v
            +------------------+
            | Tab status: paid |
            +------------------+
                    |
                    v
            +------------------+
            | POST /qr-codes/  |
            | :id/unbind       |
            +------------------+
                    |
                    v
            +------------------+
            | QR status: ready |
            | (reutilizavel)   |
            +------------------+
```

### 3.6 Fechamento da Noite

```
Final da noite (5h)
         |
         v
+------------------+
| Admin acessa     |
| gestao de QRs    |
+------------------+
         |
         v
+------------------+
| POST /qr-codes/  |
| deactivate       |
| { all_ready: true}
+------------------+
         |
         v
+------------------+
| Todas pulseiras  |
| status: inactive |
+------------------+
         |
         v
+------------------+
| Gera relatorio   |
| da noite         |
+------------------+
```

---

## 4. Fluxo: Operacoes Especiais

### 4.1 Split de Comanda (Amigo Chega Depois)

```
Joao ja esta na mesa com Tab
         |
         v
+------------------+
| Maria chega e    |
| quer conta       |
| separada         |
+------------------+
         |
         v
+------------------+
| POST /tabs/      |
| :joao_id/split   |
| { customer_name: |
|   "Maria" }      |
+------------------+
         |
         v
+------------------+
| Sistema cria     |
| nova Tab para    |
| Maria na mesma   |
| session          |
+------------------+
         |
         v
+------------------+
| Quer dividir     |
| itens ja pedidos?|
+------------------+
         |
    +----+----+
    |         |
   Nao       Sim
    |         |
    v         v
+-------+  +------------------+
| Cada  |  | POST /tabs/      |
| um pede| | :joao_id/        |
| o seu |  | split-item       |
+-------+  | { order_item_id, |
           |   splits: [...] }|
           +------------------+
                    |
                    v
           +------------------+
           | Porcao R$35      |
           | -> R$17,50 cada  |
           +------------------+
```

### 4.2 Merge de Comandas (Pagar Conta de Outros)

```
Mesa com 5 comandas:
Joao(R$45), Maria(R$32), Ana(R$28),
Pedro(R$50), Carlos(R$40)
         |
         v
+------------------+
| Joao quer pagar  |
| dele + Maria +   |
| Ana              |
+------------------+
         |
         v
+------------------+
| POST /tabs/      |
| :joao_id/merge   |
| { source_tab_ids:|
|   [maria, ana] } |
+------------------+
         |
         v
+------------------+
| Sistema:         |
| 1. Move itens    |
|    Maria->Joao   |
| 2. Move itens    |
|    Ana->Joao     |
| 3. Maria status: |
|    merged        |
| 4. Ana status:   |
|    merged        |
| 5. Recalcula     |
|    total Joao    |
|    = R$105       |
+------------------+
         |
         v
+------------------+
| Registra em      |
| TAB_MERGE_       |
| HISTORY          |
+------------------+
         |
         v
+------------------+
| Resultado:       |
| - Joao: R$105    |
| - Pedro: R$50    |
| - Carlos: R$40   |
| (cada um paga    |
|  sua conta)      |
+------------------+
```

### 4.3 Transfer de Item (Pedido Errado)

```
Garcom lancou drink na Tab errada
         |
         v
+------------------+
| "Esse whisky era |
| do Joao, nao da  |
| Maria"           |
+------------------+
         |
         v
+------------------+
| POST /tabs/      |
| :maria_id/       |
| transfer-items   |
| { target_tab_id: |
|   joao_id,       |
|   items: [       |
|     { item_id,   |
|       quantity:1}|
|   ] }            |
+------------------+
         |
         v
+------------------+
| Sistema:         |
| 1. Move item     |
| 2. Recalcula     |
|    Tab Maria     |
| 3. Recalcula     |
|    Tab Joao      |
| 4. Registra em   |
|    TAB_ITEM_     |
|    TRANSFER      |
+------------------+
```

### 4.4 Troca de Mesa (Restaurante)

```
Cliente na Mesa 05 quer trocar
         |
         v
+------------------+
| Verifica Mesa 08 |
| disponivel       |
+------------------+
         |
         v
+------------------+
| POST /sessions/  |
| :id/transfer-table
| { new_table_id:  |
|   mesa_08_id }   |
+------------------+
         |
         v
+------------------+
| Sistema:         |
| 1. Atualiza      |
|    session.      |
|    table_id      |
| 2. Mesa 05 ->    |
|    available     |
| 3. Mesa 08 ->    |
|    occupied      |
| 4. Registra em   |
|    SESSION_TABLE_|
|    TRANSFER      |
| 5. Notifica KDS  |
+------------------+
```

### 4.5 Fechamento sem Pagamento (Cortesia/Prejuizo)

```
Cliente foi embora sem pagar
ou gerente quer dar cortesia
         |
         v
+------------------+
| Gerente acessa   |
| Tab              |
+------------------+
         |
         v
+------------------+
| POST /tabs/:id/  |
| close-unpaid     |
| { reason: "...", |
|   manager_pwd:   |
|   "***" }        |
+------------------+
         |
         v
+------------------+
| Sistema verifica |
| 1. User e gerente+
| 2. Senha correta |
+------------------+
         |
    +----+----+
    |         |
  Falha     Sucesso
    |         |
    v         v
+-------+  +------------------+
| 403   |  | Tab status:      |
| Forbid|  | closed_unpaid    |
+-------+  +------------------+
                    |
                    v
           +------------------+
           | Registra:        |
           | - closed_unpaid_ |
           |   by (user_id)   |
           | - closed_unpaid_ |
           |   reason         |
           +------------------+
```

---

## 5. Fluxo: Cliente Pode Transferir (Configuravel)

```
Tenant configurou allow_customer_transfer = true
         |
         v
+------------------+
| Cliente A quer   |
| passar item pro  |
| Cliente B        |
+------------------+
         |
         v
+------------------+
| Cliente A abre   |
| app no celular   |
+------------------+
         |
         v
+------------------+
| Seleciona item   |
| para transferir  |
+------------------+
         |
         v
+------------------+
| Como identificar |
| destino?         |
+------------------+
         |
    +----+----+
    |         |
  QR Code    CPF
    |         |
    v         v
+-------+  +------------------+
|Escaneia| | Digita CPF do   |
| QR do  |  | amigo           |
| amigo  |  +------------------+
+-------+           |
    |               |
    +-------+-------+
            |
            v
    +------------------+
    | Sistema busca    |
    | Tab do destino   |
    +------------------+
            |
            v
    +------------------+
    | POST /tabs/:id/  |
    | transfer-items   |
    | (como cliente)   |
    +------------------+
            |
            v
    +------------------+
    | Item transferido |
    +------------------+
```

---

## 6. Estados e Transicoes

### 6.1 Tab Status

```
                    +----------+
                    |   open   |<-----------------+
                    +----------+                  |
                         |                        |
          +--------------+---------------+        |
          |              |               |        |
          v              v               v        |
   +-----------+  +-----------+  +-----------+    |
   | awaiting_ |  |  merged   |  | cancelled |    |
   | payment   |  +-----------+  +-----------+    |
   +-----------+                                  |
          |                                       |
          +-----------------+                     |
          |                 |                     |
          v                 v                     |
   +-----------+     +-----------+                |
   |   paid    |     | closed_   |                |
   +-----------+     | unpaid    |                |
                     +-----------+                |
                                                  |
   (merged Tab pode ser "unmerged" voltando open)-+
```

### 6.2 Order Status

```
   +-----------+
   |  pending  |
   +-----------+
         |
         v
   +-----------+
   | confirmed |
   +-----------+
         |
         v
   +-----------+
   | preparing |
   +-----------+
         |
         v
   +-----------+
   |   ready   |
   +-----------+
         |
         v
   +-----------+
   | delivered |
   +-----------+

   (cancelled pode ocorrer de pending ate preparing)
```

### 6.3 QR Code Status

```
   +-----------+
   | inactive  |<---------+
   +-----------+          |
         |                |
         v (activate)     | (deactivate)
   +-----------+          |
   |   ready   |----------+
   +-----------+
         |
         v (bind)
   +-----------+
   |  in_use   |
   +-----------+
         |
         v (unbind after paid)
   +-----------+
   |   ready   | (reutilizavel)
   +-----------+

   Estados especiais (qualquer momento):
   - lost (perdido)
   - damaged (danificado)
   - retired (aposentado)
```

---

## 7. Diagrama de Sequencia: Pedido Completo

```
Cliente    Garcom    Sistema    KDS       Cozinha    Cumim
   |          |          |        |          |          |
   |--pede--->|          |        |          |          |
   |          |--POST--->|        |          |          |
   |          |  order   |        |          |          |
   |          |<--201----|        |          |          |
   |          |          |--poll->|          |          |
   |          |          | update |          |          |
   |          |          |        |--exibe-->|          |
   |          |          |        |          |          |
   |          |          |        |<-start---|          |
   |          |          |<--PATCH-----------|          |
   |          |          |  start |          |          |
   |          |          |        |          |          |
   |          |          |        |          |--prepara-|
   |          |          |        |          |          |
   |          |          |        |<-ready---|          |
   |          |          |<--PATCH-----------|          |
   |          |          |  ready |          |          |
   |          |          |--poll->|          |          |
   |          |          | update |          |          |
   |          |          |        |          |          |
   |          |          |        |--notifica--------->|
   |          |          |        |          |          |
   |          |          |        |          |<--busca--|
   |          |          |        |          |          |
   |<---------entrega----|--------|----------|----------|
   |          |          |        |          |          |
   |          |          |<--PATCH-------------------- |
   |          |          |delivered           |        |
```

---

## Veja Tambem

- [PRD - Product Requirements Document](../PRD.md)
- [API de QR Codes](../api/qr-codes.md)
- [API de Sessions](../api/sessions.md)
- [API de Tabs](../api/tabs.md)
- [API de Orders](../api/orders.md)
- [API de KDS](../api/kds.md)
