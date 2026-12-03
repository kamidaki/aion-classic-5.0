# Relatório Final — Auditoria Completa das 17 Funções do Main Menu (Aion Classic 5.0)

## 1. Resumo Executivo

Auditoria técnica ponta a ponta de todas as **17 funções do Main Menu** destacadas para o Aion Classic 5.0, conduzida sob a metodologia **Google Elephant Goldfish (EGM)** com evidência binária obrigatória via **REA / Ghidra** sobre o cliente oficial (`bin64/Game.dll`) e extração dos 34 arquivos BXML oficiais.

- **REA Evidence ID:** `ev_e62f8d763fdb70cdf1711e3f91454ec8f7d8ac5b0272d19e37ed8e0c6ec5cea9`
- **Game.dll SHA-256:** `26dc343465c976c0c0cb81e5fe274811f5cb1ba090fcf7e44f3c7768defbe8e2`
- **Servidores Validados:** GameForge (referência, `251` testes JUnit 5, 0 falhas), Remake (`247` testes JUnit 5, 0 falhas) e Battle Royale (propagação cirúrgica preservando overrides BR).
- **Persistência Dual:** MySQL (`aion_gs.sql` + `update_2026-12-03_main_menu_systems.sql`) e SQLite HA (`commons/resources/sqlite/schema_gs.sql`, 118 statements validados no `commons` test suite).
- **Catálogos XML/XSD Canônicos Validados via W3C SchemaFactory:** `ranking/ranking_badges.xml` (53/53 badges), `legion/legion_buffs.xml` (3x20x5 + `init_quna=400`), `legion/legion_donation.xml` (6 marcos oficiais), `login_event/login_events.xml` (71/71 eventos não-teste, 0 itens não resolvidos) e `static_data.xsd` mestre.

## 2. Matriz Consolidada das 17 Funções Auditadas

| # | Função | Categoria | Widget | Principais Correções | Inventário Individual |
| :--- | :--- | :--- | :--- | :--- | :--- |
| 01 | **Rank / Competition** | Character | `cha_rank (atalho P)` | Atualizado `AbyssRankEnum.java` com os 18 limiares exatos de `require_point` de `world/client_abyss_rank.xml` (`0` at... | `Auditoria_MainMenu_Classic_5_0/01_RANK_COMPETITION.md` |
| 02 | **Reassign** | Character | `item_skill_enchant` | Corrigido `ItemSkillService.onUnequip` para checar se outro equipamento equipado ainda concede o mesmo `buffSkill` an... | `Auditoria_MainMenu_Classic_5_0/02_REASSIGN.md` |
| 03 | **Moreth (Chronicle of Time)** | Contents | `menu_moros` | Blindado `MorosService.record` contra mapa `null`/vazio, quantidades `<= 0` e overflow aritmético usando `Math.addExa... | `Auditoria_MainMenu_Classic_5_0/03_MORETH.md` |
| 04 | **Book of Legends** | Contents | `menu_storybook` | Corrigido `SM_STORYBOOK_FINISHED_LIST` para serializar `finishedStorybookIds` no layout exato de `Game.dll 0x1808CB1B... | `Auditoria_MainMenu_Classic_5_0/04_BOOK_OF_LEGENDS.md` |
| 05 | **Instance Queue Info** | Contents | `menu_indun` | Corrigido `SM_INSTANCE_INFO` para calcular `(cooldown.getReuseTime() - now) / 1000L` em `long`, fazer clamp `[0, Inte... | `Auditoria_MainMenu_Classic_5_0/05_INSTANCE_QUEUE_INFO.md` |
| 06 | **Siel's Anvil** | Contents | `menu_highcraft` | Corrigido `SielAnvilService.refundDebits` para reembolsar pilhas parcialmente debitadas por `itemId` + `count` via `I... | `Auditoria_MainMenu_Classic_5_0/06_SIELS_ANVIL.md` |
| 07 | **Manastone / Godstone Removal** | Contents | `menu_option_clear` | Corrigido `Item.setGodStone(null)` para checar `if (godStone == null && this.godStone != null)`. | `Auditoria_MainMenu_Classic_5_0/07_MANASTONE_GODSTONE_REMOVAL.md` |
| 08 | **Altar of Transcendence** | Contents | `menu_item_compose` | Generalizado `ItemComposeService.hasRoom` com limite superior conservador por bag para receitas com `results.size() >... | `Auditoria_MainMenu_Classic_5_0/08_ALTAR_OF_TRANSCENDENCE.md` |
| 09 | **Abyss Ranking** | Community | `menu_ranking01` | Adicionada guarda `if (player == null) return;` e validação de `Race` em `CM_ABYSS_RANKING_LEGIONS.runImpl()`. | `Auditoria_MainMenu_Classic_5_0/09_ABYSS_RANKING.md` |
| 10 | **Ranking (Combat Power & Badges)** | Community | `menu_ranking02` | Criados `ranking_badges.xml/.xsd` (53/53 entradas oficiais), `RankingBadgeData.java` e registro em `static_data.xml/.... | `Auditoria_MainMenu_Classic_5_0/10_RANKING.md` |
| 11 | **Combat Talent (Combat Power)** | Community | `menu_ranking03` | Adicionado `RandomBonusEffect.getStats()` retornando lista imutável dos bônus. | `Auditoria_MainMenu_Classic_5_0/11_COMBAT_TALENT.md` |
| 12 | **Legion (Buff Tree, Donation, Craft, Mission & Gestão)** | Community | `menu_region (atalho G)` | Criados `legion_buffs.xml/.xsd` (3x20x5 completo), `LegionBuffData.java`, `LegionBuffDAO.java` (com fallback `REPLACE... | `Auditoria_MainMenu_Classic_5_0/12_LEGION.md` |
| 13 | **Find Legion** | Community | `menu_region_search (atalho SHIFT+G)` | Armazenada `Race` em `LegionMember` (populada a partir de `PlayerCommonData`). | `Auditoria_MainMenu_Classic_5_0/13_FIND_LEGION.md` |
| 14 | **Alliance** | Community | `menu_force (atalho L)` | Exigido `alliance.isSomeCaptain(player)` em `START`, `CANCEL` e `AUTOCANCEL` no `CheckAllianceReadyEvent`. | `Auditoria_MainMenu_Classic_5_0/14_ALLIANCE.md` |
| 15 | **League (Alliance Union)** | Community | `menu_force_union (atalho SHIFT+L)` | Corrigidos todos os 3 bugs de wire no `SM_ALLIANCE_INFO` conforme disassembly de `Game.dll 0x1808B7F50..0x1808B81C0`:... | `Auditoria_MainMenu_Classic_5_0/15_LEAGUE.md` |
| 16 | **Macro** | Support | `menu_macro (atalho U)` | Definidos `Macros.MAX_SLOTS = 12` e `Macros.MAX_XML_LENGTH = 512` com validação estrita em `Macros.add`, `CM_MACRO_CR... | `Auditoria_MainMenu_Classic_5_0/16_MACRO.md` |
| 17 | **Login Reward Event (Attendance)** | Support | `menu_reward` | Importados todos os 71 eventos oficiais não-teste de `PC/client_login_event.xml` (resolvendo 100% dos itens contra `i... | `Auditoria_MainMenu_Classic_5_0/17_LOGIN_REWARD_EVENT.md` |

## 3. Principais Defeitos Críticos Eliminados (Evidência Binária + EGM)

1. **Login Reward Event (`#17`):** Opcode `CM_REQ_LOGIN_EVENT_REWARD` corrigido de `0x022D` para **`0x0235`** (`Game.dll 0x1802B03A0`), serviço completo com 71 eventos oficiais, `SM_LOGIN_EVENT_INFO` de `3 + 34*n` bytes (`0x01AA`), reset mensal automático, estorno completo (Kinah/Quna/item) e limpeza de cache no logout.
2. **League (`#15`):** Eliminados os 3 bugs de wire em `SM_ALLIANCE_INFO` (`leagueId` em `+0x47`, bloco de loot de 40B sem `0x00` extra, remoção de `worldId` extra por Alliance), bloqueio de convite cross-faction e correção de troca de liderança (`LeagueChangeLeaderEvent`).
3. **Legion (`#12`):** `CM_LEGION_OPEN_BUFF` corrigido de 8B para **16B** (`Game.dll 0x18089B3B0`), `LegionBuffService` reescrito com catálogo 3x20x5, exclusividade de passo 20 entre árvores, cobrança real de Legion Essence e `2200` Mint Coins por árvore, `StatOwner` real, persistência MySQL/SQLite HA (incluindo ativação de árvore sem nós abertos) e 6 marcos oficiais de doação.
4. **Book of Legends (`#04`):** `SM_STORYBOOK_FINISHED_LIST` (`0x014C`) serializando livros concluídos (9B/entrada), `SM_STORYBOOK_UPDATE` (`0x014E`) enviando flag `finished=1` em `+8` (`Game.dll 0x1808CB520`) e correção de cálculo de espaço por bag em recompensas múltiplas.
5. **Ranking (`#10`) & Combat Talent (`#11`):** 53 badges canônicos (`ranking_badges.xml`), ordem corrigida `BadgeEntry(id, rankId, expireEpoch)` (bloqueador detectado na revisão EGM), persistência SQL de comentários do Rank #1 e cobertura das 10 categorias oficiais de `client_combat_power_rule.xml`.
6. **Find Legion (`#13`):** Bloqueada vulnerabilidade de candidatura/entrada direta cross-faction via `LegionApplicantService.resolveLegionRace`.
7. **Rank (`#01`), Instance Queue (`#05`), Manastone/Godstone (`#07`), Altar (`#08`), Alliance (`#14`), Macro (`#16`):** Limiares/cotas oficiais 5.0, aritmética 64-bit sem overflow, proteção OOM/buffer em CMs, rollback atômico de economia, atualização visual `SM_UPDATE_PLAYER_APPEARANCE` e limites oficiais de 12 slots / 512 chars em macros.

## 4. Sincronização `Emulador - Produto Final` (SHA-256)

- **GameServer-GameForge:** `libs/commons-LostAcademyGroup.jar`, `libs/game-server-LostAcademyGroup.jar`, `config/main/ranking.properties`, `static_data.xml/.xsd`, `ranking_badges.xml/.xsd`, `legion_buffs.xml/.xsd`, `legion_donation.xml/.xsd`, `login_events.xml/.xsd` e scripts SQL.
- **GameServer-Remake:** `libs/commons-LostAcademyGroup.jar`, `libs/game-server-remake-LostAcademyGroup.jar`, `config/main/ranking.properties`, todos os 10 XML/XSD estáticos e scripts SQL.
- **GameServer-BattleRoyale (privado/gitignored):** `libs/commons-LostAcademyGroup.jar`, `libs/game-server-battleroyale-LostAcademyGroup.jar`, `config/main/ranking.properties` e scripts SQL (sem incluir módulos desativados pelo modo BR).

## 5. Validação de Inicialização Ao Vivo (`Emulador - Produto Final`)

1. **Detecção no 1º Boot Ao Vivo (`GameServer-GameForge`):** Ao inicializar o `JAXBContext` global de `StaticData.class`, foi detectada colisão de nome XML padrão `"reward"` entre `SielHammerTable$Reward` e `LegionDonationData$Reward` (`IllegalAnnotationsException`), enquanto o `XmlMerger` + validação XSD do `static_data.xml` completo já aprovava em `5.943 ms`.
2. **Correção e Regressão Automatizada:** Adicionadas anotações `@XmlType(name = "...")` exclusivas em `LegionDonationData$Reward` (`LegionDonationReward`), `LegionBuffData$*`, `LoginEventData$*` e `RankingBadgeData$RankingBadgeTemplate`, além de assert `JAXBContext.newInstance(StaticData.class)` em `MainMenuClassic50AuditTest` (propagado para `game-server-remake` e verificado no `StaticData` do `game-server-battleroyale`).
3. **2º Boot Ao Vivo (`ChatServer -> LoginServer -> GameServer-GameForge`):**
   - **Tempo de inicialização:** `33 segundos` (`Connected to login server`, `Connected to chat server`).
   - **Catálogos carregados ao vivo:** `12.532` skill templates, `153` skill booster rules, `500` motion times, `698` option clear entries, `9` legion donation groups, `3` legion buff trees, `53` ranking badges, `71` login reward events (`1 active`), `1.640` Aion Look goods, `12` Battle Pass seasons e `118` statements SQLite HA (`mode=ONLINE integrity=ok`).
   - **Resultado dos Logs:** `server_errors.log` = **0 linhas** | `server_warnings.log` = **0 linhas** | `server_console.log` = **0 ocorrências de `ERROR` ou `WARN`**.
