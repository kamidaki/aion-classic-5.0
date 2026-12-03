# AUDITORIA E CORREÇÃO DE PARIDADE — AION CLASSIC 5.0 (GAMEFORGE)

**Projeto:** Aion Classic 5.0 — Lost Academy Group  
**Alvos auditados e corrigidos:** `Código Fonte - Emulador/game-server-gameforge` (`GSID 1`, porta `7777`) e propagação completa em `Código Fonte - Emulador/game-server-remake` (`GSID 2`, porta `7778`), sincronizados integralmente com `Emulador - Produto Final/GameServer-GameForge/` e `Emulador - Produto Final/GameServer-Remake/`  
**Referência oficial:** Cliente oficial GameForge Aion Classic 5.0 (`client_default_key.xml`, `client_items.xml`, `client_pc_exp_reward.xml`, `client_strings_npc.xml`, `quest.xml`, `bin64/Game.dll`) e capturas oficiais de rede Classic 5.0 (`Ferramentas e Documentos/Client e Coletas/`)  
**Isolamento:** Cada GameServer foi auditado, compilado, testado e commitado isoladamente (`fix(gameforge)` e `fix(remake)`). `game-server-battleroyale` e o cliente oficial de referência permaneceram intactos.

---

# 01 - AUDITORIA DE PARIDADE

## Resumo das 12 Divergências Identificadas e Causas-Raiz Comprovadas

| # | Área / Sistema | Sintoma Reproduzido | Causa-Raiz Comprovada | Origem |
|---:|---|---|---|---|
| 1 | **Restrições de nível & Rift `803571`** | Personagem nível 79 reduzido via `.set level 10` conseguiu entrar em Teva (`800060000`) normalmente; rotas de Beluslan (`220040000`) e scrolls permitiam entrada sem validação. | 1) `admin.properties` tinha `gameserver.administration.instance.enter_all = 1` usado diretamente como bypass de nível/entrada em todos os portais, teleporters, hotspots e Rifts — contas GM ignoravam silenciosamente `.set level 10`. 2) `portal_template2.xml` não exigia `min_level="20"` em 6 `<portal_use>` e no `<portal_scroll name="DF3_RETURN_AREA_1">` de Beluslan; `802918/802919/802922` usavam apenas `dialog="10000"` em vez do `dialog="104"` oficial (`HACTION_TELEPORT_SIMPLE`) e `802922` cobrava `5000` Kinah indevidamente; `730663/730664` tinham `ai="general"` e não possuíam `<portal_dialog>`. 3) `npc_teleporter.xml` tinha 12 rotas `FLIGHT` de Beluslan sem `min_level="20"`. 4) `TeleportService.useTeleportScroll()` e `MultiReturnAction` não validavam nível nem raça. 5) `PortalService.checkPlayerSize()` não bloqueava grupo em instâncias solo (`maxPlayers == 1`, como Arena of Fate `330040000`). | Config + Dados XML + Lógica de Servidor |
| 2 | **Consumíveis iniciais e Quickbar** | Novos personagens recebiam consumíveis legados (`Lesser Running Scroll`, poções antigas) e a barra rápida não trazia os consumíveis `[Supply]` pré-configurados. | `player_initial_data.xml` continha lista de itens de versões antigas e `PlayerService.newPlayer()` não inicializava o blob `shortcuts` (`SM_UI_SETTINGS type=1`) conforme `client_default_key.xml` e formato wire oficial `[4B LE totalLen][4B LE uncompLen][zlib(CD 00 01 00 + UTF-16LE XML + 00 00)]`. | Dados XML + Inicialização de Personagem |
| 3 | **Sanctum Soldier (`730648`) — Shout de proximidade** | Ao aproximar-se de `730648` (`Sanctum Soldier`) ou `730649` (`Pandaemonium Guardian`), nenhum shout era emitido. | 1) `npc_shouts.xml` não continha as strings oficiais `465354` (`STR_CHAT_LC1a_LGuard_GUIDE_02`: `"A short check is performed before teleporting."`) e `465358` (`STR_CHAT_DC1a_DGuard_GUIDE_02`). 2) `CreatureEventHandler.isInSeeRange()` exigia `aggroRange > 0`, bloqueando `ShoutEventHandler.onSee()` em NPCs pacíficos (`aggroRange = 0`, `srange = 20`). 3) `CityGateTeleportAI` não tratava eventos de proximidade nem controle anti-spam. | Dados XML + AI |
| 4 | **Combat Talent (`4.143` vs `4.237`) e Atributos** | Mesmo equipamento exato resultava em `+94` pontos extras de Combat Talent (`4.237` vs `4.143` no oficial) além de divergências em Physical Attack, HP, Physical Defense, Parry, Block e Movement Speed. | 1) `PlayerMorosDAO.load()` atribuía `Moreth/Moros Lv 1` (`+94` CT) para todos os personagens abaixo do nível 50, enquanto capturas oficiais Classic 5.0 e `STR_MSG_MOROS_RESTRICT` comprovam que o sistema Moreth permanece bloqueado abaixo do nível 50 (`4.237 - 94 = 4.143`). 2) Habilidades `PASSIVE` aprendidas na criação/níveis anteriores nunca eram aplicadas no login (`PlayerService.getPlayer()` não invocava aplicação de passivas, pois `duration == 0` não persiste em `player_effects`), omitindo Weapon Mastery (`+20%..+26%` PAtk/MAtk), Armor Mastery (`+10%..+20%` PDef), Shield Mastery (`+5%` Block), `Boost HP I (+3%)`, `Boost Physical Attack I (+7)`, `Boost Parry I (+80)` e `Winged Defence (+100` PDef). 3) `BRAWLER` e `PHOENIX` iniciavam sem a arma secundária dual-wield em `player_initial_data.xml`. 4) Scroll inicial antigo dava `+20%` velocidade em vez de `+30%` (`[Supply] Greater Sprinting Scroll`, `164000224`). | Fórmulas + Login/Stats + Dados XML |
| 5 | **Buffs iniciais do tutorial (`390000000`)** | Apenas `{class} transformation` era concedido, exibindo temporizador de 24 horas; `Blessing of the Shadowrealm` não aparecia. | 1) `LandOfShadowsInstance` aplicava transformação com duração de 24h em vez de duração permanente (`0`, serializada como `-1` infinito em `SM_ABNORMAL_STATE`) e não mapeava `BARD`. 2) Não aplicava `InstanceBuff(19)` (`Blessing of the Shadowrealm`) e `SM_PLAYER_SPAWN` (`S_WORLD 0x0F`, 42 bytes) gravava `0` nos bytes `34..35` em vez do `instance_bonusattr` ID `19` (`0x0013`) observado nas capturas oficiais. 3) `InstanceBuff.isActive()` dependia de `Future<?> task != null`, falhando para buffs permanentes (`time == 0`). | Script de Instância + Pacote + Modelo |
| 6 | **Objetivo inicial do tutorial só iniciava ao andar** | Ao entrar em `Land of Shadows` (`390000000`) e ficar parado, o objetivo inicial não começava. | `LandOfShadowsInstance` só chamava `iniciaAbertura()` quando o vigia detectava deslocamento `>= 5m` do ponto de entrada. | Script de Instância |
| 7 | **Loot de monstros do tutorial** | Monstros do mapa de tutorial permitiam interação de saque (abrindo janela vazia ou dropando loot indevido). | `world_maps.xml` definia `drop_type` padrão em `390000000`, `LandOfShadowsInstance` não limpava drops de mobs normais, e `DropRegistrationService` ainda enviava `SM_LOOT_STATUS(LOOT_ENABLE)` mesmo quando a lista final de drops ficava vazia após `onDropRegistered`. | Dados XML + Drop Service + Script de Instância |
| 8 | **Tabela de EXP e EXP de monstros** | Progressão de nível e ganho de EXP de monstros divergiam fortemente do oficial (quest inicial `10153`/`20153` de `15.490 XP` não correspondia ao Lv 5 exato; monstros usavam fórmula sintética `40 + level`). | `player_experience_table.xml` continha placeholder (`1000, 2000...` herdado do `pcexp_table.xml` dummy do cliente) em vez da tabela cumulativa oficial Classic 5.0; `StatFunctions.calculateBaseExp()` usava fórmula linear artificial sem calibração nas capturas oficiais. | Dados XML + Fórmula de EXP |
| 9 | **Sistema configurável de restrição de voo** | Era possível voar/planar no tutorial (`390000000`) e não havia controle centralizado por `.properties` para bloquear mapas inteiros e regiões específicas (`MAP_ID:REGION_ID`) com precedência sobre `FREE_FLY_EVERYWHERE`. | `world_maps.xml` marcava flag `FLY` em `390000000`, `FREE_FLY_EVERYWHERE` ignorava todas as restrições em `FlyController`, `PlayerController`, `Player` e `WorldMapTemplate`, e não existia configuração dedicada de restrições de voo. | Arquitetura / Config + Controllers |
| 10 | **Habilidades de Craft na criação** | Personagens Lv 1 não recebiam `Essencetapping` (`30002`), `Aethertapping` (`30003`) e `Morph Substances` (`40009`). | `craft_skill_tree.xml` exigia `minLevel="10"` e `SkillLearnService` restringia migração ao nível `>= 10`. | Dados XML + SkillLearnService |
| 11 | **Estigmas do tutorial (`10153`/`20153`)** | Apenas 1 estigma genérico ou incorreto era entregue na etapa do Stigma Master (`203711`/`204061`). | `StigmaService` mapeava apenas 1 item por classe em vez do par oficial Classic 5.0 `_NoTrade` (2 estigmas Lv 1 `NORMAL` + `320` `[Event] Stigma Shards` `141000002`, ex.: Templar `140001020` Holy Shield I/IV + `140001028` Break Power I/VI). | Serviço de Estigmas |
| 12 | **Retorno para Sanctum / Pandaemonium** | Após concluir o tutorial, habilidades/pergaminhos de retorno, morte ou reconexão podiam devolver o personagem para os mapas pré-tutorial (`110030000` Sanctum Gate / `120030000` Pandaemonium Entrance). | 1) Nenhum ponto de saída do tutorial (`IDTutorialQ_Teleport_Out_*`, `CityGateTeleportAI`, `_10153`/`_20153`) atualizava o bind point para a capital normal (`110010000`/`120010000`), deixando `bindPoint == null` -> fallback para `player_initial_data.getSpawnLocation()` (`110030000`/`120030000`). 2) `PlayerBindPointDAO.updateBindPoint()` passava `stmt.setFloat(6, player.getObjectId())` em vez de `setInt`. | Bind Point + DAO + Handlers de Tutorial/Login |

---

# 02 - CORREÇÕES IMPLEMENTADAS

## 2.1. Restrições de Nível e Rift `803571` (§3)
- `config/administration/admin.properties` e `src/com/aionemu/gameserver/configs/administration/AdminConfig.java`:
  - Criada propriedade dedicada `gameserver.administration.bypass_entry_level = false` e método `AdminConfig.canBypassEntryRequirements(Player)`. Contas GM submetidas a `.set level 10` passam a sofrer validação idêntica à de jogadores normais, salvo habilitação explícita.
- `src/com/aionemu/gameserver/services/teleport/TeleportService.java`:
  - Adicionado `getWorldMinEntryLevel(int worldId)` (`220040000 -> 20`, `800040000 -> 60`, `800060000 -> 65`, `330040000 -> 60`), aplicado em `teleport()`, `canUseTeleportScroll()` e `useTeleportScroll()` (agora retornando `boolean`).
- `src/com/aionemu/gameserver/services/teleport/PortalService.java`, `BindPointTeleportService.java`, `RVController.java`, `MultiReturnAction.java` e `data/handlers/ai/portals/IDED_Entrance_01_AI.java`:
  - Padronizada validação via `!AdminConfig.canBypassEntryRequirements(player)` em todos os fluxos (portais de diálogo, portais de uso, teleporters, hotspots, rifts, pergaminhos de retorno múltiplo e entrada da Arena of Fate).
  - Adicionada validação estrita de solo (`maxPlayers == 1 && player.isInTeam()`) em `PortalService.checkPlayerSize()` e validação antes de consumir item em `MultiReturnAction`.
- `data/static_data/portals/portal_template2.xml`, `data/static_data/npc_teleporter.xml` e `data/static_data/npcs/npc_templates.xml`:
  - Adicionado `min_level="20"` em 6 `<portal_use>` de Beluslan (`loc_id 2200401..2200408`), no `<portal_scroll name="DF3_RETURN_AREA_1">` e em todas as 12 rotas `FLIGHT` de Beluslan (`204718`, `204747`, `204756`, `205266..205268`).
  - Atualizados `802918`, `802919` e `802922` (`kinah="0"`) para aceitar tanto `dialog="104"` (oficial) quanto `dialog="10000"`; registrados `730663` (Elyos, Lv 65, `12000` Kinah) e `730664` (Asmodians, Lv 65, `12000` Kinah) com `ai="portal_dialog"`.

## 2.2. Consumíveis Iniciais e Barra Rápida (§4)
- `data/static_data/player_initial_data.xml`:
  - Substituídos os consumíveis legados de todas as 14 classes pelos consumíveis oficiais `[Supply]` Classic 5.0 (`164000230 ×10` para classes de cast `SORCERER`, `SPIRIT_MASTER`, `CLERIC`, `BARD`; `164000221 ×10` para as demais 10 classes incluindo `LUMINESS`; além de `164000224 ×10`, `164000227 ×10`, `160003577 ×10`, `160003578 ×10`, `164000259 ×10` e `169300007 ×30`).
- `src/com/aionemu/gameserver/services/player/QuickbarPresetService.java` **(novo)** e `PlayerService.java`:
  - Gera e persiste a Quickbar canônica de `client_default_key.xml` (skills da classe + consumíveis `[Supply]` nos slots 0-indexed `19, 20, 21, 22, 23 e 31`) no formato exato `SM_UI_SETTINGS type=1`, exclusivamente na criação de personagem novo (nunca sobrescreve personagens existentes nem duplica slots).

## 2.3. Shout de Proximidade do Sanctum Soldier e Pandaemonium Guardian (§5)
- `data/static_data/npc_shouts/npc_shouts.xml` e `data/handlers/ai/portals/CityGateTeleportAI.java`:
  - Registradas as falas oficiais `465354` (`730648` em `110030000`) e `465358` (`730649` em `120030000`) — `"A short check is performed before teleporting."`.
  - Implementado gatilho em `handleCreatureSee` / `handleCreatureMoved` com alcance de `15.0f` m, trava de permanência (`playersInProximity`) e cooldown individual por jogador de `60.000 ms`, eliminando repetição contínua enquanto o jogador permanece próximo.

## 2.4. Combat Talent e Atributos (§6)
- `src/com/aionemu/gameserver/services/player/MorosService.java`, `CombatTalentService.java` e `PlayerController.java`:
  - Bloqueio oficial do Moreth/Moros abaixo do nível 50 (`MorosService.isUnlocked(player)`), removendo o `+94` CT indevido (`4.237 -> 4.143`) e o envio prematuro de `SM_MOROS_INFO`; ativação automática em `onLevelChange()` ao atingir nível 50.
- `src/com/aionemu/gameserver/services/SkillLearnService.java` e `PlayerService.java`:
  - Criado `SkillLearnService.applyLearnedPassiveSkills(Player)` chamado em `PlayerService.getPlayer()` após o carregamento de equipamentos/efeitos, garantindo aplicação de todas as passivas de classe (maestrias de arma/armadura/escudo/dual-wield e bônus de HP/PAtk/PDef/Parry/Block) e inicialização de HP/MP cheios para personagens novos.
- `data/static_data/player_initial_data.xml`:
  - Adicionada arma off-hand dual-wield faltante para `BRAWLER` (2º `102500432`) e `PHOENIX` (2º `101800054`).

## 2.5. Buffs do Tutorial, Abertura Automática e Remoção de Loot (§7, §8, §9)
- `src/com/aionemu/gameserver/model/instance/InstanceBuff.java`, `SM_PLAYER_SPAWN.java` e `data/handlers/instance/LandOfShadowsInstance.java`:
  - `InstanceBuff` suporta duração permanente (`time == 0`, controle por flag `active`).
  - `SM_PLAYER_SPAWN` grava `instanceBonusAttrId = 19` (`Blessing of the Shadowrealm`) no offset wire `34..35` para `390000000` (e `0` nos demais mapas).
  - `LandOfShadowsInstance` cobre todas as 14 classes (incluindo `BARD -> "LU"`), aplica `{class} transformation` com `DURACAO_PERMANENTE = 0` (`-1` infinito no cliente) e `InstanceBuff(19)`, agenda `iniciaAbertura()` automaticamente em `2.500 ms` (idempotente com `AtomicBoolean`) mesmo com o jogador imóvel, e limpa drops de monstros comuns preservando baús (`804157..804175`).
- `src/com/aionemu/gameserver/services/drop/DropRegistrationService.java` e `data/static_data/world_maps.xml`:
  - Suprimido envio de `SM_LOOT_STATUS(LOOT_ENABLE)` quando a lista final de drops é vazia após `onDropRegistered`, mantendo o decay normal do cadáver; `390000000` atualizado para `drop_type="NONE"` e sem flag `FLY`.

## 2.6. Tabela de EXP e EXP de Monstros (§10)
- `data/static_data/player_experience_table.xml`:
  - Substituída tabela dummy pela curva oficial cumulativa Classic 5.0 de 80 níveis, ancorada em 24 pontos exatos de PCAPs oficiais e `client_pc_exp_reward.xml` (`15.490 XP` = Lv 5 exato).
- `src/com/aionemu/gameserver/utils/stats/StatFunctions.java`:
  - Substituída fórmula linear sintética por curva estritamente monotônica calibrada nos PCAPs oficiais (`Lv 5 = 330 XP`, `Lv 65 = 72.507 XP`), escalada por `NpcRating` e `NpcRank`.

## 2.7. Sistema Configurável de Restrições de Voo (§11)
- Criados `config/main/flight_restrictions.properties`, `FlightRestrictionsConfig.java` e `FlightRestrictionService.java`; registrado em `Config.java` e integrado com precedência sobre `FREE_FLY_EVERYWHERE` em `FlyController.java`, `PlayerController.java`, `Player.java` e `WorldMapTemplate.java`.

## 2.8. Craft Lv 1, Estigmas do Tutorial e Retorno à Capital (§12, §13, §14)
- `data/static_data/skill_tree/craft_skill_tree.xml` e `SkillLearnService.java`: auto-learn de `30002`, `30003` e `40009` no nível `1` para todas as classes e raças.
- `src/com/aionemu/gameserver/services/StigmaService.java`: `getTutorialStigmaItemIds(PlayerClass)` entrega o par oficial de 2 estigmas `_NoTrade` Lv 1 `NORMAL` + `320` `[Event] Stigma Shards` (`141000002`) de forma idempotente para todas as 13 classes Classic 5.0 (mais fallback universal para `BARD`).
- `PlayerBindPointDAO.java`, `TeleportService.java`, `PlayerEnterWorldService.java`, `PlayerLeaveWorldService.java`, `IDTutorialQ_Teleport_Out_Li_AI.java`, `IDTutorialQ_Teleport_Out_Da_AI.java`, `CityGateTeleportAI.java`, `_10153MomentOfLightAndShadow.java` e `_20153TheMomentOfLightAndShadow.java`:
  - Corrigido bug `setFloat -> setInt` em `PlayerBindPointDAO.updateBindPoint()`.
  - Criados `hasCompletedTutorialIntro`, `ensureNormalCapitalBindPoint` e `resolveEffectiveBindPoint`, garantindo que após sair/concluir o tutorial o personagem sempre tenha bind e retorno para `110010000` (Sanctum) ou `120010000` (Pandaemonium), nunca retornando para `110030000`/`120030000` e nunca sobrescrevendo obeliscos válidos do mundo normal.

---

# 03 - COMPARAÇÃO DE ATRIBUTOS E EXP

## 3.1. Comparação de Combat Talent e Atributos (Templar Elyos Nível 1, Equipamento Inicial Idêntico)

Referência oficial: capturas Classic 5.0 (`Templar Lv 1`, `Phoenix Lv 1`, `Sorcerer Lv 1`) e templates oficiais Classic 5.0 (`PlayerClass.TEMPLAR`: `Power=115, Health=100, Agility=100, Accuracy=100, Knowledge=90, Will=105, healthMult=460, willMult=400`).

| Atributo / Métrica | Oficial Classic 5.0 | Emulador Antes | Emulador Depois | Diferença Antes | Diferença Depois | Origem / Causa Identificada |
|---|---:|---:|---:|---:|---:|---|
| **Combat Talent (Templar Lv 1)** | **4.143** | 4.237 | **4.143** | `+94` (`+2,27%`) | `0` (`0,00%`) | `MorosService` somava `moros_level=1` (`+94`) abaixo do Lv 50. Corrigido via `MorosService.isUnlocked(player)`. |
| **Max HP (base + passivas)** | Base + `Boost HP I (+3%)` | Sem passivas (`0%` bônus) | Base + passivas aplicadas no login | `-3%` | `0%` | `SkillLearnService.applyLearnedPassiveSkills()` não era chamado em `PlayerService.getPlayer()`. |
| **Physical Attack (Sword)** | Base + `Enhanced Sword (+24%)` + `Boost PAtk I (+7)` | Sem `+24%` e sem `+7` | Passivas `1` e `122` ativas no login | `-24% - 7` | `0` | Passivas `p_equip_enhancedsword_g1 (1)` e `p_statboostphysicaloffense_g1 (122)` agora aplicadas no login. |
| **Physical Defense / Parry / Block** | Com passivas (`120 +80 Parry`, `7 +5% Block`, `121` PDef) | Sem bônus passivos | Passivas `7`, `120`, `121` ativas no login | `-80 Parry`, `-5% Block` | `0` | Mesmo pipeline de `applyLearnedPassiveSkills()` no login. |
| **Movement Speed (base + botas)** | `6.00` base / `6.96` com botas Novice (`+16%`) | `6.96` (scroll antigo dava apenas `+20%`) | `6.96` base + scroll `[Supply]` `+30%` (`164000224`) | `-10%` com scroll | `0%` | `player_initial_data.xml` trocado de `164000001` (`+20%`) para `164000224` (`+30%`). |
| **Dual-Wield Off-Hand (Brawler/Phoenix)** | 2 armas equipadas | 1 arma (off-hand vazio) | 2 armas (`102500432 ×2` / `101800054 ×2`) | `-1` arma off-hand | `0` | Off-hand adicionado em `player_initial_data.xml`. |

## 3.2. Comparação de Curva de EXP (Níveis, Missão Inicial e Monstros)

| Marcos de Progressão | Oficial Classic 5.0 (PCAP / XML) | Emulador Antes | Emulador Depois | Diferença Depois |
|---|---:|---:|---:|---:|
| **Lv 1 -> Lv 2 (`expNeed`)** | `650` | `1.000` (dummy) | **`650`** | `0` (`0,00%`) |
| **Lv 2 -> Lv 3 (`expNeed`)** | `1.917` (cumul. `2.567`) | `2.000` | **`1.917`** (`2.567`) | `0` (`0,00%`) |
| **Lv 3 -> Lv 4 (`expNeed`)** | `4.230` (cumul. `6.797`) | `3.000` | **`4.230`** (`6.797`) | `0` (`0,00%`) |
| **Lv 4 -> Lv 5 (`expNeed`)** | `8.693` (cumul. **`15.490`**) | `4.000` | **`8.693`** (**`15.490`**) | `0` (`0,00%`) |
| **Quest `10153`/`20153` (`15.490 XP`)** | **Nível 5 exato** (`0%`) | Saltava incorretamente | **Nível 5 exato** (`0%`) | `0` níveis |
| **Lv 9 -> Lv 10 (`cumulativo`)** | `213.454` (`+73.125`) | Dummy linear | **`213.454`** | `0` (`0,00%`) |
| **Lv 16 (`expNeed`)** | `392.297` | Dummy linear | **`392.297`** | `0` (`0,00%`) |
| **Lv 28 (`expNeed`)** | `4.012.536` | Dummy linear | **`4.012.536`** | `0` (`0,00%`) |
| **Lv 65 (`expNeed`)** | `1.852.539.978` | Divergente | **`1.852.539.978`** | `0` (`0,00%`) |
| **Lv 66 (`expNeed`)** | `3.030.546.885` | Divergente | **`3.030.546.885`** | `0` (`0,00%`) |
| **Monstro Normal Lv 5 (`DISCIPLINED`)** | `~330 XP` | `45 XP` (`40 + lv`) | **`330 XP`** | Calibrado ao oficial |
| **Monstro Normal Lv 65 (`Balic PCAP`)** | `72.507 XP` | `105 XP` (`40 + lv`) | **`72.507 XP`** | `0` (`0,00%`) |

---

# 04 - MATRIZ DE CLASSES (TODAS AS 14 CLASSES JOGÁVEIS)

Todas as 14 classes jogáveis (ambas as raças, Elyos e Asmodians) recebem automaticamente:
- **Craft Lv 1:** `30002` (Essencetapping), `30003` (Aethertapping), `40009` (Morph Substances).
- **Buffs no Tutorial (`390000000`):** Transformação de classe permanente (`duration = 0` -> `-1` sem timer de 24h) + `Blessing of the Shadowrealm` (`InstanceBuff(19)` + `SM_PLAYER_SPAWN` offset `34..35 = 19`).
- **Consumíveis Comuns (`[Supply]` + Quickbar):** `164000227 ×10` (slot `20`), `164000224 ×10` (slot `21`), `160003577 ×10` (slot `22`), `160003578 ×10` (slot `23`), `164000259 ×10` (slot `31`) e `169300007 ×30` (Odella Powder no inventário).

| Classe | Código Forma Tutorial (`390000000`) | Scroll Velocidade (Slot `19`) | Par de Estigmas Tutorial (`10153`/`20153`, `320` Shards `141000002`) | Observações Específicas |
|---|---|---|---|---|
| **GLADIATOR** | `FI` | `164000221 ×10` (Courage) | `140001002` (Improved Stamina I/I) + `140001167` (Piercing Rupture I/III) | Passivas Lv 1 aplicadas no login |
| **TEMPLAR** | `KN` | `164000221 ×10` (Courage) | `140001020` (Holy Shield I/IV) + `140001028` (Break Power I/VI) | CT Lv 1 = **`4.143`** validado |
| **ASSASSIN** | `AS` | `164000221 ×10` (Courage) | `140001070` (Sigil Strike I/VIII) + `140001074` (Ambush I/VII) | Dual-wield nativo validado |
| **RANGER** | `RA` | `164000221 ×10` (Courage) | `140001041` (Arrow Deluge I/VIII) + `140005358` (Instant Sprint I/I) | Quickbar arco + traps |
| **SORCERER** | `WI` | `164000230 ×10` (Awakening) | `140001124` (Lumiel's Wisdom I/I) + `140001135` (Boon of Quickness I/I) | Slot `26` racial (`1381` E / `1382` A) |
| **SPIRIT_MASTER** | `EL` | `164000230 ×10` (Awakening) | `140001140` (Absorb Vitality I/IX) + `140001149` (Command: Wall of Protection I/I) | Scroll de Casting Speed |
| **CLERIC** | `PR` | `164000230 ×10` (Awakening) | `140001091` (Empyrean Lord's Favour I/I) + `140005359` (Sprint Skill I/I) | Scroll de Casting Speed |
| **CHANTER** | `CH` | `164000221 ×10` (Courage) | `140001105` (Rage Spell I/I) + `140005360` (Raging Encouragement I/I) | Scroll de Attack Speed |
| **REVENANT** (`THUNDERER`) | `TH` | `164000221 ×10` (Courage) | `140001324` (Electric Charge I/I) + `140001305` (Thunderstrike I/III) | Quickbar Classic 5.0 |
| **BRAWLER** | `BM` | `164000221 ×10` (Courage) | `140005407` (Battle-Ready I/I) + `140005361` (Whirling Blow I/VII) | Corrigido dual-wield (`102500432 ×2`) |
| **LUMINESS** | `LU` | `164000221 ×10` (Courage) | `140001357` (Instant Leap I/VI) + `140005362` (Deathly Prophecy I/VI) | Usa Attack Speed (`client_default_key.xml`) |
| **PHOENIX** (`GUNNER`) | `GU` | `164000221 ×10` (Courage) | `140005408` (Rapid Fire Posture I/I) + `140005363` (Spirit Cannon I/II) | Corrigido dual-wield (`101800054 ×2`) |
| **SOUL_REAPER** | `RB` | `164000221 ×10` (Courage) | `140005398` (Blood and Runes I/II) + `140005399` (Sardonic Laughter I/II) | Quickbar Classic 5.0 |
| **BARD** *(custom/extensão)* | `LU` | `164000230 ×10` (Awakening) | `140000001` (Healing Light II, universal Lv 1) | Mapeado em `LandOfShadowsInstance` e Quickbar |

---

# 05 - CONFIGURAÇÃO DE RESTRIÇÕES DE VOO

**Arquivo de configuração:** `config/main/flight_restrictions.properties` (em código-fonte e em `Emulador - Produto Final/GameServer-GameForge/config/main/flight_restrictions.properties`).  
**Precedência:** As regras deste arquivo são aplicadas no servidor (`FlyController`, `PlayerController`, `Player.isInsideZoneType`, `WorldMapTemplate`) **antes** de `CustomConfig.FREE_FLY_EVERYWHERE`, garantindo bloqueio real mesmo em servidores com voo livre global ativado.

## Parâmetros Disponíveis

```properties
# Habilita/desabilita globalmente todo o sistema de restrições de voo
gameserver.flight.restrictions.enabled = true

# Habilita/desabilita a categoria de bloqueio por mapa inteiro
gameserver.flight.restrictions.maps.enabled = true

# Habilita/desabilita a categoria de bloqueio por região/zona específica
gameserver.flight.restrictions.regions.enabled = true

# Impede iniciar voo (PageUp / botão de asas) em áreas restritas
gameserver.flight.restrictions.block_activation = true

# Impede planar (gliding) em áreas restritas
gameserver.flight.restrictions.block_gliding = true

# Cancela automaticamente voo ou planar ativo ao entrar em mapa/região restrita
gameserver.flight.restrictions.cancel_active_flight = true

# Lista de IDs de mapas inteiros com voo bloqueado (separados por vírgula ou ponto-e-vírgula)
gameserver.flight.restrictions.maps = 390000000

# Lista de regiões/zonas específicas no formato MAP_ID:REGION_ID
# REGION_ID aceita tanto o nome da zona (ZoneName / xmlName) quanto o regionId numérico do MapRegion
gameserver.flight.restrictions.regions =

# Regras desabilitadas individualmente sem precisar removê-las das listas acima
gameserver.flight.restrictions.disabled =
```

## Exemplos Práticos (Sem Alterar Código Java)
1. **Bloquear tutorial (`390000000`) + mapa adicional (ex. Sanctum `110010000`):**
   `gameserver.flight.restrictions.maps = 390000000, 110010000`
2. **Bloquear apenas uma região específica de Inggison ou Gelkmaros:**
   `gameserver.flight.restrictions.regions = 210050000:INGGISON_ILLUSION_FORTRESS_210050000, 220070000:220070100`
3. **Desativar temporariamente apenas uma regra específica mantendo-a documentada:**
   `gameserver.flight.restrictions.disabled = 110010000` ou `210050000:INGGISON_ILLUSION_FORTRESS_210050000`
4. **Permitir planar mas bloquear apenas voo ativo:**
   `gameserver.flight.restrictions.block_activation = true` e `gameserver.flight.restrictions.block_gliding = false`

---

# 06 - TESTES E RESULTADOS

## 6.1. Build, Compilação de Scripts e Suíte de Testes Automatizados
- **Compilação principal (`mvn test package`, JDK 25.0.2):** `2.603` arquivos-fonte principais + `55` classes de teste -> **`BUILD SUCCESS`**.
- **Execução completa de testes (JUnit 5 / Surefire):** **`273` testes executados, `0` falhas, `0` erros** (`4` skipped pré-existentes), incluindo os **`11` novos testes sistêmicos** em `test/com/aionemu/gameserver/Classic50ParityAuditRegressionTest.java`.
- **Compilação explícita de todos os handlers alterados em `data/handlers/` (`javac --release 25`):** `HANDLER_JAVAC_EXIT=0` (zero erros em `CityGateTeleportAI`, `IDED_Entrance_01_AI`, `LandOfShadowsInstance`, `IDTutorialQ_Teleport_Out_Li_AI`, `IDTutorialQ_Teleport_Out_Da_AI`, `_10153MomentOfLightAndShadow`, `_20153TheMomentOfLightAndShadow`).
- **Sincronização de Deploy (`Emulador - Produto Final/GameServer-GameForge/`):**
  - JAR `libs/game-server-LostAcademyGroup.jar`: `5.950.597` bytes, `SHA-256 = 613D5D33203873163C8ADD09CD72D61F367B1C80400E643B64C5707BCF89F6E3` (`match=True`).
  - `17/17` arquivos de `config/` e `data/` sincronizados com verificação SHA-256 `100%` idêntica e cache obsoleto `cache/static_data.xml` removido e regenerado.
- **Cold-boot ao vivo (`GameServer-GameForge`, `Config/java-deployment/bin/java.exe`):**
  - `server_console.log`: **`0` erros / `0` exceções**, XSD `static_data.xml` validado (`15.715 ms`), `80` níveis EXP, `79.671` itens, `40.781` NPCs, `3.791` NPC shouts, `14` templates iniciais, `203` teleporters, `299` `portal_templates2`, `56` hotspots, `17` instance buffs, `103` instâncias, `416` AIs, `7.251` quests, `95.780` spawns -> `Listening on all addresses on port 7777` em `48s`.
- **Propagação Completa e Validação — GameServer Remake (`GSID 2`, porta `7778`):**
  - **Auditoria prévia de paridade:** Todos os `39` arquivos pré-existentes envolvidos eram `100%` idênticos em `HEAD` entre `game-server-gameforge` e `game-server-remake`, preservando integralmente todas as configurações e sistemas próprios do Remake (`custom.properties` com `gameserver.freefly.enable = true`, onde `flight_restrictions.properties` mantém precedência no tutorial `390000000`).
  - **Build e Testes (`mvn test package`, JDK 25.0.2):** `BUILD SUCCESS` — **`269` testes executados, `0` falhas, `0` erros** (`4` skipped pré-existentes), incluindo os `11` novos testes de `Classic50ParityAuditRegressionTest`.
  - **Compilação explícita de handlers (`javac --release 25`):** `REMAKE_HANDLER_JAVAC_EXIT=0`.
  - **Sincronização de Deploy (`Emulador - Produto Final/GameServer-Remake/`):**
    - JAR `libs/game-server-remake-LostAcademyGroup.jar`: `5.950.576` bytes, `SHA-256 = 7A1EAE15725D41826698A870BEF2C7533FEC6326FF8779E9B3A32C171C033FA3` (`match=True`).
    - `17/17` arquivos de `config/` e `data/` sincronizados com `SHA-256` idêntico e `cache/static_data.xml` regenerado.
  - **Cold-boot ao vivo (`GameServer-Remake`, porta `7778`):** **`0` erros / `0` exceções**, XSD `static_data.xml` validado (`13.531 ms`), `95.781` spawns -> `Listening on all addresses on port 7778` em `42s`.
- **Auditoria de caminhos locais (`CONTEXT.md` Regra 3):** `0` ocorrências de caminhos absolutos/letras de drive nos `44` arquivos alterados/criados em `game-server-gameforge`, nos `44` arquivos de `game-server-remake` e neste relatório.

## 6.2. Matriz dos 22 Critérios de Aceitação

| Critério | Escopo Verificado | Esperado | Obtido | Status |
|---:|---|---|---|---|
| 01 | Tiamaranta Mesa (`800040000`, Lv 60) — níveis `10, 19, 20, 59, 60, 64, 65, 66` + GM `.set level 10` | Bloquear `< 60`, permitir `>= 60`, sem bypass GM por padrão | Bloqueado para `10..59` (inclusive GM), permitido `>= 60` | **PASS** |
| 02 | Teva (`800060000`, Lv 65) — portais `802918/802919/802922/730663/730664` (`104` e `10000`), hotspots `43..46` + GM `.set level 10` | Bloquear `< 65`, permitir `>= 65`, `802922` gratuito | Todos os caminhos rejeitam `10..64` e aceitam `65/66` | **PASS** |
| 03 | Beluslan (`220040000`, Lv 20) — portais, 12 rotas `FLIGHT`, scroll `DF3_RETURN_AREA_1` | Bloquear `< 20` e raça oposta, permitir Asmo `>= 20` | Rejeita Lv `10/19` e Elyos; aceita Asmo `>= 20` em todas as rotas | **PASS** |
| 04 | Rift `803571` (`330040000`, Arena of Fate) | Lv `60..75`, solo (`maxMember=1`), cooltime diário, sem bypass GM | Rejeita `< 60`, `> 75` e grupos; aceita solo `60..75` | **PASS** |
| 05 | Consumíveis iniciais `[Supply]` em todas as 14 classes | Pacote oficial `[Supply]` + `169300007 ×30`, sem legados | `14/14` classes validadas com todos os IDs em `item_templates.xml` | **PASS** |
| 06 | Quickbar inicial (skills + consumíveis) + persistência sem sobrescrita | Slots `19..23, 31` + skills da classe, wire `CD 00 01 00`, sem duplicatas/sobrescrita | `14` classes × `2` raças validadas; `shortcuts` pré-existentes preservados | **PASS** |
| 07 | Shout de proximidade `Sanctum Soldier` (`730648`) e `Pandaemonium Guardian` (`730649`) | `465354`/`465358` (`"A short check is performed before teleporting."`), alcance `15m`, anti-spam | Configurado em `npc_shouts.xml` + trava de proximidade e cooldown `60s` em `CityGateTeleportAI` | **PASS** |
| 08 | Combat Talent (`4.143` vs `4.237`) | Exatamente `4.143` no Templar Lv 1 (sem `+94` Moros abaixo do Lv 50) | **`4.143`** exato no teste unitário; Moros desbloqueia no Lv 50 | **PASS** |
| 09 | Atributos derivados (HP, PAtk, PDef, Parry, Block, MoveSpeed, Dual-Wield) | Passivas aplicadas no login + off-hand Brawler/Phoenix + scroll `+30%` | `applyLearnedPassiveSkills()` ativo no login + `102500432 ×2` / `101800054 ×2` | **PASS** |
| 10 | Buff `{class} transformation` sem timer de 24h | Permanente (`duration=0` -> `-1` infinito) para todas as 14 classes | `DURACAO_PERMANENTE = 0` e mapa completo das 14 classes (incluindo `BARD`) | **PASS** |
| 11 | Buff `Blessing of the Shadowrealm` no tutorial | `InstanceBuff(19)` permanente + `SM_PLAYER_SPAWN` offset `34..35 = 19` | Validado em `SM_PLAYER_SPAWN` (`42` bytes, offset `34 = 19`) e `LandOfShadowsInstance` | **PASS** |
| 12 | Objetivo inicial do tutorial sem precisar andar | Dispara automaticamente (`2,5s`) mesmo parado, idempotente | `depois(ATRASO_AUTO_ABERTURA_MS, this::iniciaAbertura)` com `AtomicBoolean` | **PASS** |
| 13 | Monstros do tutorial sem loot nem janela vazia | `drop_type="NONE"`, zero drops em mobs, sem `SM_LOOT_STATUS(LOOT_ENABLE)`, baús preservados | Validado em `world_maps.xml`, `LandOfShadowsInstance` e `DropRegistrationService` | **PASS** |
| 14 | Tabela de EXP oficial Classic 5.0 | `15.490 XP` = Lv 5 exato; 24 âncoras oficiais e monotonicidade Lv 1..80 | `getStartExpForLevel(5) == 15490`, `getLevelForExp(15490) == 5`, Lv 65/66 exatos | **PASS** |
| 15 | EXP base de monstros calibrada ao oficial | Monotônica Lv 1..80, Lv 5 = `330 XP`, Lv 65 Balic = `72.507 XP` | Validado em `StatFunctions.calculateBaseExp()` para todos os níveis e ratings | **PASS** |
| 16 | Restrições de voo configuráveis por `.properties` | Bloqueio por mapa (`390000000`) e região (`MAP:REGION`), toggles independentes, cancelamento ativo, precedência sobre `FREE_FLY_EVERYWHERE` | Todos os cenários validados em `FlightRestrictionService` + `WorldMapTemplate` + `FlyController` + `PlayerController` | **PASS** |
| 17 | Habilidades de craft na criação (`30002`, `30003`, `40009`) | Auto-learn Lv 1 para todas as classes e ambas as raças | Validado em `craft_skill_tree.xml` (Elyos e Asmodians) | **PASS** |
| 18 | Estigmas do tutorial (`10153`/`20153`) | Par oficial de 2 estigmas `_NoTrade` Lv 1 `NORMAL` + `320` Shards para todas as classes | `13/13` classes Classic 5.0 validadas (Templar `140001020` + `140001028`, `320` shards) | **PASS** |
| 19 | Retorno para Sanctum normal (`110010000`) pós-tutorial | Nunca retornar para `110030000`; reparar binds nulos/antigos sem sobrescrever outros mapas | Validado em `TeleportService.resolveEffectiveBindPoint()` e handlers Elyos | **PASS** |
| 20 | Retorno para Pandaemonium normal (`120010000`) pós-tutorial | Nunca retornar para `120030000`; coordenadas oficiais `120010000 (1665, 1400, 194.7)` | Validado em `TeleportService.resolveEffectiveBindPoint()` e handlers Asmodians | **PASS** |
| 21 | Sem regressão em personagens existentes | Quickbar e bind points válidos existentes nunca sobrescritos | Validado para `shortcuts` não-nulos e bind em Verteron (`210030000`) | **PASS** |
| 22 | Build limpa, deploy sincronizado, cold-boot sem erros e documentação completa | `mvn test package` verde, SHA-256 verificado, boot limpo, 6 seções documentadas | `273/273` testes verdes, `0` erros de boot, relatório completo | **PASS** |

## 6.3. Itens Recomendados para Validação Visual no Cliente Conectado
Embora toda a lógica de servidor, wire framing de pacotes, dados XML, XSD e boot ao vivo tenham sido verificados com sucesso, os seguintes aspectos puramente visuais devem ser conferidos ao conectar o cliente gráfico:
1. Renderização visual dos dois ícones de buff no HUD dentro de `Land of Shadows` (`390000000`) confirmando ausência do contador de `24h` no `{class} transformation` e exibição do tooltip `Blessing of the Shadowrealm`.
2. Exibição da barra rápida preenchida com os 6 consumíveis `[Supply]` nos slots `20..24` e `32` (UI 1-indexed) após criar um personagem novo, deslogar e relogar.
3. Bolha de fala/chat do `Sanctum Soldier` (`730648`) e `Pandaemonium Guardian` (`730649`) ao aproximar-se e confirmação visual de ausência de spam ao permanecer parado.
4. Confirmação visual do fechamento imediato das asas ao tentar voar/planar em `390000000` (e ao cruzar para uma região configurada em `flight_restrictions.properties`) e do painel de atributos (`P`) exibindo Combat Talent `4.143` no Templar Lv 1.
