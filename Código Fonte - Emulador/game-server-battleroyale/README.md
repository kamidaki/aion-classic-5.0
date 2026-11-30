# Aion Classic 5.0 — GameServer Battle Royale (Código-Fonte)

> [!IMPORTANT]
> **Aviso de Desenvolvimento Privado:** A partir deste ponto, **todo o desenvolvimento do modo Battle Royale seguirá de forma privada**. Tanto o diretório de código-fonte (`Código Fonte - Emulador/game-server-battleroyale/`) quanto o diretório do produto final (`Emulador - Produto Final/GameServer-BattleRoyale/`) foram adicionados ao `.gitignore` do repositório público e removidos do rastreamento ativo no GitHub, mantendo apenas este `README.md` público. Nenhuma nova alteração, recurso ou atualização deste servidor será enviada ao repositório público no GitHub (a base arquitetural inicial reestruturada permanece apenas no histórico de commits anteriores).

> **Status Atual:** Reestruturação arquitetural concluída e validada em inicialização real (`Aion Classic - EMULADOR.exe`). Desenvolvimento contínuo do modo **Battle Royale** em andamento de forma **privada**.  
> **Escopo da Base Estrutural:** Infraestrutura enxuta, isolada e preparada exclusivamente para o desenvolvimento do modo **Battle Royale** com o mapa inicial **Tiamaranta Mesa (`800040000` / `LDF4b`)**.

---

## 1. Objetivo do GameServer Battle Royale

O módulo `game-server-battleroyale` (GSID `3`, porta de clientes `7779`) é uma implementação especializada, independente e enxuta do GameServer do Aion Classic 5.0, projetada exclusivamente para hospedar o futuro modo de jogo **Battle Royale** (conceito inspirado em Fortnite, com Tiamaranta Mesa atuando futuramente como ambiente de lobby/preparação e partidas instanciadas gerenciadas pelo módulo dedicado).

Seu objetivo nesta etapa fundacional é fornecer um servidor:

- Livre de sistemas convencionais de progressão PvE/MMO do Aion (missões, instâncias PvE, sieges, crafting, coleta, legiões, lojas de NPCs, teleporters convencionais, world raids, auto-group);
- Controlado por uma ativação centralizada de mapas via arquivo `.properties` (`config/main/world.properties`);
- Reduzido em espaço em disco e consumo de memória RAM (apenas os ativos físicos e spawns do mapa ativo **Tiamaranta Mesa** permanecem presentes);
- Compilável, testável e inicializável de forma isolada pelo launcher oficial (`Aion Classic - EMULADOR.exe`) sem qualquer impacto sobre os demais GameServers (`game-server-gameforge` e `game-server-remake`).

---

## 2. Diferenças em Relação ao GameServer Convencional do Aion

| Aspecto | GameServer Convencional | GameServer Battle Royale |
| :--- | :--- | :--- |
| **Propósito** | Progressão completa MMO/PvE/PvP/Siege | Base enxuta exclusiva para o modo Battle Royale |
| **Mapas carregados** | Todos os 151 mapas definidos em `world_maps.xml` | Exclusivamente os mapas declarados em `gameserver.world.enabled_maps` (inicialmente **1 mapa**: Tiamaranta Mesa `800040000`) |
| **Ativos físicos (`.geo`, `.nav`, `.dat`, spawns)** | Todos os mapas do mundo (~1,1 GB+) | Apenas Tiamaranta Mesa + `models.mesh` compartilhado (~116 MB de ativos de mapa; ~247 MB no produto final limpo) |
| **Quests e Instâncias PvE** | Carregadas (`data/handlers/quest`, `data/handlers/instance`) | Permanentemente removidas |
| **Siege, Legião, Crafting, Gather, Lojas NPC** | Ativos e acoplados ao ciclo de vida | Permanentemente removidos (código, XMLs, handlers e inicializadores) |
| **Filtragem de XMLs de mapas** | Carrega todo `static_data` | `XmlMerger` filtra arquivos de mapas desativados **antes** de abrir, ler, calcular hash ou fazer parse |
| **Consumo de Heap no boot** | Elevado (múltiplos GB) | **276 MiB** usados no boot a frio (`-Xms1G -Xmx6G`), inicialização completa em **15 s** |
| **Desenvolvimento futuro** | Misturado em pacotes genéricos | Isolado no namespace dedicado `com.lostacademy.battle-royale` |

---

## 3. Arquitetura Geral

O servidor mantém o núcleo essencial do motor Java 25 (`commons` + núcleo do `gameserver`), mas reorganiza o fluxo de inicialização em torno de três pilares:

1. **Orquestração isolada no Launcher (`Config/config.json`)**: apenas `chat`, `login` e `battleroyale` (GSID `3`, `-Xms1G -Xmx6G`) ficam habilitados; `gameforge` e `remake` permanecem desativados.
2. **Ativação Centralizada de Mapas (`EnabledMapsManager`)**: inicializado em `GameServer.initUtilityServicesAndConfig()` imediatamente após `Config.load()`, antes da carga de `DataManager`, `GeoService`, `NavService`, `NativePathData` e `World`. Ele:
   - Lê `gameserver.world.enabled_maps` em `config/main/world.properties`;
   - Valida cada identificador contra o catálogo completo `data/static_data/world_maps.xml`;
   - Verifica a presença física obrigatória dos arquivos do mapa (`.geo`, `.png`, `models.mesh`, `.nav`, `*-path.dat`);
   - Aborta a inicialização com erro explícito se houver identificador inválido ou arquivo físico obrigatório ausente;
   - Registra no log todos os mapas habilitados e o resumo dos mapas ignorados.
3. **Filtragem Pré-Leitura no `XmlMerger` e Isolamento dos DataHolders**:
   - `XmlMerger` consulta `EnabledMapsManager.shouldLoadXmlFile(File)` antes de abrir, ler, calcular hash ou unificar XMLs específicos de mapas (`spawns`, `zones`, `npc_walker`, `npc_skills`), além de gravar a assinatura `__enabled_maps_signature__` em `cache/static_data.xml.properties` para invalidar automaticamente o cache quando `world.properties` muda;
   - DataHolders opcionais/desativados (como `StaticDoorData`, `HotspotData`, `Portal2Data`, `RiftData`, `VortexData`, `WindstreamData`, `FlyRingData`, `RoadData`, `CuringObjectsData`, `ChestData`) são inicializados em `StaticData.afterUnmarshal()` como instâncias vazias *null-safe*.

---

## 4. Estrutura dos Diretórios

```text
game-server-battleroyale/
├── pom.xml                                # Descritor Maven (Java 25, perfil battleroyale)
├── assembly.xml                           # Empacotamento de distribuição (game-server-battleroyale.zip)
├── README.md                              # Esta documentação (código-fonte)
├── config/
│   ├── logback.xml                        # Configuração de logs (sem appenders mortos de craft/siege/auction)
│   ├── administration/                    # Permissões e comandos administrativos
│   ├── main/
│   │   ├── world.properties               # Propriedade centralizada gameserver.world.enabled_maps
│   │   └── ...                            # Configurações gerais (combate, geo, nav, taxas, etc.)
│   └── network/                           # Rede, GeoIP e database.properties (prioridade primária)
├── data/
│   ├── geo/                               # models.mesh + 800040000.geo + 800040000.png
│   ├── nav/                               # 800040000.nav (Recast/Detour)
│   ├── native-path/                       # 800040000_ldf4b/ldf4b-path.dat
│   ├── handlers/                          # 193 handlers preservados (admincommands, ai, chat, console, player, zone)
│   └── static_data/                       # Catálogo de dados estáticos enxuto (apenas spawns de Tiamaranta Mesa)
├── sql/                                   # Scripts SQL e migrações do banco aionclassic_gs3
├── src/
│   ├── com/aionemu/gameserver/            # Núcleo do GameServer (rede, entidades, combate, movimento, mundo)
│   └── com/lostacademy/
│       ├── battle-royale/.gitkeep         # Diretório reservado para os futuros módulos Battle Royale
│       ├── nav/                           # Sistema NavMesh (Recast/Detour sob demanda)
│       ├── nativepath/                    # Leitor de path.dat nativo da CryEngine
│       └── ...                            # Motores auxiliares preservados (Eleanor, LostSocket, Dps_Meter)
└── test/                                  # 150 testes unitários JUnit 5 (incl. EnabledMapsManagerTest e NullSafetyTest)
```

---

## 5. Sistemas Removidos

Os seguintes sistemas convencionais foram **removidos permanentemente** (classes Java, pacotes, registradores, listeners, handlers dinâmicos, arquivos XML/XSD, configurações exclusivas e referências):

- **Sistema completo de Housing e Vilas Oriel/Pernon** (casas, estúdios, construção, decoração, móveis/objetos de casa, scripts de casa, leilão de casas, aluguel/manutenção, mordomo/placas/portais de estúdio e vilas `TownService`/`TownDAO`/`town_spawns`, `data/static_data/housing/`, `config/main/housing.properties`, pacotes `CM_HOUSE_*`/`SM_HOUSE_*`/`CM_PLACE_BID`/`SM_TOWNS_LIST`, appender `HOUSE_AUCTION_LOG`);
- **Handlers de instâncias convencionais** (`data/handlers/instance/` e `data/handlers/ai/instance/` — 304 handlers de AI de instâncias removidos);
- **Handlers de missões/quests** (`data/handlers/quest/`, `data/handlers/ai/quests/` e comandos exclusivos de quest);
- **Sistema de Quests** (`quest_data`, `quest_script`, `QuestEngine`, `QuestService`, `QuestState`, `PlayerQuestList`, `PlayerQuestListDAO`, pacotes exclusivos);
- **Auto Group / Matchmaking PvE convencional** (`auto_group`, `AutoGroupService`, instâncias PvP/PvE legadas como Arena/Harmony/Dredgion);
- **Coleta / Gatherables** (`gatherables`, `Gatherable`, `GatherableTemplate`, `GatherSkill`, serviços e spawns de coleta);
- **Siege / Fortalezas / Artefatos / Bases / Camps / Shields** (`siege`, `bases`, `shields`, `data/handlers/ai/siege/`, `SiegeService`, `BaseService`, `ShieldService`, appender `SIEGE_LOG`);
- **Configurações convencionais de instâncias** (`instance_cooltimes`, `instance_exits`, `instance_bonusattrs`, `instance_buffs`);
- **Legiões e Legion Dominion** (`legion`, `legion_dominion`, `LegionService`, `LegionDominionService`, DAOs e pacotes exclusivos);
- **Sistema Moro** (`moros`, `MoroData`, `MoroService`);
- **Crafting, Receitas e Artesanato** (`recipes`, `RecipeData`, `CraftService`, `CraftSkillUpdateService`, `SielAnvil`, appender `CRAFT_LOG`);
- **World Raid** (`world_raid`, `WorldRaidService`);
- **Lojas de NPCs** (`goodslists`, `npc_trade_list`, `TradeListData`, `GoodsListData`, pacotes exclusivos de compra/venda em NPC);
- **Teleporters convencionais de NPC** (`teleport_location`, `npc_teleporter`, `TeleporterTemplate`).

### Categorias Desativadas no `static_data.xml` (preservadas no código-fonte)

Permanecem no código-fonte para compatibilidade estrutural e eventual reutilização futura, mas **não são carregadas** pelo `static_data.xml`:

- `portal_locs`, `portal_templates2`, `windstreams`, `fly_rings`, `roads`, `flypath_template`, `hotspot_template`;
- `rift_locations`, `dimensional_vortex`, `staticdoor_templates`, `curing_objects`, `chest_templates`.

---

## 6. Sistemas Preservados

Foram mantidos integralmente os subsistemas fundamentais para o funcionamento do Aion Classic 5.0 e reutilizáveis pelo futuro modo Battle Royale:

- **Rede e Autenticação:** `NioServer`, protocolo Aion (`GameConnectionFactoryImpl`, `AionConnection`, `CM_*`/`SM_*`), conexão com `LoginServer` e `ChatServer`, `GeoIPFilterService`, `LocalWebServer` (Cloud Control API na porta `17779`);
- **Infraestrutura Genérica de Mapas e Instâncias:** `World`, `WorldMap`, `WorldMapInstance`, `WorldMapInstanceFactory`, `InstanceService`, `InstanceEngine`, `InstanceHandler`, `GeneralInstanceHandler`, `TeleportService.teleportTo(...)` — **essenciais** para a futura criação dinâmica de arenas/partidas Battle Royale;
- **Entidades, Jogadores e Combate:** `Player`, `Npc`, `VisibleObject`, `KnownList`, `PlayerController`, `CreatureController`, `AttackUtil`, `SkillEngine`, `EffectController`, `MotionData`, `PlayerInitialData`, `ItemData`, `NpcData`, `SkillData`, `SkillTreeData`, `TribeRelationsData`;
- **Movimento, Colisão e Pathfinding:** `GeoService`, `GeoWorldLoader`, `NavService` (Recast/Detour sob demanda), `PathDatService` / `NativePathData` (CryEngine `path.dat`), `ZoneService`, `SpawnEngine`, `AIEngine` (84 handlers genéricos preservados);
- **Infraestrutura de Administração e Utilitários:** `ChatProcessor` (107 comandos preservados), `ThreadPoolManager`, `IDFactory`, `CronService`, `DatabaseFactory` (no módulo `commons`), `DatabaseSchemaService`, `HTMLCache`, `GameTimeService`, `ShutdownHook`.

---

## 7. Funcionamento do Carregamento de Mapas

1. `Config.load()` lê `config/main/world.properties` e popula `WorldConfig.ENABLED_MAPS`.
2. `EnabledMapsManager.getInstance().init()` executa o parsing de `data/static_data/world_maps.xml` para indexar todos os 151 mapas conhecidos por **ID numérico** (ex.: `800040000`), **nome normalizado** (ex.: `tiamaranta_mesa`) e **cName** (ex.: `ldf4b`).
3. Para cada token em `gameserver.world.enabled_maps`:
   - Valida se o mapa existe no catálogo. Se não existir, lança `GameServerError` com mensagem clara listando os formatos aceitos;
   - Valida a presença física obrigatória em disco:
     - `data/geo/models.mesh` (malha compartilhada);
     - `data/geo/<mapId>.geo`;
     - `data/geo/<mapId>.png` (mapa de terreno/altura);
     - `data/nav/<mapId>.nav`;
     - `data/native-path/<mapId>_*/*.dat` (ou `<mapId>/*.dat`).
   - Se qualquer arquivo obrigatório estiver ausente, **aborta a inicialização** com a lista exata de arquivos faltantes — o servidor **nunca** sobe silenciosamente um mapa incompleto.
4. Em seguida, o servidor registra no log os mapas habilitados e os mapas ignorados.
5. Durante a carga dos dados estáticos (`XmlMerger` -> `DataManager`), apenas XMLs pertencentes a mapas habilitados são lidos; `WorldMapsData`, `SpawnsData`, `ZoneData`, `MapWeatherData`, `GeoWorldLoader`, `NavData`, `NativePathData` e `PathDatService` consultam exclusivamente `EnabledMapsManager` e ignoram completamente mapas desativados.

---

## 8. Configuração do `world.properties`

Arquivo: `config/main/world.properties`

```properties
# Lista centralizada de mapas habilitados (separados por vírgula).
# Aceita ID numérico (ex.: 800040000), nome normalizado (ex.: tiamaranta_mesa)
# ou cName do cliente (ex.: ldf4b) definidos em data/static_data/world_maps.xml.
gameserver.world.enabled_maps = tiamaranta_mesa
```

**Configuração inicial obrigatória:** somente `tiamaranta_mesa` (`800040000`, `cName=LDF4b`).  
Todos os outros 150 mapas continuam declarados em `data/static_data/world_maps.xml`, mas ficam desativados e não são carregados.

---

## 9. Como Desativar um Mapa

1. Abra `config/main/world.properties`.
2. Remova o identificador do mapa da propriedade `gameserver.world.enabled_maps` (mantendo pelo menos 1 mapa habilitado, como `tiamaranta_mesa`).
3. Salve o arquivo e reinicie o GameServer.
4. O `XmlMerger` detectará automaticamente a mudança na assinatura `__enabled_maps_signature__`, reconstruirá `cache/static_data.xml` ignorando os XMLs do mapa desativado antes mesmo de lê-los, e o mapa deixará de ser carregado.
5. *(Opcional)* Para liberar espaço em disco, remova os arquivos físicos do mapa desativado em `data/geo/`, `data/nav/`, `data/native-path/` e `data/static_data/spawns/`. **Nunca remova `data/geo/models.mesh`.**

---

## 10. Como Ativar um Novo Mapa

1. Localize o mapa desejado em `data/static_data/world_maps.xml` e anote seu `id` (ex.: `210010000`), `name` (ex.: `Poeta` -> `poeta`) e `cName` (ex.: `lf1`).
2. Adicione manualmente todos os arquivos físicos obrigatórios do mapa (Seção 11) e os XMLs de spawn desejados (Seção 12).
3. Edite `config/main/world.properties` adicionando o mapa separado por vírgula:
   ```properties
   gameserver.world.enabled_maps = tiamaranta_mesa, poeta
   ```
   *(Também é aceito por ID numérico `800040000, 210010000` ou cName `ldf4b, lf1`.)*
4. Reinicie o servidor e confira nos logs a confirmação de `EnabledMapsManager`, `XmlMerger`, `GeoWorldLoader` e `World`.

---

## 11. Como Adicionar Manualmente `.geo`, `.nav`, `.dat` e Demais Recursos

Ao ativar um novo mapa de ID `<mapId>` e `cName` `<cname>`, copie seus arquivos físicos para as pastas abaixo (tanto no código-fonte quanto no diretório publicado `GameServer-BattleRoyale`, caso não republique via build completo):

| Tipo de Arquivo | Destino Relativo | Obrigatório? | Observação |
| :--- | :--- | :---: | :--- |
| Malhas compartilhadas | `data/geo/models.mesh` | Sim | Compartilhado entre todos os mapas — já presente; nunca excluir |
| Geometria do mapa | `data/geo/<mapId>.geo` | Sim | Obrigatório para colisão/raycast do `GeoWorldLoader` |
| Terreno (heightmap) | `data/geo/<mapId>.png` | Sim | Obrigatório para leitura de relevo no `GeoWorldLoader` |
| Malha de navegação | `data/nav/<mapId>.nav` | Sim | Usado sob demanda pelo `NavService` (Recast/Detour) |
| Dados nativos CryEngine | `data/native-path/<mapId>_<cname>/<cname>-path.dat` | Sim | Usado pelo `PathDatService` / `NativePathData` |
| Zonas *(opcional)* | `data/static_data/zones/<mapId>.xml` | Não | Lido automaticamente se existir e o mapa estiver ativo |

---

## 12. Como Adicionar os XMLs de Spawn de um Novo Mapa

1. Coloque os XMLs de spawn do mapa dentro de `data/static_data/spawns/Npcs/` seguindo a convenção de nomenclatura com o ID do mapa no prefixo:
   ```text
   data/static_data/spawns/Npcs/<mapId>_<Nome_Do_Mapa>.xml
   ```
   Exemplo já existente para Tiamaranta Mesa:
   - `data/static_data/spawns/Npcs/800040000_Tiamaranta_Mesa.xml`
   - `data/static_data/spawns/Npcs/800040000_Tiamaranta_Mesa_Baus.xml`
2. Garanta que o elemento `<spawn_map map_id="<mapId>">` corresponda exatamente ao ID do mapa ativado em `world.properties`.
3. Não é necessário editar `static_data.xml`: a diretiva `<import file="spawns" singleRootTag="true" />` descobre automaticamente os XMLs cujo `<mapId>` esteja habilitado em `EnabledMapsManager`, ignorando antes da leitura qualquer XML de mapa desativado.

---

## 13. Como Validar se os Arquivos de um Mapa Estão Completos

Existem duas formas de validação:

1. **Validação automática na inicialização (`EnabledMapsManager`):** ao iniciar o servidor, o `EnabledMapsManager` verifica todos os 5 requisitos físicos (`models.mesh`, `<mapId>.geo`, `<mapId>.png`, `<mapId>.nav` e `data/native-path/<mapId>_*/*.dat`). Se faltar qualquer arquivo, o processo aborta imediatamente com `GameServerError` listando o caminho exato ausente.
2. **Validação via testes unitários (`EnabledMapsManagerTest`):**
   ```powershell
   mvn -P battleroyale -pl game-server-battleroyale -Dtest=EnabledMapsManagerTest test
   ```
   Os testes validam resolução de identificadores (ID, nome e cName), rejeição de identificadores desconhecidos, detecção de arquivos físicos ausentes, múltiplos mapas simultâneos e filtro pré-leitura de arquivos XML.

---

## 14. Como Compilar o GameServer

Requisitos: **JDK 25** (`JAVA_HOME` apontando para JDK 25) e **Apache Maven 3.9+**.

A partir do diretório raiz `Código Fonte - Emulador/` (um nível acima deste diretório):

1. **Compilar e instalar o módulo compartilhado `commons`** (sempre que houver alteração em `commons/`):
   ```powershell
   mvn -f pom.xml -pl commons clean install
   ```
2. **Compilar, executar toda a suíte de testes e empacotar o `game-server-battleroyale`:**
   ```powershell
   mvn -f pom.xml -P battleroyale -pl game-server-battleroyale clean package
   ```

Artefatos gerados em `game-server-battleroyale/target/`:
- `game-server-battleroyale-LostAcademyGroup.jar`
- `game-server-battleroyale.zip` (pacote completo conforme `assembly.xml`)

Resultado validado na entrega atual:
- `commons`: **13/13 testes aprovados** (`0` falhas, `0` erros);
- `game-server-battleroyale`: **150/150 testes aprovados** (`0` falhas, `0` erros, `3` testes externos de cliente ignorados por ausência de cliente local).

---

## 15. Como Publicar uma Nova Versão

Para publicar no diretório de execução `../Emulador - Produto Final/GameServer-BattleRoyale/`:

1. **Preserve sempre** as configurações locais do ambiente publicado (`config/network/*`, `config/mygs.properties`, `sql/`). **Nunca** sobrescreva credenciais locais nem salve backups dentro do diretório publicado.
2. Copie o JAR recém-compilado:
   - De `target/game-server-battleroyale-LostAcademyGroup.jar` -> para `../Emulador - Produto Final/GameServer-BattleRoyale/libs/game-server-battleroyale-LostAcademyGroup.jar`.
   - Caso `commons` tenha sido alterado, atualize também `commons-LostAcademyGroup.jar` nas pastas `libs/` de `GameServer-BattleRoyale`, `ChatServer` e `LoginServer`.
3. Se houver alterações em `config/main/`, `config/logback.xml`, `data/handlers/` ou `data/static_data/`:
   - Sincronize os arquivos alterados preservando os overrides locais;
   - Certifique-se de que **nenhum** arquivo físico (`.geo`, `.png`, `.nav`, `.dat`) ou XML de spawn de mapas desativados seja copiado para o produto final;
   - Remova `../Emulador - Produto Final/GameServer-BattleRoyale/cache/` para forçar a regeneração limpa do `static_data.xml` e validação XSD completa no próximo boot.

---

## 16. Como Inicializar o Servidor

A inicialização oficial deve ser feita sempre pelo executável orquestrador no diretório do produto final:

```text
../Emulador - Produto Final/Aion Classic - EMULADOR.exe
```

Em `../Emulador - Produto Final/Config/config.json`, o ambiente já está configurado para iniciar **exclusivamente**:

1. **ChatServer** (`-Xms72m -Xmx72m`, porta clientes `10241`, porta GS `9021`);
2. **LoginServer** (`-Xms48m -Xmx48m`, porta clientes `2106`, porta GS `9014`);
3. **GameServer Battle Royale** (`-Xms1G -Xmx6G`, GSID `3`, porta clientes `7779`, Cloud Control API `127.0.0.1:17779`).

`gameforge` (`GSID 1`, porta `7777`) e `remake` (`GSID 2`, porta `7778`) estão com `"enabled": false` e **não** são iniciados.

---

## 17. Como Acompanhar os Logs

| Componente | Arquivo de Log (relativo a `../Emulador - Produto Final/`) | Conteúdo |
| :--- | :--- | :--- |
| Orquestrador (Launcher) | `logs/YYYY-MM-DD.log` | Sequência de boot, validação de bancos e prontidão de portas |
| GameServer Battle Royale | `GameServer-BattleRoyale/log/server_console.log` | Log completo de inicialização, mapas, spawns, memória e rede |
| GameServer Battle Royale | `GameServer-BattleRoyale/log/server_warnings.log` | Somente registros `WARN` |
| GameServer Battle Royale | `GameServer-BattleRoyale/log/server_errors.log` | Somente registros `ERROR` (deve permanecer vazio: 0 bytes) |
| LoginServer | `LoginServer/log/server_console.log`, `server_warnings.log`, `server_errors.log` | Autenticação e registro do GSID 3 |
| ChatServer | `ChatServer/log/server_console.log`, `server_warnings.log`, `server_errors.log` | Serviço de chat e registro do GSID 3 |

---

## 18. Como Solucionar Problemas de Inicialização

- **Erro `Unknown map identifier '...' in gameserver.world.enabled_maps`:** o token informado em `config/main/world.properties` não existe em `data/static_data/world_maps.xml`. Verifique o ID, nome ou `cName` correto.
- **Erro `Cannot initialize GameServer Battle Royale because enabled map(s) are missing required physical files`:** um mapa foi habilitado sem todos os arquivos obrigatórios (`.geo`, `.png`, `models.mesh`, `.nav`, `*-path.dat`). Adicione os arquivos listados na mensagem de erro (Seção 11).
- **Falha de validação XSD em `cache/static_data.xml`:** verifique se algum XML editado manualmente viola o respectivo `.xsd`, apague `cache/` e reinicie.
- **Falha de conexão com o banco de dados (`ERROR`):** verifique se tanto `config/network/database.properties` quanto `../Config/config.json` (seção `databases.battleroyale`) apontam para um MySQL acessível e com o banco `aionclassic_gs3` ativo.
- **Porta `7779` ou `17779` já em uso:** encerre instâncias antigas de `java.exe` / `Aion Classic - EMULADOR.exe` antes de reiniciar.

---

## 19. Como Funciona a Conexão com o Banco de Dados

A inicialização de banco é gerenciada por `com.aionemu.commons.database.DatabaseFactory` (no módulo `commons`), chamada via `DatabaseFactory.init("battleroyale")`:

1. **Tentativa 1 (Primária):** lê `config/network/database.properties`. Antes de instanciar o `HikariDataSource`, realiza um *probe* leve via `DriverManager.getConnection(...)`.
2. **Fluxo esperado de Fallback (`WARN`, não `ERROR`):** se a fonte primária estiver indisponível (por exemplo, `database.properties` com padrão `127.0.0.1:3306` enquanto o MySQL real está configurado em `../Config/config.json`), a tentativa 1 é registrada em nível **`WARN`** — sem disparar falso `ERROR` no `HikariPool` — e aciona automaticamente o fallback para `../Config/config.json` (`databases.battleroyale`).
3. **Tentativa 2 (Fallback):** lê `../Config/config.json` com parser JSON puro em Java (`SimpleJsonParser`, eliminando avisos de `sun.misc.Unsafe` no JDK 25), abre o `HikariDataSource` e registra em **`INFO`** a fonte efetivamente conectada.
4. **Falha definitiva (`ERROR`):** se não houver fallback configurado ou se **ambas** as fontes falharem, o `DatabaseFactory` registra **`ERROR`** completo com a causa detalhada e interrompe a inicialização para proteger a integridade dos serviços.

---

## 20. Como Adicionar Futuramente os Módulos Battle Royale

Todo o desenvolvimento futuro do modo Battle Royale deverá ser organizado de forma modular dentro de `src/com/lostacademy/battle-royale/` (e subpacotes como `match/`, `lobby/`, `zone/`, `loot/`, `ranking/`, `config/`), integrando-se ao núcleo preservado por meio de:

- `WorldMapInstanceFactory` / `InstanceService` / `InstanceHandler` para criar e isolar arenas de partida;
- `EnabledMapsManager` para adicionar mapas de arena conforme necessário;
- `TeleportService.teleportTo(...)` para transição entre o lobby (Tiamaranta Mesa) e as partidas;
- Listeners de combate/morte/movimento do `PlayerController` e `World` sem reintroduzir sistemas PvE convencionais.

---

## 21. Finalidade do Namespace `com.lostacademy.battle-royale`

O diretório `src/com/lostacademy/battle-royale/` (atualmente preservado com `.gitkeep`) é o **espaço arquitetural reservado exclusivamente para a futura lógica de domínio do Battle Royale**. Mantê-lo separado do núcleo `com.aionemu.gameserver.*` garante:

- Baixo acoplamento entre a engine base do Aion Classic 5.0 e as regras proprietárias do Battle Royale;
- Facilidade de manutenção, testes unitários isolados e evolução incremental;
- Prevenção contra contaminação cruzada com sistemas legados removidos.

---

## 22. Funcionalidades Ainda Não Implementadas

Em estrita conformidade com o escopo desta etapa (reestruturação arquitetural pura), **nenhuma** das mecânicas abaixo foi implementada ainda:

- Sistema de gerenciamento de partidas (ciclo de vida, contagem regressiva, encerramento);
- Matchmaking e filas de entrada;
- Lobby funcional de preparação em Tiamaranta Mesa;
- Safe zones (zonas seguras progressivas);
- Ondas de gás / fechamento de tempestade e dano fora da zona segura;
- Sistema de eliminação e contagem de sobreviventes;
- Sistema de equipes / duos / squads para Battle Royale;
- Sistema de loot específico do Battle Royale (baús dinâmicos, airdrops, tabelas de armas/armaduras de partida);
- Recompensas de fim de partida;
- Ranking e estatísticas de partidas Battle Royale.
