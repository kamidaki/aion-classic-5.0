# Relatório Técnico Final — Auditoria Completa, Correção e Publicação (Aion Classic 5.0 GameForge & Remake)

**Status:** Concluído e validado com **0 `ERROR` e 0 `WARN`** no boot frio real de ambos os GameServers.  
**Escopo:** `Código Fonte - Emulador/game-server-gameforge`, `Código Fonte - Emulador/game-server-remake`, suas respectivas distribuições em `Emulador - Produto Final/GameServer-{GameForge,Remake}` e evoluções no `Aion Emulator Generator - Lost Academy Group`.  
**Isolamento:** `0` alterações em `game-server-battleroyale` e `GameServer-BattleRoyale`; preservação integral das configurações e testes exclusivos do `game-server-remake`.

---

## 1. Resumo Executivo e Comparação Antes vs. Depois (Aion Emulator Generator v3.1.0)

### 1.1. Comparação Client Oficial vs. Client Modificado (`compare-clients`)
- **100% idênticos entre os dois clients:** Missões (`6.124`), lojas (`2.221` goodslists / `166` trade-in / `13` purchase), `WorldId.xml` (`151` mapas), `client_instance_cooltime.xml` (`94`), `client_instance_init.xml` (`94`) e diálogos.
- **Diferenças intencionais no client modificado:** `+2` NPCs custom (`299901`, `299902`), `+10` itens custom, `-11` itens removidos (`188040540..188059650`), flags `artist`/`bard` + `393` skills custom/bard, e pacote `l10n/BRA/`.

### 1.2. Matriz Comparativa — Antes vs. Depois (`audit-deep`)

| Domínio / Métrica | Baseline (Antes) | GameForge (Depois) | Remake (Depois) | Resultado |
|---|---:|---:|---:|---|
| NPCs do client ausentes no servidor (`missing_in_server`) | 1.762 | **0** | **0** | 100% cobertura (`40.723/40.723`) |
| Spawns com `npc_id` sem template (`missing_template_for_spawned`) | 4 | **0** | **0** | Zerado |
| Divergências de `title_id` (`title_id_mismatch`) | 91 | **0** | **0** | Zerado |
| Divergências de `arange` / `hpgauge` | 3.448 | **47** | **47** | -98,6% |
| Divergências de velocidade (`speed_mismatch`) | 651 | **127** | **127** | -80,5% |
| Arquivos de spawn (`total_spawn_files`) | 180 | **156** | **156** | -24 arquivos duplicados/obsoletos |
| Pares duplicados `< 2m` (`duplicate_pairs`) | 1.222 | **476** | **476** | -61,0% (preservados `walker_id`/fases) |
| Rotas divergentes em `npc_walker.xml` (`divergent_route_steps`) | 3.008 | **0** | **0** | 100% sincronizado (`64.087` pontos) |
| Spawns com conflito `walker_id` + `random_walk` | 130 | **0** | **0** | Zerado |
| Lojas (`npc_trade_list`) ausentes / divergentes | 4 / 2 | **0 / 0** | **0 / 0** | `1.015/1.015` (100%) |
| NPCs de diálogo sem `is_dialog="true"` | 154 | **0** | **0** | Zerado |
| Teleporters / Portals quebrados | 106 / 7 | **0 / 0** | **0 / 0** | Zerado |
| Quests com propriedades divergentes | 45 | **8** | **8** | -82,2% |
| Quests com dependências quebradas | 743 | **221** | **221** | -70,3% |
| Handlers de quest incompletos/stubs | 21 | **7** | **7** | 0 stubs `TODO` restantes |
| Quests Classic 5.0 jogáveis sem handler | 51 | **0** | **0** | 100% implementadas |
| Cooltimes Classic 5.0 (`instance_cooltimes.xml`) | 111 (38 quebrados + 32 legados 4.8) | **94 (0 divergências)** | **94 (0 divergências)** | 100% EU GameForge 5.0 |
| Handlers de instância registrados (`@InstanceID`) | 51 | **83** | **83** | +32 handlers, 0 duplicatas |
| `SM_ALLIANCE_MEMBER_INFO` (`JOIN` / `ENTER_OFFLINE`) | +43..100+ bytes extras | **84B / 86B exatos** | **84B / 86B exatos** | Byte-a-byte com PCAP 5.0 |
| `SM_ALLIANCE_INFO` bloco de Liga (7º grau `Divinity`) | Ausente (-5 bytes) | **Completo (+Divinity + `0x00`)** | **Completo (+Divinity + `0x00`)** | Compatível Classic 5.0 |

---

## 2. Evoluções no Aion Emulator Generator (v3.1.0)

1. **Correção do decodificador `.pak` (`native/csrc/eg_native.c`)**: corrigido `EG_PAK_XOR_TABLE[958]` (`0x0a` -> `0xa0`, com teste de regressão em `native/src/lib.rs`), restaurando decodificação de `WorldId.xml` (151/151), `client_instance_cooltime.xml` (94/94) e `client_instance_init.xml` (94/94).
2. **Motor de auditoria profunda (`static-data-engine/src/deep_audit.rs`) e CLI (`application/src/cli.rs`)**: adicionados `--cli compare-clients` e `--cli audit-deep` cobrindo os 14 datasets de client e todos os domínios do emulador.
3. **Scanner de Quest Handlers (`static-data-engine/src/quest_reconstructor.rs`)**: suporte a `super(questId, ...)` com múltiplos argumentos e reconhecimento de `extends CampaignQuestHandler` (eliminando 40 falsos negativos).
4. **Validação:** `cargo test --workspace` 100% aprovado, `cargo build --release` com **0 warnings**, executável atualizado em `Produto Compilado/Aion Emulator Generator - Lost Academy Group.exe`.

---

## 3. Detalhamento das Correções Aplicadas (GameForge e Remake)

### 3.1. NPCs, IAs, Spawns, Rotas, Lojas e Diálogos
- **`data/static_data/npcs/npc_templates.xml`**: adição dos 1.762 NPCs faltantes do Classic 5.0, calibração de 431 mobs/bosses Lv1 placeholder, correção de 20 IAs inválidas de housing, 32 IAs de combate e 22 tribos hostis, além de 91 `title_id`, 620 `speeds`, 95 `arange`, 3.416 `hpgauge` e 154 `talk_info is_dialog="true"`.
- **`data/static_data/spawns/**` & `data/static_data/npc_walker/npc_walker.xml`**: remoção de 17 arquivos duplicados de instâncias, 3 Gather vazios, 6 mapas mortos 4.8 e a duplicata `spawns/Instances/800090000_Balic_Treasury_of_Torment.xml`; deduplicação de 733 pontos `< 2.0m` preservando 100% dos `walker_id`; sincronização de 3.312 rotas (`64.087` pontos) com `waypoint.csv`; atribuição de `walker_id` a 130 NPCs estacionários; correção de 233 pontos enterrados em 41 arquivos via raycast 3D nas malhas `.geo` do servidor (preservando cavernas, interiores, pontes e mobs aéreos).
- **`data/static_data/npc_trade_list.xml`**: adição de 5 lojas (`205310`, `205311`, `205324`, `205325`, `802087`), 2 `trade_in_list_template` (`800502`, `800503`), correção de 2 lojas divergentes (`203735`, `204202`) e remoção de 2 trade-ins excedentes (`800178`, `800182`).
- **Teleporters e Portais**: remoção de 78 `teleport_location` de mapas inexistentes, 209 `<telelocation>` + 56 templates vazios em `npc_teleporter.xml`, 107 `portal_loc` inválidos e 10 `<portal_path>` + 20 nós vazios em `portal_template2.xml`.

### 3.2. Missões (6.124 Quests Classic 5.0)
- **`data/static_data/quest_data/quest_data.xml`**: sincronização de 35 `minlevel_permitted`, 10 `maxlevel_permitted`, 3 `max_repeat_count`, 4 recompensas de AP, 30 `reward_item`, 4 `selectable_reward_item` e 6 `collect_items` contra `data/europe/Quest/Quest.pak::quest.xml`.
- **`data/static_data/quest_script_data/*.xml` (99/99 válidos em XSD)**: correção de 23 NPCs quebrados 4.8 em `aturam_sky_fortress.xml` e `rentus_base.xml`, poda de 512 NPCs removidos em `work_order.xml` e correlatos, adição de 4 eventos em `event.xml` e criação de `returning_daeva.xml` (32 missões).
- **`data/handlers/quest/`**: implementação de 8 handlers Java Returning Daeva (`33004..33039`), 6 handlers Memories (`19100..19102`, `29100..29102`), `_9615UnlimitedBattleHiddenQuest.java` e correção integral dos 7 stubs `TODO` de Steel Rake (`_3217.._4220`).

### 3.3. Instâncias Classic 5.0
- **`instance_cooltimes.xml`**: reconstruído com as 94 entradas oficiais EU GameForge 5.0 (removendo 32 legados 4.8 e corrigindo 38 IDs deslocados/ausentes, preservando níveis jogáveis de dungeons clássicas).
- **`instance_exit.xml`**: removidos 37 exits legados 4.8, corrigidos os exits inválidos de `300540000` (apontava para `600090000`) e `300800000` (apontava para `600100000`) e adicionadas 57 saídas ausentes.
- **`world_maps.xml`, `auto_group.xml` e `AutoGroupType.java`**: sincronizados 23 `cName` com `WorldId.xml`, adicionada flag `instance="true"` em 8 instâncias e eliminada a colisão de `TIARKH_LAB` (`id=33` -> `id=50` para `300440000`).
- **Null-safety**: protegidos `SM_INSTANCE_INFO.java` e `InstanceCooltimeData.java`.
- **32 Novos Handlers `@InstanceID`** (`data/handlers/instance/classic50/` e `pvparenas/`): base `AbstractClassic50Instance` sem vazamento de `Future<?>` + 32 handlers concretos (`301000000` Tiamat's Sanctuary, `300670000` Dokkaebi Realm, `300650000` Dranium Battlefield, `300660000` Burning Blood Fortress, `300580000` Phaistos' Disc, `300590000` Tartarus, `300500000` Tempus, `300480000` Draupnir Grotto, `300490000` Liberated Beshmundir Temple, `300540000` Misty Hollow, `300560000` The Red Throne: Telos, `300620000` Dayshade Hall, `300690000` Sunayaka's Treasure Chamber, `300710000` Vindachinerk's Infinity Cube, `300720000` Secret of the Cube Trial, `300900000` Beast Rival War, `330010000` Jakunerk Game, `330020000` Punishing Aster, `330030000` Bloody Aster, `330040000` Arena of Fate, `300030000` Nochsana, `300150000`/`300151000` Udas, `300161000` Lower Udas Quest, `310050000` Aetherogenetics Lab, `310090000` Indratu, `310100000` Azoturan, `320050000` Sky Temple Interior, `320110000` Alquimia, `320120000` Shadow Court, `300470000` Classic Arena of Glory, `300530000` Cooperation Training Grounds). Total: **83 handlers `@InstanceID` sem duplicatas**.

### 3.4. Grupo, Aliança e Liga (Validado contra PCAP Oficial 5.0)
- **`SM_ALLIANCE_MEMBER_INFO.java`**: corrigido `JOIN` e `ENTER_OFFLINE` para encerrar imediatamente após `writeS(pcd.getName())` (eliminando +43..100+ bytes de corrupção comprovados contra a captura oficial `06_Sistemas_Novos_5.0_2026-10-19_22-54-40`), além de null-safety em `writeEffects`.
- **`SM_ALLIANCE_INFO.java`**: adicionado `writeD(lootLeagueRules.getDivinityItemAbove())` + `writeC(0x00)` no bloco de Liga e null-guard em `league.getMember(...)`.
- **`PlayerLifeStats.java`**: adicionado `sendGroupPacketUpdate()` em `synchronizeWithMaxStats()`, `updateCurrentStats()`, `onIncreaseFp()` e `onReduceFp()`.
- **Autorização, Reconexão e Estabilidade**: endurecidos `PlayerTeamCommandService`, `CM_PLAYER_STATUS_INFO`, `CM_DISTRIBUTION_SETTINGS`, `TeamCommand`, `LootGroupRules`, `GeneralTeam.updateLeader`, `PlayerAlliance`, `PlayerGroupLeavedEvent`, `PlayerAllianceLeavedEvent`, `PlayerConnectedEvent` (Grupo e Aliança), `PlayerDisconnectedEvent`, `PlayerAllianceUpdateEvent`, `ChangeMemberGroupEvent`, `LeagueLeftEvent`, `PlayerGroupService`, `PlayerAllianceService` e `LeagueService`.
- **Suíte JUnit 5 adicionada em ambos os GameServers**: `test/com/aionemu/gameserver/network/aion/serverpackets/GroupAllianceLeagueWireTest.java` (6 testes de wire e invariantes de estado validados byte-a-byte contra o PCAP oficial).

---

## 4. Evidências de Build, Testes, Boot Real e Publicação

1. **Validação Estática XSD:** 100% dos arquivos XML modificados aprovados (`fail=0`).
2. **Maven + JDK 25 (`commons`, `game-server-gameforge`, `game-server-remake`):**
   - `commons`: **17/17 testes PASS** (`0 failures, 0 errors`).
   - `game-server-gameforge`: **205 testes executados — 0 failures, 0 errors** (4 skipped de fixtures externas pré-existentes).
   - `game-server-remake`: **201 testes executados — 0 failures, 0 errors** (4 skipped de fixtures externas pré-existentes).
3. **Boot Frio Real (`Emulador - Produto Final`, `cache/` e `log/` limpos):**
   - `GameServer-GameForge` (porta `7777` / API `17777`): iniciado em **33s**, `server_errors.log = 0 B`, `server_warnings.log = 0 B`, **`0 ERROR / 0 WARN`** (40.781 NPCs, 9.465 quests, 6.245 quest handlers, 94 cooltimes, 161 exits, 83 instance handlers, 414 AI handlers, 95.694 spawns).
   - `GameServer-Remake` (porta `7778` / API `17778`): iniciado em **46s**, `server_errors.log = 0 B`, `server_warnings.log = 0 B`, **`0 ERROR / 0 WARN`**.
4. **Publicação Local Verificada por SHA-256 (`match=True`):**
   - `Emulador - Produto Final/GameServer-GameForge/libs/{commons-LostAcademyGroup.jar, game-server-LostAcademyGroup.jar}` + `data/{handlers,static_data}`.
   - `Emulador - Produto Final/GameServer-Remake/libs/{commons-LostAcademyGroup.jar, game-server-remake-LostAcademyGroup.jar}` + `data/{handlers,static_data}`.
5. **Limitação de Escopo de Teste:** não foram executados testes interativos in-game com client gráfico ao vivo nesta sessão; a fidelidade de protocolo foi validada via testes unitários byte-a-byte contra os PCAPs oficiais 5.0 e boot real completo dos servidores.

---

## 5. Limitações Externas Transparentes (Dados Oficiais do Client)

1. **Quests desabilitadas/QA da NCSoft (`1.011`):** `926` missões bloqueadas oficialmente com `minlevel_permitted="99"`, `80` missões internas de QA em coreano (`Q9521..Q9685`) e `5` stubs inativos. Todas as `51` missões Classic 5.0 jogáveis pendentes foram implementadas.
2. **Goodslists vazias no client oficial (`27` de `2.221`):** listas sem itens no próprio `client_npc_goodslist.xml` da GameForge.
3. **Instâncias sem pacote de spawns (`9` mapas):** mapas de teste (`300010000`, `300020000`, `900120000..900140000`) e instâncias sem dados de spawn publicados (`300260000`, `300270000`, `300310000`, `300640000`, `300680000`, `300730000`).
4. **Spawns em cavernas/interiores vs. `land_map.h32`:** a checagem estática do terreno de superfície naturalmente sinaliza cavernas subterrâneas e interiores; todas as altitudes reais foram corrigidas sobre a colisão 3D `.geo` do servidor.
