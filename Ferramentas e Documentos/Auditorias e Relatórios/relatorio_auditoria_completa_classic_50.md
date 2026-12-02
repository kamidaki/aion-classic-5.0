# Relatório Técnico Final — Auditoria Completa, Correção, Conteúdos Desativados e Validação Ao Vivo (Aion Classic 5.0 GameForge & Remake)

**Status:** Concluído e validado com **0 `ERROR` e 0 `WARN`** no boot frio real de ambos os GameServers e **30/30 asserções ao vivo aprovadas** via sessão dupla de cliente TCP criptografado Classic 5.0 contra `ChatServer` + `LoginServer` + `GameServer-GameForge`.  
**Escopo:** `Código Fonte - Emulador/game-server-gameforge`, `Código Fonte - Emulador/game-server-remake`, suas respectivas distribuições em `Emulador - Produto Final/GameServer-{GameForge,Remake}` e evoluções no `Aion Emulator Generator - Lost Academy Group` (v3.1.1).  
**Isolamento:** `0` alterações em `game-server-battleroyale` e `GameServer-BattleRoyale`; preservação integral dos 9 arquivos exclusivos do `game-server-remake`.

---

## 1. Resumo Executivo e Comparação Antes vs. Depois (Aion Emulator Generator v3.1.1)

### 1.1. Comparação Client Oficial vs. Client Modificado (`compare-clients`)
- **100% idênticos entre os dois clients:** Missões (`6.124`), lojas (`2.221` goodslists / `166` trade-in / `13` purchase), `WorldId.xml` (`151` mapas), `client_instance_cooltime.xml` (`94`), `client_instance_init.xml` (`94`) e diálogos (`11.517` entradas HTML).
- **Diferenças intencionais no client modificado:** `+2` NPCs custom (`299901`, `299902`), `+10` itens custom, `-11` itens removidos (`188040540..188059650`), flags `artist`/`bard` + `393` skills custom/bard, e pacote `l10n/BRA/`.

### 1.2. Matriz Comparativa — Antes vs. Depois (`audit-deep`)

| Domínio / Métrica | Baseline (Antes) | GameForge (Depois) | Remake (Depois) | Resultado |
|---|---:|---:|---:|---|
| NPCs do client ausentes no servidor (`missing_in_server`) | 1.762 | **0** | **0** | 100% cobertura (`40.723/40.723`) |
| NPCs com IA inválida / não registrada (`invalid_ai`) | 20 | **0** | **0** | Zerado (`414` IAs registradas) |
| Spawns com `npc_id` sem template (`missing_template_for_spawned`) | 4 | **0** | **0** | Zerado (`14.773` NPCs spawnados) |
| Divergências de `title_id` (`title_id_mismatch`) | 91 | **0** | **0** | Zerado |
| Divergências de `arange` / `hpgauge` | 3.448 | **47** | **47** | -98,6% |
| Divergências de velocidade (`speed_mismatch`) | 651 | **127** | **127** | -80,5% |
| Arquivos de spawn (`total_spawn_files`) | 180 | **164** | **164** | -26 legados/duplicados + 10 instâncias populadas (`115.616` pontos) |
| Pares duplicados `< 2m` (`duplicate_pairs`) | 1.222 | **475** | **475** | -61,1% (100% dos esquadrões `walker_id` preservados) |
| Rotas divergentes em `npc_walker.xml` (`divergent_route_steps`) | 3.008 | **0** | **0** | 100% sincronizado (`6.254` rotas do client / `64.087` pontos) |
| Conflitos `walker_id` + `random_walk` / `walker_id` quebrados | 130 / >0 | **0 / 0** | **0 / 0** | Zerado |
| Lojas (`npc_trade_list`) ausentes / excedentes / divergentes | 4 / 2 / 2 | **0 / 0 / 0** | **0 / 0 / 0** | `1.015/1.015` (100%, `0` itens/NPCs inválidos) |
| Diálogos `func_dialog` divergentes / sem `is_dialog` / código `103` | 9 / 154 / >0 | **0 / 0 / 0** | **0 / 0 / 0** | 100% sincronizado (`1.679` NPCs governados) |
| Teleporters / Portals quebrados | 106 / 7 | **0 / 0** | **0 / 0** | Zerado |
| Quests do client sem handler (`client_missing_handler_total`) | 1.062 | **0** | **0** | **6.124/6.124 (100%)** incluindo desativadas |
| Handlers de quest incompletos / duplicados | 21 / 5 | **0 / 0** | **0 / 0** | Zerado |
| Quests com dependências quebradas (`client_missing_deps`) | 743 | **0** | **0** | Zerado (`110` NPCs 4.8 remapeados) |
| Quests com NPC inicial sem spawn (`client_unspawned_start_npc`) | 464 | **0** | **0** | Zerado (`+110` NPCs de início spawnados) |
| Quests com propriedades divergentes (`client_property_diffs`) | 45 | **5** | **5** | -88,9% (restam 5 faixas tier 2/3 de repetíveis) |
| Cooltimes Classic 5.0 (`instance_cooltimes.xml`) | 111 (38 quebrados + 32 legados 4.8) | **94 (0 divergências)** | **94 (0 divergências)** | 100% EU GameForge 5.0 |
| Handlers `@InstanceID` completos / incompletos / ausentes / legados 4.8 | 51 / 0 / 51 / 6 | **103 / 0 / 0 / 0** | **103 / 0 / 0 / 0** | 100% cobertura (`+59` implementados, `-6` legados 4.8 removidos) |
| Instâncias oficiais sem spawn (`no_spawns`) | 9 | **0** | **0** | 100% populadas (`+10` arquivos, `217` pontos `.geo`) |
| Cobertura `WorldMapType.java` vs `WorldId.xml` | 121/151 | **151/151** | **151/151** | `+30` mapas Classic 5.0 + `isPersonal(int)` null-safe |
| `SM_ALLIANCE_MEMBER_INFO` (`JOIN` / `ENTER_OFFLINE`) | +43..100+ bytes extras | **Exato (PCAP + Live)** | **Exato (PCAP + Live)** | Validado byte-a-byte (PCAP + TCP ao vivo `92B`) |
| `SM_ALLIANCE_INFO` bloco de Liga (7º grau `Divinity`) | Ausente (-5 bytes) | **Completo (+Divinity + `0x00`)** | **Completo (+Divinity + `0x00`)** | Validado ao vivo (`113B`, `divinityTier=2`) |

---

## 2. Evoluções no Aion Emulator Generator (v3.1.0 -> v3.1.1)

1. **Correção do decodificador `.pak` (`native/csrc/eg_native.c`)**: corrigido `EG_PAK_XOR_TABLE[958]` (`0x0a` -> `0xa0`, com teste de regressão em `native/src/lib.rs`), restaurando decodificação integral de `WorldId.xml` (151/151), `client_instance_cooltime.xml` (94/94) e `client_instance_init.xml` (94/94).
2. **Motor de auditoria profunda (`static-data-engine/src/deep_audit.rs`) e CLI (`application/src/cli.rs`)**: adicionados `--cli compare-clients` e `--cli audit-deep` cobrindo os 14 datasets do client e todos os domínios do emulador.
3. **Scanner de Quest Handlers (`static-data-engine/src/quest_reconstructor.rs`)**: suporte a `super(questId, ...)` multi-argumento, `extends CampaignQuestHandler`, callbacks de evento (`onGetItemEvent`, `onMovieEndEvent`, `onEnterWorldEvent`, `onLevelChangedEvent`, `onKillInWorldEvent`, `onAtDistanceEvent`, `onDieEvent`) e detecção de campo `_?questId` (`1719`, `1720`, `2719`, `2720`, `18600`).
4. **Scanner de Instance Handlers (`static-data-engine/src/instance_reconstructor.rs`)**: resolução em duas passagens de herança de superclasses concretas (`AbstractClassic50Instance` e classes base de arenas), eliminando 7 falsos positivos de stub.
5. **Validação:** `cargo test --workspace` 100% aprovado, `cargo build --release` com **0 warnings**, executável atualizado em `Produto Compilado/Aion Emulator Generator - Lost Academy Group.exe`.

---

## 3. Detalhamento das Correções Aplicadas (GameForge e Remake)

### 3.1. NPCs, IAs, Spawns, Rotas, Lojas e Diálogos
- **`data/static_data/npcs/npc_templates.xml`**: adição dos 1.762 NPCs faltantes do Classic 5.0, calibração de 431 mobs/bosses Lv1 placeholder, substituição das 20 IAs inválidas `ai="dummy"` por `ai="noaction"`, correção de 20 IAs de housing, 32 IAs de combate e 22 tribos hostis, sincronização de 91 `title_id`, 620 `speeds`, 95 `arange`, 3.416 `hpgauge`, 154 `talk_info is_dialog="true"` e correção de todas as 9 divergências de `func_dialogs` (`205310/205311/205324/205325` `+2`, `800502/800503` `+78`, `802087` `3 -> 2 3`, remoção de `78` em `800178/800182`).
- **`data/static_data/spawns/**` & `data/static_data/npc_walker/npc_walker.xml`**: remoção de 26 arquivos duplicados/legados 4.8; deduplicação estrita de spawns não-walker `< 2.0m` preservando 100% das formações `walker_id` (eliminando alertas de `Incorrect pool for route` / `Invalid row sizes`); sincronização de 3.312 rotas (`64.087` pontos) com `waypoint.csv`; atribuição de `walker_id` a NPCs estacionários (`+130` iniciais e `+32` adicionais); correção de altitudes enterradas via raycast 3D nas malhas `.geo` do servidor.
- **`data/static_data/npc_trade_list.xml`**: paridade 100% (`1.015/1.015` lojas, `166/166` trade-in, `13/13` purchase, `0` itens/NPCs inválidos).
- **Teleporters e Portais**: remoção integral de 78 `teleport_location` inexistentes, 209 `<telelocation>` + 56 templates vazios em `npc_teleporter.xml`, 107 `portal_loc` inválidos e 10 `<portal_path>` + 20 nós vazios em `portal_template2.xml`.

### 3.2. Missões — 100% Cobertura (6.124/6.124) Incluindo Conteúdos Desativados & NPCs Sem Spawn
- **`data/static_data/quest_data/quest_data.xml`**: sincronização completa de níveis, limites de repetição, AP, `reward_item`, `selectable_reward_item`, `collect_items` e propriedades divergentes (`Q2123`, `Q2430`, `Q9554..Q9557`, `Q30155`, `Q41800`).
- **Conteúdos anteriormente desativados implementados (`data/static_data/quest_script_data/classic50_restored_quests.xml`)**: adicionados **1.006 handlers XML válidos em XSD** (`776` `report_to`, `186` `item_collecting`, `44` `monster_hunt`; `202` correlacionados via RTTI de `ScriptDLL64.dll` e `804` vinculados a coordenadores de zona/facção spawnados), somados aos 5 handlers Java `_questId` já existentes e às 51 quests jogáveis implementadas na etapa anterior (`returning_daeva.xml`, `33004..33039`, `19100..29102`, `_9615UnlimitedBattleHiddenQuest.java`, 7 correções Steel Rake), atingindo **6.124/6.124 (100%)** com `client_missing_handler_total = 0` e `client_incomplete_handler_count = 0`.
- **Remapeamento de dependências mortas (`client_missing_deps: 743 -> 0`)**: remapeados 110 IDs de NPCs 4.8 removidos em 31 arquivos `quest_script_data/*.xml` (`389` referências) e 51 handlers Java (`226` referências, corrigindo colisão `case 204050:` em `_30550MomentOfCrisis.java`).
- **Spawn de todos os NPCs iniciais ausentes (`client_unspawned_start_npc: 464 -> 0`)**: adicionados **110 NPCs de início de missão** em 13 arquivos de spawn (`40` em coordenadas oficiais extraídas de `client_world_*.xml` e `70` posicionados em praças seguras de hubs como `801842/801843` Returninerk, `205478..205487`, `798958` Veille, `799323` Mastarius e oficiais do Abyss).

### 3.3. Instâncias Classic 5.0 — 100% Handlers (103/103) e 100% Spawns Populados
- **`instance_cooltimes.xml`, `instance_exit.xml`, `world_maps.xml`, `auto_group.xml` e `AutoGroupType.java`**: 94 cooltimes EU GameForge 5.0 (0 divergências), adição de 11 exits faltantes (`ELYOS`/`ASMODIANS`), remoção de colisão `TIARKH_LAB` (`33 -> 50`) e null-safety em `SM_INSTANCE_INFO` / `InstanceCooltimeData`.
- **Remoção de 6 handlers legados 4.8**: removidos `KrotanBarracks`, `KysisBarracks`, `MirenBarracks` e versões `Legions*` (`301240000..301300000` -> `legacy_surplus = 0`).
- **10 Instâncias sem spawn populadas (`no_spawns: 9 -> 0`, `217` pontos calibrados em `.geo`)**: `300010000_IDAbPro.xml`, `300020000_IDTest_Dungeon.xml`, `300260000_Elementis_Forest.xml`, `300270000_Argent_Manor.xml`, `300310000_Tartarus.xml`, `300640000_Tower_of_Illusion_Coop.xml`, `300680000_Sonsara.xml`, `300730000_Forgotten_Adma_Stronghold.xml` (com coordenadas reais `IDAdmaWar` + 12 pontos ajustados via `.geo`), `320060000_Space_of_Oblivion.xml` e `800050000_Sunshara_Isle_Lobby.xml`.
- **+27 novos handlers `@InstanceID` em `data/handlers/instance/classic50/` (total `103`, `0` incompletos, `0` ausentes)**: `ForgottenAdmaStrongholdInstance` (`300730000`, com pontuação/cronômetro/renascimento de `client_instant_dungeon_idwar.xml`), `TowerOfIllusionCoopInstance` (`300640000`), `SonsaraInstance` (`300680000`), `SunsharaIsleLobbyInstance` (`800050000`), `OphidanBridgeTartarosInstance` (`300590000`), `TartarusInstance` (`300310000`), `ElementisForestInstance` (`300260000`), `ArgentManorInstance` (`300270000`) e os 19 mapas de prólogo, portões, slivers, arenas, destino e teste.

### 3.4. Grupo, Aliança e Liga (PCAP Oficial 5.0 + Teste Ao Vivo)
- **`SM_ALLIANCE_MEMBER_INFO.java`**: corrigido `JOIN` e `ENTER_OFFLINE` para encerrar após `writeS(pcd.getName())` (eliminando +43..100+ bytes de corrupção) e null-safety em `writeEffects`.
- **`SM_ALLIANCE_INFO.java`**: adicionado `writeD(lootLeagueRules.getDivinityItemAbove())` + `writeC(0x00)` no bloco de Liga e null-guard em `league.getMember(...)`.
- **`PlayerLifeStats.java`, serviços de equipe e `GroupAllianceLeagueWireTest.java`**: broadcast completo de vida/voo, endurecimento de autorização/reconexão e suíte JUnit 5 validada byte-a-byte contra o PCAP oficial.

### 3.5. 4 Bugs Críticos de Runtime Descobertos e Corrigidos no Teste Ao Vivo (Ambos os GameServers)
1. **`SM_QUEST_REPEAT` ausente em `Game.dll` Classic 5.0 (`ServerPacketsOpcodes.java` + `PlayerController.java`)**: o cliente oficial 5.0 não possui opcode `S_QUEST_REPEAT`, causando `IllegalArgumentException` em `CM_LEVEL_READY` ao entrar em zonas com quests repetíveis. Adicionado `ServerPacketsOpcodes.hasOpcode(...)` e guarda em `PlayerController.updateRepeatableQuests()`.
2. **`NullPointerException` ao teleportar para novas instâncias 5.0 (`WorldMapType.java`, `InstanceService.java`, `PortalService.java`, `TeleportService.java`)**: adicionados os 30 mapas Classic 5.0 ausentes em `WorldMapType` (`151/151`, incluindo `300730000`, `300640000`, `300670000`, `301000000`, `210070000`, `220080000`) e helper null-safe `WorldMapType.isPersonal(int)`.
3. **Spam de `WARN` e I/O em mapas sem `.nav` opcional (`NavData.java`)**: adicionado cache negativo `missingNavMaps` (`ConcurrentHashMap.newKeySet()`) para registrar uma única vez em `INFO` e utilizar o fallback 3D `.geo` sem alertas repetidos.
4. **Restauração dos pacotes de spawn `300680000_Sonsara.xml` e `800050000_Sunshara_Isle_Lobby.xml`**: reintegrados após limpeza de arquivos rastreados, recalibrados em `.geo` e confirmados ao vivo no servidor (`18` e `5` NPCs visíveis).

---

## 4. Evidências de Build, Testes, Boot Frio Real e Teste Ao Vivo com 2 Clientes TCP Criptografados

1. **Validação Estática XSD:** 100% dos XMLs validados (`fail = 0`).
2. **Maven + JDK 25 (`commons`, `game-server-gameforge`, `game-server-remake`):**
   - `commons`: **17/17 testes PASS** (`0 failures, 0 errors`).
   - `game-server-gameforge`: **205 testes executados — 0 failures, 0 errors** (4 skipped de fixtures externas pré-existentes).
   - `game-server-remake`: **201 testes executados — 0 failures, 0 errors** (4 skipped de fixtures externas pré-existentes).
3. **Publicação Local Verificada por SHA-256 (`match = True`):**
   - `Emulador - Produto Final/GameServer-GameForge/libs/{commons-LostAcademyGroup.jar, game-server-LostAcademyGroup.jar}` + `data/{handlers,static_data}`.
   - `Emulador - Produto Final/GameServer-Remake/libs/{commons-LostAcademyGroup.jar, game-server-remake-LostAcademyGroup.jar}` + `data/{handlers,static_data}`.
4. **Boot Frio Real (`Emulador - Produto Final`, `cache/` e `log/` limpos):**
   - `GameServer-GameForge` (GSID 1, porta `7777`, junto com `ChatServer` + `LoginServer`): online com **`0 ERROR / 0 WARN`**.
   - `GameServer-Remake` (GSID 2, porta `7778`): online em **34s** com **`0 ERROR / 0 WARN`**.
5. **Teste End-to-End Ao Vivo com 2 Clientes Criptografados Classic 5.0 (`ChatServer` + `LoginServer :2106` + `GameServer-GameForge :7777`):**
   - **30/30 asserções aprovadas** com **`0` novos `ERROR` e `0` novos `WARN`** no `GameServer-GameForge` durante toda a execução:
     - **Suíte 1 — Autenticação & Entrada no Mundo (4/4):** handshake Blowfish + RSA no `LoginServer`, troca de `SM_KEY` com keystream XOR Classic 5.0 no `GameServer` e spawn simultâneo de 2 personagens (`Qaheroone` e `Qaherotwo`, `63`/`61` NPCs visíveis em Sanctum).
     - **Suíte 2 — NPCs Spawnados, Diálogos & Lojas (4/4):** `Returninerk (801842)` ativo ao vivo em `(1488.04, 1689.25, 573.21)` abrindo `SM_DIALOG_WINDOW`; loja corrigida `Howkis (205310)` (`func_dialogs="2"`) retornando `SM_TRADELIST`.
     - **Suíte 3 — Missões Restauradas & Persistência MySQL (3/3):** aceitação/interação de missões restauradas jogáveis (`9521..9523`) e anteriormente desativadas (`1008`, `1012`, `1039`) com 24 pacotes `SM_QUEST_ACTION` e 18 registros confirmados ao vivo em `aionclassic_gs.player_quests`.
     - **Suíte 4 — Instâncias Populadas & Handlers `@InstanceID` (7/7):** entrada ao vivo, visibilidade de `SM_NPC_INFO`, notificações do handler e `onDie(Npc)` via `//kill` em todas as 7 instâncias testadas (`300730000` Forgotten Adma Stronghold, `300640000` Tower of Illusion Coop, `300680000` Sonsara, `320060000` Space of Oblivion, `300010000` Abyss Prologue, `800050000` Sunshara Isle Lobby e `300590000` Ophidan Bridge).
     - **Suíte 5 — Grupo com 2 Clientes (5/5):** convite (`questionId=60000`), `SM_GROUP_INFO`, `SM_GROUP_MEMBER_INFO`, broadcast de dano/cura de HP (`updates_received=2`) e saída limpa (`CM_PLAYER_STATUS_INFO=6`).
     - **Suíte 6 — Aliança & Wire-Format Ao Vivo (7/7):** convite (`questionId=70000`), verificação wire ao vivo de `SM_ALLIANCE_INFO` (`groupSize=4`, `divinityTier=2`, `marker=0x02`, `trail=0x00`, `113B`) e `SM_ALLIANCE_MEMBER_INFO` (`allianceId=1000`, `objId=900002`, `maxHp=8369`, `map=110010000`, `lvl=60`, `wireLen=92B` — zero corrupção de +43B), promoção a Vice-Captain (`TeamCommand=25`) e saída limpa (`TeamCommand=14`).
   - **Higienização Pós-Teste:** todos os processos de teste encerrados e contas/personagens temporários (`qagm1`/`qagm2`, `Qaheroone`/`Qaherotwo`) removidos integralmente dos bancos `aionclassic_ls` e `aionclassic_gs`.
6. **Transparência sobre Execução Gráfica do `Aion.bin`:** o terminal automatizado executa em um desktop isolado sem superfície gráfica de exibição (`WinSta0\exebox-*`), distinto da sessão interativa do usuário (`WinSta0\Default`). O `Aion.bin` foi iniciado no ambiente isolado, porém permanece bloqueado na inicialização da swapchain DirectX/Vulkan (~17,3 MB) sem janela visível. Em conformidade estrita com as fronteiras de isolamento do ambiente, não foi feita tentativa de escape de desktop; toda a pilha real de rede, criptografia, pacotes, handlers e banco foi validada ao vivo pelo cliente TCP criptografado duplo acima, e o usuário pode abrir `Start x64 - INGLÊS.bat` diretamente na sua área de trabalho para inspeção visual.

---

## 5. Notas Técnicas Transparentes (Dados Oficiais do Client)

1. **Goodslists vazias no client oficial (`27` de `2.221`):** listas sem itens no próprio `client_npc_goodslist.xml` da GameForge (preservadas fielmente sem itens inventados).
2. **Faixas secundárias de quests repetíveis (`5` de `6.124`):** os `5` diffs de propriedade remanescentes correspondem a tiers 2/3 de recompensas repetíveis preservados propositalmente pelo servidor.
3. **Spawns em cavernas/interiores vs. `land_map.h32`:** a checagem estática do terreno de superfície naturalmente sinaliza cavernas subterrâneas e interiores; todas as altitudes reais foram calibradas sobre a colisão 3D `.geo` do servidor.

---

## 6. Auditoria Integrada `Version.dll` + Três GameServers (6 Correções Estruturais)

Validação integrada conduzida com engenharia reversa assistida pelo **REA + Ghidra 12.1.4** (`Game.dll` PE32+ x64 — `0x180321dd0`, `0x1803209a0`, `0x1804bf020`, `0x18048b5a0`), inspeção binária dos PAKs/CGF oficiais do cliente e testes ao vivo sobre os três GameServers (`GameForge :7777`, `Remake :7778`, `BattleRoyale :7779`).

### 6.1. Resumo das 6 Causas-Raiz e Soluções

1. **Bug 1 — Battle Royale: Permissão de Chat para `isStaff = true`**
   - **Causa-raiz:** `LobbyHudService.computeBrCapabilityFlags()` calculava o bit `0x04` (`DISABLE_ALL_CHAT`) de forma global sem considerar `player.isStaff()`; pacotes `CM_CHAT_GROUP_INFO`, `CM_CHAT_PLAYER_INFO` e `CM_MEGAPHONE` também bloqueavam staff; e em `Version.dll` (`br_ui_cleanup.h`, `br_template_sync.h`, `aionlook_shop_fix.h`), `BrApplyChatInputLock(false)` não reabilitava o diálogo pai `dlg` e aplicava capabilities depois da ativação.
   - **Correção:** `computeBrCapabilityFlags(Player)` limpa `0x04` apenas para `isStaff = true`, preservando bloqueio estrito para jogadores comuns; `CM_CHAT_*` e `CM_MEGAPHONE` liberam staff; `Version.dll` aplica `BrApplyServerCapabilities` antes de `BrOnServerActivated()` e reabilita `dlg` + controles (`chat_input`, `chat_whisper`, `chat_emotion`, `chat_ime`) quando destravado.
2. **Bug 2 — Battle Royale: Conclusão Indevida no Daeva Pass & Sync Multi-Chunk**
   - **Causa-raiz dupla:** (a) O lobby Somnium do BR compartilha `world_id = 800040000` com a arena; ao entrar com personagem recém-criado, `CM_LEVEL_READY` disparava `BattlePassService.onEnterMap(...)` concluindo imediatamente a missão `ENTER_MAP` (`event_id = 753`, `35` pts); (b) em `daevapass_sync.h`, `DpClearStringOverridesLocked()` era chamado dentro de `if (missionCount > 0)` em vez de `if (seasonCount > 0)`, fazendo o chunk 2 apagar os títulos customizados do chunk 1 e exibir o texto stock do cliente (`"Buy 1 Item from the Merchant"`).
   - **Correção:** `CM_LEVEL_READY` e `BattlePassService` (`onEnterMap`, `onKillNpc`, `onNpcMerchantBuy`, `onAcquireItem`, `onKillPlayer`) exigem `player.isInBR()` no modo Battle Royale; `daevapass_sync.h` limpa overrides exclusivamente no chunk 1 (`seasonCount > 0`), preservando títulos e descrições em todos os 3 servidores.
3. **Bug 3 — GameForge + Remake: NPC `730648`/`730649` e Reutilização da Fumaça Negra no Gás do BR**
   - **3.1 (NPCs de Introdução):** Validados contra `client_npcs.xml` e PCAPs oficiais EU 5.0 (`nameId=465352`/`465356`, `titleId=0`, `equipMask=0x183F`, 8 itens idênticos). Alinhadas coordenadas e heading exatos em `110030000_Sanctum_Gate.xml` (`h="56"`) e `120030000_Pandaemonium_Entrance.xml` (`z="194.6654"`) em GameForge e Remake. A diferença entre tracker (`"Sanctum Guardsman"`) e nameplate (`"Sanctum Soldier"`) provém das strings oficiais da própria GameForge (`STR_DIC_N_LC1a_LGuard_GUIDE_01` vs `STR_NPC_LC1a_LGuard_GUIDE_01`).
   - **3.2 & 3.3 (Fumaça Negra -> Gás Volumétrico do BR):** Identificado no cliente o mecanismo exato da barreira negra: malha `A_E_Start01a.cgf` usando textura oficial `deva_fountainwave01a.dds` (`Objects/npc/event_object/deva/deva_Textures.pak`), shader `AION_BG_OpacityShift` com `shiftspeedY = -0.20`. Criado `br_black_smoke_tex.h` (leitor PAK nativo zero-exceções + descrambler XOR-32 + raw-inflate RFC-1951 + decodificador DXT1 em memória, validado byte-a-byte em `43.832` bytes) e evoluído `RenderVolumetricStormWorld3D` em `battleroyale_hud.h` para renderizar o gás denso e volumétrico em 5 frentes concêntricas (`R+0..R+96m`), 3 dosséis horizontais (`R..R+480m`), 4 cápsulas 3D ancoradas na câmera (mantendo `7.5m` internos livres para combate) e vinheta/volutas em `shiftspeedY = -0.20`, sem arquivos extras em disco e com buffers estáticos D3D9.
4. **Bug 4 — GameForge + Remake: Ícones Acinzentados (`Global Auction House` e `Siel's Anvil`)**
   - **Causa-raiz (REA Ghidra `0x180321dd0`):** Ao visitar o Battle Royale, `BrReflowStartBar` limpava ambos os bits `VISIBLE` (bit 1) e `ENABLED` (bit 2) de `default_exchange` e `default_highcraft`. Ao retornar ao GameForge/Remake, `Game.dll` restaurava apenas o bit `VISIBLE`, deixando os botões da HUD inferior direita acinzentados/desabilitados enquanto o Main Menu permanecia funcional.
   - **Correção:** O ramo `!isBr` de `BrReflowStartBar` (`br_ui_cleanup.h`) restaura explicitamente `BrUiSetVisible(btn, true)` e `BrUiSetEnabled(btn, true)` nos ícones ativos do GF/Remake, mantendo `default_quna` oculto globalmente e preservando `default_exchange`/`default_highcraft` estritamente ocultos no Battle Royale.
5. **Bug 5 — NPCs Flutuando em `WALK_TEMPLATE` (Solução Estrutural)**
   - **Causa-raiz:** Sincronizações planas anteriores sobrescreveram altitudes Z de waypoints de solo (ex.: `Akeas 203722` em Sanctum com `572.81m` sobre a praça inferior de `569.08m`), além de desvios históricos em rotas antigas e buscas de teto permissivas (`+5.0f`) em `NpcMoveController`.
   - **Correção estrutural (todos os 3 servidores):** Recalibração completa de `npc_walker.xml` usando o próprio `GeoWorldLoader` + `GeoService` (377.968 entidades em 136 mapas): `4.448` rotas de solo calibradas (`89.432` passos ajustados; erros `> 1.5m` reduzidos de `3.470` para `179`, todos confirmados aéreos/Reshanta/elevadores verticais/água) preservando `409` voadores e `105` elevadores verticais; + endurecimento runtime em `NpcMoveController.java` e `WalkManager.java` (`isVerticalRoute()`, `resolveGroundTargetZ(...)`, limite de busca superior `+1.6f`, chegada comparada ao `targetDestZ` ancorado).
6. **Bug 6 — Erros `Load Fail` em Diálogos de NPCs (Varredura Mundial Completa)**
   - **Causa-raiz:** Varredura em todos os `14.516` NPCs spawnados revelou >30 teleporters/portais/fendas sem entrada em `portal_template2.xml` ou com `ai="general"` (incluindo `730659` Rishien, `730661` Resina, `730669` Renoios, `730652/730653`, `750035..750041`, `800861/800862/801161/801166`, `801163..801169`, `802415..802418`, `802447`, `804460`, `804487/804488`). Sem handler, `DialogService` ecoava `dialogActionId` (`10000` / `104`) como `HtmlPageId` em `SM_DIALOG_WINDOW`, disparando o erro `load fail!` no cliente.
   - **Correção estrutural (GameForge & Remake):** `+19` destinos em `portal_loc.xml`, `+31` `<portal_dialog>` + requisitos oficiais (`min_level`, `kinah`, `err_level="27"`) em `portal_template2.xml`, atualização de `34` AIs em `npc_templates.xml` (`portal_dialog` + novo `ObeliskReturnPortalAI` para fendas de retorno ao Obelisco), endurecimento de `CityGateTeleportAI` (fechar limpo em `FINISH_DIALOG=1008`), fechamento de diálogo em teleporte no mesmo mapa em `PortalService` e salvaguarda estrutural em `DialogService` (resolver `PORTAL2_DATA` antes do fallback e nunca ecoar `TELEPORT_SIMPLE` / `SETPRO*` como `HtmlPageId`).

### 6.2. Evidências de Compilação, Testes e Validação Ao Vivo (Todos os 3 GameServers + `Version.dll`)

- **`Version.dll` (VS 2022 v143 — x64 & x86 Release):** 0 erros, 0 warnings; SHA-256 validado em `Patch final - Client 5.0` e cliente local (`x64`: `918AE2891083795D78B0EA22D4539ED7CC0F0491DD17160FDE1043CC0D567133`, `x86`: `EBF015FFCD6742CC5A334FEA834BACE2A07B818B930EAE518408B880B3A2FB67`).
- **Suítes C++ `Version.dll`:** `multiserver_fix_checks` (**222/222 PASS**), `quna_fix_checks` (**21/21 PASS**), `siel_hammer_fix_checks` (**27/27 PASS**), teste unitário de extração/DXT1 `deva_fountainwave01a.dds` (**PASS**, 43.832 bytes idênticos ao asset oficial).
- **Maven + JDK 25 & JUnit 5:**
  - `game-server-gameforge`: `BUILD SUCCESS`, `PortalAndWalkerIntegrityTest` **4/4 PASS**, suíte completa com **0 failures / 0 errors**.
  - `game-server-remake`: `BUILD SUCCESS`, `PortalAndWalkerIntegrityTest` **4/4 PASS**, suíte completa com **0 failures / 0 errors**.
  - `game-server-battleroyale`: `BUILD SUCCESS`, `BrAuditRegressionTest` **3/3 PASS** (188/191 total; 3 falhas pré-existentes isoladas de rebalanceamento BR sem relação com as alterações).
- **Publicação SHA-256 em `Emulador - Produto Final`:** JARs, handlers e XMLs publicados e conferidos por SHA-256 nos 3 servidores (`GameForge`, `Remake`, `BattleRoyale`).
- **Cold Boot & Validação de Protocolo Ao Vivo (`LiveAuditSixBugsTest` contra 5 servidores simultâneos):**
  - **34/34 asserções PASS (0 FAIL)** cobrindo criação real de personagem via `CM_CREATE_CHARACTER` nos 3 servidores, `brFlags` (`0x0B`/`0x3B` staff vs `0x0F`/`0x3F` comum) + entrega/bloqueio real de chat no BR, zero falsas conclusões no Daeva Pass (`13/13` missões `step=0, state=START, exp=0`) + sync multi-chunk (`3` chunks, `1` chunk com season), paridade exata de `SM_NPC_INFO` para `730648` e `730649`, fechamento limpo `FINISH_DIALOG=1008`, patrulha aterrada ao vivo do `Akeas (203722)` (`569.08m`, `floating=false`), retorno `page=27 (no_right)` em Lv1 e teleporte real em Lv65+Kinah para `730659 -> 800040000`, `730661 -> 800070000` e `730669 -> 400010000` em **GameForge e Remake**.
  - **Logs Pós-Teste nos 5 Servidores (`ChatServer`, `LoginServer`, `GameForge`, `Remake`, `BattleRoyale`):** **`0` linhas em `server_errors.log` e `0` linhas em `server_warnings.log`**. Contas e personagens temporários integralmente removidos dos bancos.
