# Auditoria Técnica Classic 5.0 — Função 08: Altar of Transcendence

## 1. Identificação da Função

- **Função no Main Menu:** `Altar of Transcendence`
- **Categoria UI:** `Contents`
- **Widget Oficial (`game_menu_dialog.xml`):** `menu_item_compose`
- **Status Final:** **100% Auditado, Corrigido, Validado e Sincronizado (Classic 5.0)**

## 2. Evidência Oficial do Cliente & Engenharia Reversa (REA / Ghidra)

- **REA Evidence ID:** `ev_e62f8d763fdb70cdf1711e3f91454ec8f7d8ac5b0272d19e37ed8e0c6ec5cea9`
- **Binário Analisado:** `bin64/Game.dll` (`SHA-256: 26dc343465c976c0c0cb81e5fe274811f5cb1ba090fcf7e44f3c7768defbe8e2`)
- **Arquivos BXML Oficiais do Cliente 5.0:**
  - `items/client_item_compose.xml`
- **Endereços Virtuais (VAs) e Contratos Verificados no `Game.dll`:**
  - **C_ITEM_COMPOSE_CANCEL (0x022F):** Cancelamento seguro da barra de progresso do Altar of Transcendence
  - **S_ITEM_COMPOSE_EVENT / S_ITEM_COMPOSE_RESULT:** Início, aborto e lista de recompensas sorteadas

## 3. Protocolo de Rede (CM / SM)

| Pacote | Opcode | Tamanho Wire | Descrição |
| :--- | :--- | :--- | :--- |
| `CM_ITEM_COMPOSE` | `C 0x022E` | `Variável` | Inicia composição com receita, materiais e quantidade |
| `CM_ITEM_COMPOSE_CANCEL` | `C 0x022F` | `4 bytes` | Cancela composição em andamento |
| `SM_ITEM_COMPOSE_EVENT` | `S 0x0175` | `9 bytes` | Evento STARTED / ABORTED |
| `SM_ITEM_COMPOSE_RESULT` | `S 0x0176` | `Variável` | Lista de recompensas geradas |

## 4. Arquitetura no Emulador (Código, XML/XSD e SQL)

### Arquivos Principais (GameForge — Referência)
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/services/item/ItemComposeService.java`

### Dados Estáticos e Persistência (MySQL + SQLite HA)
- data/static_data/items/item_compose.xml e item_compose.xsd

## 5. Divergências Identificadas na Auditoria (incluindo EGM)

- **`hasRoom` limitado a receitas com <= 3 resultados:** O loop aninhado de 3 posições falhava ou subestimava espaço para receitas com 4+ resultados distintos.
- **Débito não atômico de Kinah/materiais e ausência de persistência imediata:** `decreaseKinah` não checava retorno booleano, falha no meio do loop de materiais não revertia Kinah nem materiais já debitados, e faltava `InventoryDAO.store(requester)` após entregar recompensas.

## 6. Correções Implementadas

- Generalizado `ItemComposeService.hasRoom` com limite superior conservador por bag para receitas com `results.size() > 3`.
- Substituído débito por `tryDecreaseKinah` + `Math.multiplyExact`, implementado rollback completo (Kinah + todos os materiais já consumidos) em caso de falha mid-loop e adicionado `InventoryDAO.store(requester)`.

## 7. Propagação nos 3 Game Servers

- **Fase 1 — GameForge (Referência):** 100% aplicado, compilado e validado na suíte GameForge.
- **Fase 2 — Remake:** 100% propagado e validado na suíte Remake.
- **Fase 3 — Battle Royale (Privado / Gitignored):** 100% propagado cirurgicamente em `ItemComposeService.java`.

## 8. Validação Automatizada

- Classic50ProtocolParityAndFlowTest (CM_ITEM_COMPOSE_CANCEL) e build completo nos 3 servidores.
