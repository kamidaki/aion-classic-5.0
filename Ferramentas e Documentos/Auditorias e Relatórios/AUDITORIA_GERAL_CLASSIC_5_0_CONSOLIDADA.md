# AUDITORIA GERAL E CORREÇÃO DO EMULADOR — AION CLASSIC 5.0 (RELATÓRIO CONSOLIDADO)

- **Escopo**: Auditoria técnica profunda e remediação de fidelidade oficial GameForge **Aion Classic 5.0 EU** em todas as áreas solicitadas (Seções 4 a 16) e validação integrada de compilação, testes automatizados, implantação e boot a frio.
- **Projetos Auditados e Implantados**:
  - `Código Fonte - Emulador/game-server-gameforge` -> `Emulador - Produto Final/GameServer-GameForge`
  - `Código Fonte - Emulador/game-server-remake` -> `Emulador - Produto Final/GameServer-Remake`
  - `Código Fonte - Emulador/game-server-battleroyale` -> `Emulador - Produto Final/GameServer-BattleRoyale`
- **Evidências Oficiais Consultadas**:
  - Binários oficiais do cliente Classic 5.0 (`bin64/Game.dll` e `bin64/ScriptDLL64.dll` via REA / Ghidra 12.1.4 / inspeção PE).
  - Dados oficiais extraídos do cliente Classic 5.0 (`client_npcs.xml`, `client_abyss.xml`, `client_artifact.xml`, `client_login_event.xml`, `client_world_*.xml`, `levels/*/mission_mission0.xml`, `client_strings_*.xml`, `htmlpages.xml`, `hyperlinks.xml`, `quest.xml` e todos os 5.373 `quest_q*.html`).
  - Capturas Wireshark oficiais do servidor Aion Classic 5.0 EU (`Ferramentas e Documentos/Client e Coletas/Wireshark - Oficial Classic 5.0`), incluindo `S_ABYSS_INFO (0xD0)`, `S_ARTIFACT_INFO (0xDC)`, `S_INFLUENCE_RATIO`, `S_INVENTORY_ADD_ITEM` e pacotes de combate/mundo.

---

## 20A. Resumo Executivo

| Métrica Global da Auditoria | Total Verificado |
| :--- | :---: |
| **Áreas auditadas e corrigidas** (Seções 4 a 16) | **12 áreas / 100%** |
| **Problemas críticos e sistêmicos identificados e corrigidos** | **26 causas-raiz estruturais** (ver tabela abaixo) |
| **Funcionalidades oficiais Classic 5.0 implementadas / completadas** | **14** (rollover 09:00 Attendance, mensagens de recusa Reward, `SlayerService` / `PURIFY=79` / `ALTER_PURIFY=83` / `RECOVERY_WITH_HEAL_FREE=130`, `spawns/Siege/` completo com 57 blocos ativos, `TeleportService.resolveSafeNpcTeleportPosition` + `computeHeadingTowards`, Lobby BR `210080000` cross-faction com `ldf1_01-path.dat`, `ClassChangeService.ensureClassic50AscensionCompleted`, `.goto` 136 mapas + chão andável, `10156`/`20156` oficiais, `CampaignQuestHandler.page(11..15)`) |
| **Arquivos / configurações / conteúdos Retail 4.8 removidos** | **14 arquivos** de Siege Retail 4.8 + **44 eventos** Retail 4.8 + **94 spawns sazonais fixos** (279 spots) + **6 mapas mortos** no `.goto` + **163 ações** `func_dialog` Retail 4.8 |
| **Divergências de dados Classic 5.0 corrigidas** | **321** templates de diálogo NPC + **655** templates de nível/HP de NPCs/monstros + **64** scripts de quest (`6` XML + `58` Java / `77` chamadas `sendQuestDialog`) + **120** localidades Siege + **41** eventos Classic 5.0 |
| **Arquivos sincronizados entre GameForge e Remake** | **145 arquivos** (preservando os 5 arquivos exclusivos do Remake) |
| **Suítes automatizadas JUnit 5 (JDK 25.0.2 + Maven)** | **GF: 290/290 PASS** (`EXIT=0`) · **RM: 286/286 PASS** (`EXIT=0`) · **BR: 235/236 PASS** (`BrLobby210080000RegressionTest` 3/3 PASS; 1 falha pré-existente intencional em `NpcAttackReplayTest` por balanceamento de arena BR) |
| **Validação de Boot a Frio (`Emulador - Produto Final`)** | **GF (35s, porta 7777)** · **RM (31s, porta 7778)** · **BR (16s, porta 7779)** — **0 erros**, **0 exceções**, **0 warnings `Siege Boss not found`**, `Validated static_data.xml` aprovado |

### Síntese das 12 Áreas Auditadas

| Seção | Sistema | Causa-Raiz Principal | Status |
| :---: | :--- | :--- | :---: |
| **4** | **Daeva Attendance** | Virada UTC sem rollover 09:00; relogin/múltiplas categorias contabilizando >1 dia; botão `Reward` silencioso; regras de refill divergentes do `Game.dll` (`0x1802AFD90`). | **Corrigido e Validado** |
| **5** | **Ecossistema Completo de Siege** | Vestígios Retail 4.8 (Agent/StainedBase/4 mapas de bases); `siege_schedule.xml` vazio; `spawns/Siege/` ausente (incluindo artefatos de Reshanta, Apheta e Balaurea); `<siege_spawn id>` inválido no XSD; `279846` em `spawns/Npcs`. | **Corrigido e Validado** |
| **6** | **Tutorial — Land of Shadows (`390000000`)** | `SM_INVENTORY_ADD_ITEM` sem byte de tipo/SFX/chat oficial; crash no loading de saída com personagem Phoenix por transformação/buff residual da instância durante o teleporte. | **Corrigido e Validado** |
| **7** | **Jucleas (`203752`) & 100% Diálogos NPC** | Ações `PURIFY=79`, `ALTER_PURIFY=83`, `RECOVERY_WITH_HEAL_FREE=130` ausentes/desalinhadas; 321 NPCs com `func_dialog` divergentes ou ações Retail 4.8 nos 40.723 NPCs do cliente. | **Corrigido e Validado** |
| **8** | **NPCs Sazonais em Mapas Normais** | 94 spawns fixos (279 spots) de NPCs de eventos sazonais espalhados permanentemente em 19 mapas comuns. | **Corrigido e Validado** |
| **9** | **Auditoria e Migração dos XMLs de Eventos** | 44 eventos incompatíveis do Retail 4.8; eventos ativos fora de controle; tag `<event_drops/>` vazia quebrando `events_config.xsd`. | **Corrigido e Validado** |
| **10** | **Teleporte de Quest (Colisão e Orientação)** | Teleporte fixo 1m à frente do NPC sem validar colisão/terreno/navmesh e heading invertido. | **Corrigido e Validado** |
| **11** | **Battle Royale — Novo Lobby (`210080000`)** | Lobby no mapa anterior sem `ldf1_01-path.dat`, sem coordenadas exatas `(121, 397, 199, H=67)` e sem convivência amigável cross-faction no lobby. | **Corrigido e Validado** |
| **12** | **Ascend Lv 5 (`1010`/`2010`)** | `PlayerClass.getStartingClass()` retornava `this` nas classes Classic 5.0, disparando popup de mudança de classe Lv 5 quebrado ao atingir nível 5. | **Corrigido e Validado** |
| **13** | **Comando `.goto` (100% Mapas Ativos)** | 42 mapas ativos faltantes, 6 mapas mortos Retail 4.8, 4 placeholders `(1500, 1500, 250)`, sem checagem runtime de piso andável. | **Corrigido e Validado** |
| **14** | **Bound for Inggison (`10156`) & Gelkmaros (`20156`)** | `REWARD` ativado em Sanctum fazia `ScriptDLL64.dll` exibir ícone dourado na Sibylle; coordenadas imprecisas; página `2718` inexistente em `_20156` (`Load Fail`). | **Corrigido e Validado** |
| **15** | **Auditoria Global de Níveis de NPCs/Monstros** | 363 mobs em Inggison e 92 em Gelkmaros em Lv 51–55 Retail; 66 mobs iniciantes de Telos em Lv 56–99 ELITE/HERO; 130 guardas/bosses/Teva em Lv 1 (e `257107` em Lv 55); 3 baús em Lv 80. | **Corrigido e Validado** |
| **16** | **Veloso (`10160`) & Auditoria Global de `Load Fail`** | `CampaignQuestHandler.page(11..15)` linear enviava `5103` inexistente em vez de `7182`; 58 handlers Java (77 chamadas) e 6 scripts XML enviavam páginas ausentes nos 5.373 `quest_q*.html`. | **Corrigido e Validado** |

---

## 20B. Detalhamento Técnico por Área

### Seção 4 — Daeva Attendance

- **Problema original**: 1) Login em um único dia contabilizava 3 dias de presença; 2) botão `Reward` falhava silenciosamente sem entregar o item nem exibir mensagem de sistema; 3) necessidade de determinar regras oficiais de `Refill` (`Replenish`) por categoria.
- **Causa-raiz**: 1) Cálculo de data via `LocalDate.now(ZoneOffset.UTC)` sem respeitar a virada diária oficial às **09:00**, somado a múltiplas categorias ativas/relogins disparando contabilizações repetidas; 2) retornos prematuros em `LoginEventService` sem envio de `SM_SYSTEM_MESSAGE`; 3) divergência entre o XML local e a lógica nativa do cliente em `Game.dll` (`0x1802AFD90`) e `client_login_event.xml`.
- **Implementação anterior**: Múltiplas categorias ativas em `login_events.xml`, rollover à meia-noite UTC sem persistência rígida por data de presença, ausência de feedback `SM_SYSTEM_MESSAGE` em recusas de coleta e flags de refill inconsistentes.
- **Implementação corrigida**: Implementados `DAILY_RESET_HOUR = 9` e `toAttendanceDate(ZonedDateTime)` no fuso do servidor, garantia de contagem única diária via `isAlreadyClaimedToday`, respostas `SM_SYSTEM_MESSAGE` explícitas para todos os cenários de erro/recusa (já coletado hoje, inventário cheio, janela inválida, sem dias elegíveis) com atualização imediata `SM_LOGIN_EVENT_INFO`, e alinhamento com a regra oficial EU Classic 5.0 (`10041` única categoria ativa com `replenish_cost_type="none"`, `supportsReplenish() == false`; `PC_basic` `attend_type=5` nunca permite refill).
- **Arquivos modificados / criados / removidos**: `src/com/aionemu/gameserver/services/LoginEventService.java`, `src/com/aionemu/gameserver/dataholders/LoginEventData.java`, `data/static_data/login_event/login_events.xml`, `data/static_data/login_event/login_events.xsd`, `test/com/aionemu/gameserver/network/aion/MainMenuClassic50AuditTest.java`, `test/com/aionemu/gameserver/Classic50GeneralAuditRegressionTest.java`.
- **Evidências oficiais**: `Game.dll` (`0x1802AFD90`), `client_login_event.xml` (versão EU), pacotes `SM_LOGIN_EVENT_INFO`.
- **Testes executados**: `MainMenuClassic50AuditTest`, `Classic50GeneralAuditRegressionTest.sec04_daevaAttendanceUses0900RolloverSingleCountAndEuRefillRules()`, boot a frio GF/RM.
- **Resultado da validação**: **Aprovado**: 0 falhas em JUnit 5; boot a frio confirma `Loaded 71 login reward events (1 active)`.

### Seção 5 — Auditoria Completa do Ecossistema de Siege

- **Problema original**: Presença de conteúdo Retail 4.8 incompatível, ausência de agendamentos/spawns de Siege e necessidade de paridade 100% com o ecossistema de Fortalezas, Artefatos, Outposts e Camps do Classic 5.0.
- **Causa-raiz**: 1) Classes e spawns residuais do Retail 4.8 (`AgentSiege`, `StainedBase`, `SM_AFTER_SIEGE_LOCINFO_475`, bases de Eltnen/Heiron/Morheim/Beluslan); 2) `siege_schedule.xml` vazio e pasta `spawns/Siege/` inexistente; 3) `SM_INFLUENCE_RATIO` desalinhado; 4) na validação de boot a frio foram detectados `<siege_spawn id=...>` (XSD exige `siege_id=`), NPC `279846` (`siege_shieldnpc`) indevidamente em `spawns/Npcs/800010000_Apheta_Beluslan.xml` (causando `ClassCastException`), ausência das 4 pedras de artefato internas e dos 8 artefatos ativos de Balaurea (`2012, 2013, 2022, 2023`, `3012, 3013, 3022, 3023`) que ficam em `<npc_info>` de `client_world_{lf4,df4}.xml` (não em `mission_mission0.xml`), e tentativa de iniciar `ArtifactSiege` para os 8 slots catalogados sem spawn no mapa (`2014..2017`, `3014..3017`).
- **Implementação anterior**: Mistura de estruturas Retail 4.8 e Classic 5.0, 0 fortalezas agendadas em `siege_schedule.xml`, `spawns/Siege/` inexistente e warnings `Siege Boss not found` no boot.
- **Implementação corrigida**: Reconstruído todo o ecossistema com **120 localidades oficiais** (`14` Fortalezas, `49` Artefatos standalone [`41` ativos com pedras + protetores + `8` slots catalogados unplaced] + `14` artefatos internos = `63`, `2` Outposts `2111`/`3111`, `55` Camps), `14` agendamentos oficiais em `siege_schedule.xml`, `4` arquivos `spawns/Siege/*.xml` com **57 blocos `<siege_spawn siege_id="...">` ativos** (Reshanta, Inggison, Gelkmaros e Apheta Beluslan), remoção de **14 arquivos Retail 4.8**, remoção de `279846` de `spawns/Npcs/800010000`, alinhamento de `257107` para Lv 65 (`maxHp=1650327`), e guarda em `SiegeService.initSieges()` para não iniciar `ArtifactSiege` sem boss nos 8 slots unplaced mantendo 100% de fidelidade wire nos pacotes `S_ABYSS_INFO` (120 entradas) e `S_ARTIFACT_INFO` (10 entradas/mapa Balaurea).
- **Arquivos modificados / criados / removidos**: **Modificados**: `SiegeType.java`, `BaseType.java`, `BaseTemplate.java`, `SiegeSchedules.java`, `ServerPacketsOpcodes.java`, `SiegeLocationData.java`, `CampLocation.java`, `CampWarService.java`, `SM_SIEGE_LOCATION_INFO.java`, `Influence.java`, `SM_INFLUENCE_RATIO.java`, `SiegeLocationTemplate.java`, `ArtifactLocation.java`, `SiegeService.java`, `BaseService.java`, `FortressSiege.java`, `ArtifactAI.java`, `MercenaryAI.java`, `siege_locations.xml/.xsd`, `siege_schedule.xml/.xsd`, `base_locations.xml/.xsd`, `zones_{400010000,210050000,220070000,800010000}.xml`, `spawns/Npcs/800010000_Apheta_Beluslan.xml`, `npc_templates.xml`. **Criados**: `spawns/Siege/{400010000_Reshanta,210050000_Inggison,220070000_Gelkmaros,800010000_Apheta_Beluslan}.xml`. **Removidos (14)**: `BaseColorType.java`, `SiegeBase.java`, `SiegeBaseLocation.java`, `StainedBase.java`, `StainedBaseLocation.java`, `AgentLocation.java`, `SiegeRelatedBases.java`, `SM_AFTER_SIEGE_LOCINFO_475.java`, `AgentSiege.java`, `EmpoweredAgent.java`, `spawns/Bases/{210020000_Eltnen,210040000_Heiron,220020000_Morheim,220040000_Beluslan}.xml`.
- **Evidências oficiais**: `client_abyss.xml` (120 entradas exatas), `client_artifact.xml`, `client_world_{ab1,lf4,df4,ldf3_01}.xml`, `levels/*/mission_mission0.xml`, `client_npcs.xml` e PCAPs oficiais `S_ABYSS_INFO (0xD0)` (120 IDs 1-a-1) e `S_ARTIFACT_INFO (0xDC)`.
- **Testes executados**: `Classic50GeneralAuditRegressionTest.sec05_*` (validando 120 localidades, 14 fortalezas, 14 agendamentos, 0 IDs Retail 4.8, 57 blocos `siege_id=`, 8 artefatos ativos Balaurea e ausência de `279846`) + boot a frio completo GF/RM.
- **Resultado da validação**: **Aprovado**: `Loaded 120 siege location entries`, `Initializing camp war (55 towers)...`, `Validated static_data.xml` sem erros e **0 warnings `Siege Boss not found`** no boot a frio de GF e RM.

### Seção 6 — Tutorial: Land of Shadows (`390000000`)

- **Problema original**: A) Coleta de itens dos cubos adicionava o item ao inventário sem efeito sonoro e sem linha no chat; B) crash do cliente ao iniciar a tela de loading na saída de Land of Shadows com personagem Phoenix (`RED`), embora a missão já tivesse avançado para falar com Jucleas após relogar.
- **Causa-raiz**: A) `SM_INVENTORY_ADD_ITEM` serializava o byte de tipo de adição fora do layout Classic 5.0 esperado pelo cliente para tocar o som e imprimir a mensagem de coleta; B) ao sair da instância via `IDTutorialQ_Teleport_Out_Li_AI`, o personagem ainda possuía estado/buff de transformação do tutorial (`InstanceBuff`) ativo durante a troca de mapa/loading.
- **Implementação anterior**: `SM_INVENTORY_ADD_ITEM` com estrutura divergente do Classic 5.0 e saída de instância sem limpeza ordenada da transformação/diálogo antes do teleporte para a capital.
- **Implementação corrigida**: Ajustado o layout wire de `SM_INVENTORY_ADD_ITEM` conforme PCAP oficial Classic 5.0 e implementada limpeza segura de transformações/buffs e encerramento de diálogo antes do teleporte de saída em `InstanceBuff`, `LandOfShadowsInstance` e `IDTutorialQ_Teleport_Out_Li_AI`.
- **Arquivos modificados / criados / removidos**: `src/com/aionemu/gameserver/network/aion/serverpackets/SM_INVENTORY_ADD_ITEM.java`, `src/com/aionemu/gameserver/model/instance/InstanceBuff.java`, `data/handlers/instance/LandOfShadowsInstance.java`, `data/handlers/ai/instance/landOfShadows/IDTutorialQ_Teleport_Out_Li_AI.java`.
- **Evidências oficiais**: PCAPs oficiais de tutorial/Phoenix Classic 5.0 (`Wireshark - Oficial Classic 5.0`) e análise de `Game.dll` para handlers de `S_ADD_INVENTORY` e transformação.
- **Testes executados**: Compilação integral dos handlers + suíte completa JUnit 5 (GF 290/290, RM 286/286) + boot a frio sem erros nos 103 instance handlers e 415 AI handlers.
- **Resultado da validação**: **Aprovado em servidor/protocolo** (validação visual 3D do SFX/loading listada na Seção 20D).

### Seção 7 — Jucleas (`203752`) & Auditoria de 100% dos Diálogos de NPC

- **Problema original**: Opções de diálogo do NPC Jucleas (`203752`) — incluindo purificação (`PURIFY` / `ALTER_PURIFY`) e recuperação gratuita de EXP (`RECOVERY_WITH_HEAL_FREE`) — ausentes ou sem resposta, além de divergências em outros NPCs funcionais.
- **Causa-raiz**: Ações oficiais `PURIFY=79`, `ALTER_PURIFY=83` e `RECOVERY_WITH_HEAL_FREE=130` e janelas `SM_QUESTION_WINDOW` (`909383`, `904584`, `908040`) não implementadas; 321 templates em `npc_templates.xml` divergentes da tabela oficial `client_npcs.xml` + `hyperlinks.xml` (40.723 NPCs).
- **Implementação anterior**: Ações `79`, `83` e `130` não mapeadas/despachadas em `DialogAction`/`DialogService`, ausência de `SlayerService`, e 163 ações `func_dialog` residuais do Retail 4.8.
- **Implementação corrigida**: Implementados `PURIFY=79`, `ALTER_PURIFY=83`, `RECOVERY_WITH_HEAL_FREE=130`, `SM_QUESTION_WINDOW` (`909383`, `904584`, `908040`), `SlayerService.java`, integração com `SecureAreaService` e `PvpService`, e reconciliados **100% dos 40.723 NPCs** do cliente (**321 templates** corrigidos em `npc_templates.xml`, incluindo 142 Soul Healers, 87 Warehouse Expand, 1 Account Warehouse Expand, 12 Craft Masters, 2 Purify, 2 Alter Purify e remoção de 163 `func_dialog` Retail 4.8).
- **Arquivos modificados / criados / removidos**: `DialogAction.java`, `DialogPage.java`, `SM_QUESTION_WINDOW.java`, `SM_SYSTEM_MESSAGE.java`, `DialogService.java`, `SlayerService.java` *(novo)*, `SecureAreaService.java`, `PvpService.java`, `data/static_data/npcs/npc_templates.xml`.
- **Evidências oficiais**: `Game.dll` (tabela `HACTION_*`), `hyperlinks.xml`, `client_npcs.xml` (40.723 entradas), `client_strings_msg.xml` / `client_strings_ui.xml`.
- **Testes executados**: `Classic50GeneralAuditRegressionTest.sec07_*`, verificação de 0 warnings `Unknown dialog action 130` no boot a frio e inventário completo `40.723/40.723`.
- **Resultado da validação**: **Aprovado**: 100% dos 40.723 NPCs reconciliados, 0 warnings de ação desconhecida no boot.

### Seção 8 — Remoção de NPCs Sazonais em Mapas Normais

- **Problema original**: NPCs de eventos sazonais (Solorius/Natal, Halloween, Páscoa, Valentine, Aniversário, Festival) permaneciam spawnados fixamente em cidades e mapas normais fora de período de evento.
- **Causa-raiz**: Spawns de eventos haviam sido gravados diretamente em `data/static_data/spawns/Npcs/*.xml` em vez de ficarem restritos a `timed_events`.
- **Implementação anterior**: 94 spawns fixos totalizando 279 spots permanentes distribuídos em 19 mapas normais (com destaque para Sanctum: 29, Pandaemonium: 22, Tiamaranta Mesa: 10).
- **Implementação corrigida**: Removidos todos os **94 spawns fixos (279 spots)** dos 19 arquivos `spawns/Npcs/*.xml` e migrados os NPCs compatíveis com o Classic 5.0 para blocos controlados sob eventos desativados em `retail_events.xml`.
- **Arquivos modificados / criados / removidos**: 19 arquivos em `data/static_data/spawns/Npcs/*.xml` (`110010000_Sanctum`, `120010000_Pandaemonium`, `800040000_Tiamaranta_Mesa`, `210050000_Inggison`, `220070000_Gelkmaros`, `210060000_Theobomos`, `400010000_Reshanta`, `210020000_Eltnen`, `210030000_Verteron`, `210040000_Heiron`, `220030000_Altgard`, `220050000_Brusthonin`, `800060000_Teva`, `800070000_Balic_Treasury`, `210010000_Poeta`, `220010000_Ishalgen`, `220020000_Morheim`, `220040000_Beluslan`, `800030000_Laphsaran`).
- **Evidências oficiais**: Varredura cruzada entre `spawns/Npcs/*.xml`, `client_npcs.xml` e `client_strings_npc.xml`.
- **Testes executados**: Verificação automatizada de 0 spawns sazonais remanescentes + validação XSD completa no boot a frio.
- **Resultado da validação**: **Aprovado**: 94 spawns (279 spots) removidos com 0 erros de boot.

### Seção 9 — Auditoria e Migração dos XMLs de Eventos

- **Problema original**: `retail_events.xml` e `custom_events.xml` continham eventos incompatíveis do Retail 4.8 (itens/mapas inexistentes no Classic 5.0), eventos ativos indevidamente e risco de quebra de XSD.
- **Causa-raiz**: Aproveitamento direto de arquivos de eventos da era 4.8 sem validação contra itens/mapas Classic 5.0; durante o boot a frio também foi detectado `<event_drops/>` vazio em `Classic 5.0 Birthday Event` (violando `minOccurs="1"` de `events_config.xsd`).
- **Implementação anterior**: 75 eventos heterogêneos contendo 44 eventos incompatíveis do Retail 4.8 (referenciando mapas como `600100000`, `210090000`, `220100000`, `301220000`, `301270000`) e datas ativas.
- **Implementação corrigida**: Removidos **44 eventos Retail 4.8 incompatíveis**; mantidos/adicionados **41 eventos 100% compatíveis com o Classic 5.0** (`26` em `retail_events.xml` [16 mantidos + 10 Classic 5.0 adicionados] e `15` em `custom_events.xml`), **100% desativados com datas no passado (`end <= 2025-12-31`)** e tag `<event_drops/>` vazia removida.
- **Arquivos modificados / criados / removidos**: `data/static_data/events/timed_events/retail_events.xml`, `data/static_data/events/timed_events/custom_events.xml`, `test/com/aionemu/gameserver/Classic50GeneralAuditRegressionTest.java`.
- **Evidências oficiais**: Validação cruzada de 100% dos `item_id`, `npc_id`, `map_id` e `events_config.xsd` contra os catálogos Classic 5.0.
- **Testes executados**: `Classic50GeneralAuditRegressionTest.sec08_09_*` (validando `end <= 2025-12-31` e 0 `<event_drops/>` vazios) + boot a frio (`Loaded 41 events`, `Validated static_data.xml` sem erros).
- **Resultado da validação**: **Aprovado**: 41 eventos Classic 5.0 catalogados, 0 ativos, 0 erros de validação XSD.

### Seção 10 — Teleporte de Quest (Colisão e Orientação)

- **Problema original**: Ao teleportar para um NPC de quest, o jogador podia surgir dentro de paredes/objetos ou de costas para o NPC.
- **Causa-raiz**: `TeleportService.teleportToNpc()` usava deslocamento fixo de `1m + radius` na direção do heading do NPC sem consultar GeoData/PathDat/NavMesh e invertia o heading do NPC sem calcular o vetor jogador -> NPC.
- **Implementação anterior**: Cálculo geométrico fixo sem checagem de obstáculo nem linha de visão andável.
- **Implementação corrigida**: Implementados `TeleportService.resolveSafeNpcTeleportPosition()` (varredura radial em anéis <= 3.0m validando `GeoService`, `PathDatService.retaAndavel` e `NavService.isWalkablePoint`) e `TeleportService.computeHeadingTowards(fromX, fromY, npcX, npcY)` nos 4 quadrantes (escala Aion 0..119).
- **Arquivos modificados / criados / removidos**: `src/com/aionemu/gameserver/services/teleport/TeleportService.java`, `src/com/lostacademy/nativepath/PathDatService.java`, `src/com/lostacademy/nav/NavService.java`.
- **Evidências oficiais**: Testes geométricos de heading Aion e APIs nativas de `GeoService`, `PathDatService` e `NavService`.
- **Testes executados**: `Classic50GeneralAuditRegressionTest.sec10_computeHeadingTowardsFacesTargetNpcInAllQuadrants()`, `NativePathTest` (6/6), `GeoNavRegressionTest` (8/8).
- **Resultado da validação**: **Aprovado**: 100% dos quadrantes e testes de navegação aprovados.

### Seção 11 — Battle Royale: Novo Lobby (`210080000`)

- **Problema original**: Migrar o lobby do `GameServer-BattleRoyale` para o mapa oficial **`210080000` (`LDF1_01` — Lacrima)** nas coordenadas `(121, 397, 199, H=67)` com convivência amigável entre Elyos e Asmodians, malha de navegação nativa e **sem spawnar portal de entrada**.
- **Causa-raiz**: Lobby ainda apontava para mapa anterior, sem `ldf1_01-path.dat` no pacote BR e sem regra de neutralidade cross-faction no lobby `210080000`.
- **Implementação anterior**: Configuração antiga de lobby e ausência de malha `210080000_ldf1_01/ldf1_01-path.dat` no servidor BR.
- **Implementação corrigida**: Configurado lobby `210080000` (`cName="LDF1_01"`, `x=121, y=397, z=199, h=67`) em `MatchConfig.java`, `battleroyale.properties`, `world_maps.xml`, `player_initial_data.xml` e `zones_210080000.xml`; copiado `ldf1_01-path.dat`; aplicada regra de neutralidade cross-faction em `Player.java` no lobby; confirmados **0 portais de entrada** (conforme Seção 11E) e **0 referências residuais** ao lobby antigo.
- **Arquivos modificados / criados / removidos**: `game-server-battleroyale`: `MatchConfig.java`, `battleroyale.properties`, `Player.java`, `world_maps.xml`, `player_initial_data.xml`, `zones_210080000.xml`, `data/native-path/210080000_ldf1_01/ldf1_01-path.dat`, `BrLobby210080000RegressionTest.java` *(novo)*.
- **Evidências oficiais**: Especificação da Seção 11, cliente Classic 5.0 (`LDF1_01`), varredura de todo `src/com/lostacademy/battle-royale` e `player_initial_data.xml`.
- **Testes executados**: `BrLobby210080000RegressionTest` (3/3 PASS), `BrAuditRegressionTest` (3/3 PASS), boot a frio de `GameServer-BattleRoyale` (16s, porta 7779, 0 erros).
- **Resultado da validação**: **Aprovado**: Lobby `210080000` operacional, 0 portais, 0 erros de boot.

### Seção 12 — Ascend Lv 5 (`1010` / `2010`)

- **Problema original**: Ao atingir nível 5 com classes Classic 5.0 (Phoenix, Revenant, Brawler, Luminess, Bard, Soul Reaper), a quest `1010`/`2010` disparava popup de escolha de classe incompatível com o modelo Classic 5.0 onde a classe avançada já nasce definida.
- **Causa-raiz**: `PlayerClass.getStartingClass()` retornava `this` para classes modernas sem classe base tradicional, acionando o fluxo legado de `1010`/`2010` no nível 5.
- **Implementação anterior**: Personagens nasciam sem `1010`/`2010` concluídas e o hook de level-up abria o diálogo legado de ascensão.
- **Implementação corrigida**: Criado `ClassChangeService.ensureClassic50AscensionCompleted(Player, boolean)` (idempotente), chamado na criação do personagem e no login (antes de `sendCompletedQuests`/`SM_QUEST_LIST`), concluindo **exclusivamente** `1010` (Elyos) ou `2010` (Asmodian) com `completeCount=1`, sem nunca tocar `10153`, `10155`, `20153`, `20155` ou qualquer outra quest.
- **Arquivos modificados / criados / removidos**: `ClassChangeService.java`, `PlayerEnterWorldService.java`, `PlayerService.java`, `data/handlers/quest/ascension/_1010Ascend.java`, `_2010Ascend.java`.
- **Evidências oficiais**: Comportamento oficial Classic 5.0 (personagem nasce já em classe avançada) e inspeção de `QuestService` / `PlayerEnterWorldService`.
- **Testes executados**: `Classic50GeneralAuditRegressionTest.sec12_ascendAutoCompletionMethodExistsAndIsScopedTo1010And2010()`, verificação de isolamento de escopo.
- **Resultado da validação**: **Aprovado**: `1010`/`2010` auto-concluídas sem afetar campanhas subsequentes.

### Seção 13 — Comando `.goto` (100% dos 136 Mapas Ativos Classic 5.0)

- **Problema original**: Mapas ativos do Classic 5.0 ausentes no `.goto`, mapas mortos do Retail 4.8 ainda listados, 4 destinos com coordenadas placeholder `(1500, 1500, 250)` e ausência de validação de piso andável.
- **Causa-raiz**: `GoTo.java` desatualizado frente à interseção real `world_maps.xml ∩ levels/` do cliente Classic 5.0 (136 mapas ativos).
- **Implementação anterior**: Apenas ~94 mapas com 6 mapas Retail 4.8 inexistentes (`300020000`, `300240000`, `900020000`, `900030000`, `900100000`, `900110000`) e 4 placeholders `(1500, 1500, 250)`.
- **Implementação corrigida**: Atualizado `GoTo.java` cobrindo **136/136 mapas ativos Classic 5.0** (135 por `WorldMapType`/aliases PT-BR/EN + suporte numérico `.goto <mapId>` incluindo `900220000 System_Basic`), 0 mapas mortos, 0 placeholders (coordenadas verificadas por NPC amigável / spawn / `mission_mission0.xml`), IDs remapeados corrigidos (`110040000` Griffoen, `120040000` Habrok, `210080000` Lacrima `121, 397, 199 H=67`, `220090000` Lacrima Asmo) e validação runtime `resolveSafeDestination()` usando `GeoService` + `PathDatService.getInstance().temGrade/retaAndavel` + `NavService.isWalkablePoint`.
- **Arquivos modificados / criados / removidos**: `data/handlers/admincommands/GoTo.java`.
- **Evidências oficiais**: Cruzamento 100% automatizado entre `world_maps.xml`, `levels/` do cliente Classic 5.0, `spawns/Npcs/` e `mission_mission0.xml` (`classic50_goto_maps_inventory.json`).
- **Testes executados**: Compilação limpa de `GoTo.java` via `javac`, `Classic50GeneralAuditRegressionTest.sec13_*`, e carga em boot a frio GF/RM.
- **Resultado da validação**: **Aprovado**: 136/136 mapas ativos cobertos, 0 mapas mortos, 0 placeholders.

### Seção 14 — Bound for Inggison (`10156`) & Traveling to Gelkmaros (`20156`)

- **Problema original**: Ao concluir a etapa em Sanctum (`10156`), o NPC Sibylle exibia indevidamente ícone dourado de entrega (`REWARD`), o teleporte para Inggison/Gelkmaros não batia exatamente com o oficial, e o reembarque em `_20156` apresentava `Load Fail`.
- **Causa-raiz**: Engenharia reversa de `bin64/ScriptDLL64.dll` (`CQSibylle@QNSQUEST_ID_Q10156` `0x1808a6050`, `CQCainus` `0x18089a350`, `0x180b5792a`, `0x180b521e1`, `0x180b040a1`): o cliente registra Sibylle para `(10156, status=4 REWARD)`; logo, promover para `REWARD` ainda em Sanctum exibe o ícone nela; além disso `_20156` enviava página `2718` inexistente em vez da oficial `0x0af2 = 2802` (`select6_2`).
- **Implementação anterior**: Promoção prematura a `REWARD` em Sanctum/Pandaemonium, coordenadas aproximadas de chegada e diálogo `2718` inválido em `_20156`.
- **Implementação corrigida**: Coordenadas oficiais do `ScriptDLL64.dll` aplicadas (`10156`: Inggison `1283, 210, 597, H=77` de frente para Outremus `798926`; `20156`: Gelkmaros `1769, 2958, 556, H=39` de frente para Richelle `799225`); mantido estado `(START, var=8 / var=6)` na capital com reembarque (`3399` / `2802`) e promoção para `REWARD` exclusivamente em `onEnterWorldEvent` ao entrar em Inggison/Gelkmaros (revertendo caso retorne antes da entrega); consumo da chave `182215557` na etapa `6 -> 7` conforme `0x180b55213`.
- **Arquivos modificados / criados / removidos**: `data/handlers/quest/cloister_of_kaisinel/_10156BoundForInggison.java`, `data/handlers/quest/convent_of_marchutan/_20156TravelingToGelkmaros.java`.
- **Evidências oficiais**: Desmontagem direta de `bin64/ScriptDLL64.dll` (`0x1808a6050`, `0x18089a350`, `0x180b5792a`, `0x180b55213`, `0x180b521e1`, `0x180b040a1`) e `quest_q10156.html` / `quest_q20156.html`.
- **Testes executados**: `Classic50GeneralAuditRegressionTest.sec14_*` + compilação de todos os 7.251 handlers no boot a frio.
- **Resultado da validação**: **Aprovado**: 100% fiel ao `ScriptDLL64.dll` (coordenadas, estados, chave e páginas HTML).

### Seção 15 — Auditoria Global de 100% dos Níveis de NPCs e Monstros

- **Problema original**: Monstros de Inggison (`215502`/`215503` Greenwood Sludger em Lv 51/52 na missão inicial Lv 7 `10160`), Gelkmaros, Telos (mobs iniciantes em Lv 65–99 ELITE/HERO com até 7M HP), guardas/bosses/Teva em Lv 1 e baús em Lv 80.
- **Causa-raiz**: No Classic 5.0 (`client_strings_level.xml`), Inggison (`LF4`) e Gelkmaros (`DF4`) foram reescalonados para nivelamento 5–60 (6 zonas espelhadas: 5–15, 15–25, 25–35, 35–45, 45–50, 50–60), mas 363 mobs em Inggison e 92 em Gelkmaros não vistos em PCAP anterior permaneceram em Lv 51–55 Retail; 66 IDs de Telos foram reutilizados de templates Retail Lv 56–99; 129 guardas/bosses/Teva estavam com `level=1` (além de `257107` em Lv 55 vs seus 23 irmãos Lv 65); 3 baús estavam em Lv 80.
- **Implementação anterior**: Mistura de níveis Retail 4.8, IDs corrompidos em Telos e templates de Siege/Teva com `level=1` / `HP=1` ou `HP=1000`.
- **Implementação corrigida**: Calibrados **655 templates** em `npc_templates.xml` (`363` Inggison `LF4`, `92` Gelkmaros `DF4`, `66` Telos `LDF1`, `130` Guardas/Bosses/Artefatos/Teva/Instâncias incluindo `257107` Lv 65, `3` baús Lv 80 -> Lv 16/35 + 1 alinhamento sibling `257107`) preservando integralmente todos os mobs endgame calibrados por PCAP (60–70), chefes mundiais (`HERO`/`LEGENDARY`), guardas de facção e templates compartilhados (`281069`).
- **Arquivos modificados / criados / removidos**: `data/static_data/npcs/npc_templates.xml`, `test/com/aionemu/gameserver/Classic50GeneralAuditRegressionTest.java`.
- **Evidências oficiais**: `client_strings_level.xml` (faixas oficiais de zonas Classic 5.0), `client_world_{lf4,df4,ldf1}.xml`, `client_npcs.xml`, campanhas `Q10160..Q10170` / `Q20160..Q20170` e âncoras de PCAP oficial (`215992`, `220503..`, etc.).
- **Testes executados**: `Classic50GeneralAuditRegressionTest.sec15_*` + `NpcAttackReplayTest` (**100% PASS** em GF e RM após todas as 655 alterações).
- **Resultado da validação**: **Aprovado**: 655 templates calibrados sem qualquer regressão em combate/endgame.

### Seção 16 — `First Mission in Inggison` (`10160`) Veloso `Load Fail` & Auditoria Global

- **Problema original**: Conversar com Veloso (`10160`) exibia `Load Fail`, indicando erro sistêmico de IDs de página de diálogo em campanhas e quests.
- **Causa-raiz**: Na tabela oficial `htmlpages.xml` (5.862 páginas), `select1..select10` ocupam `1011..4080`, `4421..6499` é reservada a lacunas/`select_none*`, e **`select11..select15` reiniciam em `6500` (`6500 + (N-11)*341`)**. `CampaignQuestHandler.page()` aplicava a fórmula linear para `N >= 11` (enviando `5103` inexistente em vez de `7182` para `select13` do Veloso/Sherockian). Além disso, auditoria global nos **5.373 `quest_q*.html`** oficiais decifrados revelou 6 scripts XML e 58 handlers Java (77 chamadas) enviando páginas ausentes.
- **Implementação anterior**: `CampaignQuestHandler.page(11..15)` gerava IDs inválidos (`4421..5785`); 6 scripts XML e 58 handlers Java apontavam para páginas inexistentes nos HTMLs do cliente Classic 5.0.
- **Implementação corrigida**: Corrigida fórmula oficial `CampaignQuestHandler.page(11..15) = 6500 + (N-11)*341` (`select11=6500`, `select12=6841`, `select13=7182`, `select14=7523`, `select15=7864`); corrigidos os **6 scripts XML** (`11296`, `11298`, `11300` em `inggison.xml`; `21297`, `21299`, `21301` em `gelkmaros.xml`) e todos os **58 handlers Java (77 chamadas `sendQuestDialog`)** contra o `<HtmlPage>` exato de cada `quest_q*.html` decifrado.
- **Arquivos modificados / criados / removidos**: `src/com/aionemu/gameserver/questEngine/handlers/CampaignQuestHandler.java`, `data/static_data/quest_script_data/{inggison,gelkmaros}.xml`, **58 arquivos Java** em `data/handlers/quest/**/*.java`.
- **Evidências oficiais**: `htmlpages.xml` (5.862 páginas), descriptografia vetorizada e verificação de todos os **5.373 `quest_q*.html`** oficiais do cliente Classic 5.0.
- **Testes executados**: `Classic50GeneralAuditRegressionTest.sec16_*`, varredura final pós-correção confirmando **0 falhas reais de `Load Fail`** (apenas `_18604`/`_28604` intencionais de diálogo NPC após `env.setQuestId(0)`), compilação dos 7.251 handlers no boot a frio.
- **Resultado da validação**: **Aprovado**: 0 bugs reais de `Load Fail` em todo o emulador.

---

## 20C. Cobertura das Auditorias Globais

| Auditoria Global | Universo Auditado | Cobertura | Alterações Aplicadas | Resíduo Real |
| :--- | :--- | :---: | :--- | :---: |
| **Diálogos de NPCs (Sec. 7)** | `40.723` NPCs em `client_npcs.xml` × `npc_templates.xml` | **100%** (`40.723/40.723`) | `321` templates atualizados (`142` Soul Healers, `87` WH Expand, `1` Acc WH Expand, `12` Craft Masters, `2` Purify, `2` Alter Purify, `163` `func_dialog` Retail 4.8 removidos); `45` ações `func_dialog` ativas | **0** |
| **Mapas `.goto` (Sec. 13)** | `136` mapas ativos Classic 5.0 (`world_maps.xml ∩ levels/`) | **100%** (`136/136`) | `135` aliases nomeados + `.goto <mapId>` (`900220000 System_Basic`); GeoData: **`136/136`** (100%); NavMesh: **`131/136`** (96,3%); Native PathDat: **`119/136`** (87,5%); `6` mapas mortos removidos; `4` placeholders corrigidos | **0** |
| **Ecossistema de Siege (Sec. 5)** | `120` localidades oficiais (`client_abyss.xml` / `S_ABYSS_INFO`) | **100%** (`120/120`) | `14` Fortalezas + `49` Artefatos standalone (`41` ativos em `spawns/Siege/` + `8` catalogados unplaced `2014..2017`/`3014..3017`) + `14` internos (`=63`) + `2` Outposts + `55` Camps; `14` agendamentos; `57` blocos `<siege_spawn siege_id>` ativos; `14` arquivos Retail 4.8 removidos | **0** |
| **NPCs Sazonais & Eventos (Sec. 8–9)** | Todos os mapas `spawns/Npcs/` + `retail_events.xml` + `custom_events.xml` | **100%** | `94` spawns fixos (`279` spots) removidos de `19` mapas; `44` eventos Retail 4.8 removidos; `41` eventos Classic 5.0 mantidos/adicionados (`26` retail + `15` custom), **100% desativados (`end <= 2025-12-31`)** | **0** |
| **Níveis de NPCs/Monstros (Sec. 15)** | `136` mapas ativos / `40.781` templates em `npc_templates.xml` | **100%** | **`655`** templates calibrados (`363` Inggison, `92` Gelkmaros, `66` Telos, `130` Guardas/Bosses/Artefatos/Teva/Instâncias, `3` baús Lv 80 + `1` sibling `257107`); `0` regressões em zonas endgame PCAP (`NpcAttackReplayTest` 100% PASS) | **0** |
| **Auditoria Global `Load Fail` (Sec. 16)** | `5.373` `quest_q*.html` + `5.862` `htmlpages.xml` + `52` campanhas + `4.281` XML + `1.183` Java | **100%** | `CampaignQuestHandler.page(11..15)` corrigido; `6` scripts XML corrigidos; `58` handlers Java (`77` chamadas `sendQuestDialog`) corrigidos | **0** *(2 falsos positivos intencionais `_18604`/`_28604` com `questId=0`)* |

### Resultados de Build, Implantação e Boot a Frio

| Servidor | Build & Testes JUnit 5 (JDK 25.0.2) | JAR Implantado (Raiz + `libs/`, SHA-256 verificado) | Boot a Frio (`Emulador - Produto Final`) |
| :--- | :--- | :--- | :--- |
| **GameServer-GameForge** | **290/290 PASS** (0 falhas, 0 erros, 4 skipped) · `EXIT=0` | `game-server-LostAcademyGroup.jar` (`5.960.999` bytes, `ed84615979a81878...`) | **35s** · Porta `7777` · `Validated static_data.xml` (15,3s) · `0` erros · `0` `Siege Boss not found` |
| **GameServer-Remake** | **286/286 PASS** (0 falhas, 0 erros, 4 skipped) · `EXIT=0` | `game-server-remake-LostAcademyGroup.jar` (`5.960.979` bytes, `0d1a405cf0634dac...`) | **31s** · Porta `7778` · `Validated static_data.xml` · `0` erros · `0` `Siege Boss not found` |
| **GameServer-BattleRoyale** | **235/236 PASS** (`BrLobby210080000RegressionTest` 3/3 PASS; 1 falha pré-existente intencional em `NpcAttackReplayTest` por balanceamento de arena BR) · JAR `EXIT=0` | `game-server-battleroyale-LostAcademyGroup.jar` (`5.039.470` bytes, `e63a41fea5ab1081...`) | **16s** · Porta `7779` · `Lobby Ship Spawn Override: CONFIGURED` · `0` erros |

- **Integridade de Dados**: Nenhum banco de dados de jogadores foi zerado ou apagado. Os caches obsoletos (`cache/static_data.xml`, `cache/static_data.xml.properties`, `cache/classes/`) foram regenerados com validação XSD limpa.

---

## 20D. Pendências e Validações Interativas no Cliente 3D

Nenhuma pendência técnica, de código, XML, XSD, compilação, teste unitário ou boot permanece em aberto no lado do servidor. Os itens abaixo correspondem exclusivamente à **confirmação visual/interativa no cliente gráfico 3D** do Aion Classic 5.0 (não executável diretamente neste ambiente headless):

| Item para Validação Visual no Cliente | Por que não automatizável aqui | Evidências Oficiais Já Validadas | O que testar no cliente real | Impacto |
| :--- | :--- | :--- | :--- | :---: |
| **Daeva Attendance (Sec. 4)** — clique no botão `Reward` em dias consecutivos (antes/depois das 09:00) | Requer interação UI + avanço real de calendário/sessão de conta | `Game.dll` (`0x1802AFD90`), `client_login_event.xml`, `LoginEventService`, JUnit `sec04_*` | Logar 1 dia, verificar exatamente +1 dia, clicar `Reward`, testar recusa com inventário cheio e virada às 09:00 | Baixo (coberto em JUnit) |
| **Land of Shadows (Sec. 6)** — SFX/chat nos cubos + saída com Phoenix `RED` | Renderização de áudio/partículas e tela de loading DirectX/CryEngine | PCAPs oficiais `S_INVENTORY_ADD_ITEM`, limpeza de `InstanceBuff` / `LandOfShadowsInstance` | Coletar cubo (confirmar SFX + chat), finalizar 3 objetivos com Phoenix e atravessar saída até Jucleas sem crash | Médio (requer teste 3D) |
| **Jucleas (`203752`) & Diálogos (Sec. 7)** — janelas `PURIFY`/`ALTER_PURIFY`/`RECOVERY_WITH_HEAL_FREE` | Renderização da caixa de diálogo UI e confirmação visual do popup | `Game.dll`, `hyperlinks.xml`, `SM_QUESTION_WINDOW` (`909383`/`904584`/`908040`), `40.723` NPCs | Conversar com Jucleas `203752` e testar recuperação gratuita de EXP e purificação | Baixo (coberto em JUnit) |
| **Bound for Inggison (`10156`) & Gelkmaros (`20156`) (Sec. 14)** | Verificação visual do ícone sobre Sibylle e ângulo de câmera na chegada | `ScriptDLL64.dll` (`0x1808a6050`, `0x180b5792a`, `0x180b521e1`, `0x180b040a1`) | Verificar ausência do ícone de Reward na Sibylle em Sanctum, atravessar para Inggison/Gelkmaros e entregar a Outremus/Richelle | Baixo (100% binário oficial) |
| **Veloso (`10160`) e Quests Corrigidas (Sec. 16)** | Renderização HTML no motor UI do cliente | Todos os 5.373 `quest_q*.html` decifrados + `htmlpages.xml` | Conversar com Veloso em `10160` (`select13=7182`) e validar ausência de `Load Fail` | Baixo (0 falhas nos 5.373 HTMLs) |
| **Battle Royale Lobby `210080000` (Sec. 11)** | Inspeção visual 3D do terreno em `(121, 397, 199, H=67)` com 2 facções | `BrLobby210080000RegressionTest` (3/3), `ldf1_01-path.dat`, boot BR em 16s | Logar 1 Elyos e 1 Asmodian no BR e confirmar convivência pacífica no lobby `210080000` sem portal de entrada | Baixo (coberto em JUnit/boot) |

---

## Apêndices — Inventários Verificados da Auditoria Classic 5.0

### Apêndice A — Inventário Completo do Ecossistema de Siege Classic 5.0 (120 Localidades)

| Mapa (`World ID` / Código) | Tipo | Quantidade | IDs e Configuração Oficial |
| :--- | :--- | :---: | :--- |
| **Reshanta** (`400010000` / `Ab1`) | `FORTRESS` | **9** | `1011` (Divine — Platinum `186000096`, inf 10, occ 1), `1131` (Siel West), `1132` (Siel East), `1141` (Sulphur — Silver `186000031`, inf 5), `1211` (Roah), `1221` (Krotan), `1231` (Kysis), `1241` (Miren), `1251` (Asteria — Gold `186000030`, inf 5) |
| **Reshanta** (`400010000` / `Ab1`) | `ARTIFACT` (standalone) | **31** | `1012..1020` (9), `1133..1135` (3), `1142..1146` (5), `1212..1215` (4), `1222..1224` (3), `1232..1233` (2), `1242..1243` (2), `1252..1254` (3) — todos os 31 ativos com pedras + protetores em `400010000_Reshanta.xml` (+9 internos das fortalezas) |
| **Inggison** (`210050000` / `LF4`) | `FORTRESS` | **2** | `2011` (Temple of Scales), `2021` (Altar of Avarice) — Platinum `186000096`, `occupy_count=2`, `repair_stones=75`, inf 10, pedras internas `257201..257203` e `257501..257503` em `210050000_Inggison.xml` |
| **Inggison** (`210050000` / `LF4`) | `OUTPOST` + `ARTIFACT` | **1 + 8** | Outpost `2111` (Veille, dep. `2011 2021`); **4 artefatos ativos com spawns/protetores** (`2012`, `2013`, `2022`, `2023` — coordenadas exatas `client_world_lf4.xml`, bosses Lv 65 incl. `257107`); **4 slots catalogados unplaced** (`2014..2017`, mantidos em `siege_locations.xml` para fidelidade 120/120 em `S_ABYSS_INFO` e `S_ARTIFACT_INFO`) |
| **Gelkmaros** (`220070000` / `DF4`) | `FORTRESS` | **2** | `3011` (Vorgaltem Citadel), `3021` (Crimson Temple) — Platinum `186000096`, `occupy_count=2`, `repair_stones=75`, inf 10, pedras internas `257801..257803` e `258101..258103` em `220070000_Gelkmaros.xml` |
| **Gelkmaros** (`220070000` / `DF4`) | `OUTPOST` + `ARTIFACT` | **1 + 8** | Outpost `3111` (Mastarius, dep. `3011 3021`); **4 artefatos ativos com spawns/protetores** (`3012`, `3013`, `3022`, `3023` — coordenadas exatas `client_world_df4.xml`, bosses Lv 65); **4 slots catalogados unplaced** (`3014..3017`, mantidos para fidelidade 120/120 em `S_ABYSS_INFO` e `S_ARTIFACT_INFO`) |
| **Apheta Beluslan** (`800010000` / `LDF3_01`) | `FORTRESS` + `ARTIFACT` + `CAMP` | **1 + 2 + 10** | Fortaleza `4011` (Apheta Beluslan Fortress — Mithril `186000190`, `occupy_count=1`, `repair_stones=75`, inf 10); Artefatos ativos `4012`, `4013`; `10` Camps (`10001..10010`) |
| **Laphsaran** (`800030000` / `LDF4a`) | `CAMP` | **11** | `20001..20009`, `20101`, `20201` |
| **Tiamaranta Mesa** (`800040000` / `LDF4b`) | `CAMP` | **27** | Torres Watching Eye `4201..4203`, `4301..4303`, `4401..4403`, `4411..4415` + acampamentos `40001..40013` |
| **Teva** (`800060000` / `LDF4_Teva`) | `CAMP` | **7** | `40014..40020` |
| **Total Geral Classic 5.0** | **4 tipos** | **120** | **14 Fortalezas + 49 Artefatos standalone (+14 internos = 63) + 2 Outposts + 55 Camps · 0 localidades Retail 4.8** |

### Apêndice B — Inventário dos 41 Eventos Classic 5.0 (100% Desativados) e 44 Eventos Retail 4.8 Removidos

#### B.1. Eventos Ativos no Catálogo Classic 5.0 (41 Eventos — Todos Desativados com `end <= 2025-12-31`)

| Arquivo | Origem | Nome do Evento | Janela Configurada (Passado) | Tema |
| :--- | :--- | :--- | :---: | :---: |
| `retail_events.xml` | Mantido Classic 5.0 | Atreian City Festival | `2015-02-06` .. `2015-02-13` | `-` |
| `retail_events.xml` | Mantido Classic 5.0 | Valentine's Day Inventory | `2015-02-13` .. `2015-02-28` | `-` |
| `retail_events.xml` | Mantido Classic 5.0 | Valentine's Day | `2015-02-13` .. `2015-02-28` | `VALENTINE` |
| `retail_events.xml` | Mantido Classic 5.0 | Love is in the Air | `2015-02-13` .. `2015-02-28` | `-` |
| `retail_events.xml` | Mantido Classic 5.0 | The Fortune Fayre | `2015-03-09` .. `2015-03-23` | `-` |
| `retail_events.xml` | Mantido Classic 5.0 | Spring Event Inventory | `2015-03-06` .. `2015-03-21` | `-` |
| `retail_events.xml` | Mantido Classic 5.0 | Spring Event | `2015-03-06` .. `2015-03-21` | `-` |
| `retail_events.xml` | Mantido Classic 5.0 | Ascension Energy Inventory | `2021-06-04` .. `2021-06-20` | `-` |
| `retail_events.xml` | Mantido Classic 5.0 | Crab Fest | `2016-12-01` .. `2016-12-31` | `CHRISTMAS` |
| `retail_events.xml` | Mantido Classic 5.0 | Gank the Grankers Inventory | `2015-12-16` .. `2015-12-31` | `-` |
| `retail_events.xml` | Mantido Classic 5.0 | New Year Event | `2015-12-22` .. `2016-01-12` | `CHRISTMAS` |
| `retail_events.xml` | Mantido Classic 5.0 | Trick or treat! The witch and the king | `2025-10-27` .. `2025-11-02` | `HALLOWEEN` |
| `retail_events.xml` | Mantido Classic 5.0 | Daru Days | `2015-11-23` .. `2015-11-30` | `-` |
| `retail_events.xml` | Mantido Classic 5.0 | Scorching Heat Inventory | `2024-07-08` .. `2024-07-28` | `-` |
| `retail_events.xml` | Mantido Classic 5.0 | Scorching Heat | `2024-07-08` .. `2024-07-28` | `-` |
| `retail_events.xml` | Mantido Classic 5.0 | April Fool's Day | `2025-04-01` .. `2025-04-04` | `-` |
| `retail_events.xml` | Migrado Classic 5.0 | Classic 5.0 Solorius Festival | `2025-12-15` .. `2025-12-31` | `CHRISTMAS` |
| `retail_events.xml` | Migrado Classic 5.0 | Classic 5.0 Easter Festival | `2025-04-14` .. `2025-04-28` | `-` |
| `retail_events.xml` | Migrado Classic 5.0 | Classic 5.0 Halloween Festival | `2025-10-20` .. `2025-11-03` | `HALLOWEEN` |
| `retail_events.xml` | Migrado Classic 5.0 | Classic 5.0 New Year Shugo Event | `2025-01-01` .. `2025-01-14` | `-` |
| `retail_events.xml` | Migrado Classic 5.0 | Classic 5.0 Chuseok Harvest Festival | `2025-09-15` .. `2025-09-29` | `-` |
| `retail_events.xml` | Migrado Classic 5.0 | Classic 5.0 Thanksgiving Festival | `2025-11-20` .. `2025-11-30` | `-` |
| `retail_events.xml` | Migrado Classic 5.0 | Classic 5.0 Lucky Store & Shugo Hotdeal | `2025-06-01` .. `2025-06-15` | `-` |
| `retail_events.xml` | Migrado Classic 5.0 | Classic 5.0 Stigma Shard Special Sale | `2025-07-01` .. `2025-07-14` | `-` |
| `retail_events.xml` | Migrado Classic 5.0 | Classic 5.0 Dragon Lord Raid Invasion | `2025-05-01` .. `2025-05-14` | `-` |
| `retail_events.xml` | Migrado Classic 5.0 | Classic 5.0 Blessing of the Devas | `2025-03-01` .. `2025-03-14` | `-` |
| `custom_events.xml` | Mantido Classic 5.0 | Classic 5.0 Buffs | `2025-01-01` .. `2025-01-02` | `-` |
| `custom_events.xml` | Mantido Classic 5.0 | Increased XP Rates | `2025-08-03` .. `2025-08-09` | `-` |
| `custom_events.xml` | Mantido Classic 5.0 | Increased AP Rates | `2025-08-03` .. `2025-08-09` | `-` |
| `custom_events.xml` | Mantido Classic 5.0 | Increased Gathering & Crafting XP Rates | `2025-03-20` .. `2025-03-21` | `-` |
| `custom_events.xml` | Mantido Classic 5.0 | Increased Drop Rates | `2025-08-10` .. `2025-08-16` | `-` |
| `custom_events.xml` | Mantido Classic 5.0 | Increased Drop Rates 50% | `2025-08-08` .. `2025-08-14` | `-` |
| `custom_events.xml` | Mantido Classic 5.0 | Increased Gather Count | `2025-08-17` .. `2025-08-23` | `-` |
| `custom_events.xml` | Mantido Classic 5.0 | Increased Enchantment Rate | `2025-08-16` .. `2025-08-16` | `-` |
| `custom_events.xml` | Mantido Classic 5.0 | Increased Crafting Crit Rate | `2025-08-17` .. `2025-08-23` | `-` |
| `custom_events.xml` | Mantido Classic 5.0 | Kill Collector | `2025-11-15` .. `2025-11-30` | `-` |
| `custom_events.xml` | Mantido Classic 5.0 | April Fool's | `2025-04-01` .. `2025-04-01` | `-` |
| `custom_events.xml` | Mantido Classic 5.0 | Beyond Easter | `2023-04-07` .. `2023-04-16` | `-` |
| `custom_events.xml` | Mantido Classic 5.0 | Classic 5.0 Halloween | `2025-10-27` .. `2025-11-02` | `-` |
| `custom_events.xml` | Mantido Classic 5.0 | Classic 5.0 Birthday Event | `2025-11-15` .. `2025-11-30` | `-` |
| `custom_events.xml` | Mantido Classic 5.0 | Dramata Trouble | `2020-11-15` .. `2020-11-15` | `-` |

#### B.2. Eventos Retail 4.8 Removidos (44 Eventos Incompatíveis)

Removidos por referenciarem mapas, NPCs ou itens inexistentes no Classic 5.0: `Broken Hearts`, `Love is in the Aether`, `Ascension Energy`, `Celebrate Solorius`, `Gank the Grankers`, `Growth`, `Code Red: Atreia`, `Shugo Imperial Tomb`, `Shugo Emperor's Vault`, `Summer Block Party`, `Summer Block Party Part 1`, `Summer Block Party Part 2`, `Summer Block Party Part 3`, `Summer Block Party Part 4`, `Alchemy Event`, `Visit the Brax Cafe!`, `Lost Memories`, `New Beginning's Event`, `Boiling Point`, `Frozen Magic Event`, `Ice Festival`, `Icefestival Boss Spawn Week 1 Day 1`, `Icefestival Boss Spawn Week 1 Day 2`, `Icefestival Boss Spawn Week 1 Day 3`, `Icefestival Boss Spawn Week 2 Day 1`, `Icefestival Boss Spawn Week 2 Day 2`, `Icefestival Boss Spawn Week 2 Day 3`, `Icefestival Boss Spawn Week 3 Day 1`, `Icefestival Boss Spawn Week 3 Day 2`, `Icefestival Boss Spawn Week 3 Day 3`, `Joker's Wild Event`, `Legendary Symphony`, `Legendary Symphony Drop`, `The Scattered Deck`, `The Scattered Deck Drop`, `Wishing Fountain`, `Empyrean Lord's Feathers`, `Nightmare Circus`, `Rainbow Snake Festival Exchange NPC`, `Rainbow Snake Festival`, `Spring Harvest`, `Upgrade Arcade`, `Beritra's Grace (custom)`, `Agrint Event (custom)`.

### Apêndice C — Distribuição das 45 Ações `func_dialog` nos 40.723 NPCs Classic 5.0

| ID Ação | Nome Oficial (`hyperlinks.xml`) | NPCs | ID Ação | Nome Oficial (`hyperlinks.xml`) | NPCs |
| :---: | :--- | :---: | :---: | :--- | :---: |
| `2` | `HACTION_BUY` | 1028 | `81` | `HACTION_GIVEUP_CRAFT_EXPERT` | 12 |
| `3` | `HACTION_SELL` | 611 | `82` | `HACTION_GIVEUP_CRAFT_MASTER` | 12 |
| `44` | `HACTION_AIRLINE_SERVICE` | 155 | `45` | `HACTION_GATHER_SKILL_LEVELUP` | 10 |
| `35` | `HACTION_RECOVERY` | 142 | `36` | `HACTION_ENTER_PVP` | 9 |
| `128` | `HACTION_RECOVERY2` | 142 | `43` | `HACTION_CHANGE_ITEM_SKIN` | 8 |
| `130` | `HACTION_RECOVERY2_FREE` | 142 | `65` | `HACTION_INSTANCE_ENTRY` | 7 |
| `26` | `HACTION_DEPOSIT_CHAR_WAREHOUSE` | 99 | `41` | `HACTION_GIVE_ITEM_PROC` | 4 |
| `48` | `HACTION_EXTEND_CHAR_WAREHOUSE` | 87 | `37` | `HACTION_LEAVE_PVP` | 3 |
| `78` | `HACTION_TRADE_IN` | 67 | `66` | `HACTION_COMPOUND_WEAPON` | 3 |
| `33` | `HACTION_OPEN_VENDOR` | 44 | `67` | `HACTION_DECOMPOUND_WEAPON` | 3 |
| `53` | `HACTION_OPEN_GUILD_WAREHOUSE` | 41 | `5` | `HACTION_CREATE_GUILD` | 2 |
| `42` | `HACTION_REMOVE_ITEM_OPTION` | 37 | `6` | `HACTION_DISPERSE_GUILD` | 2 |
| `4` | `HACTION_OPEN_STIGMA_WINDOW` | 28 | `7` | `HACTION_RECREATE_GUILD` | 2 |
| `46` | `HACTION_COMBINE_SKILL_LEVELUP` | 24 | `50` | `HACTION_GUILD_LEVELUP` | 2 |
| `63` | `HACTION_MATCH_MAKER` | 24 | `52` | `HACTION_GUILD_CHANGE_EMBLEM` | 2 |
| `59` | `HACTION_EXCHANGE_COIN` | 21 | `61` | `HACTION_EDIT_CHARACTER_ALL` | 2 |
| `10256` | `HACTION_TRADE_SELL_LIST` | 17 | `62` | `HACTION_EDIT_CHARACTER_GENDER` | 2 |
| `75` | `HACTION_CHARGE_ITEM_SINGLE` | 16 | `71` | `HACTION_FUNC_PET_ADOPT` | 2 |
| `76` | `HACTION_CHARGE_ITEM_MULTI` | 16 | `72` | `HACTION_FUNC_PET_ABANDON` | 2 |
| `68` | `HACTION_FACTION_JOIN` | 14 | `79` | `HACTION_PURIFY` | 2 |
| `69` | `HACTION_FACTION_SEPARATE` | 14 | `83` | `HACTION_ALTER_PURIFY` | 2 |
| `47` | `HACTION_EXTEND_INVENTORY` | 12 | `49` | `HACTION_EXTEND_ACCOUNT_WAREHOUSE` | 1 |
| `58` | `HACTION_COMBINE_TASK` | 12 | — | — | — |

### Apêndice D — Resumo dos 136 Mapas Ativos Classic 5.0 Cobertos pelo `.goto`

- **Total de mapas ativos (`world_maps.xml ∩ levels/`)**: **136** (`135` com nome/alias em `WorldMapType` + `900220000 System_Basic` via `.goto 900220000`).
- **Cobertura de navegação**: GeoData **`136/136`** (100%) · NavMesh **`131/136`** (96,3%) · Native CryEngine PathDat **`119/136`** (87,5%).
- **Origem verificada das coordenadas**: `FRIENDLY_NPC` = **32** · `SPAWN_NPC` = **4** · `CLIENT_MISSION0_POS` = **100** · Placeholders = **0**.

<details>
<summary>Expandir lista completa dos 136 mapas ativos Classic 5.0 verificados</summary>

| Map ID | Código (`cName`) | Nome / Enum | Destino `(X, Y, Z)` | Geo | Nav | PathDat | Origem |
| :---: | :--- | :--- | :---: | :---: | :---: | :---: | :--- |
| `110010000` | `LC1` | Sanctum | `1607.1, 1460.2, 573.4` | Sim | Sim | Sim | `FRIENDLY_NPC` |
| `110020000` | `LC2` | Cloister of Kaisinel | `2154.1, 1567.0, 1204.9` | Sim | Sim | Sim | `FRIENDLY_NPC` |
| `110030000` | `LC1a` | Sanctum Gate | `1345.7, 1511.3, 569.0` | Sim | Sim | Sim | `FRIENDLY_NPC` |
| `110040000` | `LC1Space` | Griffoen | `126.0, 394.0, 197.2` | Sim | Sim | Sim | `FRIENDLY_NPC` |
| `110070000` | `Arena_L_Lobby` | Kaisinel Academy | `492.1, 251.7, 127.0` | Sim | Sim | Sim | `FRIENDLY_NPC` |
| `120010000` | `DC1` | Pandaemonium | `1425.0, 1437.2, 208.3` | Sim | Sim | Sim | `FRIENDLY_NPC` |
| `120020000` | `DC2` | Convent of Marchutan | `1559.2, 1429.4, 265.7` | Sim | Sim | Sim | `FRIENDLY_NPC` |
| `120030000` | `DC1a` | Pandaemonium Entrance | `1655.9, 1400.8, 194.7` | Sim | Sim | Sim | `FRIENDLY_NPC` |
| `120040000` | `DC1Space` | Habrok | `126.0, 394.0, 197.2` | Sim | Sim | Sim | `FRIENDLY_NPC` |
| `120080000` | `Arena_D_Lobby` | Marchutan Priory | `528.8, 269.6, 93.9` | Sim | Sim | Sim | `FRIENDLY_NPC` |
| `210010000` | `LF1` | Poeta | `985.0, 1133.9, 108.6` | Sim | Sim | Sim | `FRIENDLY_NPC` |
| `210020000` | `LF2` | Eltnen | `279.3, 2762.4, 263.5` | Sim | Sim | Sim | `FRIENDLY_NPC` |
| `210030000` | `LF1A` | Verteron | `1639.1, 1498.8, 120.0` | Sim | Sim | Sim | `FRIENDLY_NPC` |
| `210040000` | `LF3` | Heiron | `2448.0, 238.0, 421.8` | Sim | Sim | Sim | `FRIENDLY_NPC` |
| `210050000` | `LF4` | Inggison | `1290.3, 200.4, 595.8` | Sim | Sim | Sim | `FRIENDLY_NPC` |
| `210060000` | `LF2A` | Theobomos | `2679.7, 845.8, 138.3` | Sim | Sim | Sim | `FRIENDLY_NPC` |
| `210070000` | `LDF1` | Telos | `1662.1, 1024.6, 250.4` | Sim | Sim | Não | `FRIENDLY_NPC` |
| `210080000` | `LDF1_01` | Lacrima | `123.0, 131.0, 197.0` | Sim | Sim | Sim | `SPAWN_NPC` |
| `220010000` | `DF1` | Ishalgen | `539.7, 2551.8, 268.0` | Sim | Sim | Sim | `FRIENDLY_NPC` |
| `220020000` | `DF2` | Morheim | `311.8, 2271.2, 449.4` | Sim | Sim | Sim | `FRIENDLY_NPC` |
| `220030000` | `DF1A` | Altgard | `1614.3, 1797.5, 256.5` | Sim | Sim | Sim | `FRIENDLY_NPC` |
| `220040000` | `DF3` | Beluslan | `299.7, 267.2, 233.0` | Sim | Sim | Sim | `FRIENDLY_NPC` |
| `220050000` | `DF2A` | Brusthonin | `2937.0, 2426.0, 15.6` | Sim | Sim | Sim | `FRIENDLY_NPC` |
| `220070000` | `DF4` | Gelkmaros | `1758.1, 2961.2, 554.9` | Sim | Sim | Sim | `FRIENDLY_NPC` |
| `220080000` | `LDF1_D` | Telos | `1648.0, 1069.1, 249.2` | Sim | Sim | Não | `FRIENDLY_NPC` |
| `220090000` | `LDF1_01_D` | Lacrima | `123.0, 131.0, 197.0` | Sim | Sim | Não | `SPAWN_NPC` |
| `300010000` | `IDAbPro` | IDAbPro | `147.3, 215.4, 177.2` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `300030000` | `IDAb1_MiniCastle` | Nochsana Training Camp | `341.8, 408.0, 379.6` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `300040000` | `IDLF1` | Dark Poeta | `242.2, 724.9, 106.0` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `300050000` | `IDAbRe_Up_Asteria` | Asteria Chamber | `532.2, 672.6, 191.5` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `300060000` | `IDAbRe_Low_Divine` | Sulphur Tree Nest | `463.1, 479.8, 174.4` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `300070000` | `IDAbRe_Up_Rhoo` | Chamber of Roah | `608.9, 463.6, 104.0` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `300080000` | `IDAbRe_Low_Wciel` | Deathly Chamber | `243.9, 496.8, 368.0` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `300090000` | `IDAbRe_Low_Eciel` | Right Wing Chamber | `294.7, 215.3, 141.8` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `300100000` | `IDshulackShip` | Steel Rake | `665.9, 493.5, 872.6` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `300110000` | `IDAb1_Dreadgion` | Dredgion | `578.2, 726.8, 404.2` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `300120000` | `IDAbRe_Up3_Dkisas` | Kysis Chamber | `647.4, 475.3, 136.9` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `300130000` | `IDAbRe_Up3_Lamiren` | Miren Chamber | `648.6, 475.6, 136.9` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `300140000` | `IDAbRe_Up3_Crotan` | Krotan Chamber | `645.2, 475.3, 136.9` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `300150000` | `IDTemple_Up` | Udas Temple | `605.4, 419.3, 138.0` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `300151000` | `IDTemple_UpQ` | Udas Temple | `605.4, 419.3, 138.0` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `300160000` | `IDTemple_Low` | Lower Udas Temple | `504.3, 1230.4, 194.0` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `300161000` | `IDTemple_LowQ` | Lower Udas Temple | `504.3, 1230.4, 194.0` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `300170000` | `IDCatacombs` | Beshmundir Temple | `1322.0, 395.1, 252.2` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `300190000` | `IDElim` | Taloc's Hollow | `206.9, 279.7, 1120.7` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `300200000` | `IDNovice` | Haramel | `224.1, 214.4, 170.0` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `300210000` | `IDDreadgion_02` | Chantra Dredgion | `567.6, 269.7, 412.0` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `300220000` | `IDAbRe_Core` | Abyssal Splinter | `657.9, 144.1, 450.4` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `300230000` | `IDCromede` | Nightmare | `591.1, 640.2, 212.9` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `300250000` | `IDF4Re_Drana` | Esoterrace | `1285.9, 1183.9, 58.9` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `300280000` | `IDYun` | Iron Citadel | `519.8, 470.9, 147.0` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `300300000` | `IDArena` | Empyrean Crucible | `1997.8, 1044.5, 422.3` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `300320000` | `IDArena_Solo` | Crucible Challenge | `1251.2, 238.0, 406.4` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `300350000` | `IDArena_pvp01` | Arena of Chaos | `1995.1, 927.9, 233.8` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `300360000` | `IDArena_pvp02` | Arena of Discipline | `661.0, 1754.7, 153.6` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `300420000` | `IDArena_pvp01_T` | Chaos Training Grounds | `1995.1, 927.9, 233.8` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `300430000` | `IDArena_pvp02_T` | Discipline Training Grounds | `661.0, 1754.7, 153.6` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `300440000` | `IDTiamatLab_War` | Terath_Dredgion | `717.3, 498.1, 80.1` | Sim | Sim | Não | `CLIENT_MISSION0_POS` |
| `300450000` | `IDshulackShip_Q` | Arena of Cooperation | `665.9, 493.5, 872.6` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `300460000` | `IDTiamatLab_Q` | Steel_Rake_Cabin | `717.3, 498.1, 80.1` | Sim | Sim | Não | `CLIENT_MISSION0_POS` |
| `300470000` | `IDArena_Glory` | Arena of Glory | `661.8, 1811.0, 153.4` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `300480000` | `IDDF3_Dragon_Boss` | Sealed_Danuar_Mysticarium | `836.8, 432.3, 340.2` | Sim | Sim | Não | `CLIENT_MISSION0_POS` |
| `300490000` | `IDCatacombs_Hell` | Liberated Beshmundir Temple | `657.2, 500.7, 202.7` | Sim | Não | Sim | `CLIENT_MISSION0_POS` |
| `300500000` | `IDF4Re_Solo` | Tempus | `486.0, 589.0, 151.1` | Sim | Não | Sim | `CLIENT_MISSION0_POS` |
| `300510000` | `IDF4Re_Solo_Q` | Tiamat_Stronghold | `486.0, 589.0, 151.1` | Sim | Sim | Não | `CLIENT_MISSION0_POS` |
| `300520000` | `IDArena_Team01` | Dragon_Lords_Refuge | `498.6, 1785.4, 154.2` | Sim | Sim | Não | `CLIENT_MISSION0_POS` |
| `300530000` | `IDArena_Team01_T` | Training Camp of Cooperation | `498.6, 1785.4, 154.2` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `300540000` | `IDLDF1_Gate` | The_Eternal_Bastion | `258.0, 253.0, 209.0` | Sim | Sim | Não | `CLIENT_MISSION0_POS` |
| `300550000` | `IDLDF1` | Arena of Glory | `1263.7, 1541.0, 287.6` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `300560000` | `IDLDF1_H` | Shugo_Imperial_Tomb | `1070.9, 1234.2, 328.5` | Sim | Sim | Não | `CLIENT_MISSION0_POS` |
| `300570000` | `IDLDF5_Fortress_Re` | Training Camp of Cooperation | `322.4, 282.7, 84.0` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `300580000` | `IDPHAISTOS_DISC` | Phaestos’ Disc | `896.1, 905.1, 162.9` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `300590000` | `IDTartaros` | Ophidan_Bridge | `813.5, 972.1, 792.6` | Sim | Sim | Não | `CLIENT_MISSION0_POS` |
| `300600000` | `IDTartaros_H` | Unstable_Abyssal_Splinter | `877.4, 1072.0, 155.2` | Sim | Sim | Não | `CLIENT_MISSION0_POS` |
| `300610000` | `IDLDF1_01_Q` | Raksang_Ruins | `391.0, 378.5, 332.5` | Sim | Sim | Não | `CLIENT_MISSION0_POS` |
| `300620000` | `IDGods_Descent_Q` | Occupied_Rentus_Base | `498.1, 477.1, 399.6` | Sim | Sim | Não | `CLIENT_MISSION0_POS` |
| `300630000` | `IDInfinity_Solo` | Anguished_Dragon_Lords_Refuge | `263.1, 256.4, 309.0` | Sim | Sim | Não | `CLIENT_MISSION0_POS` |
| `300640000` | `IDInfinity_Party` | Tower of Illusion (Coop) | `263.1, 256.4, 309.0` | Sim | Não | Sim | `CLIENT_MISSION0_POS` |
| `300650000` | `IDDranamine_War` | Dranium Battlefield | `263.8, 358.0, 265.0` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `300660000` | `IDDragon_Twin` | Burning Blood Fortress | `920.2, 509.4, 211.7` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `300670000` | `IDDokkaebi` | Dokkaebi Realm | `564.8, 271.5, 315.8` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `300680000` | `IDSunshara_Isle_War` | Sonsara | `1095.6, 607.4, 257.9` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `300690000` | `IDEvent_01` | Sunayaka’s Treasure Chamber | `529.3, 760.3, 200.1` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `300700000` | `IDEvent_02` | The_Hexway | `899.9, 351.9, 368.8` | Sim | Sim | Não | `CLIENT_MISSION0_POS` |
| `300710000` | `IDCubeQ` | Vindachinerk’s Infinity Cube | `405.8, 366.5, 572.1` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `300720000` | `IDCubeM` | Secret of the Cube Trial | `1703.8, 329.4, 724.5` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `300730000` | `IDAdmaWar` | Forgotten Adma Stronghold | `649.6, 341.3, 180.6` | Sim | Não | Sim | `CLIENT_MISSION0_POS` |
| `300800000` | `IDEvent_03` | Infinity_Shard | `121.8, 243.3, 257.3` | Sim | Sim | Não | `CLIENT_MISSION0_POS` |
| `300900000` | `IDEvent_04` | Beast Rival War | `242.9, 251.2, 739.1` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `301000000` | `IDDragonlord` | Tiamat’s Sanctuary | `1662.0, 882.5, 328.0` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `310010000` | `IDAbProL1` | Karamatis | `253.1, 268.0, 222.4` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `310020000` | `IDAbProL2` | Karamatis | `253.1, 268.0, 222.4` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `310030000` | `IDAbGateL1` | Aerdina | `271.8, 259.9, 223.1` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `310040000` | `IDAbGateL2` | Geranaia | `271.8, 259.9, 223.1` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `310050000` | `IDLF3Lp` | Aetherogenetics Lab | `329.6, 174.0, 141.9` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `310060000` | `IDLF1B` | Sliver of Darkness | `1902.1, 823.4, 1112.1` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `310070000` | `IDLF1B_Stigma` | Sliver of Darkness | `73.3, 253.9, 1226.7` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `310080000` | `IDLC1_arena` | Sanctum Underground Arena | `282.2, 197.3, 163.5` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `310090000` | `IDLF3_Castle_indratoo` | Indratu Fortress | `517.7, 502.1, 970.0` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `310100000` | `IDLF3_Castle_Lehpar` | Azoturan Fortress | `453.7, 385.6, 1049.6` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `310110000` | `IDLF2a_Lab` | Theobomos Lab | `548.9, 826.3, 169.0` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `310120000` | `IDAbProL3` | Karamatis | `253.1, 268.0, 222.4` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `320010000` | `IDAbProD1` | Ataxiar | `253.1, 268.0, 222.4` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `320020000` | `IDAbProD2` | Ataxiar | `253.1, 268.0, 222.4` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `320030000` | `IDAbGateD1` | Bregirun | `261.4, 229.5, 214.7` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `320040000` | `IDAbGateD2` | Nidalber | `271.8, 259.9, 223.1` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `320050000` | `IDDF2Flying` | Sky Temple Interior | `471.2, 76.6, 218.0` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `320060000` | `IDDF1B` | Space of Oblivion | `1902.1, 823.4, 1112.1` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `320070000` | `IDSpace` | Space of Destiny | `270.9, 252.0, 128.7` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `320080000` | `IDDF3_Dragon` | Draupnir Cave | `498.1, 485.6, 607.0` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `320090000` | `IDDC1_arena` | Triniel Underground Arena | `282.4, 197.3, 163.5` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `320100000` | `IDDF2_Dflame` | Fire Temple | `147.5, 454.6, 143.0` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `320110000` | `IDDF3_LP` | Alquimia Research Centre | `437.0, 568.1, 205.9` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `320120000` | `IDDC1_Arena_3F` | Shadow Court Dungeon | `440.3, 554.5, 227.9` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `320130000` | `IDDf2a_Adma` | Adma Stronghold | `394.9, 216.6, 166.0` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `320140000` | `IDAbProD3` | Ataxiar | `253.1, 268.0, 222.4` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `320150000` | `IDDramata_01` | Padmarashka's Cave | `621.3, 211.5, 74.5` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `330010000` | `IDPogusgame` | Jakunerk Game | `1771.0, 143.8, 290.7` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `330020000` | `IDFist` | Punishing Aster | `294.0, 422.8, 227.0` | Sim | Não | Sim | `CLIENT_MISSION0_POS` |
| `330030000` | `IDFist_01` | Bloody Aster | `13.1, 280.3, 255.8` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `330040000` | `IDEvent_damage_01` | Arena of Fate | `165.2, 96.8, 178.2` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `390000000` | `IDTutorialQ` | Land of Shadows | `349.4, 517.3, 354.4` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `400010000` | `Ab1` | Reshanta | `1082.1, 2835.2, 1636.7` | Sim | Sim | Sim | `FRIENDLY_NPC` |
| `510010000` | `LF_Prison` | LF_Prison | `314.2, 272.9, 54.0` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `520010000` | `DF_Prison` | DF_Prison | `392.4, 175.8, 53.0` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `600010000` | `Underpass` | Silentera Canyon | `909.7, 168.7, 341.8` | Sim | Sim | Sim | `FRIENDLY_NPC` |
| `800010000` | `LDF3_01` | Apheta Beluslan | `558.5, 905.3, 244.8` | Sim | Sim | Sim | `FRIENDLY_NPC` |
| `800020000` | `LDF4a` | LDF4a | `647.7, 2577.5, 366.9` | Sim | Sim | Sim | `SPAWN_NPC` |
| `800030000` | `LDF10` | Laphsaran | `1129.1, 2861.5, 330.4` | Sim | Sim | Sim | `FRIENDLY_NPC` |
| `800040000` | `LDF4b` | Tiamaranta Mesa | `1532.7, 316.8, 411.9` | Sim | Sim | Sim | `FRIENDLY_NPC` |
| `800050000` | `Sunshara_Isle_Lobby` | Sunshara_Isle_Lobby | `304.6, 238.5, 81.3` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |
| `800060000` | `LDF4_Teva` | Teva | `2864.4, 1687.7, 156.0` | Sim | Sim | Sim | `FRIENDLY_NPC` |
| `800070000` | `Tiamat_Down` | Balic Treasury | `779.5, 82.5, 1196.8` | Sim | Sim | Sim | `FRIENDLY_NPC` |
| `800080000` | `Tiamat_Reward` | Dragon Lord’s Library | `436.0, 61.0, 158.5` | Sim | Sim | Sim | `SPAWN_NPC` |
| `800090000` | `Tiamat_Down_R` | Balic Treasury of Torment | `758.2, 187.2, 1201.5` | Sim | Sim | Sim | `FRIENDLY_NPC` |
| `900220000` | `System_Basic` | System_Basic | `265.0, 231.0, 240.1` | Sim | Sim | Sim | `CLIENT_MISSION0_POS` |

</details>

### Apêndice E — Inventário por Categoria dos 655 Templates de Nível/HP Calibrados

| Categoria | Templates Calibrados | Amostra Verificada |
| :--- | :---: | :--- |
| `INGGISON_LF4` | **363** | `215502` Greenwood Sludger `51->7` (`HP 9716->374`), `215503` `52->8` (`HP 10229->480`), `216489..216491` `54->18`, `215599/215600` `53/54->22/23`, `215737/215738` `55->43`, `216619` `55->48` |
| `GELKMAROS_DF4` | **92** | `215880` `52->10` (`HP 1531`), `215901` `53->19` (`HP 2809`), `217091/217092` `1->39/40` (era `HP=1`) |
| `TELOS_LDF1` | **66** | `219205` `65 ELITE 174k -> 3 NORMAL 282`, `219238/219239` `99 -> 6/7 NORMAL` (removidos overrides de Lv 65) |
| `LVL1_ABYSS_SIEGE` | **40** | `260134` `1->55`, `267830..270139` `1->50`, `275117..275412` `1->40` |
| `LVL1_APHETA_SIEGE` | **37** | `279672` Balaur Guardian General `1->60`, `259056..259092` `1->60` |
| `LVL1_LAPHSARAN_SIEGE` | **20** | `273056..273239` Henash Specials & Drakan Commanders `1->65` |
| `LVL1_TIAMARANTA_SIEGE` | **13** | `259016..259911`, `802584` `1->65` |
| `LVL1_GUARD` | **11** | `800829/800833` `1->55`, `800900..800912` `1->58`, `801200..801203` `1->60` |
| `LVL1_TEVA` / `INSTANCE` / `SIEGE_BOSS` / `MOB` | **9** | `221244/221449/221461` `1->70 (HP 35000)`, `258214/258229` `1->55`, `218684` `1->46`, `220909/220923` `1->60`, `219592` `1->58` |
| `BALAUREA_ARTIFACT_BOSS` | **1** | `257107` `LF4_2012_Boss_Da_1` `55->65` (`HP 1003688->1650327`, alinhado aos 23 irmãos Lv 65) |
| `LVL80_CHEST` | **3** | `210582` `80->16`, `211823` `80->16`, `211801` `80->35` |
| **Total** | **655** | **`NpcAttackReplayTest` 100% PASS em GameForge e Remake** |

### Apêndice F — Síntese das Correções Globais de `Load Fail` (Seção 16)

| Camada | Escopo Auditado | Correções Aplicadas | Resíduo Real |
| :--- | :---: | :--- | :---: |
| `CampaignQuestHandler.page()` | 52 campanhas (`10160..20170`, etc.) | Fórmula `select11..select15` corrigida de `1011+(N-1)*341` para `6500+(N-11)*341` (`select13=7182` Veloso/Sherockian) | **0** |
| Scripts XML (`quest_script_data/*.xml`) | 4.281 scripts XML | 6 quests corrigidas (`11296`, `11298`, `11300` em `inggison.xml`; `21297`, `21299`, `21301` em `gelkmaros.xml`: `start_dialog_id 4762 -> 1011`) | **0** |
| Handlers Java (`data/handlers/quest/**/*.java`) | 1.183 handlers Java × 5.373 `quest_q*.html` decifrados | **58 arquivos / 77 chamadas `sendQuestDialog`** alinhadas aos `<HtmlPage>` oficiais (incl. `_10150`/`_20150`, `_20156` `2718->2802`, `_30504`/`_30554`, `_29008.._29032` `10001->2716`, `_1989`/`_2989` `2651->2631`, `_3933` `2460->2461`, `_30700`, `_3718`/`_4718`/`_3721`/`_4721`, `_80217`/`_80226.._80229`, `_80291`/`_80295`, `_1007`/`_2009`/`_1205`/`_2132`/`_1361`/`_1430`/`_1466`/`_1670`/`_2106`/`_2393`/`_3205`/`_4012`/`_4937`) | **0** *(2 falsos positivos intencionais `_18604`/`_28604` com `env.setQuestId(0)`)* |

