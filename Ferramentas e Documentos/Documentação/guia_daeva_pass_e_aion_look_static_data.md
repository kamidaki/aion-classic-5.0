# Guia Técnico Oficial — Daeva Pass & Aion Look Shop 100% em `static_data`

Este documento descreve a arquitetura definitiva (Single Source of Truth) do **Daeva Pass** e do **Aion Look Shop (SHIFT+R -> SHOP)** nos três GameServers do emulador Aion Classic 5.0 (`game-server-gameforge`, `game-server-remake` e `game-server-battleroyale`) e sua integração com a `Version.dll`.

Todo conteúdo estático (temporadas, missões, Actions, recompensas, categorias da loja, catálogo de itens e parâmetros de rotação/exclusividade) reside **exclusivamente em XML validado por W3C XSD dentro de `data/static_data/`**. O banco de dados armazena **estritamente** o estado individual de progresso, missões e resgates dos jogadores.

---

## 1. Estrutura Completa de Pastas

### 1.1. Daeva Pass (`data/static_data/battle_pass/`)

```text
data/static_data/battle_pass/
├── battle_pass.xsd          # Schema W3C XSD compartilhado (valida raiz e temporadas)
├── policy.xml               # Politica global do servidor (MMORPG ou BATTLE_ROYALE, fuso, regras)
├── actions.xml              # Catalogo documentado de Actions reutilizaveis
├── temporada_01/            # Janeiro
│   ├── season.xml
│   ├── missions.xml
│   └── rewards.xml
├── temporada_02/            # Fevereiro
│   ├── season.xml
│   ├── missions.xml
│   └── rewards.xml
...
└── temporada_12/            # Dezembro
    ├── season.xml
    ├── missions.xml
    └── rewards.xml
```

### 1.2. Aion Look Shop (`data/static_data/aion_look_shop/`)

```text
data/static_data/aion_look_shop/
├── aion_look_shop.xsd       # Schema W3C XSD da loja
├── categories.xml           # 5 categorias, cotas por rotacao (15 Skins / 5 Candies / 5 Pets) e seed salts
├── rotation.xml             # Ciclo de 12h em America/Sao_Paulo e janela de exclusividade de 3 meses
└── items/
    ├── fashion.xml          # Trajes e roupas cosmeticas (270 itens)
    ├── skins.xml            # Skins especiais / escudos / visuais (30 itens)
    ├── wings.xml            # Asas cosmeticas (64 itens)
    ├── stigmas.xml          # Estigmas de classe (487 itens)
    ├── candies.xml          # Doces de transformacao (283 itens)
    ├── pets.xml             # Pets (156 itens)
    └── consumables.xml      # Comidas (249) e Pergaminhos (101) — 350 itens
```

Ambos os diretórios são importados automaticamente por `data/static_data/static_data.xml` via `XmlMerger` com `singleRootTag="true"` e `recursiveImport="true"`, e validados na inicialização em `DataManager` (`BattlePassData.linkAndValidate(ITEM_DATA)` e `AionLookShopData.linkAndValidate(ITEM_DATA)`).

---

## 2. Esquema dos XMLs e XSDs

### 2.1. `policy.xml` (Daeva Pass)

```xml
<battle_pass_data xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
                  xsi:noNamespaceSchemaLocation="battle_pass.xsd">
    <policy profile="MMORPG"
            timezone="America/Sao_Paulo"
            allow_same_race_pvp="false"
            pvp_antifeed_cooldown_sec="300"
            required_context="ANY"
            min_unique_skins_per_season="0"
            wings_only_final_tier="false"
            exclusivity_months="3"/>
</battle_pass_data>
```

No `game-server-battleroyale`, `policy.xml` ativa as salvaguardas obrigatórias de boot:
- `profile="BATTLE_ROYALE"`
- `allow_same_race_pvp="true"` (combate todos-contra-todos / equipes mistas)
- `required_context="BR_MATCH"` (ignora eventos fora de partida ativa, impedindo qualquer farm no Lobby)
- `forbidden_triggers="PVE_KILL,QUEST_COMPLETE,CRAFT,GATHER,NPC_BUY"` (falha no boot caso qualquer Action/missão utilize gatilhos tradicionais de MMORPG)
- `min_unique_skins_per_season="5"` (falha no boot se alguma temporada tiver menos de 5 skins únicas ou repetir skins entre temporadas)
- `wings_only_final_tier="true"` (falha no boot se o nível 40 não for Asa ou se houver Asa nos níveis 1..39)
- `exclusivity_months="3"` (alimenta dinamicamente o `CosmeticExclusivityIndex`)

### 2.2. `temporada_XX/season.xml`

```xml
<battle_pass_data xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
                  xsi:noNamespaceSchemaLocation="../battle_pass.xsd">
    <season month="12" client_season_id="2031" category="STANDARD" min_level="1" max_level="40"
            theme_en="Solorius Festival" theme_pt="Festival de Solorius"
            name_en="Season 12: Solorius Festival" name_pt="Temporada 12: Festival de Solorius"/>
</battle_pass_data>
```

Regras validadas pelo XSD e pelo boot:
- `month`: inteiro `1..12` (exatamente 1 temporada por mês, sem omissões nem duplicatas).
- `category`: estritamente `STANDARD` (nenhuma categoria Premium/Deluxe é aceita).
- `min_level`: `1` (acessível desde o nível 1 do personagem).
- `client_season_id`: `2020..2031` (slots nativos da `BattlePassSeasonTable` no cliente 5.0).

### 2.3. `temporada_XX/missions.xml`

```xml
<battle_pass_data xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
                  xsi:noNamespaceSchemaLocation="../battle_pass.xsd">
    <season_missions month="12">
        <!-- Missao simples com filtro contextual (<bind>) -->
        <mission event_id="199" category="DAILY" action_id="1102" target="3" exp="35"
                 title_en="Heart of Tiamaranta Brawler"
                 desc_en="Eliminate 3 enemy players inside Heart of Tiamaranta."
                 title_pt="Lutador do Coracao de Tiamaranta"
                 desc_pt="Elimine 3 jogadores inimigos no Coracao de Tiamaranta.">
            <bind zone_names="TIAMARANTA_HEART"/>
        </mission>

        <!-- Missao composta (exige todas as <sub_action> na mesma partida) -->
        <mission event_id="216" category="SEASON" action_id="1501" target="3" exp="150"
                 reset_on="MATCH_END"
                 title_en="Ultimate Match: Solorius"
                 desc_en="In a single match: eliminate 4+ players, open 3+ chests, and claim 1st place."
                 title_pt="Partida Perfeita: Solorius"
                 desc_pt="Em uma unica partida: elimine 4+ jogadores, abra 3+ baus e conquiste o 1o lugar.">
            <sub_action action_id="1101" target="4"/>
            <sub_action action_id="1301" target="3"/>
            <sub_action action_id="1003" target="1"/>
        </mission>
    </season_missions>
</battle_pass_data>
```

### 2.4. `temporada_XX/rewards.xml`

```xml
<battle_pass_data xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
                  xsi:noNamespaceSchemaLocation="../battle_pass.xsd">
    <season_rewards month="12">
        <reward reward_id="1441" level="1" item_id="186000462" count="15"/>
        <!-- Skin exclusiva: automaticamente bloqueada no Aion Look Shop por 3 meses -->
        <reward reward_id="1448" level="8" item_id="110901234" count="1" exclusive="true" is_skin="true"/>
        <!-- Nivel 40: Asa exclusiva (obrigatoria no Battle Royale) -->
        <reward reward_id="1480" level="40" item_id="187060110" count="1" exclusive="true" is_wings="true"/>
    </season_rewards>
</battle_pass_data>
```

---

## 3. Catálogo Oficial de Actions (`actions.xml`)

O motor de missões (`BattlePassEventDispatcher`) é 100% ortogonal e orientado a dados: cada `<action>` combina um **Trigger** (evento real de gameplay), um **Modo de Acumulação** (`SUM`, `SLIDING_WINDOW`, `DISTINCT`, `COMPOSITE`), um **Reset opcional** (`NONE`, `TRUE_DEATH`, `MATCH_END`, `MATCH_LOSS`, `ZONE_LEAVE`) e filtros opcionais (`<filter>` na Action + `<bind>` na missão).

Toda Action não utilizada em nenhuma temporada causa erro de boot (zero Actions mortas ou fictícias).

### 3.1. Actions MMORPG (`game-server-gameforge` — 27 Actions; `game-server-remake` — 26 Actions)

| Action ID | Código | Trigger | Mode | Reset | Parâmetros / Filtros | Utilização |
|---:|---|---|---|---|---|---|
| 101 | `PVP_KILL_ANY` | `PVP_KILL` | `SUM` | `NONE` | Anti-feed 300s, facção oposta, sem duelo/mesma conta/grupo | Abates PvP legítimos em qualquer mapa |
| 102 | `PVP_KILL_MAP` | `PVP_KILL` | `SUM` | `NONE` | `<bind map_ids="..."/>` | Abates PvP em mapas específicos (Reshanta, Inggison, Gelkmaros, etc.) |
| 103 | `PVP_KILL_RACE` | `PVP_KILL` | `SUM` | `NONE` | `<bind target_race="OPPOSING\|ELYOS\|ASMODIANS"/>` | Abates PvP filtrados por raça alvo |
| 104 | `PVP_KILL_STREAK` | `PVP_KILL` | `SUM` | `TRUE_DEATH` | `target` (sequência sem morrer) | Sequência de abates PvP consecutivos sem morrer |
| 105 | `PVP_TIMED_HUNT` | `PVP_KILL` | `SLIDING_WINDOW` | `NONE` | `window_sec="600"` (10 minutos) | Múltiplos abates PvP dentro de janela deslizante |
| 106 | `PVP_UNIQUE_VICTIMS` | `PVP_KILL` | `DISTINCT` | `NONE` | `distinct_by="VICTIM_ID"` | Eliminar jogadores inimigos distintos (sem repetir vítima) |
| 107 | `PVP_DAMAGE_DEALT` | `DAMAGE_DEALT` | `SUM` | `NONE` | `<filter damage_source="PVP"/>` | Dano direto acumulado em combate PvP |
| 108 | `PVP_KILL_WITH_SKIN` | `PVP_KILL` | `SUM` | `NONE` | `<bind required_skins="..."/>` | Abates PvP vestindo/remodelando skin da temporada |
| 201 | `PVE_KILL_ANY` | `PVE_KILL` | `SUM` | `NONE` | `target` (abates; ignora pets/flags/housing) | Caça PvE geral em qualquer mapa |
| 202 | `PVE_KILL_MAP` | `PVE_KILL` | `SUM` | `NONE` | `<bind map_ids="..."/>` | Expedições PvE em mapas específicos |
| 203 | `PVE_KILL_RATING` | `PVE_KILL` | `SUM` | `NONE` | `<bind npc_ratings="ELITE,HERO,LEGENDARY"/>` | Caça a monstros Elite, Hero ou Legendary |
| 204 | `PVE_FAST_CLEAR` | `PVE_KILL` | `SLIDING_WINDOW` | `NONE` | `window_sec="300"` (5 minutos) | Abates rápidos de monstros dentro de janela curta |
| 205 | `PVE_KILL_WITH_SKIN` | `PVE_KILL` | `SUM` | `NONE` | `<bind required_skins="..."/>` | Caça PvE vestindo skin temática da temporada |
| 301 | `ITEM_COLLECT_GAMEPLAY` | `ITEM_ACQUIRE` | `SUM` | `NONE` | `<filter sources="MONSTER_DROP,CRAFT,GATHER,QUEST"/>` | Coleta de itens de gameplay legítimo (exclui Shop/Trade/Broker/Mail) |
| 302 | `ITEM_COLLECT_QUALITY` | `ITEM_ACQUIRE` | `SUM` | `NONE` | `<filter sources="MONSTER_DROP,CRAFT,QUEST"/>` + `<bind item_qualities="..."/>` | Obtenção de itens por raridade em gameplay |
| 303 | `NPC_MERCHANT_BUY` | `NPC_BUY` | `SUM` | `NONE` | `<filter sources="NPC_MERCHANT"/>` | Compras legítimas em mercadores NPC (`TradeService`) |
| 401 | `EXPLORE_MAP` | `ZONE_ENTER` | `SUM` | `NONE` | `<bind map_ids="..."/>` | Chegada a um mapa específico de Atreia |
| 402 | `EXPLORE_DISTINCT_MAPS` | `ZONE_ENTER` | `DISTINCT` | `NONE` | `distinct_by="MAP_ID"` | Exploração de múltiplos mapas distintos de Atreia |
| 403 | `STAY_IN_MAP` | `TIME_TICK` | `SUM` | `NONE` | `<bind map_ids="..."/>` | Minutos permanecidos ativo dentro de um mapa específico |
| 404 | `EXPLORE_WITH_SKIN` | `ZONE_ENTER` | `SUM` | `NONE` | `<bind map_ids="..." required_skins="..."/>` | Visitar território vestindo skin comemorativa da temporada |
| 405 | `INSTANCE_ENTER` | `INSTANCE_ENTER` | `SUM` | `NONE` | Validação estrita em `BattlePassService.isValidDaevaPassInstance` (exclui cidades, mundo aberto, tutoriais, salas de campanha solo e prisões; deduplicado por `(mapId, instanceId)` na sessão) | Entrada efetiva em instâncias/masmorras válidas PvE/PvP (ex.: missão `201` da Temporada 12) |
| 501 | `CRAFT_ITEMS` | `CRAFT` | `SUM` | `NONE` | `target` (itens fabricados via `CraftService`) | Criação de itens por Crafting |
| 502 | `GATHER_NODES` | `GATHER` | `SUM` | `NONE` | `target` (coletas Essencetapping/Aethertapping) | Coleta de recursos em nódulos de Gathering |
| 503 | `QUEST_COMPLETE` | `QUEST_COMPLETE` | `SUM` | `NONE` | `target` (quests concluídas via `QuestService`) | Conclusão legítima de quests em Atreia |
| 504 | `ONLINE_TIME` | `TIME_TICK` | `SUM` | `NONE` | `target` (minutos vivo e online) | Tempo ativo conectado em Atreia |
| 505 | `EQUIP_SEASON_SKIN` | `EQUIP_SKIN` | `SUM` | `NONE` | `<bind required_skins="..."/>` | Equipar ou remodelar (Wardrobe/Remodel) skin da temporada |
| 601 | `COMPOSITE_SEASONAL_ALL` | — | `COMPOSITE` (`ALL`) | `NONE` | Filhos `<sub_action>` com `action_id`, `target` e `<bind>` próprios | Desafios compostos semanais/sazonais multi-etapa |

### 3.2. Actions Exclusivas do Battle Royale (`game-server-battleroyale` — 27 Actions)

Zero gatilhos de PvE, quests, craft, coleta ou mercadores. Todas exigem `context="BR_MATCH"` em Tiamaranta Mesa (`800040000`).

| Action ID | Código | Trigger | Mode | Reset | Parâmetros / Filtros | Utilização |
|---:|---|---|---|---|---|---|
| 1001 | `BR_PLAY_MATCH` | `BR_MATCH_END` | `SUM` | `NONE` | `target` (partidas) | Concluir partidas de Battle Royale |
| 1002 | `BR_TOP_PLACEMENT` | `BR_MATCH_END` | `SUM` | `NONE` | `<bind max_placement="5"/>` | Terminar no Top N |
| 1003 | `BR_WIN_MATCH` | `BR_MATCH_END` | `SUM` | `NONE` | `max_placement="1"` | Vitória Royale (1º lugar) |
| 1004 | `BR_WIN_STREAK` | `BR_MATCH_END` | `SUM` | `MATCH_LOSS` | `max_placement="1"` | Vitórias consecutivas sem derrota |
| 1005 | `BR_WIN_NO_TRUE_DEATH` | `BR_MATCH_END` | `SUM` | `NONE` | `max_placement="1" no_true_death="true"` | Vencer sem morte definitiva (revive de aliado em Duo/Trio/Squad permitido!) |
| 1006 | `BR_SURVIVE_MINUTES` | `TIME_TICK` | `SUM` | `NONE` | `target` (minutos vivo na partida) | Tempo sobrevivido em partida ativa |
| 1007 | `BR_SURVIVE_ROUNDS` | `BR_PHASE_SURVIVE` | `SUM` | `NONE` | `target` (fases sobrevividas) | Sobreviver a fechamentos de fase |
| 1101 | `BR_PVP_KILL` | `PVP_KILL` | `SUM` | `NONE` | `target` (eliminações) | Eliminações PvP no Battle Royale |
| 1102 | `BR_PVP_KILL_REGION` | `PVP_KILL` | `SUM` | `NONE` | `<bind zone_names="..."/>` | Abates em setor específico de Tiamaranta |
| 1103 | `BR_PVP_KILL_SINGLE_MATCH` | `PVP_KILL` | `SUM` | `MATCH_END` | `target` (abates na mesma partida) | Desempenho explosivo em 1 partida |
| 1104 | `BR_PVP_KILL_STREAK` | `PVP_KILL` | `SUM` | `TRUE_DEATH` | `target` (abates sem morte definitiva) | Sequência de abates sem eliminação permanente |
| 1105 | `BR_PVP_FAST_KILLS` | `PVP_KILL` | `SLIDING_WINDOW` | `NONE` | `window_sec="180"` (3 minutos) | Abates rápidos em confronto frenético |
| 1106 | `BR_PVP_DAMAGE_DEALT` | `DAMAGE_DEALT` | `SUM` | `NONE` | `damage_source="PVP"` | Dano PvP acumulado no BR |
| 1107 | `BR_PVP_KILL_WITH_SKIN` | `PVP_KILL` | `SUM` | `NONE` | `<bind required_skins="..."/>` | Abates vestindo skin/asa da temporada |
| 1108 | `BR_WIN_WITH_SKIN` | `BR_MATCH_END` | `SUM` | `NONE` | `max_placement="1"` + `<bind required_skins="..."/>` | Vitória Royale vestindo skin da temporada |
| 1201 | `BR_VISIT_REGION` | `ZONE_ENTER` | `SUM` | `NONE` | `<bind zone_names="..."/>` | Alcançar setor específico de Tiamaranta |
| 1202 | `BR_VISIT_DISTINCT_REGIONS_MATCH` | `ZONE_ENTER` | `DISTINCT` | `MATCH_END` | `distinct_by="REGION_NAME"` | Visitar N setores distintos na mesma partida |
| 1203 | `BR_STAY_IN_REGION` | `TIME_TICK` | `SUM` | `NONE` | `<bind zone_names="..."/>` | Permanecer N minutos em setor de Tiamaranta |
| 1204 | `BR_EQUIP_SEASON_SKIN` | `EQUIP_SKIN` | `SUM` | `NONE` | `<bind required_skins="..."/>` | Entrar/equipar skin comemorativa da temporada |
| 1301 | `BR_OPEN_CHEST` | `CHEST_OPEN` | `SUM` | `NONE` | `target` (baús) | Abrir baús de suprimentos |
| 1302 | `BR_OPEN_CHEST_TIER` | `CHEST_OPEN` | `SUM` | `NONE` | `<bind chest_tiers="TIER_3,TIER_4,TIER_5"/>` | Abrir baús de tier específico |
| 1303 | `BR_LOOT_RESOURCES` | `ITEM_ACQUIRE` | `SUM` | `NONE` | `sources="BR_LOOT,CHEST"` | Coletar itens de baús ou corpos derrotados |
| 1304 | `BR_LOOT_RARITY` | `ITEM_ACQUIRE` | `SUM` | `NONE` | `sources="BR_LOOT,CHEST"` + `<bind item_qualities="..."/>` | Coletar itens de raridade específica |
| 1401 | `BR_STORM_DAMAGE_TAKEN` | `DAMAGE_TAKEN` | `SUM` | `NONE` | `damage_source="STORM"` | Suportar dano acumulado da tempestade/gás |
| 1402 | `BR_SURVIVE_STORM_PHASE` | `BR_PHASE_SURVIVE` | `SUM` | `NONE` | `<bind storm_phase_min="3"/>` | Alcançar fase avançada da tempestade |
| 1403 | `BR_SAFE_ZONE_MINUTES` | `TIME_TICK` | `SUM` | `NONE` | `in_safe_zone="true"` | Permanecer N minutos dentro da Safe Zone |
| 1501 | `BR_COMPOSITE_MATCH` | — | `COMPOSITE` (`ALL`) | `MATCH_END` | Filhos `<sub_action>` | Desafio composto de partida única |

---

## 4. Como Criar ou Editar Temporadas, Missões e Recompensas (Somente XML)

Nenhuma alteração em código Java, SQL ou `.properties` é necessária para ajustar conteúdo futuro:

1. **Alterar missões de um mês (`temporada_MM/missions.xml`)**:
   - Edite `target`, `exp`, `title_en/pt`, `desc_en/pt`, `action_id` ou `<bind .../>` diretamente no XML.
   - Para adicionar uma nova missão, utilize um `event_id` único (entre os slots disponíveis em `ScheduledMissionEventTable`) referenciando um `action_id` existente em `actions.xml`.
   - Para criar uma nova variação sem alterar código, declare uma nova `<action>` em `actions.xml` combinando qualquer `trigger` + `mode` + `reset_on` + `<filter>`.
2. **Alterar recompensas de um mês (`temporada_MM/rewards.xml`)**:
   - Edite `item_id` e `count` (níveis `1..40`). Todo `item_id` é validado no boot contra `item_templates.xml`.
   - Marque `exclusive="true"` e `is_skin="true"` (ou `is_wings="true"` no nível 40) em cosméticos sazonais: o servidor atualiza **automaticamente** o bloqueio de 3 meses no Aion Look Shop sem editar nenhuma lista no código.
3. **Aplicar em produção**:
   - Copie os XMLs alterados para a pasta `data/static_data/` do GameServer correspondente em `Emulador - Produto Final`, remova o cache de merge (`cache/`) ou deixe o `XmlMerger` detectar a mudança pelo timestamp/CRC32, e reinicie o servidor.
   - Qualquer erro de XSD, ID de item inexistente, Action órfã ou violação de política BR aborta o boot com mensagem diagnóstica explícita.

---

## 5. Calendário Automático em `America/Sao_Paulo`

Implementado em `BattlePassSeasonCalendar`:
- Fuso horário real `America/Sao_Paulo` (`java.time.ZoneId`), independente do relógio UTC ou fuso do sistema operacional.
- Cada temporada inicia no **dia 01 às `00:00:00` BRT** do mês correspondente (`Janeiro = temporada_01` ... `Dezembro = temporada_12`) e encerra na transição exata para o dia 01 às `00:00:00` BRT do mês seguinte (respeitando meses de 28/29/30/31 dias, anos bissextos e eventuais regras de horário de verão).
- Virada automática `temporada_12 -> temporada_01` na passagem de ano sem necessidade de reinicialização manual (`BattlePassService` verifica a cada minuto e sincroniza jogadores online instantaneamente).
- **Isolamento absoluto entre temporadas e anos**: toda persistência individual usa `season_cycle = year * 100 + month` (ex.: `202612` em Dezembro/2026, `202701` em Janeiro/2027), garantindo que progresso, missões e resgates nunca se misturem.

---

## 6. Regras Gerais (Standard-Only) e Integração com `Version.dll`

- **Disponível desde o Nível 1** (`min_level="1"`, `Start_Limit_Lv=0`).
- **Exclusivamente categoria `STANDARD`**:
  - `S_BATTLEPASS_LIST` (`0x0117`) e `S_BATTLEPASS_UPDATED` (`0x0118`) enviam `STANDARD_PASS_TYPE = 1` (confirmado via desmontagem de `Game.dll` em `0x18048D27D` e `0x18048E617`: `passType=1` habilita exclusivamente a trilha Standard e bloqueia a trilha Premium no cliente) e zeram os 100 bytes de unlock.
  - `SM_DAEVAPASS_SYNC` (`0x01E5` / wire `0x027D`) zera incondicionalmente os 4 campos de recompensa Premium (`unlockItem1/2`, `unlockCount1/2`).
  - `Version.dll` (`daevapass_sync.h`) intercepta `DlgBattlePass::Refresh` (`0x48B5A0`) e percorre recursivamente toda a árvore de widgets via `UIWidget::GetChildren()` (vtable `+0x2F8`), ocultando e desabilitando `btn_open_advanced`, `STR_DEVAPASS_DIALOG_UNLOCK_ACTIVATION`, `reward_list_p`, `buy_level_popup_btn`, `buy_personalpass_popup_btn`, `bp_charge`, `end_buypass_*`, `bp_tab_2..6`, `path_tab_new_2..6`, `badge_event_2..6`, `badge_hot_2..6` e popups de compra (`popup_buyexp`, `popup_advanced`, `popup_buypersonalpass`), centralizando `receiv_all` em `x = 166`.
  - **Sincronização de textos de missões e integridade wire (GameForge 2026-12-11):**
    - `Version.dll` (`daevapass_sync.h`) também intercepta via AOB único `ScheduledMissionAction::GetTitle` (`0xA00630`), `GetDesc` (`0xA00770`) e `GetIndicatorDesc` (`0xA008B0`) em `Game.dll`, garantindo que títulos/descrições enviados em `SM_DAEVAPASS_SYNC` sobrescrevam com precisão os textos fixos do cliente e sejam limpos na troca de servidor.
    - `S_PROGRESS_ACHIEVEMENT` (`0x0110`) serializa exatamente **34 bytes por entrada** (`36 bytes` para 1 missão: `u16 count`, `u32 objId`, `u32 eventId`, `u32 step`, `u8 state`, `u64 start`, `u64 end`, `u8 unknown`, `u8 completedFlag`, alinhado a `Game.dll @ 0x8C7810`), e `S_REWARD_ACHIEVEMENT_EVENT_RESULT` serializa **15 bytes** (`Game.dll @ 0x8C83E0`).
    - Contabilização de eliminações PvP (`onKillPlayer` -> trigger `PVP_KILL`) ocorre **exclusivamente** em `PvpService.java` (dentro de `updateKillQuests`, após validação de jogador atacante/vítima e regras PvP válidas), nunca por listeners genéricos de morte.
    - Progresso de acumuladores `SLIDING_WINDOW` é persistido em `player_battle_pass_quest.meta` (prefixo `w:<ts1>,<ts2>,...`) e reidratado na reconexão sem reset indevido; o evento `CM_LEVEL_READY` chama `BattlePassService.onLevelReady` para sincronizar a sessão sem contar login como entrada de instância.

---

## 7. Particularidades do Battle Royale (`game-server-battleroyale`)

1. **9 Setores Canônicos de Tiamaranta Mesa (`800040000`, 3072×3072)**:
   `br.map.TiamarantaRegionResolver` particiona deterministicamente o mapa nos 9 códigos referenciados em `missions.xml`: `TIAMARANTA_HEART`, `TIAMARANTA_NORTH_BASTION`, `TIAMARANTA_SOUTH_PLAINS`, `TIAMARANTA_EAST_CITADEL`, `TIAMARANTA_WEST_HIGHLANDS`, `TIAMARANTA_NW_COAST`, `TIAMARANTA_NE_VOLCANO`, `TIAMARANTA_SW_RUINS`, `TIAMARANTA_SE_CRYSTALS`.
2. **Regra de Revive de Grupo (`BR_WIN_NO_TRUE_DEATH` e `TRUE_DEATH`)**:
   - Em modos de equipe (`Duo`, `Trio`, `Squad`), quando um membro cai enquanto ainda há pelo menos 1 aliado em pé (`MatchTeam.hasOtherStandingMember`), o jogador entra em estado **derrubado (`downed`)** — NÃO é eliminado permanentemente, não dropa baú de corpo e NÃO dispara `onPlayerPermanentDeath`.
   - Aliados podem revivê-lo via habilidade de ressurreição (`ResurrectEffect` + `CM_REVIVE(SKILL_REVIVE)` + `PlayerReviveService.skillRevive` -> `MatchManager.onPlayerRevivedByTeammate`), removendo o estado `downed` com `wasPermanentlyEliminated == false`.
   - Se o último aliado em pé cair (eliminação total da equipe), em modo `Solo`, ou em desconexão, todos os membros recebem eliminação permanente (`recordElimination` -> `onPlayerPermanentDeath`), zerando sequências `TRUE_DEATH` e marcando `noTrueDeath = false`.
3. **Recompensas Exclusivas do BR**:
   - 60 skins únicas (5 por temporada, níveis 8, 16, 24, 32 e 36) com **zero repetição** entre as 12 temporadas.
   - 12 Asas únicas **estritamente no nível 40** (zero asas nos níveis 1..39).
   - Quna nos demais níveis (zero Kinah no Battle Royale).

---

## 8. Aion Look Shop e Regra Dinâmica de Exclusividade de 3 Meses

- **Motor unificado (`com.aionemu.gameserver.services.shop.AionLookShopService`)**: código idêntico nos 3 GameServers, alimentado 100% por `data/static_data/aion_look_shop/`.
- **Rotação determinística de 12h** (`America/Sao_Paulo`, ciclos `00:00..11:59` e `12:00..23:59` BRT): 15 Skins/Fashion/Wings, todos os Stigmas da classe, 5 Candies, 5 Pets e todos os Consumíveis (Foods & Scrolls).
- **Exclusividade Dinâmica de 3 Meses (`CosmeticExclusivityIndex`)**:
  - Construído automaticamente na inicialização a partir dos itens marcados `exclusive="true"` / `is_skin="true"` / `is_wings="true"` em `temporada_01..12/rewards.xml` (zero listas fixas no código!).
  - Para um cosmético da temporada `M` (`1..12`) no mês atual `C` (`1..12` em `America/Sao_Paulo`), permanece bloqueado enquanto:
    `((C - M + 12) % 12) < 3`
  - Exemplos práticos:
    - Temporada 01 (Jan): bloqueado em **Jan, Fev, Mar** -> liberado automaticamente em **Abril**.
    - Temporada 11 (Nov): bloqueado em **Nov, Dez, Jan** -> liberado automaticamente em **Fevereiro**.
    - Temporada 12 (Dez): bloqueado em **Dez, Jan, Fev** -> liberado automaticamente em **Março**.
  - Aplicada em **duas camadas**: ocultação na listagem (`getActiveCatalogFor`) e rejeição server-side na compra (`handlePurchase`).

---

## 9. Persistência, Migração de Banco e Troubleshooting

- **Tabelas mantidas (estritamente estado individual dos jogadores)**:
  - `player_battle_pass` (`PK: id, player_id, season_cycle`)
  - `player_battle_pass_reward` (`PK: id, player_id, season_id, season_cycle`)
  - `player_battle_pass_quest` (`PK: object_id`, colunas `season_cycle` e `meta`)
- **Tabelas aposentadas e removidas**: `daeva_pass_seasons`, `daeva_pass_missions`, `daeva_pass_rewards`, `daeva_pass_season_state`, `aionlook_shop`, `aionlook_shop_rotation`.
- **Migração idempotente**: `sql/update_static_data_daevapass_shop.sql` (MariaDB/MySQL), `PlayerBattlePassDAO.ensurePlayerTables()` e `SqliteSchemaBootstrap.migratePlayerBattlePassTables()` (SQLite HA em `commons`), preservando integralmente os registros históricos dos jogadores.
- **Erros comuns no boot**:
  - `Unknown item_id=...`: o item listado em `rewards.xml` ou `aion_look_shop/items/*.xml` não existe em `item_templates.xml`. Corrija o XML.
  - `Dead/unused Action id=...`: uma Action em `actions.xml` não foi referenciada por nenhuma temporada. Remova ou utilize-a.
  - `Forbidden trigger ...`: uma missão do Battle Royale tentou usar gatilho proibido (`PVE_KILL`, `NPC_BUY`, `CRAFT`, `GATHER`, `QUEST_COMPLETE`). Substitua por Action BR (`1001..1501`).
