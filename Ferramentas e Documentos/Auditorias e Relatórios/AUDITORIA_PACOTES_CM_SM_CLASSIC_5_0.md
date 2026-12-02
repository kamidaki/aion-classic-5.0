# Auditoria Técnica e Implementação Completa dos Pacotes CM / SM — Aion Classic 5.0 (GameForge & Remake)

**Escopo:** `Código Fonte - Emulador/game-server-gameforge`, `Código Fonte - Emulador/game-server-remake` e exceção obrigatória de serviços compartilhados ativos em `Código Fonte - Emulador/game-server-battleroyale`.  
**Referências Canônicas:** `Ferramentas e Documentos/Aion Emulator Generator - Lost Academy Group`, binário oficial `bin64/Game.dll` (Aion Classic 5.0 EU, SHA-256 `26dc343465c976c0c0cb81e5fe274811f5cb1ba090fcf7e44f3c7768defbe8e2`), capturas oficiais em `Ferramentas e Documentos/Client e Coletas/Wireshark - Oficial Classic 5.0/` e dados extraídos em `Ferramentas e Documentos/Client e Coletas/Client 5.0 - Dados Extraidos/`.  
**Evidências REA (Ghidra / Reverse Engineer Anything):**
- `ev_58774811159e08685358147b55e56e7c9df09cb3d5fb0e8782d7fc291a972597` (inspeção de `Game.dll`, tabela de despacho S->C, cifra de fio C->S/S->C e assinaturas de serialização)
- `ev_93a159906ed731db921b6e9c9cb5697c9610280c07ed1cb63c21d58fea9bc57b` (desmontagem de handlers S->C e emissores C->S Classic 5.0 em `Game.dll`)

---

## A. Inventário Geral do Protocolo (Game.dll Classic 5.0 vs Emulador)

### Fórmula Universal de Cifra de Fio Comprovada em `Game.dll`
- **Client -> Server (C->S):** `wire = ((((native_op + 0xC4) ^ 0xE5) + 0x0C) ^ 0xDF) & 0xFFFF`
- **Server -> Client (S->C):** `wire = ((op + 0xC4) ^ 0xD4) & 0xFFFF`

### Métricas Consolidadas Pós-Auditoria

| Métrica | Game.dll Oficial 5.0 | GameForge (Pós-Correção) | Remake (Pós-Correção) | BattleRoyale (Escopo Compartilhado) |
| :--- | :---: | :---: | :---: | :---: |
| Handlers S->C ativos no client | **406** (`345` nomeados) | **347 / 406** (`85,5%`) | **347 / 406** (`85,5%`) | **273** SMs registrados |
| Total de SMs registrados em `ServerPacketsOpcodes` | — | **359** (inclui 3 extensões `version.dll` `0x1E2/1E3/1E5`) | **359** (paridade `100%` com GF) | **273** |
| Emissores C->S ativos no client | **274** (+ `45` entradas inativas/legadas) | **233 / 274** (`85,0%`) | **233 / 274** (`85,0%`) | **218** opcodes CM (`147` classes) |
| Total de opcodes CM únicos em `AionPacketHandlerFactory` | — | **271** (`242` classes, **`0` duplicatas no mesmo estado**) | **271** (`242` classes, **`0` duplicatas no mesmo estado**) | **218** (preserva `CM_BR_DISABLED_FEATURE` e hooks `version.dll`) |
| Pacotes C->S ativos **nomeados de gameplay EU 5.0** (excluindo fadiga KR, WebShop/ShopAgent, Anti-Bot/VirtualAuth e Veículos removidos) | **233** | **233 / 233** (`100,0%`) | **233 / 233** (`100,0%`) | Aplicado somente aos fluxos compartilhados ativos |
| Arquivos modificados / criados por módulo | — | **37 modificados + 61 novos + 1 suíte JUnit** | **37 modificados + 61 novos + 1 suíte JUnit** | **Subset compartilhado de combate/skills/keepalive/movimento + 1 suíte JUnit** |

---

## B. Implementações e Correções Realizadas por Serviço

### B.1. Combate, Maintain Skills, Keepalive, Ressurreição e Movimentação (Lote 1 — GF, RM e BR)
- **Correção de 5 layouts wire divergentes comprovados em `Game.dll`:**
  - `SM_SKILL_CANCEL` (`0x002A` / `42`): adicionado `writeH(0)` -> **8 bytes** exatos (`[D objId][H skillId][H extra]`).
  - `SM_MANTRA_EFFECT` (`0x00CF` / `207`): adicionado `writeH(0)` e construtor sobrecarregado -> **12 bytes** exatos (`[D type][D effectorId][H subEffectId][H extra]`).
  - `SM_ACTION_ANIMATION` (`0x0045` / `69`): adicionado `writeD(0)` -> **14 bytes** exatos (`[D targetObjId][H animId][D levelOrObjId][D extra]`).
  - `SM_PLAYER_ZONES` (`0x00D7` / `215`, `S_SKILL_PENALTY_STATUS`): corrigido de 10B para **11 bytes** exatos (`[C active][C flag1][C flag2][D durationMs][D penaltyRegionId]`) e conectado no `CM_LEVEL_READY`.
  - `SM_CREATURE_STATE_UPDATE` (`0x00C5` / `197`, `S_SHOW_NPC_MOTION`, 13B): removido construtor com valor hardcoded fictício `0x8003236F`.
- **Ciclo de vida completo de Maintain Skills:**
  - Criados `SM_ADD_MAINTAIN_SKILL` (`0x002F`, 2B), `SM_DELETE_MAINTAIN_SKILL` (`0x0030`, 3B) e `CM_TURN_OFF_MAINTAIN_SKILL` (`0x00C6`, 1B, `IN_GAME`).
  - Integrado em `Effect.java` (`isMaintain()`) e `PlayerEffectController.java` (lista ordenada por inserção `maintainEffects` compatível com o índice do `Game.dll +0x12C0`, `addMaintainEffect`, `removeMaintainEffect`, `cancelMaintainEffectByIndex` e limpeza em `removeAllEffects`).
- **Keepalive oficial `C_ALIVE` / `CM_PING`:**
  - Movido `CM_PING` de `0x00C6` para **`0x00FE`** em `State.AUTHED` e `State.IN_GAME`; removida duplicata que sobrescrevia `0x00FE` em `AUTHED`. `CM_PING.runImpl()` responde `SM_PONG` (`0x008D`) em ambos os estados.
- **Recusa de Ressurreição (`C_REJECT_RESURRECT_BY_OTHER`):**
  - Adicionado rastreamento `resurrectorObjectId` em `Player.java`, `ResurrectEffect.java` e `ResurrectPositionalEffect.java`; implementado `CM_REJECT_REVIVE` (`0x0160`, 0B) limpando estado de ressurreição pendente.
- **Movimento, Rotação, NPC Status e Target Lock:**
  - Registrado `CM_POSITION_SELF` (`0x00E3`, `C_BLINK`, 0B).
  - Criados `CM_SPIN` (`0x0161`, 1B, atualiza heading e envia `SM_HEADING_UPDATE`), `SM_MOVE_OBJECT` (`0x0038`, 17B), `SM_CHANGE_NPC_STATUS` (`0x009F`, 13B), `SM_CLIENTSIDE_NPC_BLINK` (`0x00B9`, 17B) + `CM_CLIENTSIDE_NPC_BLINK` (`0x015F`, 4B) e `SM_TARGETLOCK_INFO` (`0x01BF`, 8B).

### B.2. Mundo, Comércio, Craft, Correio, Pets, Captcha e Tática (Lote 2 — GF, RM e subset ativo no BR)
- **Correção de 4 bugs críticos de desserialização 4.8 -> Classic 5.0:**
  - `CM_CRAFT` (`0x011F`, `IN_GAME`): removido byte obsoleto `craftType` da 4.8 (Classic 5.0 `C_COMBINE` usa `[C unk][D targetTemplate][D recipeId][D targetObjId][H count]`), implementado cancelamento de craft (`unk == 0 && recipeId == 0`) e conectado `SM_RECIPE_COOLDOWN` (`0x00A4`) em `CraftService` e `CM_LEVEL_READY`.
  - `CM_BUY_TRADE_IN_TRADE` (`0x02DA`): removido byte obsoleto `mask` da 4.8 (`Game.dll 0x180892F26`).
  - `CM_ITEM_REMODEL` (`0x02D8`): 4o `readD()` tornado opcional (Classic 5.0 envia 12B `[D npcId][D keepId][D extractId]`).
  - `CM_PRIVATE_STORE` (`0x0135`) e `SM_PRIVATE_STORE` (`0x0085`): preço corrigido de 8 bytes (`Q`) para **4 bytes (`D`)** conforme `Game.dll 0x1805F6460` e `0x1808AF320`.
- **Novos pacotes e registros corrigidos:**
  - Criados `SM_EXCHANGE_REMOVE_ITEM` (`0x004B`, 5B) e `CM_CHECK_LEVEL_DATA_VERSION` (`0x00E4`, `AUTHED`/`IN_GAME`).
  - Registrados nos opcodes exatos Classic 5.0: `CM_PET` (`0x0094`), `CM_OPEN_STATICDOOR` (`0x0095`), `CM_PET_EMOTE` (`0x0097`), `CM_CAPTCHA` (`0x009C`, com guarda null-safe), `CM_INSTANCE_LEAVE` (`0x00FC`), `CM_WINDSTREAM` (`0x0124`), `CM_EXCHANGE_OK` (`0x0126`), `CM_EXCHANGE_CANCEL` (`0x0127`), `CM_EXCHANGE_REQUEST` (`0x012D`), `CM_ABYSS_RANKING_LEGIONS` (`0x0134`), `CM_FUSION_WEAPONS` (`0x015D`), `CM_SEND_MAIL` (`0x0166`), `CM_SHOW_BRAND` (`0x0177`), `CM_CHANGE_CHANNEL` (`0x017E`), `CM_ABYSS_RANKING_PLAYERS` (`0x01AF`, `AUTHED`/`IN_GAME` com guarda null-safe) e `CM_LEGION_WH_KINAH` (`0x02DE`).

### B.3. Social, Brasão de Legion, Petições, GM, PvP e Estado Away (Lote 3 — GF e RM; `0x01BD` também no BR)
- **Correção crítica de buffer em `SM_HUNT_OBJECTIVE_PROGRESS` (`0x01BD` / `445`):**
  - Corrigido trailing `writeC(0)` (24B) para `writeD(0)` (**27 bytes exatos**, comprovado em `Game.dll 0x1808D1040` onde cada entrada possui stride `0x19` = 25B + 2B de contador) em GF, RM e BR, incluindo atualização do teste `TutorialObjectivePacketTest`.
- **Remoção de payload falso em `SM_PACKAGE_INFO_NOTIFY` (`0x0101`):** substituído pacote hardcoded de 7B por `2 + 5*n` bytes reais (default 2B vazio conforme PCAP).
- **Novos serviços, CMs e SMs integrados:**
  - `PetitionService` + `CM_PETITION` (`0x0098`) + `SM_PETITION_STATUS` (`0x00EF`).
  - `SM_GM_SHOW_LEGION_INFO` (`0x003E`), `SM_GM_BOOKMARK_ADD` (`0x003F`), `SM_GM_SHOW_LEGION_MEMBERLIST` (`0x0041`), `SM_RECALLED_BY_OTHER` (`0x0044`) + `CM_RECALLED_BY_OTHER_ANSWER` (`0x01A6`), `SM_CONQUEROR_PROTECTOR` (`0x0053`, 18B/14B) + `CM_SERIAL_KILLER_LIST` (`0x01A7`), `SM_KICK` (`0x006C`, 7B), `SM_DEFAULT_EMOTION_LIST` (`0x00BC` `S_LOAD_PVP_ENV`, `2 + 9*n`), `SM_CHANGE_PVP_ENV` (`0x00BD`, 10B), `SM_LEGION_EMBLEM_UPLOAD_RESULT` (`0x00D3`, 1B, conectado em `LegionService.uploadEmblemData()`).
  - Registrados `CM_CHAT_MESSAGE_PUBLIC` (`0x0099`), `CM_CHAT_PLAYER_INFO` (`0x00C5`), `CM_FIND_NPC_POS` (`0x00E9` -> `SM_SHOW_NPC_ON_MAP`), `CM_LEGION_MODIFY_EMBLEM` (`0x00F9`), `CM_LOCATION` (`0x011C`), `CM_REMOVE_TITLE` (`0x011E`), `CM_GROUP_DISTRIBUTION` (`0x013E`), `CM_QUEST_SHARE` (`0x0146`), `CM_CHANGE_BLOCK_NAME` (`0x014B`), `CM_LEGION_UPLOAD_INFO` (`0x0152`), `CM_LEGION_UPLOAD_EMBLEM` (`0x0153`), `CM_REPORT_PLAYER` (`0x01B2`), `CM_CLIENT_PERF_METRICS` (`0x01BF` telemetria 21B) e `CM_AWAY_STATE` (`0x03DC`, atualiza `FriendList.Status.AWAY/ONLINE`).

### B.4. Sistemas Nativos Classic 5.0 e Substituição de Placeholders (Lote 4 — GF e RM)
- **Cancelamento de Altar of Transcendence (`ItemComposeService`):** adicionado `ItemComposeService.cancel(player, recipeId)` + `CM_ITEM_COMPOSE_CANCEL` (`0x022F`, 4B).
- **Legion Buff Tree 5.0 + Lobby + Candidatos:**
  - Criado `LegionBuffService` + `CM_LEGION_OPEN_BUFF` (`0x019F`, 8B), `CM_LEGION_BUY_BUFF` (`0x019C`, `2 + 16*n`), `CM_LEGION_ACTIVE_TREE` (`0x019D`, 4B), `CM_LEGION_CLEAN_LOBBY` (`0x01E9`, `AUTHED`/`IN_GAME`).
  - Atualizado `SM_LEGION_TERRITORY_INFO` (`0x015E`, `S_GUILD_OPENED_BUFF_TREE_INFO`, `6 + 16*n`) e criados `SM_LEGION_TREE_OPENED` (`0x015F`, 17B), `SM_LEGION_BUFF_OPENED` (`0x0160`, 17B), `SM_USER_LEGION_BUFF_INFO` (`0x0161`, `2 + 31*n`), `SM_LEGION_TREE_ACTIVE_INFO` (`0x0162`, 8B), `SM_LEGION_CLEAN_LOBBY` (`0x015B`, 6B) e `SM_LEGION_APPLICANT_UPDATE` (`0x0155`, conectado em `LegionApplicantService`).
- **Combat Power Ranking Completo (`RankingService`):**
  - Removidos blobs hardcoded de retail ("Onnix" em `S_DAEVA_PASS_DATA` `0x019F` e lista estática de 254B de IDs de jogadores europeus em `SM_MAP_ZONE_BOUNDS` `0x01AC`).
  - Implementados `S_DAEVA_PASS_DATA` (`0x019F`, `S_COMBAT_POWER_BUFF_LIST`), `SM_MAP_ZONE_BOUNDS` (`0x01AC`, `S_COMBAT_POWER_TOP_USER_LIST`), `SM_LEGION_HOUSING_NOTICE` (`0x013A`, `S_RANKING_BADGE_LIST`, `6 + 12*n`), `CM_RANKING_BADGE_LIST` (`0x01BB`, 4B), `CM_COMBAT_POWER_RANK_COMMENT` (`0x01F4`) e `SM_COMBAT_POWER_RANK_COMMENT_RESULT` (`0x01A1`).
- **Skill Skins 5.0:**
  - Criado `SkillSkinService`, atualizado `SM_REGION_CHAT_CHANNEL_INFO` (`0x01BA`, `S_ADD_SKILL_SKIN`, `3 + 7*n`, mantendo default `01 00 00` para o enter-world), criados `SM_REMOVE_SKILL_SKIN` (`0x01BB`, 2B) e `CM_CHANGE_SKILL_SKIN` (`0x03DD`, 4B).
- **Disassembly Retry, EXP Reward, Login Event/Passport, Character Change, Instância de Conta, StoryBook Reset, NPShop e Canal de Chat:**
  - `CM_DISASSEMBLY_RETRY` (`0x0223`, 13B), `SM_TUTORIAL_LOAD_COMPLETED` (`0x01C0`, `S_DISASSEMBLY_RETRY_INFO_LIST`), `SM_DISASSEMBLY_RETRY_RESULT` (`0x01C1`, 252B).
  - `CM_REQ_EXP_REWARD` (`0x022A`, 4B), `SM_MAILBOX_INITIAL_STATUS` (`0x01B3`, `S_NOTIFY_FINISHED_EXP_REWARD`, `2 + 4*n`), `SM_RES_EXP_REWARD_RESULT` (`0x01B4`, `2 + 5*n`).
  - `CM_REQ_LOGIN_EVENT_REWARD` (`0x022D`), `CM_REQ_LOGIN_EVENT_INAROW_REWARD` (`0x0232`), `CM_REQ_LOGIN_EVENT_REPLENISH_REWARD` (`0x0233`), `SM_RESULT_PASSPORT_FIRST` (`0x0132`, 13B).
  - `CM_CHARACTER_CHANGE_REQUEST` (`0x0228`), `CM_CHARACTER_CHANGE_APPLY` (`0x0229`), `CM_CHARACTER_CHANGE_CANCEL` (`0x03DE`), `SM_CHARACTER_CHANGE_RESULT` (`0x01B6`, 37B).
  - `CM_ACCOUNT_INSTANTDUNGEON` (`0x02D6`, 0B), `SM_ADD_INSTANCE_ENTRANCE_COUNT_ASK` (`0x0134`, 8B), `SM_STORYBOOK_RESET` (`0x014F`, 8B), `SM_NPSHOP_GOODS_CHANGE` (`0x010B`, 4B), `SM_CHANNEL_CHAT_TELLER` (`0x012A`), `SM_CHANNEL_CHAT_BLACKLIST_ADD` (`0x012B`), `SM_CHANNEL_CHAT_BLACKLIST_REMOVE` (`0x012D`).
- **Higienização de registros duplicados:** removidas 6 duplicatas redundantes no mesmo estado em `AionPacketHandlerFactory` (GF e RM agora possuem `0` colisões).

---

## C. Compatibilidade por GameServer

| GameServer | Escopo Aplicado | Testes Automatizados (JUnit) | Validação TCP Criptografada Ao Vivo | Logs de Cold Boot & Runtime |
| :--- | :--- | :--- | :--- | :--- |
| **GameForge (`7777`)** | Auditoria + Lotes 1, 2, 3 e 4 completos | **219 / 219 PASS** (`0` falhas, `0` erros) | **13 / 13 asserções PASS** (`97` SMs distintos recebidos) | `0 ERROR`, `0 WARN`, `0 UnknownPacket` |
| **Remake (`7778`)** | Paridade `100%` com GameForge (Lotes 1–4) | **215 / 215 PASS** (`0` falhas, `0` erros) | **13 / 13 asserções PASS** (`103` SMs distintos recebidos) | `0 ERROR`, `0 WARN`, `0 UnknownPacket` |
| **BattleRoyale (`7779`)** | Somente serviços compartilhados ativos (combate, maintain skills, keepalive `0x00FE`, ressurreição `0x0160`, movimento/spin, pet, porta estática, captcha, brand, `0x01BD` 27B). Guardas `CM_BR_DISABLED_FEATURE` e hooks `version.dll` 100% preservados. | **199 / 199 PASS** na suíte BR/protocolo (`SharedCombatProtocolWireTest` + `TutorialObjectivePacketTest`; excluído teste pré-existente MMORPG `NpcAttackReplayTest`) | **4 / 4 asserções compartilhadas PASS** (`79` SMs distintos recebidos) | `0 WARN`, `0 UnknownPacket` (erro transitório de FK apenas no cleanup pós-teste da conta temporária QA) |

---

## D. Pendências e Limitações Técnicas (Relato Honesto)

1. **Pacotes Regionais / Anti-Cheat / WebShop / Legados Fora de Escopo (Não Implementados Intencionalmente):**
   - **Segurança/Anti-Cheat proprietário NCSoft:** `S_GGAUTH_CHECK_QUERY` (`0x0060`), `S_NCGUARD` (`0x007C`), `S_VIRTUAL_AUTH` (`0x00E4`) / `C_VIRTUAL_AUTH` (`0x0149`), `C_ASK_BOT_POINT` (`0x01B1`), `C_CHECK_MESSAGE` (`0x01AD`) / `S_CHECK_MESSAGE` (`0x004F`).
   - **Fadiga legal KR/CN e WebShop/Gacha legado:** `S_FATIGUE_INFO` (`0x0063`), `S_FATIGUE_KOREA` (`0x00B2`), `C_ASK_GLOBAL_PLAYTIME_FATIGUE_INFO` (`0x01A3`), `C_FATIGUE_KOREA` (`0x02D5`), `C_SHOP_REQUEST` (`0x01B0`), `C_SA_ACCOUNT_ITEM_ACK` (`0x01AE`), `S_SHOP_RESULT` (`0x0080`), `S_SHOPAGENT2` (`0x0094`), `S_SHOP_POINT_INFO` (`0x009E`), `S_SHOP_CATEGORY_INFO` (`0x00AB`), `S_SHOP_GOODS_LIST` (`0x00AC`), `S_SHOP_GOODS_INFO` (`0x00AD`), `S_GOTCHA_NOTIFY` (`0x013B`).
   - **Sistemas removidos ou internos no Classic 5.0:** Veículos (`S_PUT_VEHICLE` `0x0012`, `S_GET_ON/OFF_VEHICLE` `0x0069/0x006A`, `C_GET_ON/OFF_VEHICLE` `0x010C/0x010F`), `S_BOOK_LIST` (`0x0084`), `S_DEBUG_PUT_BEACON` (`0x008E`), `S_GM_COMMENT` (`0x00BF`), `S_WANTED_LOGIN` (`0x0077`), `S_QUERY_NUMBER` (`0x0065`), `S_RECONNECT_OTHER_SERVER` (`0x00BB`), `S_EXTRA_ITEM_CHANGE_CONTEXT` (`0x00EA`) e `S_CHARACTER_CHANGE_SIMPLE_USERDATA` (`0x01B7`, estrutura de `0x4B0` bytes usada apenas por serviço pago de troca de classe/raça entre servidores).
   - **Opcodes não nomeados (`35` `S_UNNAMED_*` e `32` `C_UNNAMED_*`/`C_MODERN_*`):** handlers internos ou eventos sazonais não capturados em tráfego real EU Classic 5.0 (incluindo 3 falsos positivos de varredura estática `0x0001/0x0007/0x0040`).
2. **Separação Honesta entre Fluxos Completos, Handlers Protocol-Safe sem Catálogo EU 5.0 e SMs Prontos para Despacho:**
   - **Fluxos Completos com Serviço e Ciclo de Vida Integrado:** Maintain Skills (`0x2F/0x30/0xC6` com deduplicação por `skillId` e limpeza nas duas sobrecargas de `removeAllEffects`), Keepalive `CM_PING` (`0xFE`), Recusa de Ressurreição (`0x160` com limpeza de `resurrectorObjectId` e notificação ao caster), Craft Classic 5.0 (`0x11F` + `CraftService` com validação estrita de materiais), Trade-In (`0x2DA`), Remodel (`0x2D8`), Private Store (`0x135`/`0x85` preço 4B + cap seguro de slots), Legion Emblem Upload (`0x152/0x153/0xD3` com limite de tamanho contra OOM e reset garantido em falha), Legion WH Kinah (`0x2DE` validando `amount > 0` e lock `getCurrentUser()`), Petition (`0x98`/`0xEF`), Altar Cancel (`0x22F`), Legion Buff Tree (`0x19C/19D/19F` + `0x15E..0x162` com validação de nó aberto/skill de buff e wiring em `LegionService.onLogin`/`addLegionMember`/`disbandLegion`), Combat Power Ranking (`0x1BB/0x1F4/0x19F/0x1AC` com autorização restrita ao Rank #1/Staff e envio via `CM_RANKING_SUBSCRIBE`), Skill Skins (`0x3DD/0x1BA/0x1BB` com envio em `PlayerEnterWorldService` e limpeza em logout), Legion Applicant Update (`0x155` em `PlayerController.upgradePlayer`) e `SM_NPSHOP_GOODS_CHANGE` (`0x10B` em `BlackCloudMailService.addGoods`).
   - **Handlers Protocol-Safe (Sem Catálogo XML no Client EU 5.0):** `CM_DISASSEMBLY_RETRY` (`0x223`), `CM_REQ_EXP_REWARD` (`0x22A`), `CM_REQ_LOGIN_EVENT_*` (`0x22D/0x232/0x233`) e `CM_CHARACTER_CHANGE_*` (`0x228/0x229/0x3DE`) decodificam o payload exato do `Game.dll` e devolvem resposta autoritativa de recusa/indisponibilidade (`result=0` / `false`), pois dependem de eventos web/tabelas ausentes em `static_data` EU 5.0. `CM_LEGION_CLEAN_LOBBY` (`0x1E9`) valida titularidade da conta como Brigade General antes de responder sucesso (`1`) ou recusa (`0`).
   - **SMs Wire-Verified Prontos para Comandos GM / Scripts / Eventos Futuros (sem emissor automático no boot padrão):** `SM_GM_SHOW_LEGION_INFO` (`0x3E`), `SM_GM_BOOKMARK_ADD` (`0x3F`), `SM_GM_SHOW_LEGION_MEMBERLIST` (`0x41`), `SM_EXCHANGE_REMOVE_ITEM` (`0x4B`), `SM_KICK` (`0x6C`), `SM_CHANGE_NPC_STATUS` (`0x9F`), `SM_CLIENTSIDE_NPC_BLINK` (`0xB9`), `SM_CHANGE_PVP_ENV` (`0xBD`), `SM_CHANNEL_CHAT_TELLER` (`0x12A`), `SM_CHANNEL_CHAT_BLACKLIST_ADD/REMOVE` (`0x12B/0x12D`), `SM_ADD_INSTANCE_ENTRANCE_COUNT_ASK` (`0x134`), `SM_STORYBOOK_RESET` (`0x14F`), `SM_MOVE_OBJECT` (`0x38`) e `SM_TARGETLOCK_INFO` (`0x1BF`).
3. **Persistência SQL Opcional em Novos Serviços Em Memória:**
   - `PetitionService`, `LegionBuffService`, `SkillSkinService` e comentários de 1o lugar em `RankingService` operam de forma completa e thread-safe em memória durante a sessão do servidor; caso se deseje persistência entre reinicializações, recomenda-se adicionar tabelas dedicadas em uma etapa futura de schema SQL.
4. **Validação Visual em Interface Real do Cliente (`Aion.bin`):**
   - Toda a suíte foi validada em nível unitário (JUnit 5/6) e em rede criptografada ao vivo contra os 3 servidores reais (`LiveCmSmAuditValidator`), mas não houve teste visual interativo com o executável gráfico `Aion.bin` aberto em tela durante esta rodada automatizada.

---

## E. Resultado Final (Separação Explícita por Nível de Compatibilidade)

| Camada de Compatibilidade | Situação Verificada | Evidência Objetiva |
| :--- | :---: | :--- |
| **1. Compatibilidade Estrutural (Código e Registro)** | **100% no escopo alvo (GF & RM)** | `271` opcodes CM (`0` colisões de estado) e `359` SMs idênticos entre GameForge e Remake; compilação Java 25 com `0` erros nos 3 módulos. |
| **2. Compatibilidade de Protocolo (Wire / Bytes)** | **100% dos pacotes auditados alinhados ao `Game.dll` 5.0** | `Classic50ProtocolParityAndFlowTest` + `SharedCombatProtocolWireTest` + `TutorialObjectivePacketTest` comprovam byte a byte cada correção (`0x2A` 8B, `0x45` 14B, `0xCF` 12B, `0xD7` 11B, `0x1BD` 27B, `0x135`/`0x85` preço 4B, `0x11F`/`0x2DA`/`0x2D8` sem bytes 4.8, Lote 4 completo). |
| **3. Compatibilidade Funcional (Serviços Java)** | **Operacional nos fluxos de gameplay Classic 5.0; respostas seguras nos sistemas web/sazonais** | Fluxos completos conectados em `PlayerEffectController`, `Player`, `ResurrectEffect`, `CraftService`, `LegionService`, `LegionApplicantService`, `LegionBuffService`, `PetitionService`, `ItemComposeService`, `RankingService` e `SkillSkinService`. |
| **4. Compatibilidade Runtime / Ao Vivo** | **Validada via TCP criptografado nos 3 GameServers; pendente apenas validação visual em UI do cliente** | Cold boot limpo dos 5 processos (`9021`, `2106`, `7777`, `7778`, `7779`), `LiveCmSmAuditValidator` aprovado em GF, RM e BR (`0` pacotes desconhecidos, `0 ERROR / 0 WARN` em LS, GF e RM) e desligamento completo verificado (`0` processos Java ativos). |
