# Relatório Técnico Consolidado — Auditoria Geral, Correção de Bugs e Validação (Aion Classic 5.0)

- **Data:** 2026-12-11
- **Escopo:** GameServer GameForge (`GSID 1`), ChatServer, Conector Cliente (`Version.dll` x64/x86) e GameServer Battle Royale (`GSID 3`)
- **Isolamento preservado:** `game-server-remake` (`GSID 2`) e `login-server` não foram modificados.
- **Referência exclusiva de cliente:** Cliente oficial Aion Classic 5.0 instalado e dados extraídos oficiais (`Game.dll` bin64 + PAKs oficiais + capturas Wireshark Classic 5.0).

---

## 1. Resumo das Correções

### Parte I — GameServer GameForge, ChatServer e `Version.dll`

#### 1.1. Validação universal de requisitos para equipar armas e armaduras (sem bypass administrativo)
- **Problema:** Personagens conseguiam equipar itens cujas skills obrigatórias não estavam aprendidas (ex.: classe `PHOENIX` equipando escudos que exigem `Equip Shield`), e contas administrativas/GM possuíam caminhos de bypass ou lacunas em `Equipment.java`, `ItemGroup.java`, `StigmaService.java` e `ArmsfusionService.java`. Além disso, `155` templates em `item_templates.xml` possuíam `item_group` incorretos (incluindo flechas classificadas como `CL_SHIELD`).
- **Causa raiz:** `ItemGroup` e `Equipment` não impunham uniformemente todas as skills exigidas em todos os caminhos (equipar, login/recarregamento, fusão de armas e remoção de stigma de dual-wield), `WeaponDualEffect` continha decisões rígidas de classe em vez de depender exclusivamente da skill aprendida, e havia bypasses administrativos em verificações de equipamento.
- **Arquivos modificados:**
  - `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/model/gameobjects/player/Equipment.java`
  - `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/model/templates/item/enums/ItemGroup.java`
  - `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/skillengine/effect/WeaponDualEffect.java`
  - `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/services/StigmaService.java`
  - `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/services/ArmsfusionService.java`
  - `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/services/player/PlayerEnterWorldService.java`
  - `Código Fonte - Emulador/game-server-gameforge/data/static_data/items/item_templates.xml` (`155` templates corrigidos)
  - `Código Fonte - Emulador/game-server-gameforge/test/com/aionemu/gameserver/model/gameobjects/player/EquipmentRequirementsAuditTest.java`
- **Solução implementada:** Validação server-side universal sem qualquer bypass para administradores/GMs (`accessLevel` 1..10); verificação obrigatória de nível, raça, classe, gênero, legion/rank e skills de equipamento em `canUseItemRequirements` / `checkAvailableEquipSkills` (incluindo arma principal, secundária e fusionada); remoção de hardcoding de classe para dual-wield (`WeaponDualEffect.hasDualWieldEffect` / `hasDualWieldEffectExcluding`); revalidação pós-login (`validateEquippedItemsOnLogin`) executada após `StigmaService.onPlayerLogin` para não desequipar dual-wield de estigma no login e revalidar imediatamente ao remover estigmas.
- **Resultado esperado:** Nenhum personagem (comum ou GM/Admin) equipa armas, escudos, armaduras ou dual-wield sem cumprir integralmente todos os requisitos no servidor.

#### 1.2. Daeva Pass — Progressão automática indevida em `Enter Instances 1x` (§2.1)
- **Problema:** A missão exibida como `Enter Instances 1x` (`event_id="201"`, Temporada 12) contabilizava progresso periodicamente mesmo com o personagem parado na cidade, sem entrar em nenhuma instância.
- **Causa raiz:** Dupla: (a) em `temporada_12/missions.xml`, `event_id="201"` estava mapeado para `action_id="504"` (`ONLINE_TIME`, `target="20"`), disparado a cada 60 segundos pelo agendador de `TIME_TICK` (comprovado no banco `aionclassic_gs.player_battle_pass_quest` com `(player_id=469, id=201, state=3, step=20)`); (b) não existia o trigger `INSTANCE_ENTER` dedicado nem validação classificatória de instâncias reais versus cidades/mundo aberto/campanha solo/tutoriais; (c) no cliente, `ScheduledMissionAction::GetTitle/GetDesc/GetIndicatorDesc` continuava exibindo o rótulo estático do slot 201 (`Enter Instances 1x`) mesmo quando o XML enviava outro texto em `SM_DAEVAPASS_SYNC`.
- **Arquivos modificados:**
  - `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/model/templates/battle_pass/BattlePassTrigger.java`
  - `Código Fonte - Emulador/game-server-gameforge/data/static_data/battle_pass/battle_pass.xsd`
  - `Código Fonte - Emulador/game-server-gameforge/data/static_data/battle_pass/actions.xml` (Action `405` `INSTANCE_ENTER`)
  - `Código Fonte - Emulador/game-server-gameforge/data/static_data/battle_pass/temporada_12/missions.xml` (`event_id="201"` -> `action_id="405"`, `target="1"`)
  - `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/services/player/BattlePassService.java` (`isValidDaevaPassInstance`, `onEnterInstance`, `onLevelReady`, deduplicação por chave de sessão)
  - `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/network/aion/clientpackets/CM_LEVEL_READY.java`
  - `Ferramentas e Documentos/Códigos bin64/Código Fonte - Version.dll/src/AionVersionDll/battle-royale/sync/daevapass_sync.h` (hooks `GetTitle`/`GetDesc`/`GetIndicatorDesc`)
- **Solução implementada:** Criação do trigger `INSTANCE_ENTER` e da Action `405`; filtragem rigorosa em `BattlePassService.isValidDaevaPassInstance` (rejeita cidades, mundo aberto, tutoriais como `LAND_OF_SHADOWS`, salas solo de campanha como `KARAMATIS`, prisões e instâncias inválidas; aceita masmorras/instâncias PvE e PvP válidas); registro em `onEnterInstance` com deduplicação por `(mapId, instanceId)` na sessão para que login, relogin ou permanência na cidade jamais contem como entrada de instância.

#### 1.3. Daeva Pass — Reset indevido de progresso após login (§2.2)
- **Problema:** Ao reconectar, o progresso voltava a resetar/contabilizar indevidamente e acumuladores de janela deslizante perdiam seu histórico.
- **Causa raiz:** (a) Acumuladores `SLIDING_WINDOW` mantinham timestamps apenas em memória RAM (`meta` vazio no banco — confirmado em `(player_id=469, id=209, step=3, meta='')`), resetando o progresso para `1` na primeira ação pós-relogin; (b) `S_PROGRESS_ACHIEVEMENT` tinha erro de tamanho binário (truncamento de 1 byte na dessincronização do cliente) e `CM_LEVEL_READY` não isolava login de transição de instância.
- **Arquivos modificados:**
  - `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/services/player/BattlePassEventDispatcher.java`
  - `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/services/player/BattlePassService.java`
  - `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/network/aion/clientpackets/CM_LEVEL_READY.java`
- **Solução implementada:** Persistência dos timestamps de `SLIDING_WINDOW` em `quest.meta` (`w:<ts1>,<ts2>,...`) com reidratação automática após logout/login; controle explícito de sessão no login (`onLevelReady`) impedindo disparo de progresso na autenticação/reconstrução do personagem.

#### 1.4. Daeva Pass — Contabilização de kills PvP exclusivamente via `PvpService.java` (§2.3)
- **Problema:** Missões de PvP podiam contabilizar eventos fora do fluxo PvP oficial ou por listeners genéricos de morte.
- **Causa raiz:** `PlayerController.onDie` invocava `BattlePassService.getInstance().onKillPlayer(...)` diretamente, paralelamente ao fluxo oficial de validação PvP em `PvpService.java`.
- **Arquivos modificados:**
  - `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/controllers/PlayerController.java` (remoção da chamada)
  - `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/services/PvpService.java` (chamada exclusiva dentro de `updateKillQuests`, validando atacante jogador, vítima jogador e eliminação PvP válida)
  - `Código Fonte - Emulador/game-server-gameforge/test/com/aionemu/gameserver/services/player/DaevaPassAuditTest.java` (teste automatizado varrendo toda a árvore `src/` garantindo que `PvpService.java` é o único chamador de `.onKillPlayer(`)
- **Solução implementada:** Eliminação de todos os outros caminhos de disparo de `PVP_KILL`; integração exclusiva no ponto validado de `PvpService.java`.

#### 1.5. Auditoria estrutural da engine do Daeva Pass e wire packets (§2.4)
- **Problema:** Divergências binárias nos pacotes do Daeva Pass enviados em tempo real e falta de guarda de estado entre eventos.
- **Causa raiz:** Desmontagem de `Game.dll` via REA confirmou que `S_PROGRESS_ACHIEVEMENT` (`Game.dll @ 0x8C7810`) espera **34 bytes por entrada** (36 bytes para 1 missão) e `S_REWARD_ACHIEVEMENT_EVENT_RESULT` (`Game.dll @ 0x8C83E0`) espera **15 bytes**, enquanto o emulador enviava layout divergente (35 bytes / 1 byte desalinhado).
- **Arquivos modificados:**
  - `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/network/aion/serverpackets/S_PROGRESS_ACHIEVEMENT.java`
  - `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/network/aion/serverpackets/S_REWARD_ACHIEVEMENT_EVENT_RESULT.java`
  - `Código Fonte - Emulador/game-server-gameforge/test/com/aionemu/gameserver/services/player/DaevaPassAuditTest.java`

#### 1.6. Fechamento inesperado do cliente Aion parado na cidade (§3)
- **Problema:** Após entrar no mundo e permanecer parado na cidade por ~3–5 minutos (corroborado pelos logs de conexão em `GameServer-GameForge/log/gameconnections.log`: personagem `Sanctumb` desconectando repetidamente em intervalos de 3–5 minutos), o cliente fechava sem exibir mensagem de erro.
- **Causa raiz:** Convergência de três defeitos críticos identificados via análise binária (`Game.dll` + `Version.dll`) e logs:
  1. O timer periódico de 60 segundos do Daeva Pass (`ONLINE_TIME`) enviava pacotes `S_PROGRESS_ACHIEVEMENT` com erro de 1 byte de enquadramento a cada minuto enquanto o personagem ficava parado na cidade, corrompendo o buffer de leitura/estado do cliente.
  2. Em `Version.dll`, a thread `TelemetryClientThread` (`battleroyale_hud.h`) tentava reconectar continuamente ao WebSocket de telemetria (`127.0.0.1:2132`) mesmo conectado ao GameServer GameForge (`GSID 1`), e `shader_fix.cpp` executava `GetRenderTargetData` (GPU readback) sem guarda restrita a clientes WebPort nem proteção SEH (`__try/__except`).
  3. `charge_fix.h` e `br_template_sync.h` manipulavam ponteiro de conexão sem atomicidade/limpeza no reconnect e sem guarda de sincronização ativa.
- **Arquivos modificados:**
  - `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/network/aion/serverpackets/S_PROGRESS_ACHIEVEMENT.java`
  - `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/network/aion/serverpackets/S_REWARD_ACHIEVEMENT_EVENT_RESULT.java`
  - `Ferramentas e Documentos/Códigos bin64/Código Fonte - Version.dll/src/AionVersionDll/shader_fix.cpp`
  - `Ferramentas e Documentos/Códigos bin64/Código Fonte - Version.dll/src/AionVersionDll/battle-royale/hud/battleroyale_hud.h`
  - `Ferramentas e Documentos/Códigos bin64/Código Fonte - Version.dll/src/AionVersionDll/battle-royale/br_module.h`
  - `Ferramentas e Documentos/Códigos bin64/Código Fonte - Version.dll/src/AionVersionDll/charge_fix.h`
  - `Ferramentas e Documentos/Códigos bin64/Código Fonte - Version.dll/src/AionVersionDll/battle-royale/sync/br_template_sync.h`
  - `Ferramentas e Documentos/Códigos bin64/Código Fonte - Version.dll/src/AionVersionDll/version.cpp` (diagnóstico limitado a 64 KB `aion_exit_diag.log` apenas em trap fatal VEH ou saída não-zero)
- **Solução implementada:** Correção do layout binário de `S_PROGRESS_ACHIEVEMENT` e `S_REWARD_ACHIEVEMENT_EVENT_RESULT`, eliminação dos envios espúrios de `event_id=201`, ativação da thread WebSocket `127.0.0.1:2132` exclusivamente quando `GSID == 3` (`BrHudSetServerActive`), restrição e blindagem SEH do `GetRenderTargetData`, ponteiro atômico em `charge_fix.h` e compilação limpa x64/x86 de `version.dll`.

#### 1.7. Auditoria dos WebSockets do launcher e do emulador (§4)
- **Diagnóstico:** Não existe redundância nem duplicação no mesmo processo:
  - **Supervisor Rust (`Aion Classic - EMULADOR.exe`)**: porta `18080` — **HTTP REST puro** (zero WebSockets).
  - **LoginServer (`2106`/`2107`/`9014`) e ChatServer (`10241`/`9021`)**: **zero WebSockets**.
  - **GameServer-GameForge (`GSID 1`)**: porta HTTP `17777` (`LocalWebServer`, REST puro) e porta WebSocket `2130` (`LostSocket` — **desativado por padrão** em `custom.properties`: `gameserver.telemetry.websocket.enable = false`).
  - **GameServer-BattleRoyale (`GSID 3`)**: porta HTTP `17779` (`LocalWebServer`, REST puro) e porta WebSocket `2132` (`LostSocket` — **ativo**, `enable = true`, obrigatório para HUD/SafeZone/Mapa `M` via `Version.dll` com autenticação `X-Token`).
  - **GameServer-Remake (`GSID 2`, desabilitado)**: reservado na porta `2131`.
- **Decisão técnica:** Manter portas separadas por processo JVM (cada GameServer é uma JVM isolada e não pode compartilhar a mesma porta TCP de escuta); manter `2130` desativada no GameForge e restringir a conexão da `Version.dll` à porta `2132` exclusivamente quando conectado ao Battle Royale. Documentado em `CONTEXT.md`.

#### 1.8. Portais e rifts de Sanctum/Kaisinel para Inggison (e Pandaemonium/Marchutan para Gelkmaros) (§5)
- **Problema:** Os portais abriam o diálogo de indisponibilidade (`(The boarding gate of the airship won't open)` / `(The teleporter isn't working.)`) e não teleportavam para Inggison.
- **Causa raiz:** `portal_template2.xml` exigia pré-requisitos de campanhas legadas desativadas no Classic 5.0 (`10001`/`10031` para Elyos e `20001`/`20031` para Asmodians, marcadas com `minlevel_permitted="99"`), em vez das campanhas ativas oficiais do Classic 5.0 (`10156` step 8 e `20156` step 6). Além disso, as estátuas sobrepostas `804457` (Kaisinel) e `804458` (Marchutan) não estavam declaradas em `portal_template2.xml`.
- **Arquivos modificados:**
  - `Código Fonte - Emulador/game-server-gameforge/data/static_data/portals/portal_template2.xml`
  - `Código Fonte - Emulador/game-server-gameforge/test/com/aionemu/gameserver/dataholders/InggisonPortalsAuditTest.java`
- **Solução implementada:** Atualização dos portais `730218`, `730425`, `730529` para exigir `10156` step `8` (destino `2100500` -> Inggison `210050000`), dos portais `730219`, `730428`, `730530` para `20156` step `6` (destino `2200700` -> Gelkmaros `220070000`) e adição das estátuas `804457` e `804458`, preservando todas as condições legítimas de campanha e facção.

#### 1.9. Aprendizado e disponibilização de missões secundárias (§6)
- **Problema:** Personagens recebiam essencialmente campanhas e missões do Daeva Pass, sem acesso às missões secundárias nas múltiplas categorias visuais (`QUEST` azul-claro, `IMPORTANT` azul-escuro, `SIGNIFICANT` rosa, `SEEN_MARKER` roxo, `GROUP`, `EVENT`, `NON_COUNT`).
- **Causa raiz:** Quatro problemas encadeados identificados contra os PCAPs oficiais Classic 5.0 e os dados extraídos do cliente 5.0:
  1. `625` missões secundárias do Classic 5.0 estavam registradas em `quest_script_data/*.xml` como stubs vazios sem `start_npc_ids`/`end_npc_ids` (incluindo `14600..14727`, `24600..24727`, `12137`, `14320`, `19105`, `19508`, `14500`, `60110`, `31000`).
  2. `QuestEngine.onDialog` não aplicava fallback dos novos `DialogAction` do Classic 5.0 (`QUEST_ACCEPT_SIMPLE`, `QUEST_REFUSE_SIMPLE`, `SELECT_QUEST_REWARD_REMOTE`, `CHECK_USER_HAS_QUEST_ITEM_REMOTE`) para os 83 handlers Java legados, e `registerOnLevelChanged` não registrava quests `Race.PC_ALL` para ambas as facções.
  3. `ReportTo`, `MonsterHunt`, `ItemCollecting`, `AbstractQuestHandler` e `DialogService` não cobriam completamente o fluxo de reporte remoto (`can_report="true"`, `targetId == 0`, página `56`, `SELECTED_QUEST_AUTO_REWARD*`) e ecoavam páginas inválidas (`20000`/`20001`).
  4. `global_types.xsd` omitia `STRIKER` e `ORCHESTRATOR` em `playerClass`, `14` quests ativas em `quest_data.xml` continham tokens inválidos (`MARTIAL_ARTIST`/`RIDER`) e `QuestTemplate.getSelectableRewardByClass` não mapeava `PHOENIX` e `BARD`.
- **Arquivos modificados:**
  - `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/questEngine/QuestEngine.java`
  - `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/questEngine/handlers/AbstractQuestHandler.java`
  - `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/questEngine/handlers/template/ReportTo.java`
  - `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/questEngine/handlers/template/MonsterHunt.java`
  - `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/questEngine/handlers/template/ItemCollecting.java`
  - `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/services/DialogService.java`
  - `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/model/templates/QuestTemplate.java`
  - `Código Fonte - Emulador/game-server-gameforge/data/static_data/global_types.xsd`
  - `Código Fonte - Emulador/game-server-gameforge/data/static_data/quest_data/quest_data.xml`
  - 9 arquivos em `Código Fonte - Emulador/game-server-gameforge/data/static_data/quest_script_data/`: `classic_reconstructed_report.xml`, `classic_reconstructed_collect.xml`, `classic_reconstructed_hunt.xml`, `tiamaranta_mesa.xml`, `teva.xml`, `balic_treasury.xml`, `apheta_beluslan.xml`, `laphsaran.xml`, `dokkaebi_realm.xml` (**625 missões reconstruídas** a partir de `client_npcs.xml` e diálogos oficiais do cliente 5.0)
  - `Código Fonte - Emulador/game-server-gameforge/test/com/aionemu/gameserver/questEngine/SecondaryQuestsAuditTest.java`

#### 1.10. Logs `DefaultEventExecutorGroupT`, `requested channel` e identificação `AION.KOR` (§7)
- **Problema:** O console do `ChatServer` exibia threads com nome genérico `DefaultEventExecutorGroupT` e mensagens rotineiras `requested channel` / connect / disconnect em nível `INFO`, além da identificação `AION.KOR`.
- **Causa raiz:** `LoginToClientPipeLineFactory` instanciava `DefaultEventExecutorGroup` sem `ThreadFactory` nomeada; `ChatChannels`, `AbstractChannelHandler`, `ClientChannelHandler` e `ChatService` registravam eventos operacionais normais em `INFO`; `chatserver.log.channel.request` estava `true`. Quanto a `AION.KOR`, a análise binária via REA confirmou a string codificada diretamente em `Game.dll @ RVA 0xE42708` como identificador legítimo de canal de chat do cliente Classic 5.0 (não deve ser alterado).
- **Arquivos modificados:**
  - `Código Fonte - Emulador/chat-server/src/com/aionemu/chatserver/network/netty/pipeline/LoginToClientPipeLineFactory.java` (`DefaultThreadFactory("ChatClientPool")`)
  - `Código Fonte - Emulador/chat-server/src/com/aionemu/chatserver/model/channel/ChatChannels.java`
  - `Código Fonte - Emulador/chat-server/src/com/aionemu/chatserver/network/netty/handler/AbstractChannelHandler.java`
  - `Código Fonte - Emulador/chat-server/src/com/aionemu/chatserver/network/netty/handler/ClientChannelHandler.java`
  - `Código Fonte - Emulador/chat-server/src/com/aionemu/chatserver/service/ChatService.java`
  - `Código Fonte - Emulador/chat-server/config/main/logging.properties` (`chatserver.log.channel.request = false`, mantendo `invalid = true`)

---

### Parte II — GameServer Battle Royale

#### 2.1. Sincronização das configurações `.properties`
- **Ação realizada:** Sincronização dos valores atualizados da distribuição final (`Emulador - Produto Final/GameServer-BattleRoyale/config/main/`) para o código-fonte (`Código Fonte - Emulador/game-server-battleroyale/config/main/`), preservando estrutura e comentários:
  - `world.properties`: `gameserver.world.enabled_maps = lacrima,tiamaranta_mesa`.
  - `battleroyale.properties`: `20` propriedades sincronizadas (`br.match.arena_map_id = 210080000`, `18` propriedades `br.combat.*` e `br.rewards.quna.participation = 5`).

#### 2.2. Validação de mapas sem `.png` em `EnabledMapsManager.java`
- **Problema:** `EnabledMapsManager` rejeitava e abortava o boot de mapas sem arquivo `.png` (como `210080000` Lacrima, que possui `.geo`, `.nav` e `.dat`, mas não requer heightmap `.png`).
- **Arquivos modificados:**
  - `Código Fonte - Emulador/game-server-battleroyale/src/com/aionemu/gameserver/world/EnabledMapsManager.java` (removida obrigatoriedade de `.png`; mantida obrigatoriedade estrita de `.geo`, `.nav` e `.dat`; log `DEBUG` quando `.png` ausente)
  - `Código Fonte - Emulador/game-server-battleroyale/test/com/aionemu/gameserver/world/EnabledMapsManagerTest.java` (cobertura de mapas com `.png` e sem `.png` — `8/8` testes aprovados)

---

## 2. Compilação e Testes Unitários

| Módulo / Artefato | Ferramenta | Erros | Warnings Novos | Warnings Preexistentes | Testes Unitários | Resultado |
| :--- | :--- | :---: | :---: | :---: | :---: | :---: |
| `game-server-gameforge` | Maven + JDK 25.0.2 (`mvn clean test package`) | 0 | 0 | 12 (src) | 304 executados, 0 falhas, 0 erros, 4 skipped | **BUILD SUCCESS** |
| `chat-server` | Maven + JDK 25.0.2 (`mvn clean test package`) | 0 | 0 | Nota deprecation Netty | 0 (módulo sem testes) | **BUILD SUCCESS** |
| `game-server-battleroyale` | Maven + JDK 25.0.2 (`mvn clean test` / `package`) | 0 | 0 | 12 (src) | 237/238 aprovados (`EnabledMapsManagerTest` 8/8 OK; 1 falha preexistente conhecida em `NpcAttackReplayTest`, documentada em `CONTEXT.md`) | **BUILD SUCCESS** |
| `Version.dll` (x64 & x86 Release) | MSBuild VS 2022 (`v143`) | 0 | 0 | 0 | AOBs validados 1:1 no `Game.dll` oficial (`0xA00630`, `0xA00770`, `0xA008B0`) | **BUILD SUCCESS** |

---

## 3. Publicação e Verificação de Integridade (SHA-256)

Todos os `24` artefatos publicados (JARs, `logging.properties`, `16` XML/XSD estáticos do GameForge e `version.dll` x64/x86 no cliente oficial e no `Patch final - Client 5.0`) foram previamente backupeados e tiveram seus hashes **SHA-256** conferidos entre origem e destino, com limpeza do cache `GameServer-GameForge/cache/static_data.xml*` para reconstrução integral no boot.

---

## 4. Inicialização Real do Emulador e Auditoria de Logs

Executado o launcher real `Emulador - Produto Final/Aion Classic - EMULADOR.exe`, que validou os 4 bancos MySQL (`aionclassic_cs`, `aionclassic_ls`, `aionclassic_gs`, `aionclassic_gs3`) e inicializou sequencialmente todos os 4 serviços habilitados:

| Serviço | Portas TCP Ativas | Banco & Static Data | Registros | `server_errors.log` | `server_warnings.log` | Status |
| :--- | :--- | :--- | :--- | :---: | :---: | :---: |
| **Supervisor Rust (Launcher)** | `127.0.0.1:18080` (`HTTP 200`) | 4 schemas MySQL validados | GSID 1 e GSID 3 registrados | 0 | 0 | **OPERACIONAL** |
| **ChatServer** | `127.0.0.1:10241`, `127.0.0.1:9021` | `aionclassic_cs` + SQLite HA (`ONLINE`) | GSID 1 online | `0 bytes` | `0 bytes` | **OPERACIONAL** |
| **LoginServer** | `127.0.0.1:2106`, `::2107`, `127.0.0.1:9014` | `aionclassic_ls` + SQLite HA (`ONLINE`) | GSID 1 e GSID 3 online | `0 bytes` | `0 bytes` | **OPERACIONAL** |
| **GameServer-GameForge (GSID 1)** | `::7777`, `127.0.0.1:17777` (`/api/status` `ONLINE`) | `aionclassic_gs` + SQLite HA; `static_data.xml` validado em XSD (`12,5s`); `79.671` itens, `9.465` quests, `7.245` handlers, `301` portais, `12` temporadas/`27` actions Daeva Pass; `151` mapas | Conectado ao LS e CS; WS `2130` desativado | `0 bytes` | 1 WARN preexistente (`ShieldService` mapa `400010000`, 0 novos) | **OPERACIONAL** |
| **GameServer-BattleRoyale (GSID 3)** | `::7779`, `127.0.0.1:17779` (`/api/status` `ONLINE`), `::2132` (`LostSocket` c/ `X-Token`) | `aionclassic_gs3` + SQLite HA; `2` mapas habilitados: `210080000` (Lacrima **sem `.png`**) e `800040000` (Tiamaranta Mesa **com `.png`**); `18.356` entidades em `2` mapas | Conectado ao LS; WS `2132` ativo | `0 bytes` | `0 bytes` no boot (1 aviso legítimo de segurança ao rejeitar sonda TCP sem `X-Token`) | **OPERACIONAL** |
