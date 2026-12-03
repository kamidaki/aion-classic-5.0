# Auditoria Técnica Classic 5.0 — Função 10: Ranking (Combat Power & Badges)

## 1. Identificação da Função

- **Função no Main Menu:** `Ranking (Combat Power & Badges)`
- **Categoria UI:** `Community`
- **Widget Oficial (`game_menu_dialog.xml`):** `menu_ranking02`
- **Status Final:** **100% Auditado, Corrigido, Validado e Sincronizado (Classic 5.0)**

## 2. Evidência Oficial do Cliente & Engenharia Reversa (REA / Ghidra)

- **REA Evidence ID:** `ev_e62f8d763fdb70cdf1711e3f91454ec8f7d8ac5b0272d19e37ed8e0c6ec5cea9`
- **Binário Analisado:** `bin64/Game.dll` (`SHA-256: 26dc343465c976c0c0cb81e5fe274811f5cb1ba090fcf7e44f3c7768defbe8e2`)
- **Arquivos BXML Oficiais do Cliente 5.0:**
  - `world/client_ranking_badge.xml`
  - `world/client_ranking_season.xml`
  - `world/client_ranking_reward.xml`
  - `europe/World/client_ranking_reward.xml`
  - `system/client_combat_power_rank_buff.xml`
- **Endereços Virtuais (VAs) e Contratos Verificados no `Game.dll`:**
  - **S_RANKING_BADGE (0x0138):** [D badgeId][C shown] (5 bytes)
  - **S_RANKING_BADGE_LIST (0x013A / SM_LEGION_HOUSING_NOTICE) @ 0x1808CAF90:** [D activeBadgeId][H count] + count * ([D badgeId][D param1(rankId)][D expireTime])
  - **C_COMBAT_POWER_RANK_COMMENT (0x01F4) / S_COMBAT_POWER_RANK_COMMENT_RESULT (0x01A1):** Comentário do Rank #1 persistido no banco

## 3. Protocolo de Rede (CM / SM)

| Pacote | Opcode | Tamanho Wire | Descrição |
| :--- | :--- | :--- | :--- |
| `SM_RANKING_BADGE` | `S 0x0138 (312)` | `5 bytes` | Badge ativo + flag de exibição do próprio jogador |
| `SM_RANKING_BADGE_OTHER` | `S 0x0139 (313)` | `5 bytes` | Broadcast de exibição de badge para jogadores próximos |
| `SM_LEGION_HOUSING_NOTICE` | `S 0x013A (314)` | `6 + 12*n bytes` | S_RANKING_BADGE_LIST: lista oficial de badges adquiridos |
| `CM_RANKING_BADGE_DISPLAY` | `C 0x00C8` | `9 bytes` | Alterna exibição do ranking badge e salva em `player_settings` |
| `CM_RANKING_BADGE_LIST` | `C 0x01BB` | `0 bytes` | Solicita S_RANKING_BADGE_LIST |
| `CM_COMBAT_POWER_RANK_BUFF` | `C 0x01F3` | `Variável` | Solicita buff de ranking |
| `CM_COMBAT_POWER_RANK_COMMENT` | `C 0x01F4` | `String` | Define comentário do Rank #1 (máx. 15 chars) |

## 4. Arquitetura no Emulador (Código, XML/XSD e SQL)

### Arquivos Principais (GameForge — Referência)
- `Código Fonte - Emulador/game-server-gameforge/data/static_data/ranking/ranking_badges.xml`
- `Código Fonte - Emulador/game-server-gameforge/data/static_data/ranking/ranking_badges.xsd`
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/dataholders/RankingBadgeData.java`
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/dao/RankingCommentDAO.java`
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/services/ranking/RankingService.java`
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/network/aion/serverpackets/SM_RANKING_BADGE.java`
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/network/aion/clientpackets/CM_RANKING_BADGE_DISPLAY.java`
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/network/aion/clientpackets/CM_COMBAT_POWER_RANK_BUFF.java`
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/dao/PlayerSettingsDAO.java`
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/services/player/PlayerEnterWorldService.java`

### Dados Estáticos e Persistência (MySQL + SQLite HA)
- data/static_data/ranking/ranking_badges.xml + .xsd (53/53 badges oficiais de `world/client_ranking_badge.xml`)
- Tabela `ranking_comments` em `aion_gs.sql`, `update_2026-12-03_main_menu_systems.sql` e `commons/resources/sqlite/schema_gs.sql`

## 5. Divergências Identificadas na Auditoria (incluindo EGM)

- **IDs de badges inventados no código Java:** `RankingService` fabricava `type * 100 + rank` em vez de usar os 53 IDs canônicos de `world/client_ranking_badge.xml`.
- **Comentários do Rank #1 perdidos no restart:** `rankComments` existia apenas em memória sem DAO/tabela SQL.
- **`SM_RANKING_BADGE` sempre enviava `badgeId = 0` e não enviava `S_RANKING_BADGE_LIST` no login.**
- **`PlayerSettingsDAO.saveSettings` não redefinia `PersistentState.UPDATED`** e `CM_RANKING_BADGE_DISPLAY` não persistia a alteração no banco.
- **Achado BLOCKER na revisão adversarial EGM:** Ordem dos parâmetros de `BadgeEntry` em `RankingService.buildBadgeListPacket` tinha `expireEpoch` e `rankId` trocados (`Game.dll 0x1808CAF90` espera `[D badgeId][D param1][D expireTime]`).

## 6. Correções Implementadas

- Criados `ranking_badges.xml/.xsd` (53/53 entradas oficiais), `RankingBadgeData.java` e registro em `static_data.xml/.xsd`, `StaticData.java` e `DataManager.java`.
- Criado `RankingCommentDAO.java` (MySQL + SQLite HA) e integrado preload/persistência em `RankingService`.
- Atualizado `SM_RANKING_BADGE` com `(int badgeId, boolean shown)`, corrigida ordem `BadgeEntry(id, rankId, expireEpoch)`, adicionado envio de `SM_RANKING_BADGE` + `SM_LEGION_HOUSING_NOTICE` em `PlayerEnterWorldService`, e persistência imediata em `CM_RANKING_BADGE_DISPLAY` + `PlayerSettingsDAO`.

## 7. Propagação nos 3 Game Servers

- **Fase 1 — GameForge (Referência):** 100% aplicado, validado via XSD + JUnit e sincronizado via SHA-256.
- **Fase 2 — Remake:** 100% propagado (incluindo XML/XSD/SQL) e validado na suíte Remake.
- **Fase 3 — Battle Royale (Privado / Gitignored):** Propagados `SM_RANKING_BADGE`, `CM_RANKING_BADGE_DISPLAY`, `CM_COMBAT_POWER_RANK_BUFF`, `PlayerSettingsDAO` e `RankingService.getActiveBadgeId` compatível com BR.

## 8. Validação Automatizada

- MainMenuClassic50AuditTest#staticDataXmlsPassXsdValidationAndLoadCanonicalClassic50Catalogs (53/53 badges + XSD) e #function09_10_11_rankingBadgeWireAndCombatTalentCategories.
