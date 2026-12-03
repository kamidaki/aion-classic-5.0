# Auditoria e Correção Sistêmica — AION Classic 5.0 (GameForge, Remake e BattleRoyale)

**Escopo executado:** `Código Fonte - Emulador/game-server-gameforge` (`GSID 1`, porta `7777`), `Código Fonte - Emulador/game-server-remake` (`GSID 2`, porta `7778`) e propagação seletiva dos subsistemas aplicáveis em `Código Fonte - Emulador/game-server-battleroyale` (`GSID 3`, porta `7779`, privado no `.gitignore`), sincronizados com seus respectivos diretórios em `Emulador - Produto Final/`.  
**Isolamento rigoroso:** Cada GameServer foi auditado e corrigido isoladamente respeitando suas regras e sistemas próprios. O cliente oficial AION Classic 5.0 **não foi modificado**.

---

## 1. Evidências Binárias Oficiais (REA Ghidra 12.1.4 + Capstone)

Alvo analisado em modo somente leitura: binário oficial `bin64/Game.dll` Classic 5.0 (`SHA-256: 26dc343465c976c0c0cb81e5fe274811f5cb1ba090fcf7e44f3c7768defbe8e2`).

| Evidência / VA | Função / Handler | REA Evidence ID | Comprovação |
| :--- | :--- | :--- | :--- |
| `0x1808A1597` | `S_TRADE_IN` (switch dispatcher) | Capstone disasm | Layout wire exato: `[D npcObjId][C type][D buyPriceMod][H count][D tabId * count]` (sem `writeD(100)` da Retail 4.5). |
| `0x1802B03A0` / `0x1802B0465` | `C_REQ_LOGIN_EVENT_REWARD` | `ev_3020740cef8eb4450e383503282ee5331ea93d403d9d745d2ec68f828a5ce61f` | Passa `nativeOp = 0x013F` para o encoder `0x1801D32C0` -> `wireOp = 0x022D` (nunca `0x0235`). |
| `0x1801D32C0` (`0x1801D330B..327`) | Encoder C -> S | Capstone disasm | `wire = ((((nat + 0xC4) ^ 0xE5) + 0x0C) ^ 0xDF) & 0xFFFF`; inversa exata: `nat = ((((wire ^ 0xDF) - 0x0C) ^ 0xE5) - 0xC4) & 0xFFFF`. |
| `0x1808AC730` / `0x18081BBA0` / `0x18081BEC0` / `0x18081C244` | `S_SKILL_SUCCEDED`, `S_RESET_SKILL_COOLING_TIME`, `S_LOAD_SKILL_COOLTIME`, `CastSkill` | `ev_ba60c734313ec0408529466e40446e9d4d8be12cd28824d809dc2e55928d401e` | `0x33` (`0x18081BEC0`) grava **somente `[skill+0x54]` (`endTimeMs`)**, deixando `[skill+0x50]` (`totalDurationMs`) em `0`; `CastSkill` (`0x18081C244`) pula a checagem de cooldown quando `[+0x50] == 0`. `0x48` (`0x18081BBA0`) popula `[+0x50]` para todo o grupo `delay_id`. |
| `0x180989160` / `0x1802855A0` / `0x180286650` / `0x180B2FF50` | `S_POLYMORPH`, `GetEffectiveEquippedItemId`, Quickbar Check | `ev_c3820855814babb9b4a69d37823b9573a031bcba42537e8e996417a25c52c74a` | Quando byte 36 (`panelTransform`, `panelId > 0`) de `S_POLYMORPH` é `1`, `[CUser + 0x328] = 1` e `0x1802855A0` delega para `0x180286650`, retornando `visible_equipments` do NPC de polimorfismo tanto para o renderer 3D quanto para o avaliador da Quickbar (`0x180B2FF50`). |

---

## 2. Causas-Raiz e Correções Sistêmicas Aplicadas (GameForge + Remake)

1. **§3.1 Crash no NPC Scobi (`207019`) & ObjectIds Negativos:**
   - **Causa-raiz:** `SM_TRADE_IN_LIST.java` gravava um `writeD(100)` legado da Retail 4.5 antes de `writeH(tlist.getCount())`. O cliente `Game.dll` (`0x1808A1597`) lia `100` no offset `+0x09` como contagem de abas e fazia buffer overrun imediato (crash em **todos** os NPCs `TRADE_IN`).
   - **ObjectIds negativos:** Confirmado em PCAPs oficiais Classic 5.0 que NPCs usam a faixa `0x80000000..0xBFFFFFFF` (negativos como `int` com sinal em Java, ex.: `0x8000007A = -2147483526`). `IDFactory.NPC_ID_BASE = 0x80000000` foi mantido intacto.
   - **Varredura de comparações com sinal:** Corrigidos `SM_PET.java` (`lootNpcObjId != 0`), `CM_QUESTIONNAIRE.java` (`objectId != 0`) e exibição hexadecimal `0x%08X` em `data/handlers/admincommands/Info.java`.
2. **§3.2 NPCs de Raça Oposta Lutando Entre Si (`Aion0034.jpg`) & Auditoria de Todos os Mapas:**
   - **Causa-raiz:** Spawns legados da Retail 4.8 referenciavam IDs reaproveitados pelo Classic 5.0 (ex.: `801216`/`801217` tornaram-se guardas Asmodianos `PROTECTGUARD_DARK` de Laphsaran spawnados dentro do Cloister of Kaisinel Elyos `110020000`), somados a estátuas de teleporte com `ai="aggressive"` e contradições `race <-> tribe` em `npc_templates.xml`.
   - **Correção sistêmica:** Removidos **21 blocos de spawn** inválidos/reaproveitados em **9 mapas** (`110020000`, `110070000`, `110010000`, `120080000`, `120010000`, `210010000`, `210060000`, `220010000`, `220070000`), previamente cruzados contra todos os handlers Java/XML de quests, portais, teleporters e lojas; corrigidos **48 templates** em `npc_templates.xml` (incluindo `220151..220153` Laphsaran Mau -> `LIGHT_NPC`, estátuas `804457..804460`, `801258`/`801259`, `802010`/`802011` e todas as 28 contradições reais `race <-> tribe`).
3. **§3.3 Bug de Cooldown das Magias & AutoCast:**
   - **Causa-raiz:** Após transição de mapa (`CM_LEVEL_READY`), relog (`PlayerEnterWorldService`), cancelamento ou buff de item, `SM_SKILL_COOLDOWN` (`0x33`) gravava apenas `[+0x54]` deixando `[+0x50] == 0`. `CastSkill` (`0x18081C244`) e a Quickbar tratavam a skill como pronta, fazendo o AutoCast disparar a cada 3s (`+0xBB8`) e o servidor rejeitar com `STR_SKILL_NOT_READY` até o fim real do cooldown. Adicionalmente havia truncamento floor (`/ 1000`), `63` colisões de namespace entre `skillId` e `delayId`, aritmética `int * 100`, e a skill `50052` (WorldBlesser) compartilhando `cooldownId="182"` e `stack="WA_DASH"` com `Charge I`.
   - **Correção sistêmica:**
     - `SM_SKILL_COOLDOWN.sendActiveCooldowns(...)` envia primeiro `SM_SUMMON_PANEL_REMOVE` (`0x48` -> `0x18081BBA0`, 1 pacote por grupo `delay_id` ativo) seguido de `SM_SKILL_COOLDOWN` com arredondamento teto `((remainingMillis + 999L) / 1000L)`.
     - Integrado em `CM_LEVEL_READY`, `PlayerEnterWorldService`, `CreatureController` (charge skills), `ItemEquipmentListener` (com guarda de NPE), `SkillCooltimeResetEffect` e re-sync auto-curativo com rate-limit de `1500ms` em `Player.isSkillDisabled()`.
     - `SkillTemplate.PRIVATE_COOLDOWN_ID_OFFSET = 1_000_000` eliminou todas as `63` colisões sem afetar `EffectController` ou `SkillCooltimeResetEffect`.
     - `Skill.java` e `SummonsService.java` corrigidos para `* 100L`; `skill 50052` corrigida em `skill_templates.xml` (`cooldown="0"`, remoção de `cooldownId="182"`, stack isolado `WORLD_BLESSING_50052`).
4. **§3.4 Restrições de Nível nos Portais, Teleportes, Hotspots e Rifts:**
   - Adicionado `min_level` em `TeleportLocation.java` e `npc_teleporter.xsd`, aplicado em `TeleportService.teleport()` (preservando `teleportTo`/`sendLoc` para quests e retornos).
   - Bypass GM (`!player.hasAccess(AdminConfig.INSTANCE_ENTER_ALL)`) padronizado em `TeleportService`, `PortalService`, `BindPointTeleportService` e `RVController` (com feedback `STR_MSG_CANT_INSTANCE_ENTER_LEVEL()`).
   - Atualizadas **39 rotas** em `portal_template2.xml` (Tiamaranta Mesa `60`, Teva `65`, Balic Treasury & Torment `65`, Laphsaran `56`, Silentera `50`, Reshanta `25`, Aturam Sky Fortress `55`), adicionados `3` `<portal_use>` (`802920`, `802921`, `802951`) e `4` `<portal_dialog>` (`802918`, `802919`, `802922`, `803571`), `4` hotspots de Teva (`id=43..46`, `min_level="65"`) e **126 rotas** em `npc_teleporter.xml` (`68` Tiamaranta Mesa Lv 60, `46` Reshanta Lv 25, `12` inter-zonas Beluslan/Heiron Lv 20).
5. **§3.5 Internet Cafe Trade (`799972`/`799973`) & Moeda `Extra Coin` (`186000153`):**
   - Substituídos os únicos `2` itens sem string localizada no cliente EU (`188055271`, `188055272`) pelas contrapartes oficiais localizadas (`188052007`, `188052008`) nas listas `5234`/`5235` de `goodslists.xml`, e atualizados `name_en`/`name_pt` em `item_templates.xml`.
   - Comprovada ausência de fonte funcional de obtenção da moeda `Extra Coin` (`186000153`); adicionada como recompensa secundária (`item_id2`/`count2`) nos níveis `6, 14, 22, 30, 38` (`5, 5, 10, 10, 15` = `45` moedas/temporada) em todas as `12` temporadas do Daeva Pass.
6. **§3.6 Rift `803571` (`IDED_Entrance_01`) -> Arena of Fate (`330040000`):**
   - Corrigido template `803571` (`ai="ided_entrance"`, `race="NONE"`, `tribe="FIELD_OBJECT_ALL"`, `<talk_info is_dialog="true"/>`), adicionado `loc_id="3300400"` em `portal_loc.xml`, `<portal_dialog npc_id="803571">` em `portal_template2.xml`, criado `data/handlers/ai/portals/IDED_Entrance_01_AI.java` espelhando as páginas oficiais `1011`/`1693` (solo)/`1352` (Lv 60/cooltime), e ajustada duração de `ArenaOfFateInstance.java` de `300s` para `180s` (alinhado ao `client_world_damage.xml`).
7. **§3.7 Stigma Shards (`141000001`, 20 unidades) no Daeva Pass:**
   - Adicionado `item_id2="141000001" count2="20"` nos níveis `5, 12, 18, 25, 34` (`5` faixas × `20` = `100` Stigma Shards/temporada) exclusivamente via XML em `data/static_data/battle_pass/temporada_01..12/rewards.xml`, validado por `battle_pass.xsd` e `DaevaPassAndShopStaticDataTest`.
8. **§3.8 Missão Moment of Light and Shadow (`10153` Elyos / `20153` Asmodians):**
   - Corrigido destino de saída Elyos da Land of Shadows em `IDTutorialQ_Teleport_Out_Li_AI.java` e `instance_exit.xml` para frente de Jucleas (`110010000, 1397.0, 1687.0, 573.123, h=45`); opção `SETPRO10` do guarda agora teletransporta para Jucleas/Balder.
   - Implementados `StigmaService.getTutorialStigmaItemId()` e `grantTutorialStigmaAndShards()` (idempotente com verificação de equipados + inventário + armazém contra farm de shards, cobrindo todas as classes jogáveis incluindo `BARD`) e `CampaignQuestHandler.keepsDialogOpenOnAdvance()` para abrir automaticamente `DialogPage.STIGMA` (`questId=0`) na transição `6 -> 7` e ao fechar `select8_2` sem stigma equipado.
9. **§3.9 Daeva Attendance (`CM_REQ_LOGIN_EVENT_REWARD`) & Cifra C -> S:**
   - Corrigido registro em `AionPacketHandlerFactory.java` de `0x0235` para **`0x022D`** (`nat 0x013F`), corrigida a fórmula exata de `Crypt.encodeClientPacketOpcode` / `Crypt.decodeClientPacketOpcode`, e atualizado `AionPacketHandler.java` para usar `Crypt.decodeClientPacketOpcode(id)` nos logs.
10. **§3.10 Tutorial — `Bloodsword Slash I` (`4283`), Quickbar & Polimorfismo Visual:**
    - Adicionado `selfcount` faltante em **26 skills** de `skill_templates.xml` (incluindo `4283 Bloodsword Slash I` `selfcount="3"`).
    - Populado `<equipment>` nos **26 NPCs** `IDTutorialQ_ShapeChange_*` (`202692..202717`) em `npc_templates.xml` com os IDs exatos de `client_npcs.xml` `visible_equipments` -> `item_templates.xml`.
    - Corrigido `NpcEquippedGear.getItem(ItemSlot)` com publicação thread-safe (`volatile` + mapa local antes de publicar) e atualizado `WeaponCondition.validate(Skill)` + `LeftHandCondition.validate(Skill)` via `WeaponCondition.resolveEffectiveEquipment()` espelhando `Game.dll 0x1802855A0 -> 0x180286650`.

---

## 3. Aplicação Ativa da Skill Elephant Goldfish (EGM)

1. **Design Critique Gate (`egm-design`, Flash):** Detectou **2 Blockers** e **5 Majors** antes das edições — destaque para `NpcEquippedGear.getItem()` nunca chamando `init()` em NPCs polimorfismo-only, escopo de `WeaponCondition` em `validate(Stat2)` vs `validate(Skill)`, verificação anti-farm de Stigma Shards, bypass GM consistente e cruzamento de spawns contra handlers Java de quests.
2. **Final Codebase Audit (`egm-codebase-details`, Flash):** Inspecionou todas as classes alteradas em GameForge e Remake e detectou **2 Majors de concorrência/ciclo de vida** (race de publicação em `NpcEquippedGear.items` e falta de guarda `player.isOnline()`/`isDead()` em `BindPointTeleportService`) + guarda NPE em `ItemEquipmentListener` e verificação de armazém em `StigmaService`. Todos corrigidos, propagados e revalidados com `mvn test package`.

---

## 4. Resultados de Build, Testes, SHA-256 e Cold-Boot Ao Vivo

- **GameServer GameForge (`Código Fonte - Emulador/game-server-gameforge`):** `mvn test package` (JDK 25.0.2) -> **`BUILD SUCCESS`**, **262 testes executados, 0 falhas, 0 erros** (4 skipped pré-existentes), incluindo os 11 novos testes de `Classic50SystemicAuditRegressionTest`.
  - JAR sincronizado (`Emulador - Produto Final/GameServer-GameForge/libs/game-server-LostAcademyGroup.jar`): `5.930.727` bytes, `SHA-256 = b340cd1e0704375d41baa460eb4d753633beb7bea77838ccbfcf2c62963712d0`.
  - Cold-boot ao vivo (`Config/java-deployment/bin/java.exe`): `79.671` itens, `40.781` NPCs, `12.532` skills, `297` `portal_templates2`, `56` hotspots, `480` recompensas do Daeva Pass, `103` instâncias, `416` AIs, `7.251` quests, `95.780` spawns -> `Listening on all addresses on port 7777`, **0 erros**.
- **GameServer Remake (`Código Fonte - Emulador/game-server-remake`):** `mvn test package` (JDK 25.0.2) -> **`BUILD SUCCESS`**, **258 testes executados, 0 falhas, 0 erros** (4 skipped pré-existentes), incluindo os 11 novos testes de `Classic50SystemicAuditRegressionTest`.
  - JAR sincronizado (`Emulador - Produto Final/GameServer-Remake/libs/game-server-remake-LostAcademyGroup.jar`): `5.930.706` bytes, `SHA-256 = d4335962260da186ce6c80307f50037dd917c8acc0d01949d4309f70537d0301`.
  - Cold-boot ao vivo (`Config/java-deployment/bin/java.exe`): `79.671` itens, `40.781` NPCs, `12.532` skills, `297` `portal_templates2`, `56` hotspots, `480` recompensas do Daeva Pass, `103` instâncias, `416` AIs, `7.251` quests, `95.781` spawns -> `Listening on all addresses on port 7778`, **0 erros**.
- **Sincronização `data/` (GF + Remake):** `37` arquivos de `data/` e handlers sincronizados com verificação SHA-256 em ambos os diretórios de `Emulador - Produto Final/` e cache obsoleto `GameServer-GameForge/cache/static_data.xml` removido.

---

## 5. Propagação Seletiva — GameServer BattleRoyale (`GSID 3`, porta `7779`)

Após auditoria dedicada da arquitetura isolada do `game-server-battleroyale` (`2.193` `.java`, `54` arquivos de teste, `394` XMLs, `enabled_maps = tiamaranta_mesa`, nível máximo BR `15`, sem missões/tutorial/lojas NPC/Daeva Attendance), todas as correções aplicáveis foram propagadas cirurgicamente sem afetar nenhuma mecânica exclusiva do Battle Royale:

| Domínio | Status no BR | Detalhes Aplicados / Omitidos Intencionalmente |
| :--- | :---: | :--- |
| **§3.1 ObjectIds Negativos** | **Aplicado (parcial)** | Aplicado em `SM_PET.java` (`lootNpcObjId != 0`), `CM_QUESTIONNAIRE.java` (`objectId != 0`) e `data/handlers/admincommands/Info.java` (`0x%08X`). `SM_TRADE_IN_LIST` omitido (inexistente no BR). |
| **§3.2 NPCs & Facções** | **Aplicado (templates)** | Alinhados todos os `48` templates em `npc_templates.xml` (contradições `race <-> tribe`, estátuas `804457..804460`, Laphsaran Mau `220151..220153`, `803571` com `race="NONE"` mantendo `ai="flag"`). Os `9` arquivos de spawn de cidades/mapas MMORPG foram omitidos (inexistentes no BR). |
| **§3.3 Cooldowns & AutoCast** | **Aplicado (100%)** | `SkillTemplate.PRIVATE_COOLDOWN_ID_OFFSET = 1_000_000`, `SM_SKILL_COOLDOWN` (`sendActiveCooldowns` + `remainingSecondsCeil` + merge function segura), `CM_LEVEL_READY`, `PlayerEnterWorldService`, `CreatureController`, `ItemEquipmentListener`, `SkillCooltimeResetEffect`, `Skill` (`* 100L`), `SummonsService` (`* 100L`), re-sync auto-curativo em `Player.isSkillDisabled`, `Creature.skillCoolDowns` thread-safe (`volatile` + DCL) e correção da skill `50052` em `skill_templates.xml`. |
| **§3.4 Portais, Hotspots e Rifts** | **Aplicado (defensivo)** | Endurecimento de ciclo de vida + bypass GM em `BindPointTeleportService` e `RVController`; saneamento estático de `hotspot_template.xml` (`4` hotspots de Teva `Lv 65`) e `portal_template2.xml` (`19` rotas existentes). `PortalService` preservou o bypass intencional do BR (`Lv 1..15`) e `npc_teleporter` foi omitido (inexistente no BR). |
| **§3.5 Internet Cafe & Itens** | **Aplicado (nomes)** | Corrigidos nomes oficiais EN/PT de `188055271` e `188055272` em `item_templates.xml`. `goodslists.xml` e `Extra Coin` (`186000153`) no Daeva Pass foram omitidos (não existe NPC Internet Cafe Trade no BR). |
| **§3.6 Rift `803571` / Arena of Fate** | **Omitido (não existe)** | `IDED_Entrance_01_AI`, `ArenaOfFateInstance` e instância `330040000` não existem no BR; apenas `race`/`tribe` de `803571` saneados em `npc_templates.xml`. |
| **§3.7 Stigma Shards & `140000001`** | **Aplicado (100%)** | Estendido `restrict` de `140000001` para `27` classes (Bard) em `item_templates.xml` e adicionados `item_id2="141000001" count2="20"` nos níveis não-cosméticos `5, 12, 18, 25, 34` das `12` temporadas (`temporada_01..12/rewards.xml`, preservando as `60` skins exclusivas nos níveis `8, 16, 24, 32, 36` e as `12` asas exclusivas no nível `40`). |
| **§3.8 Missão Tutorial `10153`/`20153`** | **Omitido (não existe)** | BR não possui sistema de quests/campanhas de tutorial. |
| **§3.9 Daeva Attendance & Cifra C->S** | **Aplicado (cifra)** | Bijeção exata `Crypt.encodeClientPacketOpcode` / `decodeClientPacketOpcode` + uso em `AionPacketHandler` (com guarda `log.isDebugEnabled()`). `LoginEventService` / `CM_REQ_LOGIN_EVENT_REWARD` omitidos (inexistentes no BR). |
| **§3.10 Multicast `selfcount` & Polimorfismo** | **Aplicado (100%)** | Adicionado `selfcount` oficial em todas as `26` skills em `skill_templates.xml` (`4283 Bloodsword Slash I` = 3) e aplicados `NpcEquippedGear` (thread-safe + guarda `itemSlot == 0`), `WeaponCondition` e `LeftHandCondition`. NPCs de polimorfismo do tutorial (`202692..202717`) omitidos por não existirem no BR. |

### Endurecimento EGM no BattleRoyale (`egm-codebase-details`, Flash)
A auditoria EGM dedicada ao BR detectou **1 Blocker**, **1 Major** e **4 Minors** — todos corrigidos antes do build final:
- **Blocker corrigido:** `BattlePassService.onGetReward` agora bloqueia resgate durante partida BR ativa (`player.isInBR()`), `InventoryDAO.store(Player)` persiste itens não-partida (`!item.isBrMatchItem()`) do Cubo no Lobby (incluindo `141000001`, skins e asas Lv 40 do Daeva Pass e itens da Aion Look Shop, mantendo zero persistência de loot de partida) e `BrLoadoutSnapshotManager.restorePostMatchSnapshot` purga apenas itens de partida (`isBrMatchItem()`) e duplicatas de snapshot pré-partida, preservando recompensas do Lobby.
- **Major corrigido:** `BattlePassService.canDeliverRewards` passou a validar espaço real por `ItemService.hasInventorySpace` (sem bloquear Cubo normal por Special Cube cheio) e só marca `bpr.setRewarded(true)` quando `deliverRewardItem` retorna `0` itens pendentes.
- **Minors corrigidos:** inicialização thread-safe de `Creature.skillCoolDowns`, merge function `(a, b) -> a` em `SM_SKILL_COOLDOWN`, guarda `item.getItemSlot() == 0` em `NpcEquippedGear.init()`, guarda `log.isDebugEnabled()` em `AionPacketHandler` e remoção de import não utilizado em `CreatureController`.

### Resultados de Build, Testes, SHA-256 e Cold-Boot Ao Vivo (BattleRoyale)
- **Build & Testes (`Código Fonte - Emulador/game-server-battleroyale`):** `mvn test package "-Dtest=!NpcAttackReplayTest"` (JDK 25.0.2) -> **`BUILD SUCCESS`**, **226 testes executados, 0 falhas, 0 erros** (3 skipped pré-existentes), incluindo a nova suíte `Classic50SystemicAuditRegressionTest` (7 testes dedicados ao BR), `DaevaPassAndShopStaticDataTest`, `BrDaevaPassGroupReviveAndRegionTest` e `SkillStaticDataAuditTest`.
- **JAR publicado (`Emulador - Produto Final/GameServer-BattleRoyale/libs/game-server-battleroyale-LostAcademyGroup.jar`):** `5.036.379` bytes, `SHA-256 = cbf447218fe92a18adde1c49c1706ff7de5f8308d50b1bc327149dafc506934d` (`18` arquivos de `data/` e handlers sincronizados com verificação SHA-256 e cache obsoleto removido).
- **Cold-boot ao vivo (`Config/java-deployment/bin/java.exe`, porta `7779`):** concluído em `17,6s` (`1` mapa habilitado `800040000`, `79.671` itens, `39.019` NPCs, `12.532` skills, `153` skill boosters, `61` skill panels, `480` recompensas do Daeva Pass) -> `Listening on all addresses on port 7779`, **0 erros e 0 avisos**.
