# Auditoria Técnica Classic 5.0 — Função 12: Legion (Buff Tree, Donation, Craft, Mission & Gestão)

## 1. Identificação da Função

- **Função no Main Menu:** `Legion (Buff Tree, Donation, Craft, Mission & Gestão)`
- **Categoria UI:** `Community`
- **Widget Oficial (`game_menu_dialog.xml`):** `menu_region (atalho G)`
- **Status Final:** **100% Auditado, Corrigido, Validado e Sincronizado (Classic 5.0)**

## 2. Evidência Oficial do Cliente & Engenharia Reversa (REA / Ghidra)

- **REA Evidence ID:** `ev_e62f8d763fdb70cdf1711e3f91454ec8f7d8ac5b0272d19e37ed8e0c6ec5cea9`
- **Binário Analisado:** `bin64/Game.dll` (`SHA-256: 26dc343465c976c0c0cb81e5fe274811f5cb1ba090fcf7e44f3c7768defbe8e2`)
- **Arquivos BXML Oficiais do Cliente 5.0:**
  - `PC/client_guild_buff.xml`
  - `guild/client_guild_buff_config.xml`
  - `guild/client_guild_setting.xml`
  - `PC/client_guild_donation.xml`
  - `PC/client_guild_donation_reward.xml`
  - `PC/client_guild_donation_setting.xml`
  - `PC/client_guild_craft.xml`
  - `PC/client_guild_growth.xml`
  - `europe/PC/client_achievement_guild.xml`
- **Endereços Virtuais (VAs) e Contratos Verificados no `Game.dll`:**
  - **C_GUILD_OPEN_BUFF (wire 0x019F, dec 0x010D) @ 0x18078E546 -> 0x18089B3B0:** 16 bytes exatos: [D treeId][D stepId][D choiceId][D enchantLevel] (antes lia apenas 8B!)
  - **C_GUILD_BUY_BUFF (0x019C) / C_GUILD_ACTIVE_TREE (0x019D):** Compra de buffs com Mint Coins (`buy_price = 2200` por árvore) e ativação de árvore (`active_price = 1` Legion Essence)
  - **S_GUILD_BUFF_TREE (0x015E..0x0162):** Sincronização da árvore aberta, buff desbloqueado, buffs ativos do membro (31B/entrada) e árvore ativa

## 3. Protocolo de Rede (CM / SM)

| Pacote | Opcode | Tamanho Wire | Descrição |
| :--- | :--- | :--- | :--- |
| `CM_LEGION_OPEN_BUFF` | `C 0x019F` | `16 bytes` | [D treeId][D stepId][D choiceId][D enchantLevel] |
| `CM_LEGION_BUY_BUFF` | `C 0x019C` | `2 + 16*n bytes` | Compra buffs abertos na árvore ativa gastando 2200 Mint Coins por árvore |
| `CM_LEGION_ACTIVE_TREE` | `C 0x019D` | `4 bytes` | Ativa árvore PvE/PvP Def/PvP Atk consumindo 1 Legion Essence |
| `SM_LEGION_TERRITORY_INFO` | `S 0x015E (350)` | `6 + 16*n bytes` | Árvore ativa + nós abertos da Legion |
| `SM_LEGION_TREE_OPENED` | `S 0x015F (351)` | `17 bytes` | Confirmação de abertura de árvore |
| `SM_LEGION_BUFF_OPENED` | `S 0x0160 (352)` | `17 bytes` | Confirmação de abertura/encantamento de nó |
| `SM_USER_LEGION_BUFF_INFO` | `S 0x0161 (353)` | `2 + 31*n bytes` | Buffs ativos do jogador com expiração e metadados de atributo |
| `SM_LEGION_TREE_ACTIVE_INFO` | `S 0x0162 (354)` | `8 bytes` | Notificação de troca de árvore ativa |
| `CM_LEGION` | `C 0x00F1` | `Variável` | Gestão de Legion + doação de craft (case 0x14 protegido contra OOM) |

## 4. Arquitetura no Emulador (Código, XML/XSD e SQL)

### Arquivos Principais (GameForge — Referência)
- `Código Fonte - Emulador/game-server-gameforge/data/static_data/legion/legion_buffs.xml`
- `Código Fonte - Emulador/game-server-gameforge/data/static_data/legion/legion_buffs.xsd`
- `Código Fonte - Emulador/game-server-gameforge/data/static_data/legion/legion_donation.xml`
- `Código Fonte - Emulador/game-server-gameforge/data/static_data/legion/legion_donation.xsd`
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/dataholders/LegionBuffData.java`
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/dataholders/LegionDonationData.java`
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/dao/LegionBuffDAO.java`
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/services/LegionBuffService.java`
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/services/LegionDonationService.java`
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/services/LegionService.java`
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/services/LegionCraftService.java`
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/services/LegionMissionService.java`
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/network/aion/clientpackets/CM_LEGION_OPEN_BUFF.java`
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/network/aion/clientpackets/CM_LEGION.java`

### Dados Estáticos e Persistência (MySQL + SQLite HA)
- data/static_data/legion/legion_buffs.xml + .xsd (3 árvores x 20 passos x 5 enchants + `init_quna=400`)
- data/static_data/legion/legion_donation.xml + .xsd (6 marcos canônicos: 3 individuais `item_id=186000184` + 3 de guilda em Essence Pieces)
- Tabelas `legion_buff_trees` e `player_legion_buffs` em `aion_gs.sql`, `update_2026-12-03_main_menu_systems.sql` e `commons/resources/sqlite/schema_gs.sql`

## 5. Divergências Identificadas na Auditoria (incluindo EGM)

- **`CM_LEGION_OPEN_BUFF` truncado em 8 bytes:** Lia apenas `treeId` e `buffId`, descartando `choiceId` e `enchantLevel` enviados pelo cliente (`Game.dll 0x18089B3B0` envia 16 bytes).
- **`LegionBuffService` era stub em memória sem XML, sem DAO e sem aplicar atributos reais:** Não consumia Legion Essence nem Mint Coins, perdia tudo no restart e não aplicava modificadores `StatOwner` no personagem.
- **Recompensa de marcos de doação (`client_guild_donation_reward.xml`) não existia:** Faltavam as 6 recompensas individuais/guilda e o método `trySpendCoins`.
- **Vetor de OOM em `CM_LEGION` case 0x14 e falta de rollback em `LegionCraftService.donate`:** Contagem forjada alocava lista arbitrária; armazém cheio perdia item produzido em vez de enviar por `SystemMailService`.
- **`LegionService.appointRank` sem validação de faixa/BG** e **`LegionMissionService` ignorando `campaignActivity`**.
- **Achado MAJOR na revisão adversarial EGM:** `LegionBuffDAO.updateActiveTree` fazia apenas `UPDATE`, falhando em persistir a árvore ativa se a Legion ainda não tivesse passos abertos naquela árvore.

## 6. Correções Implementadas

- Criados `legion_buffs.xml/.xsd` (3x20x5 completo), `LegionBuffData.java`, `LegionBuffDAO.java` (com fallback `REPLACE INTO` no `updateActiveTree` para persistir árvore ativa vazia) e reescrito `LegionBuffService` com desbloqueio sequencial, exclusividade do passo 20 entre árvores (`STR_GUILD_BUFF_TAKING_02_DESC`), cobrança real de Legion Essence (`openBuff` e `setActiveTree`) e de `buy_price=2200` Mint Coins **uma vez por árvore** (`STR_GUILD_BUFF_BUY_DESC`), aplicação de `StatOwner` real, agendador de expiração e limpeza em logout/leave/kick/disband.
- Atualizado `CM_LEGION_OPEN_BUFF` para ler os 16 bytes completos `[D tree][D step][D choice][D enchant]`.
- Atualizados `legion_donation.xml/.xsd`, `LegionDonationData` e `LegionDonationService` com os 6 marcos canônicos (`item_id=186000184` e Essence Pieces) e `trySpendCoins`.
- Blindados `CM_LEGION` (alocação limitada em `case 0x14`), `LegionService` (`appointRank` bloqueia faixa inválida e promoção direta para `BRIGADE_GENERAL`, guardas de null e hooks de `LegionBuffService`), `LegionCraftService` (rollback atômico + fallback de correio ao BG) e `LegionMissionService`.

## 7. Propagação nos 3 Game Servers

- **Fase 1 — GameForge (Referência):** 100% aplicado, validado via XSD + JUnit (`Classic50ProtocolParityAndFlowTest` + `MainMenuClassic50AuditTest`) e sincronizado.
- **Fase 2 — Remake:** 100% propagado (incluindo XML/XSD/SQL) e validado na suíte Remake.
- **Fase 3 — Battle Royale (Privado / Gitignored):** Sistema de Legion desativado por design no Battle Royale.

## 8. Validação Automatizada

- MainMenuClassic50AuditTest#staticDataXmlsPassXsdValidationAndLoadCanonicalClassic50Catalogs, #function12_13_legionBuffCanonicalRulesBoundedPacketsAndSameRaceApplicant e Classic50ProtocolParityAndFlowTest (verifica 16B, custos exatos 8/18/1 Essence, ordem sequencial e OOM guard).
