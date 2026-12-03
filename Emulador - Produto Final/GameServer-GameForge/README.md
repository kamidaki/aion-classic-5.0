# GameServer GameForge (GSID 1) — Aion Classic 5.0 EU

Este diretório contém o código-fonte Java 25 LTS do **GameServer GameForge**, responsável pela modalidade que reproduz com fidelidade 1:1 a **experiência oficial do Aion Classic 5.0 europeu (Gameforge)**.

---

## 1. Identificação e Parâmetros de Execução

| Parâmetro | Valor Configurado |
| :--- | :--- |
| **Identificador (GSID)** | `1` |
| **Porta de Jogo (TCP)** | `7777` |
| **Porta de Telemetria / Gestão** | `2130` |
| **Schema de Banco de Dados** | `aionclassic_gs` (`68` tabelas base em `sql/aion_gs.sql` + `13` scripts de migração/rollback + espelho SQLite HA com `80` tabelas) |
| **Diretório de Distribuição** | `Emulador - Produto Final/GameServer-GameForge` |
| **Alocação de Memória JVM** | `-Xms1G -Xmx4G` |

---

## 2. Regras Inegociáveis de Isolamento Arquitetural

> [!CAUTION]
> **REGRAS OBRIGATÓRIAS E INEGOCIÁVEIS:**
> 1. **Isolamento Absoluto:** Este GameServer é um servidor 100% autônomo e independente do `game-server-remake` e do `game-server-battleroyale`.
> 2. **Validação Prévia Obrigatória:** Antes de qualquer alteração ou leitura de código neste diretório, deve-se validar explicitamente se a intervenção solicitada é para o servidor GameForge.
> 3. **Proibição de Consulta Cruzada:** NUNCA tente resolver um problema neste GameServer consultando arquivos de outros GameServers, exceto quando solicitado expressamente pelo usuário.
> 4. **Consulta ao Usuário:** Se houver dúvida ou se o usuário não tiver especificado o servidor alvo, pergunte SEMPRE antes de ler ou alterar qualquer arquivo.
> 5. **Auditoria de Conclusão:** Ao finalizar uma tarefa, confirme se não alterou ou excluiu arquivos de outros GameServers sem autorização.
> 6. **Fidelidade 1:1 ao Oficial:** Toda correção ou implementação nesta instância deve ser validada contra o **servidor oficial Gameforge**, trazendo comprovação via **Ghidra** (binários x64 em `bin64`), **Wireshark** (capturas oficiais `.pcap`) e capturas de tela in-game.

---

## 3. Sistemas Implementados e Atualizações Recentes

### 3.1. Fast Login (~30s Freeze Fix)
- Carregamento paralelo dos DAOs em `PlayerService.getPlayer()` e consulta única em lote (`InventoryDAO.loadAllPlayerStorages`) para todos os storages do personagem.
- Inicialização e persistência em lote do Daeva Pass (`PlayerBattlePassDAO` batch JDBC, `<15 ms`), eliminando o congelamento de ~30s ao clicar em **Start**.

### 3.2. Limpeza Automática de Contas Inativas & Proteção Anti-Abuso
- `InactiveAccountCleaner`: agenda diariamente a remoção automática de contas inativas há mais de **30 dias** (`config/main/cleaning.properties`: `gameserver.cleaning.min_account_inactivity = 30`, `max_level = 80`).
- `AccountCreationGuard` + `HardwareTelemetryServer` no `LoginServer` compartilhado: limita o auto-create a **3 contas/dia** por IP, MAC, serial de disco e MachineID.

### 3.3. FreeFly Global, Saldo Inicial & Edição de Aparência/Gênero
- **FreeFly** habilitado globalmente (`config/main/custom.properties`: `gameserver.freefly.enable = true`).
- **Saldo Inicial** em `data/static_data/player_initial_data.xml`: **10.000.000 Kinah** (`182400001`) + **1.000 Quna** (`<initial_quna>1000</initial_quna>`).
- **Edição Gratuita de Aparência e Gênero** com cooldown persistido em banco de dados de **5 horas** (`AppearanceCooldownDAO`, `gameserver.appearance.free_edit.enable = true`, `gameserver.appearance.cooldown_hours = 5`).

### 3.4. Localização Dinâmica (`-lang:ENG` / `-lang:BRA`) & Correção de `SpawnsData`
- `ClientL10n` + `ClientTemplateSyncService` (`CM_BR_CLIENT_INFO` / `SM_BR_TEMPLATE_SYNC`): respeita automaticamente o idioma ativo no cliente (`ENG` ou `BRA`) para exibição de nomes de itens e NPCs.
- `SpawnsData`: correção definitiva da pasta `spawns/Npcs/New/` gravando sempre nomes canônicos ASCII em inglês (`WorldMap.getNameEn()`), com fallback por prefixo `<mapId>_*.xml` e ordenação determinística na carga.

### 3.5. AION Look DB Shop Unificado & Remoção do AION Today
- `AionLookShopService` (`sql/aionlook_shop.sql`, **1.640 itens** limpos e 100% verificados contra `Data/Items/items.pak` em 5 abas: Skins, Stigmas, Candies, Pets, Foods & Scrolls) com rotação automática a cada **12h** (`15` skins, `15` candies, `15` pets por ciclo), entrega unitária (`item_count = 1`), filtragem estrita de raça/gênero (`race_permitted` + `gender_permitted` do cliente) e exclusão total de itens contendo `test`, `teste`, `event`, `evento`, `special`, `especial` ou restrições de legião/NPC.
- Botões **Modify Appearance** e **Change Gender** liberados em qualquer mapa/local (sem exigência de estar em Sanctum/Pandaemonium), aba `HOME` e botão `AION Shop` ocultos imediatamente na abertura, e contagem regressiva ao vivo da rotação de 12h exibida por extenso (ENG/BRA).
- `LocalWebServer` retorna **HTTP 204** para `/today` (AION Today removido permanentemente no cliente e servidor).

### 3.6. Daeva Pass 100% Orientado a Banco de Dados (Desbloqueado desde o Nível 1)
- Esquema completo em `sql/daeva_pass.sql` (`daeva_pass_seasons`, `daeva_pass_missions`, `daeva_pass_rewards`): **3 passes ativos** (`2027` 40 níveis, `42004` 35 níveis, `32002` 45 níveis), **45 missões** (**5 Diárias + 5 Semanais + 5 Mensais/Temporada** por passe, incluindo objetivos em Reshanta, Tiamaranta Mesa, Silentera, Inggison, Gelkmaros, Apheta Beluslan e Teva) e **120 níveis de recompensa** escalonadas em **Kinah + Quna**.
- Registro definitivo de `CM_BATTLE_PASS_REWARD` (`0x018F`) em `AionPacketHandlerFactory` e sincronização bilíngue particionada abaixo de **6 KB/pacote** via `SM_DAEVAPASS_SYNC` (`0x1E5` / wire `0x27D`) e `S_CREATE_ACHIEVEMENT_EVENT` (evitando estouro do buffer de 8192 bytes do cliente).
- Rastreamento ao vivo integrado a `NpcController` (abate de monstros e fast-kills), `PlayerController` (abate de jogadores, kill streaks e janelas de tempo), `Storage` (gasto de Kinah), `QunaService` (gasto de Quna) e ticker de tempo online (`ONLINE_MINUTES`).

### 3.7. Remoção Completa de `AccountPassport` & Hardening de `onEnterWorld` / `onLeaveWorld`
- Remoção total do sistema legado 4.8 `AccountPassport` / `AtreianPassport` (`AccountPassportsDAO`, `AtreianPassportService`, `AtreianPassportData`, `Passport`, `PassportsList`, `AttendType`, `CM_ATREIAN_PASSPORT`, `SM_ATREIAN_PASSPORT`, `login_events.xml`/`xsd` e tabelas `account_passports`/`account_stamps`).
- **Proteção de Tamanho de Pacote Pré-Criptografia (`AionServerPacket.writeSafe` + `AionConnection.writeData`)**: descarta com segurança qualquer pacote que ultrapasse `MAX_CLIENT_SUPPORTED_PACKET_SIZE` (8192 bytes) antes de avançar a chave de criptografia, além de limites reduzidos em `SM_DAEVAPASS_SYNC`, `S_CREATE_ACHIEVEMENT_EVENT`, `SM_AIONLOOK_SHOP_LIST` e `SM_BR_TEMPLATE_SYNC`.
- **Ciclo de Vida Thread-Safe e Null-Safe**: lock por `objectId` compartilhado entre `PlayerEnterWorldService` e `PlayerLeaveWorldService`, idempotência atômica (`Player.markLeaveWorldStarted()`), campo `clientConnection` `volatile`, inicialização de controladores antes das cargas paralelas em `PlayerService.getPlayer()` e isolamento por etapa em `PlayerService.storePlayer()` e `PlayerLeaveWorldService.leaveWorld()`.

### 3.8. Auditoria e Remoção Integral de Sistemas Legados Exclusivos do Retail 4.8
- **Housing e Vilas (Oriel/Pernon)**: remoção integral de serviços, DAOs, modelos, controladores, packets, handlers, templates XML/XSD, configurações (`housing.properties`), comandos (`house`, `auction`), mapas (`ORIEL`, `PERNON`, `HOUSING_*`), armários (`StorageType.HOUSE_STORAGE_*` / `Player.cabinets`) e tabelas SQL (`houses`, `house_bids`, `house_scripts`, `house_object_cooldowns`, `player_registered_items`, `towns`).
- **Montarias e Resíduos de RideRobot**: remoção de `RideController`, `MountAction`, `RideInfo`, `SM_RIDE`, `SM_RIDE_ROBOT`, `RideRobotEffect`, `RideRobotCondition`, `START_SPRINT`/`END_SPRINT`, atributo XML `ride_usable`, flag de mapa `RIDE` e zona `RIDE`/`FLY_RIDE` (preservando integralmente **Toy Pets**, `MovementMask.VEHICLE` e `FLY_SPRINT`/`FLY_SPRINT_END` do Quick Glide 5.0).
- **Shugo Arcade (`UpgradeArcadeService`)**: remoção integral de `UpgradeArcadeService`, `UpgradeArcadeData`, `ArcadeProgress`, `CM_UPGRADE_ARCADE`, `SM_UPGRADE_ARCADE`, `arcadelist.xml`/`xsd` e `gameserver.event.arcade.*`.
- **Legion Dominion & Challenge Tasks**: remoção de `LegionDominionService`, `ChallengeTaskService`, `StonespearReach` (`301500000`), packets/DAOs/configs exclusivos e tabelas/colunas SQL (`legion_dominion_locations`, `legion_dominion_participants`, `challenge_tasks`, `legions.*_legion_dominion`, `legion_members.challenge_score`), preservando integralmente Legiões Clássicas e sistemas 5.0 (`LegionApplicant`, `LegionDonation`, `LegionCraft`, `LegionMission`, `LegionGrowth`, `S_GUILD_OPENED_BUFF_TREE_INFO`, `S_RANKING_BADGE_LIST`).
- **Serviços Obrigatórios Removidos**: remoção integral de `AntiHackService` (mantendo leitura de `CM_GAMEGUARD`), pacote `services/reward` (`AdventService`, `StarterKitService`, `VeteranRewardService`, `WebRewardService`), `BonusPackService` e `FactionPackService`, incluindo DAOs, configs (`gameserver.web_rewards.enable`, `security.properties`, `custom.properties`, `logback.xml`) e tabelas SQL (`advent`, `bonus_packs`, `faction_packs`, `player_veteran_rewards`, `player_web_rewards`).
- **KillBountyData / Headhunting & Runtime Zero-WARN**: remoção integral de `KillBountyData`, `model/templates/bounty/*`, `HeadhuntingDAO`, `Headhunter`, `bounties/kill_bounties.{xml,xsd}`, `HTML/headhunting.xhtml`, evento em `custom_events.xml`, comando `headhunting`, referências em `PvpService` e tabela SQL `headhunting`; correção de 29 rotas de patrulha desalinhadas/com `pool` divergente em `spawns/Npcs/*.xml` e `npc_walker.xml` e ajuste do nível de log `INFO` no fallback esperado de `DatabaseFactory`, garantindo inicialização ao vivo com **0 `ERROR` e 0 `WARN`**.

### 3.9. Auditoria Integral Classic 5.0 (NPCs, Spawns/Rotas/Geo, Lojas, Diálogos, 6.124 Quests, Instâncias e Grupo/Aliança/Liga)
- **NPCs, IA e Atributos (`npc_templates.xml`)**: cobertura de 100% dos 40.723 NPCs do client oficial (+1.762 templates adicionados), calibração de 431 mobs/bosses Lv1 placeholder do Classic 5.0, correção de 20 IAs inválidas de housing, 32 IAs de combate e 22 tribos hostis, além de 91 `title_id`, 620 velocidades, 95 `arange`, 3.416 `hpgauge` e 154 `talk_info is_dialog="true"`.
- **Spawns, Rotas e Colisão `.geo`**: remoção de 27 arquivos de spawn duplicados/obsoletos (17 instâncias duplicadas, 3 gather vazios, 6 mapas legados 4.8 e duplicata de `800090000`), deduplicação de 733 pontos `< 2.0m` preservando 100% dos `walker_id`, sincronização de 3.312 rotas (64.087 pontos) em `npc_walker.xml` com `waypoint.csv`, atribuição de `walker_id` a 130 NPCs estacionários e ajuste de Z em 233 pontos enterrados via raycast 3D nas malhas `.geo`.
- **Lojas, Diálogos, Teleportes e Portais**: paridade 100% de lojas (`1.015/1.015` trade lists, 0 ausentes/divergentes, `166/166` trade-in, `13/13` purchase) e remoção integral de referências quebradas a mapas removidos em `teleport_location.xml`, `npc_teleporter.xml`, `portal_loc.xml` e `portal_template2.xml`.
- **Missões (6.124 Quests Classic 5.0)**: sincronização de níveis/repetições/AP/recompensas/coletas em `quest_data.xml`, reparo de 23 referências 4.8 em Aturam/Rentus e 512 referências em `work_order.xml`, adição de 32 missões Returning Daeva (`returning_daeva.xml`) + 4 eventos, implementação de 15 novos handlers Java (Returning Daeva, troca de armaduras Memories e `9615`) e correção dos 7 stubs de Steel Rake (`registerOnGetItem`).
- **Instâncias Classic 5.0**: reconstrução de `instance_cooltimes.xml` com as 94 entradas oficiais EU GameForge (removendo 32 legados 4.8 e corrigindo 38 IDs deslocados/ausentes), saneamento de `instance_exit.xml` (corrigidos `300540000` e `300800000` + 57 saídas adicionadas), sincronização de `world_maps.xml`/`auto_group.xml` (`TIARKH_LAB` sem colisão), null-safety em `SM_INSTANCE_INFO`/`InstanceCooltimeData` e **+32 novos handlers `@InstanceID`** (`83` handlers registrados, 0 duplicatas).
- **Grupo, Aliança e Liga (Validado contra PCAP Oficial 5.0)**: correção da corrupção de +43 bytes em `SM_ALLIANCE_MEMBER_INFO` (`JOIN` e `ENTER_OFFLINE`), correção dos 3 bugs de wire da Liga em `SM_ALLIANCE_INFO` (`+0x47 leagueId`, bloco de loot 40B sem `0x00` extra, remoção do `worldId` extra por aliança), sincronização completa de HP/MP/FP/MaxStats em `PlayerLifeStats`, autorização e null-safety em comandos/eventos/reconexão/saída e suíte JUnit 5 `GroupAllianceLeagueWireTest`.

### 3.10. Auditoria Completa de Skills (15 Classes) e das 17 Funções do Main Menu Classic 5.0
- **Skills & Combate (`12.532` templates, `153` Skill Boosters, `500` Motion Times):** paridade completa de todas as 15 classes do Classic 5.0 (incluindo Executioner, Brawler, Luminess, Soul Reaper e Bard), `skill_boosters.xml/.xsd` e handlers Java validados por testes dedicados.
- **17 Funções do Main Menu 5.0:** implementação e correção ponta a ponta de `Rank/Competition`, `Reassign`, `Moreth`, `Book of Legends`, `Instance Queue Info`, `Siel's Anvil`, `Manastone/Godstone Removal`, `Altar of Transcendence`, `Abyss Ranking`, `Ranking`, `Combat Talent`, `Legion` (árvores 3×20×5 + `CM_LEGION_OPEN_BUFF` 16B + 6 marcos de doação), `Find Legion` (bloqueio cross-faction), `Alliance`, `League`, `Macro` (12 slots / 512 chars) e `Login Reward Event` (71 eventos oficiais, `S 0x01AA` 34B/entrada e opcode `C 0x0235`).
- **Validação de Boot Ao Vivo (Zero-ERROR / Zero-WARN):** correção da colisão `@XmlType` no `JAXBContext` global do `StaticData` (`LegionDonationData$Reward` vs `SielHammerTable$Reward`), validação completa do `static_data.xml` contra `static_data.xsd` (`5.9s`), suíte JUnit 5 (`251` testes ativos aprovados) e inicialização ao vivo validada em **33s** com **0 `ERROR` e 0 `WARN`**.



