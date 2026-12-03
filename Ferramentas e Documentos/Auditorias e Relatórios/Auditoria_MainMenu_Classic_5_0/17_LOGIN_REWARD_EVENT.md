# Auditoria Técnica Classic 5.0 — Função 17: Login Reward Event (Attendance)

## 1. Identificação da Função

- **Função no Main Menu:** `Login Reward Event (Attendance)`
- **Categoria UI:** `Support`
- **Widget Oficial (`game_menu_dialog.xml`):** `menu_reward`
- **Status Final:** **100% Auditado, Corrigido, Validado e Sincronizado (Classic 5.0)**

## 2. Evidência Oficial do Cliente & Engenharia Reversa (REA / Ghidra)

- **REA Evidence ID:** `ev_e62f8d763fdb70cdf1711e3f91454ec8f7d8ac5b0272d19e37ed8e0c6ec5cea9`
- **Binário Analisado:** `bin64/Game.dll` (`SHA-256: 26dc343465c976c0c0cb81e5fe274811f5cb1ba090fcf7e44f3c7768defbe8e2`)
- **Arquivos BXML Oficiais do Cliente 5.0:**
  - `PC/client_login_event.xml`
  - `system/client_not_connected_period_reward_config.xml`
- **Endereços Virtuais (VAs) e Contratos Verificados no `Game.dll`:**
  - **S_LOGIN_EVENT_INFO (0x01AA / 426) @ 0x1808D0240, 0x180245602, 0x1802B01AE:** [C resetFlag][H count] + count * 34B (0x22): [+0x00 D eventId][+0x04 C attendType][+0x05 D claimedDays][+0x09 C canClaimToday][+0x0A D replenishAvailable][+0x0E D inarowClaimedCount][+0x12 Q startEpochSec][+0x1A Q endEpochSec]
  - **C_REQ_LOGIN_EVENT_REWARD (dec 0x013F -> wire 0x0235) @ 0x1802B03A0:** [D eventId] — antes registrado no opcode ERRADO 0x022D!
  - **C_REQ_LOGIN_EVENT_INAROW_REWARD (dec 0x0140 -> wire 0x0232) @ 0x18089A30E:** Resgate de baú consecutivo (`inarow_item_k`)
  - **C_REQ_LOGIN_EVENT_REPLENISH_REWARD (dec 0x0141 -> wire 0x0233) @ 0x1802B0278:** Reposição de dias perdidos via Kinah / Quna / item

## 3. Protocolo de Rede (CM / SM)

| Pacote | Opcode | Tamanho Wire | Descrição |
| :--- | :--- | :--- | :--- |
| `SM_LOGIN_EVENT_INFO` | `S 0x01AA (426)` | `3 + 34*n bytes` | Envia eventos ativos de presença no login e após cada resgate (substitui nome legado `SM_COSMETIC_TITLE_INIT`) |
| `CM_REQ_LOGIN_EVENT_REWARD` | `C 0x0235` | `4 bytes` | Resgata recompensa diária do dia atual |
| `CM_REQ_LOGIN_EVENT_INAROW_REWARD` | `C 0x0232` | `4..8 bytes` | Resgata recompensa de marco consecutivo |
| `CM_REQ_LOGIN_EVENT_REPLENISH_REWARD` | `C 0x0233` | `4 bytes` | Repõe dia perdido cobrando custo configurado no evento |

## 4. Arquitetura no Emulador (Código, XML/XSD e SQL)

### Arquivos Principais (GameForge — Referência)
- `Código Fonte - Emulador/game-server-gameforge/data/static_data/login_event/login_events.xml`
- `Código Fonte - Emulador/game-server-gameforge/data/static_data/login_event/login_events.xsd`
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/dataholders/LoginEventData.java`
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/dao/LoginEventDAO.java`
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/services/LoginEventService.java`
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/network/aion/serverpackets/SM_LOGIN_EVENT_INFO.java`
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/network/aion/serverpackets/SM_COSMETIC_TITLE_INIT.java`
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/network/aion/ServerPacketsOpcodes.java`
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/network/factories/AionPacketHandlerFactory.java`
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/network/aion/clientpackets/CM_REQ_LOGIN_EVENT_REWARD.java`
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/network/aion/clientpackets/CM_REQ_LOGIN_EVENT_INAROW_REWARD.java`
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/network/aion/clientpackets/CM_REQ_LOGIN_EVENT_REPLENISH_REWARD.java`
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/services/player/PlayerEnterWorldService.java`
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/services/player/PlayerLeaveWorldService.java`

### Dados Estáticos e Persistência (MySQL + SQLite HA)
- data/static_data/login_event/login_events.xml + .xsd (71/71 eventos oficiais não-teste de `PC/client_login_event.xml`, 0 itens sem resolução, evento `10057` ativo)
- Tabela `player_login_event` em `aion_gs.sql`, `update_2026-12-03_main_menu_systems.sql` e `commons/resources/sqlite/schema_gs.sql`

## 5. Divergências Identificadas na Auditoria (incluindo EGM)

- **Sistema completamente inexistente/stub:** Não havia XML, DataHolder, DAO, Service nem tabela SQL; o opcode `0x01AA` estava mal nomeado como `SM_COSMETIC_TITLE_INIT` e nunca enviava eventos.
- **Opcode CLIENTE ERRADO em `AionPacketHandlerFactory`:** `CM_REQ_LOGIN_EVENT_REWARD` estava registrado em `0x022D` em vez de **`0x0235`** (provado via disassembly de `Game.dll 0x1802B03A0`, decodificado `0x013F` -> wire `0x0235`), fazendo com que o clique de resgate diário jamais chegasse ao handler!
- **Achados MAJOR na revisão adversarial EGM:** (1) `LoginEventService` não limpava `progressByAccount` no logout (`PlayerLeaveWorldService`); (2) faltava reset automático de ciclo mensal quando `YearMonth(lastClaimDate) < YearMonth(today)`; (3) faltava estorno de Quna em `refundReplenishCost` e sincronização por objeto `progress` de conta.

## 6. Correções Implementadas

- Importados todos os 71 eventos oficiais não-teste de `PC/client_login_event.xml` (resolvendo 100% dos itens contra `item_templates.xml` `cName`, 0 pendências) em `login_events.xml/.xsd` + `LoginEventData.java`.
- Implementados `LoginEventDAO` (MySQL + SQLite HA), `LoginEventService` (resgate diário, marcos consecutivos `inarow`, reposição com cobrança/estorno completo de Kinah/Quna/item, reset automático mensal, trava de conta `synchronized (progress)` e limpeza no logout) e `SM_LOGIN_EVENT_INFO` (exatos `3 + 34*n` bytes).
- Corrigido `AionPacketHandlerFactory` (`0x022D` -> **`0x0235`**), atualizado `ServerPacketsOpcodes` (`426 -> SM_LOGIN_EVENT_INFO.class`), conectados os 3 CMs ao serviço e integrados hooks em `PlayerEnterWorldService` e `PlayerLeaveWorldService`.

## 7. Propagação nos 3 Game Servers

- **Fase 1 — GameForge (Referência):** 100% aplicado, validado via XSD + JUnit (`MainMenuClassic50AuditTest.function17_loginRewardEventOpcodesWireAndReplenishCalculation`) e sincronizado.
- **Fase 2 — Remake:** 100% propagado (incluindo XML/XSD/SQL) e validado na suíte Remake.
- **Fase 3 — Battle Royale (Privado / Gitignored):** Login Reward Event desativado por design no Battle Royale (`CM_BR_DISABLED_FEATURE`).

## 8. Validação Automatizada

- MainMenuClassic50AuditTest#staticDataXmlsPassXsdValidationAndLoadCanonicalClassic50Catalogs (71 eventos + XSD) e #function17_loginRewardEventOpcodesWireAndReplenishCalculation (opcode 0x0235, 37B wire exato, cálculo de replenish e virada de mês).
