# Auditoria Técnica Classic 5.0 — Função 15: League (Alliance Union)

## 1. Identificação da Função

- **Função no Main Menu:** `League (Alliance Union)`
- **Categoria UI:** `Community`
- **Widget Oficial (`game_menu_dialog.xml`):** `menu_force_union (atalho SHIFT+L)`
- **Status Final:** **100% Auditado, Corrigido, Validado e Sincronizado (Classic 5.0)**

## 2. Evidência Oficial do Cliente & Engenharia Reversa (REA / Ghidra)

- **REA Evidence ID:** `ev_e62f8d763fdb70cdf1711e3f91454ec8f7d8ac5b0272d19e37ed8e0c6ec5cea9`
- **Binário Analisado:** `bin64/Game.dll` (`SHA-256: 26dc343465c976c0c0cb81e5fe274811f5cb1ba090fcf7e44f3c7768defbe8e2`)
- **Arquivos BXML Oficiais do Cliente 5.0:**
  - `UI/force_union_dialog.xml`
- **Endereços Virtuais (VAs) e Contratos Verificados no `Game.dll`:**
  - **S_ALLIANCE_INFO (0x00F5) @ 0x1808B7F50..0x1808B81C0:** Offset +0x47 (`r15d`) DEVE ser `leagueId` (>0 ativa parser de League); bloco League = `[H count][40B lootRules (sem 0x00 extra)][count * (D pos, D allianceObjId, D members, S captainName — SEM worldId!)]`

## 3. Protocolo de Rede (CM / SM)

| Pacote | Opcode | Tamanho Wire | Descrição |
| :--- | :--- | :--- | :--- |
| `SM_ALLIANCE_INFO` | `S 0x00F5` | `113B + bloco League (205B para 2 alliances)` | Estado completo da League sincronizado no cliente |
| `CM_GROUP_DISTRIBUTION / CM_ALLIANCE_COMMAND` | `C 0x0116 / 0x0117` | `Variável` | Convite, troca de líder, movimentação e expulsão na League |

## 4. Arquitetura no Emulador (Código, XML/XSD e SQL)

### Arquivos Principais (GameForge — Referência)
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/network/aion/serverpackets/SM_ALLIANCE_INFO.java`
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/model/team/league/LeagueService.java`
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/model/team/league/events/LeagueMoveEvent.java`
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/model/team/league/events/LeagueChangeLeaderEvent.java`

### Dados Estáticos e Persistência (MySQL + SQLite HA)
- N/A (estado volátil de equipe em memória)

## 5. Divergências Identificadas na Auditoria (incluindo EGM)

- **3 BUGS CRÍTICOS DE WIRE NO `SM_ALLIANCE_INFO` QUE QUEBRAVAM A JANELA DA LEAGUE NO CLIENTE:** (1) gravava `subType` (`0`) em `+0x47` em vez de `leagueId`, fazendo o cliente ignorar o bloco da League; (2) gravava 1 byte extra `0x00` após `0x02` nas regras de loot da League (41B em vez de 40B); (3) gravava `writeD(captainWorldId)` extra ao final de cada entrada de Alliance, dessincronizando todo o stream a partir da 2ª Alliance.
- **Bug de convite cross-faction e mensagens trocadas em `LeagueService.canInvite`:** Não checava `inviter.getRace() != invited.getRace()`, não checava `inviterAlliance.isLeader(inviter)` e invertia `STR_UNION_ALREADY_MY_UNION` / `STR_UNION_ALREADY_OTHER_UNION`.
- **Bug de liderança e NPE em `LeagueChangeLeaderEvent` e `LeagueMoveEvent`:** Comparação quebrada `team.equals(leagueMember.getObject())` e argumentos invertidos em `STR_UNION_CHANGE_LEADER`.

## 6. Correções Implementadas

- Corrigidos todos os 3 bugs de wire no `SM_ALLIANCE_INFO` conforme disassembly de `Game.dll 0x1808B7F50..0x1808B81C0`: `writeD(leagueId)` em `+0x47`, bloco de loot da League com exatos 40B e entradas de Alliance sem `worldId` (tamanho exato 205B validado em teste).
- Corrigido `LeagueService.canInvite` (null/leader/same-race/ordem correta de mensagens) e `moveAlliance` (null-safe).
- Corrigidos `LeagueMoveEvent` e `LeagueChangeLeaderEvent` (troca correta de posições `0 <-> pos`, destinatários corretos e `STR_UNION_CHANGE_LEADER(oldLeader, newLeader)`).

## 7. Propagação nos 3 Game Servers

- **Fase 1 — GameForge (Referência):** 100% aplicado, testado (`GroupAllianceLeagueWireTest` + `MainMenuClassic50AuditTest`) e sincronizado.
- **Fase 2 — Remake:** 100% propagado e validado na suíte Remake.
- **Fase 3 — Battle Royale (Privado / Gitignored):** 100% propagado (`SM_ALLIANCE_INFO`, `LeagueService`, `LeagueMoveEvent`, `LeagueChangeLeaderEvent`) preservando `LootGroupRules` do BR.

## 8. Validação Automatizada

- GroupAllianceLeagueWireTest (6/6, valida exatos 205 bytes e `leagueId` em +71) e MainMenuClassic50AuditTest#function14_15_allianceReadyCaptainAndLeagueInviteAndLeadership.
