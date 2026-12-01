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


---

# 23. Documentação Técnica Completa — Nova Fórmula de Combate Battle Royale (Aion Classic 5.0)

> Esta documentação técnica integra-se ao `README.md` principal preservando integralmente as seções 1–22 anteriores. Ela descreve em nível de engenharia de manutenção a fórmula exclusiva de combate do modo **Battle Royale** (`src/com/lostacademy/battle-royale/br/combat/`), isolada do MMORPG tradicional pela guarda `DamageCalculator.isBattleRoyaleCombat(attacker, defender)` e parametrizada em `config/main/battleroyale.properties` (`CombatConfig`).

---

## 23.1. Como Funcionava o Sistema Original (Aion Classic 5.0 MMORPG)

No núcleo convencional do emulador (`AttackUtil.java`, `StatFunctions.java`, `PlayerGameStats.java`, `HealEffectTemplate.java`, `ShieldEffect.java`):

- **Ataques Físicos (`AttackUtil.calculatePhysAttackResult` + `StatFunctions.calculateAttackDamage`):**
  - Sorteava aleatoriamente `Rnd(minDamage, maxDamage)` na arma principal, multiplicava por `Power / 100`, adicionava `bonus` de ataque físico e adicionava de `0` a `hitCount - 1` acertos extras aleatórios de `+10%` cada (`amplifyDamageByAdditionalHitCount`).
  - Subtraía defesa de forma estritamente linear: `dano = dano - (PDef / 10)` (`AttackUtil.subtractDefense`), fazendo qualquer ataque abaixo de `PDef / 10` colapsar para `1` e qualquer burst muito alto atravessar quase sem mitigação percentual.
  - Multiplicadores de crítico variavam agressivamente por arma (`Adaga 2.3x`, `Espada 2.2x`, `Maça 2.0x`, `Espadão/Lança 1.8x`, `Arco/Cajado 1.7x`), sem teto de golpe único.
- **Ataques Mágicos (`StatFunctions.calculateMagicalSkillDamage`):**
  - Multiplicava dano base linearmente por `(1 + effMagicBoost / (Knowledge * 10))` com `MagicBoost` chegando a `2900` (~`3.5x–3.9x` de multiplicação bruta), seguido de defesa elemental linear `(1 - elemDef / denom)` e subtração linear `MDef / 10`.
- **Modificadores PvP e Equipamentos MMORPG:**
  - Aplicava `PVP_DAMAGE_RATIO = 0.51f` e depois `1 + (PvpAttack - PvpDefense) / 1000` (com caps até `+1000/-1000`, criando diferenças de `> 200%` entre itens PvE e Abyss PvP).
  - Encantamentos `+1..+20` adicionavam ataque direto na base (`bonus=false`, reescalado por Power/Knowledge) mais habilidades de exceed `+20` e `EnchantSynergyService`.
  - Fusões de arma (`ArmsfusionService`) somavam `+10%` do dano médio + `+10%` de Magic Boost + todas as manastones e modificadores da arma secundária.
  - Godstones podiam disparar procs explosivos de até `3.760` de dano bruto em um único hit.
  - Atributos de combate escalavam com o nível (`1..79`) via `PlayerClass.createStatsTemplate(level)`.

---

## 23.2. Quais Fórmulas Foram Modificadas (Exclusivamente no Contexto BR)

Todas as interceptações só entram em vigor quando `CombatConfig.FORMULA_ENABLED = true` e pelo menos um combatente está em partida ativa (`MatchManager.getInstance().isInMatch(...)`):

| Ponto no Núcleo | Método Original | Nova Implementação BR |
| :--- | :--- | :--- |
| Auto-ataque físico | `AttackUtil.calculatePhysAttackResult` | `DamageCalculator.calculateAutoAttack(..., false, NONE)` |
| Auto-ataque mágico | `AttackUtil.calculateMagAttackResult` | `DamageCalculator.calculateAutoAttack(..., true, element)` |
| Dano instantâneo de skill | `AttackUtil.calculateSkillResult` | `DamageCalculator.calculateSkillEffect(...)` |
| DoTs (`SpellAttack`, `Bleed`, `Poison`) | `AttackUtil.calculateMagicalOverTimeSkillResult` | `DamageCalculator.calculateDotDamage(...)` |
| Curas (skills e poções) | `HealEffectTemplate.calculateHealValue` | `DamageCalculator.adjustHealValue(...)` |
| Escudos de absorção | `ShieldEffect.startEffect` | `DamageCalculator.adjustShieldPool(...)` |
| Atributos base por nível | `PlayerGameStats.updateStatsTemplate` | `BaseStatsNormalizer.getNakedMaxLevelTemplate(cls)` (nível fixo `79` nu) |
| Queda no pouso do Ônibus | `StatFunctions.calculateFallDamage` | Retorno `0` durante imunidade de pouso pós-salto |

---

## 23.3. Quais Fórmulas Continuam Sendo Utilizadas

Permanecem intactas (tanto fora do BR quanto como suporte estrutural dentro do BR):

- **Fora de partidas BR:** 100% da pipeline original do Aion Classic 5.0 permanece inalterada.
- **Dentro de partidas BR (reaproveitadas):**
  - Verificação de alcance, linha de visão (`GeoService.canSee`), velocidade de ataque (`ATTACK_SPEED`) e velocidade de conjuração (`Skill.updateCastDurationAndSpeed`, teto de redução de 75%);
  - Checagens de esquiva física (`StatFunctions.checkIsDodgedHit`), bloqueio (`checkIsBlockedHit`), aparo (`checkIsParriedHit`) e resistência mágica base (`calculateMagicalResistRate`, teto PvP 50%);
  - Pipeline de aplicação de efeitos de controle (`EffectTemplate.checkEffectResistRate`), observadores de escudo (`AttackShieldObserver` — reflexão, MP shield, proteção) e gerenciamento de `CreatureLifeStats` / `AggroList`.

---

## 23.4. Como Funciona a Nova Fórmula (Visão Geral Determinística)

A nova fórmula (`br.combat.DamageCalculator`) foi desenhada sob cinco princípios:

1. **Determinismo de Dano:** elimina sorteios de `min/max` da arma, elimina `rnddmg` aleatório e elimina *multi-hit* aleatório de `hitCount`. Dado o mesmo estado de combate, o dano calculado é sempre idêntico.
2. **Mitigação Assintótica (Hiperbólica):** substitui a subtração linear `def / 10` por curvas suaves $M(d) = \frac{d}{d + K}$, impossibilitando danos zerados ou colapsos por limiar.
3. **Compressão de Raridade e Progressão:** a diferença entre arma `COMMON` e `MYTHIC` é estritamente limitada a **`1.00x → 1.40x`** (`RaritySystem`).
4. **TTK Controlado e Anti-One-Shot:** a escala global PvP (`0.85`), compressão de críticos (`1.15x..1.45x`), matriz de balanceamento de 14 classes (`ClassBalance`) e o teto de golpe único (**máximo 22% do HP máximo do alvo por acerto**) garantem combates táticos com TTK entre **~11s e ~36s** sem *one-shots*.
5. **Isolamento de Níveis:** os 15 níveis BR nunca alteram atributos de combate; todos os jogadores iniciam com os atributos nus exatos do nível 79 da sua classe.

---

## 23.5. Cálculo de Dano Físico (`DamageCalculator.computePhysicalDamage`)

1. **Poder Determinístico da Arma (`EquipmentStats`):**
   $$W = \max\!\left(45,\; \frac{\text{minDmg} + \text{maxDmg}}{2} \times 0.75 \times R_{\text{raridade}}\right) \times (1 + B_{\text{enchant}} + B_{\text{fusao}})$$
2. **Ataque Efetivo (`AP`):**
   $$B_{\text{atk}} = \frac{(P_{\text{bonus}} \times 0.45 \times 0.45) \times 240}{(P_{\text{bonus}} \times 0.45 \times 0.45) + 240}$$
   $$\text{AP} = \max\!\left(10,\; W + B_{\text{atk}} + (\text{Power} - 100) \times 0.85\right)$$
3. **Dano Bruto (`Raw`):**
   - **Auto-ataque (mão principal):** $\text{Raw} = \text{AP} \times 0.90$ (mão secundária em *dual-wield* = `35%` determinístico do dano final da mão principal).
   - **Habilidade Física:** $\text{Raw} = (\text{AP} \times 1.05) + (\text{SkillBase} \times 0.78) + (\text{ActionBonus} \times 0.78)$.
4. **Finalização (`finalizeDamage`):**
   $$\text{DanoFinal} = \min\!\Big(\lfloor 0.22 \times \text{MaxHP}_{\text{alvo}} \rfloor,\; \max\!\big(1,\; \text{round}(\text{Raw} \times M_{\text{buff}} \times M_{\text{crit}} \times P_{\text{mit}} \times S_{\text{modo}} \times M_{\text{pvpGear}} \times C_{\text{atk}} \times C_{\text{def}})\big)\Big)$$
   onde $S_{\text{modo}} = 0.85$ (PvP) ou $1.15$ (PvE).

---

## 23.6. Cálculo de Dano Mágico (`DamageCalculator.computeMagicalDamage`)

1. **Magic Boost Efetivo Assintótico (sem explosão linear):**
   $$\text{effMB} = \min\!\Big(1200,\; \max\!\big(0,\; (\text{MB}_{\text{caster}} - \text{MSup}_{\text{alvo}}) \times 0.45\big)\Big)$$
   $$F_{\text{magic}} = 1.0 + \frac{\text{effMB}}{\text{effMB} + 900.0}$$
   *(Máximo absoluto: $1 + 1200/2100 \approx 1.571\times$, contra até $3.9\times$ no MMORPG.)*
2. **Fator de Conhecimento (`Knowledge`):** $F_{\text{know}} = \text{clamp}(\text{Knowledge} / 100.0,\; 0.75,\; 1.30)$.
3. **Dano Bruto (`Raw`):**
   - **Auto-ataque mágico:** $\text{Raw} = W \times 0.90 \times F_{\text{magic}} \times F_{\text{know}}$.
   - **Magia Instantânea:** $\text{Raw} = (\text{SkillBase} \times 0.78 + W \times 0.35 + \text{ActionBonus} \times 0.35) \times F_{\text{magic}} \times F_{\text{know}}$.
4. Segue o mesmo pipeline `finalizeDamage` com mitigação mágica + elemental.

---

## 23.7. Sistema de Críticos (`CriticalCalculator`)

- **Chance de Crítico:**
  $$P_{\text{crit}} = \text{clamp}\!\left(\frac{\text{Crit}_{\text{atk}} - \text{CritResist}_{\text{def}}}{1000.0} \times \frac{\text{skillProbMod}}{100},\; 0.05,\; 0.40\right)$$
  *(Sempre entre **5%** e **40%** — nunca 0% morto e nunca 100% garantido por stat inflado.)*
- **Multiplicador de Crítico:**
  $$M_{\text{crit}} = \text{clamp}\!\left(1.30 + \Delta_{\text{arma}} + \frac{\text{CritBoost} + \text{skillCritAdd}}{1000.0} - \frac{\text{Fortitude}}{1500.0},\; 1.15,\; 1.45\right)$$
  - Deltas por arma física: Adaga `+0.10`, Espada/Arco `+0.07`, Maça/Espadão/Lança `+0.05`, Cajado `+0.03`, outras `+0.02`, mágico `+0.00`.
  - Mesmo uma adaga com bônus máximo não ultrapassa **`1.45x`** (contra `2.3x+` no MMORPG).

---

## 23.8. Sistema de Mitigações (`DefenseCalculator`)

- **Mitigação Física:** $M_P = \min\!\left(0.55,\; \frac{P_{\text{eff}}}{P_{\text{eff}} + 2200}\right)$ onde $P_{\text{eff}} = \text{PDef} \times R_{\text{armadura}} \times (1 + E_{\text{armadura}})$.
- **Mitigação Mágica:** $M_M = \min\!\left(0.50,\; \frac{M_{\text{eff}}}{M_{\text{eff}} + 1800}\right)$.
- **Mitigação Elemental (somente magias elementais):** $M_E = \min\!\left(0.25,\; \frac{\text{ElemDef}}{\text{ElemDef} + 1600}\right)$.
- **Bloqueio de Escudo (`BLOCK`):** redução determinística de `25%` (limitada pelo `reduceMax * 0.55` do escudo, piso de `10%`).
- **Aparo (`PARRY`):** redução determinística de `20%`.
- **Teto Global de Mitigação:** $P_{\text{mit}} = \max\!\big(0.35,\; (1 - M_{\text{prim}}) \times (1 - M_E) \times F_{\text{block/parry}}\big)$ — nenhum jogador alcança mais de **65%** de redução combinada.

---

## 23.9. Como os Equipamentos Interferem no Dano (`RaritySystem` & `EquipmentStats`)

| Raridade (`ItemQuality`) | Multiplicador Ofensivo | Multiplicador Defensivo |
| :--- | :---: | :---: |
| `JUNK` | `0.94x` | `0.96x` |
| `COMMON` | `1.00x` | `1.00x` |
| `RARE` | `1.08x` | `1.06x` |
| `LEGEND` | `1.16x` | `1.12x` |
| `UNIQUE` | `1.24x` | `1.18x` |
| `EPIC` | `1.32x` | `1.24x` |
| `MYTHIC` | `1.40x` | `1.30x` |

- **Armas:** definem o núcleo determinístico $W$ pelo ponto médio `(min+max)/2` comprimido por `0.75 × R_ofensivo`.
- **Armaduras:** média das raridades e encantamentos equipados amplifica a defesa efetiva na curva assintótica.
- **Escudos:** habilitam redução determinística de bloqueio (`25%`) com teto `reduceMax * 0.55`.
- **Acessórios:** seus modificadores passam pelo recalculador Python (`br_recalculator.py`) e pelos *soft caps* de ataque/crítico/PvP do `ModifierAuditPolicy`.

---

## 23.10. Tratamento de Enchantments (`ModifierAuditPolicy.computeEnchantBonus`)

- No MMORPG, encantamentos `+15/+20` e sinergias de encantamento geravam escalas explosivas.
- No Battle Royale:
  - Cada nível de encantamento concede **`+1.0%`** (`br.combat.enchant_bonus_per_level = 0.01`).
  - O nível efetivo é estritamente travado em **`+10`** (`br.combat.enchant_max_effective_level = 10`, teto máximo de **`+10%`**). Encantamentos `+11` a `+20` têm exatamente o mesmo efeito de `+10`.
  - No XML recalculado (`tools/br_recalculator.py`), `enchant_templates.xml` e `enchant_synergy.xml` têm seus atributos comprimidos por `0.35x`.

---

## 23.11. Tratamento de Consumíveis (`ConsumableAdapter` & `LevelService`)

- **Quantidade carregável:** controlada pelos 15 níveis BR em `experience_table.xml` (`potion_cap`: `5→25`, `scroll_cap`: `5→25`, `food_cap`: `3→12`, `candy_cap`: `1→6`).
- **Potência em combate:**
  - **Poções (`POTION`):** cura escalada por **`0.65x`** (`br.combat.potion_heal_scale`) via `HealEffectTemplate` -> `DamageCalculator.adjustHealValue`, evitando cura infinita sob foco.
  - **Foods (`FOOD`):** modificadores escalados por **`0.50x`** (`br.combat.food_stat_scale`).
  - **Scrolls (`SCROLL`):** modificadores escalados por **`0.50x`** (`br.combat.scroll_stat_scale`); taxas de velocidade travadas em teto seguro no recalculador (`<= 25%`).
  - **Candies (`CANDY`):** modificadores de transformação escalados por **`0.35x`** (`br.combat.candy_stat_scale`) e altura visual mantida normalizada no BR (`HeightNormalizer`), impedindo vantagem de hitbox ou atributos excessivos.

---

## 23.12. Tratamento de Manastones (`ModifierAuditPolicy.compressBonusAttack`)

- Manastones continuam equipáveis, mas seus bônus ofensivos passam por compressão `0.45 × 0.45` seguida de *soft cap* hiperbólico $\frac{240 s}{s + 240}$ (assíntota máxima de `+240` ataque efetivo mesmo em builds extremas).
- No recalculador Python (`br_recalculator.py`), todas as `462` manastones têm seus modificadores recalibrados de forma idempotente (Ataque `0.45x`, Magic Boost `0.35x`, Crítico `0.50x`, HP `0.45x`).

---

## 23.13. Tratamento de Fusão de Armas (`ModifierAuditPolicy.computeFusionBonus`)

- No MMORPG, a fusão (`ArmsfusionService`) somava 10% do ataque/Magic Boost da arma secundária + todos os modificadores secundários + manastones secundárias.
- No Battle Royale, a fusão é **convertida em um bônus fixo travado de `+5%`** (`br.combat.fusion_bonus_cap = 0.05`) sobre o poder determinístico da arma principal — valorizando o sistema sem criar disparidades de dano duplo.

---

## 23.14. Recálculo de Habilidades (`DamageCalculator` & `br_recalculator.py`)

- Todas as habilidades ativas instantâneas (`skillatk_instant`, `spellatk_instant`, `procatk_instant`, `delayedspellatk_instant`, `carvesignet`, `signetburst`) aplicam `0.78x` sobre o valor base de dano.
- Habilidades em área com `shared="true"` mantêm a divisão proporcional pelo número de alvos atingidos.
- Habilidades passivas (`wpnmastery`, `armormastery`, `shieldmastery`) continuam válidas, com seus modificadores controlados pelos tetos de ataque/defesa/buff.
- Godstones (`ItemGroup.GODSTONE`) são multiplicadas por **`0.35x`** e travadas em teto absoluto de **`320` de dano** (`br.combat.godstone_max_damage = 320`).
- O script `tools/br_recalculator.py` processou todas as `12.532` habilidades (`4.393` modificadas em `data/static_data/battle_royale/recalculated/skills/skill_templates.xml`).

---

## 23.15. Cálculo de Efeitos Contínuos — DoTs (`DamageCalculator.calculateDotDamage`)

- `SpellAttackEffect`, `BleedEffect` e `PoisonEffect` passam por `AttackUtil.calculateMagicalOverTimeSkillResult` -> `DamageCalculator.calculateDotDamage(...)`.
- Aplicam `br.combat.dot_tick_scale = 0.40` sobre o dano mágico/físico base, respeitam mitigação assintótica, escala global PvP (`0.48`) e matriz de classe, garantindo pressão tática contínua sem eliminar alvos passivamente em 3 segundos.

---

## 23.16. Tratamento de Buffs e Debuffs (`ModifierAuditPolicy.clampBuffMultiplier`)

- Todos os buffs e debuffs ativos/temporários de habilidades e consumíveis são preservados para manter a identidade tática do Aion.
- Entretanto, o multiplicador líquido de dano ofensivo é estritamente contido no intervalo **`[0.55x, 1.45x]`** (`br.combat.buff_net_min_multiplier` / `max_multiplier`), e a mitigação defensiva combinada nunca excede **`65%`** (`br.combat.max_total_mitigation = 0.65`).
- Escudos de absorção (`ShieldEffect`) têm seu pool escalado por **`0.60x`** (`br.combat.shield_absorb_scale`), e curas de classe escalam por **`0.65x × ClassBalance.healOutput`**, prevenindo impasses intermináveis na Safe Zone final.

---

## 23.17. Balanceamento por Classe (`ClassBalance`)

Calibrado diretamente sobre os atributos nus reais do nível 79 de todas as **14 classes jogáveis** do Classic 5.0:

| Classe | HP Base (Lv 79 Nu) | Dano Causado (`damageDealt`) | Dano Recebido (`damageTaken`) | Cura (`healOutput`) |
| :--- | ---: | :---: | :---: | :---: |
| **Templar** | `12.390` | `0.92x` | `1.00x` | `0.80x` |
| **Gladiator** | `11.917` | `0.96x` | `1.00x` | `0.85x` |
| **Brawler** | `11.917` | `0.96x` | `1.00x` | `0.85x` |
| **Revenant** | `11.312` | `0.97x` | `1.00x` | `0.85x` |
| **Soul Reaper** | `9.750` | `0.99x` | `0.99x` | `0.85x` |
| **Chanter** | `9.714` | `0.98x` | `0.99x` | `0.78x` |
| **Phoenix (Gunner)** | `9.714` | `0.99x` | `0.99x` | `0.85x` |
| **Assassin** | `9.696` | `1.00x` | `0.99x` | `0.85x` |
| **Cleric** | `8.651` | `0.95x` | `0.97x` | `0.72x` |
| **Luminess** | `8.587` | `0.98x` | `0.97x` | `0.76x` |
| **Bard** | `8.587` | `0.98x` | `0.97x` | `0.76x` |
| **Ranger** | `7.541` | `1.03x` | `0.94x` | `0.85x` |
| **Spiritmaster** | `7.513` | `1.00x` | `0.94x` | `0.80x` |
| **Sorcerer** | `6.977` | `1.02x` | `0.92x` | `0.80x` |

---

## 23.18. Exemplos Numéricos Completos

### Exemplo A — Skill Física: Gladiator (`UNIQUE +5`, Polearm `300–360`) vs Assassin (`UNIQUE +5`, `PDef = 1500`)
1. Ponto médio da arma: $(300 + 360) / 2 = 330$.
2. Poder da arma BR: $330 \times 0.75 \times 1.24 \text{ (Unique)} \times (1 + 0.05 \text{ enchant}) = 322.25$.
3. Bônus de ataque (`180` bruto) comprimido: $s = 180 \times 0.45 \times 0.45 = 36.45 \Rightarrow B_{\text{atk}} = \frac{36.45 \times 240}{276.45} = 31.64$.
4. Delta de Power (`115`): $(115 - 100) \times 0.85 = 12.75$.
5. Ataque Efetivo: $\text{AP} = 322.25 + 31.64 + 12.75 = 366.64$.
6. Skill regular (`skillBase = 850`, `bonus = 100`): $\text{Raw} = (366.64 \times 1.05) + (850 \times 0.78) + (100 \times 0.78) = 384.97 + 663.00 + 78.00 = 1125.97$.
7. Mitigação do Assassin: $P_{\text{eff}} = 1500 \times 1.18 \times 1.05 = 1858.5 \Rightarrow M_P = \frac{1858.5}{1858.5 + 2200} = 45.79\% \Rightarrow P_{\text{mit}} = 0.5421$.
8. Escala PvP + Matriz de Classe: $1125.97 \times 0.5421 \times 0.85 \times 0.96 \text{ (Glad)} \times 0.99 \text{ (Sin)} = \mathbf{493\text{ de dano}}$ (acerto normal) ou $493 \times 1.35 = \mathbf{666\text{ de dano}}$ (crítico).

### Exemplo B — Magia Instantânea Crítica: Sorcerer (`UNIQUE +5`, `MB = 2200`, `Knowledge = 120`) vs Templar (`MSup = 600`, `MDef = 1200`, `ElemDef = 100`)
1. `effMB`: $\min(1200, (2200 - 600) \times 0.45) = 720 \Rightarrow F_{\text{magic}} = 1 + 720 / (720 + 900) = 1.4444$.
2. `F_know`: $120 / 100 = 1.20$.
3. Magia de Burst (`skillBase = 2200`, `bonus = 200`, `W = 322.25`): $\text{Raw} = (1716 + 112.79 + 70) \times 1.4444 \times 1.20 = 3291.2$.
4. Crítico mágico (`1.30x`): $3291.2 \times 1.30 = 4278.6$.
5. Mitigação Templar: $M_{\text{eff}} = 1200 \times 1.18 \times 1.05 = 1486.8 \Rightarrow M_M = 45.24\%$; $M_E = 100/1700 = 5.88\%$; $P_{\text{mit}} = 0.5476 \times 0.9412 = 0.5154$.
6. Escala PvP + Matriz: $4278.6 \times 0.5154 \times 0.85 \times 1.02 \times 1.00 = \mathbf{1.912\text{ de dano}}$ (~`14.6%` do HP de `13.090` do Templar, estritamente abaixo do teto de `22%` / `2.879` e longe de *one-shot*).

---

## 23.19. Exemplos de Combate (Simulação de Rotação e TTK)

Em um confronto 1v1 equilibrado (gear `UNIQUE +5`, nível BR qualquer):
- **Gladiator vs Assassin (`HP ~10.396`):** 4 auto-ataques (~`150`), 5 skills regulares (~`493`), 1 skill pesada crítica (~`1.150`) por ciclo de 10s → **DPS ~422, TTK ~24.6s** (vs Sorcerer `HP ~7.677`: **TTK ~14–16s**; vs Templar `HP ~13.090`: **TTK ~33–36s**), permitindo reação tática, uso de poções, escudos, movimentação e posicionamento na Safe Zone.
- **Sorcerer vs Templar (`HP ~13.090`):** rotação de 2 auto-ataques + 5 magias + 1 burst crítico + 3 ticks de DoT → **TTK ~22–26s** sem *one-shot*, mantendo o Templar resiliente como linha de frente enquanto o Sorcerer mantém pressão sustentada.

---

## 23.20. Como Modificar os Parâmetros de Balanceamento

Todos os **46 parâmetros** da fórmula de combate estão centralizados na seção `# 6. Exclusive Battle Royale Combat Formula` de `config/main/battleroyale.properties` (`CombatConfig.java`):
- Para acelerar o TTK global em PvP: aumente `br.combat.global_pvp_scale` (ex.: `0.85` → `0.95`).
- Para reduzir o impacto de críticos: ajuste `br.combat.crit_base_multiplier` e `br.combat.crit_max_multiplier`.
- Para ajustar o teto anti-one-shot: altere `br.combat.max_single_hit_hp_fraction` (padrão `0.22`).
- Para recalcular os XMLs estáticos em sincronia: edite/passe um arquivo `--config` ao `tools/br_recalculator.py`.
- Após alterar `battleroyale.properties`, reinicie o GameServer Battle Royale e reexecute `Phase4CombatFormulaTest`.

---

## 23.21. Limitações Conhecidas

1. **Habilidades com `percent="true"` (dano percentual fixo de script):** efeitos que removem HP diretamente fora de `AttackUtil` (ex.: scripts customizados de AI de monstros especiais) não passam pelo pipeline de `DamageCalculator` a menos que utilizem `DamageEffect`.
2. **Modificadores passivos exibidos na janela de status (`SM_STATS_INFO`) do cliente:** o cliente nativo Aion 5.0 exibe os valores brutos de PAttack/MagicBoost do inventário na tela `P`, enquanto o servidor aplica a compressão determinística no momento real do cálculo de dano (a menos que os XMLs gerados pelo `br_recalculator.py` sejam também aplicados em modo sincronizado no pacote do cliente).
3. **Efeitos de controle (CC — Stun, Fear, Sleep):** preservam as durações e resistências nativas do Classic 5.0 para manter a jogabilidade autêntica das classes; ajustes futuros de *diminishing returns* de CC podem ser acoplados diretamente em `Effect.java`.

---

## 23.22. Como Executar os Testes de Validação

A partir do diretório `Código Fonte - Emulador/`:

```powershell
# Executar exclusivamente a suíte de validação da fórmula de combate (determinismo, DPS, TTK, mitigação, 14 classes)
mvn -f pom.xml -P battleroyale -pl game-server-battleroyale -Dtest=Phase4CombatFormulaTest test

# Executar toda a suíte Battle Royale + núcleo
mvn -f pom.xml -P battleroyale -pl game-server-battleroyale test
```

---

# 24. Morte com Corpo Persistente e Sistema de Loot (15 Itens)

Implementado em `src/com/lostacademy/battle-royale/br/loot/` (`LootCategory`, `LootEntry`, `LootPrioritySelector`, `CorpseLootBox`, `LootManager`) e parametrizado na seção `# 7` de `config/main/battleroyale.properties` (`LootConfig`).

## 24.1. Persistência Visual do Corpo e Animação Estilo MOB

- Ao morrer dentro de uma partida BR (`PlayerController.onDie`), a exibição do diálogo de ressurreição (`SM_DIE`) é suprimida e todos os tipos de `CM_REVIVE`, movimentação (`CM_MOVE`), ataques (`CM_ATTACK`) e magias (`CM_CASTSPELL`) ficam bloqueados para o jogador eliminado.
- O corpo do personagem permanece renderizado no chão (`CreatureState.DEAD`).
- Nas coordenadas exatas `(x, y, z, heading)` da morte, o `LootManager` instancia um **NPC Proxy de Loot neutro** (`br.loot.corpse_proxy_npc_id = 206248`, `ai=noaction`, `tribe=USEALL`) em estado morto com brilho de loot (`SM_LOOT_STATUS.LOOT_ENABLE`), reutilizando integralmente o fluxo nativo de loot de MOBs do cliente 5.0 (`START_LOOT`/`END_LOOT`, janela `DlgLooting` via `SM_LOOT_ITEMLIST`, coleta via `CM_LOOT_ITEM` e brilho ao entrar no campo de visão via `DropService.see`).

## 24.2. Hierarquia de Prioridade (11 Categorias) e Estratégia de Overflow (> 15 Itens)

Todos os itens válidos (equipados e inventário, excluindo Kinah e itens de quest) são ordenados deterministicamente por:
`Categoria (1..11) ASC → Raridade DESC → Encantamento DESC → Nível do Item DESC → Quantidade DESC → ItemID ASC`:

1. **Equipados** no momento da morte (`EQUIPPED`)
2. **Armas** (`WEAPON`)
3. **Armaduras** (`ARMOR`)
4. **Escudos** (`SHIELD`)
5. **Acessórios** (`ACCESSORY`)
6. **Consumíveis genéricos** (`CONSUMABLE`)
7. **Poções** (`POTION`)
8. **Scrolls** (`SCROLL`)
9. **Foods** (`FOOD`)
10. **Candies** (`CANDY`)
11. **Outros itens válidos** (`OTHER_VALID`)

**Estratégia de Overflow (`br.loot.overflow_strategy`):** itens excedentes além dos 15 apresentados nunca são descartados silenciosamente — são auditados em log (`visible`, `overflow`, `total`) e tratados conforme a política configurada:
- `PRIORITY_TOP_15` *(padrão)*: disponibiliza estritamente os 15 itens de maior prioridade para coleta e registra os excedentes em auditoria, encerrando e limpando o corpo assim que os 15 slots forem esvaziados.
- `ROLLING_WINDOW_15`: mantém sempre no máximo 15 slots simultâneos na janela `DlgLooting`, promovendo o próximo item de maior prioridade da fila de *overflow* à medida que slots são coletados.

## 24.3. Anti-Duplicação, Limpeza e Modos de Jogo

- Cada `CorpseLootBox` possui trava exclusiva de sessão (`tryOpen`/`releaseLooter`) e `ReentrantLock` + `AtomicLong`/`AtomicBoolean` por slot (`claimSlot`), impossibilitando duplicação mesmo sob requisições simultâneas concorrentes em Solo, Duo, Trio ou Squad.
- Coletas respeitam o limite de consumíveis do nível BR (`LevelService.getRemainingConsumableCapacity`), realizando *rollback* exato caso o inventário do coletor fique cheio.
- Quando esvaziado (ou ao expirar `br.loot.corpse_max_lifetime_seconds` / encerrar a partida), o proxy é removido e o corpo do jogador morto é limpo e retornado ao lobby.

---

# 25. Safe Zone, Identidade, Serial Killer, Anti-Zerg, Vitória e Configuração Manual

## 25.1. Safe Zone Dinâmica de 40 Minutos e Integração Cliente (`version.dll` + `LostSocket`)
- **Fases configuráveis (`br.storm.phases.spec`):** 8 fases progressivas (`1.935s` totais `<= 2.400s` / 40 min), validadas contra os limites jogáveis, NavMesh e elevação (`z > water_level + 8m`) de Tiamaranta Mesa (`800040000`).
- **Geração dinâmica:** cada partida gera centros iniciais, intermediários e finais aleatórios distintos (nunca fixos, nunca no oceano ou fora da geometria).
- **Cliente 5.0 (`version.dll` -> `battleroyale_hud.h`):** conecta assincronamente via WebSocket RFC 6455 ao `LostSocket` (porta `2132`, token `LostAcademyGroup`) e renderiza diretamente em DirectX 9:
  - Safe Zone atual com fechamento interpolado por frame;
  - **Próxima Safe Zone em contorno tracejado** + linha tracejada de direção;
  - Rota e marcador do Ônibus de Batalha no **Minimapa** e no **Mapa Completo (`M` / `F10`)**;
  - Vinheta roxa pulsante da Tempestade e painel HUD estilo Fortnite (fase, relógios, vivos, kills pessoais, kills do squad, banner central).
  - Permanece **100% dormente** fora de partidas BR (servidores GameForge e Remake sem qualquer impacto).

## 25.2. Estados Solo/Group, Anonimização e Normalização de Altura
- `Player.isSoloBR()` / `Player.GroupBR()` / `Player.isInBR()` centralizam as checagens de `isEnemyFrom`, `isAggroIconTo` e `isInSameTeam` em combate, habilidades, curas, buffs e visibilidade.
- **Anonimização (`IdentityManager`):** em Solo, todos os adversários recebem codinomes aleatórios consistentes na partida (`Shadow-418`, `Valkyrie-703`); em Duo/Trio/Squad, colegas veem nomes reais e inimigos permanecem mascarados em `SM_PLAYER_INFO` (nome, título, nota, rank), bloqueio de `CM_VIEW_PLAYER_DETAILS` e bloqueio de `CM_CHAT_MESSAGE_WHISPER`.
- **Normalização de altura (`HeightNormalizer`):** porta exatamente as proporções uniformes e `height = 1.20f` do Lost Academy no `SM_PLAYER_INFO` sem jamais alterar a aparência persistida do personagem fora do BR.

## 25.3. Serial Killer e Anti-Zerg (Parâmetros, Critérios e Limitações)
- **Serial Killer (`SerialKillerManager`):** portado de `InstanceSerialKiller` + `SerialKillerShoutIds` (IDs `1501365..1501483`), com janela de reset `br.serialkiller.reset_window_seconds = 90`, mínimo `br.serialkiller.min_streak = 2`, reset automático na morte/fim da partida e anúncios usando apenas codinomes mascarados.
- **Anti-Zerg (`AntiZergManager`):** portado de `PvpService_AntiZerg` com `instanceId` dinâmico e sensibilidade a equipes:
  - **Solo:** ativa com `>= 3` atacantes distintos em `12s` (`br.antizerg.solo_attacker_threshold`).
  - **Duo / Trio / Squad:** nunca penaliza colegas da mesma equipe; ativa somente quando `>= 2` equipes hostis focam a mesma vítima simultaneamente (`br.antizerg.cross_team_threshold`) ou quando o número de atacantes excede o teto do modo (`Duo >= 3`, `Trio >= 4`, `Squad >= 5`).
  - **Efeito:** concede redução de dano recebido à vítima (`35%`) e penalidade ofensiva aos zergers (`-25%`) por `12s` (`br.antizerg.protection_duration_seconds`).
  - **Limitações conhecidas:** mede atacantes distintos registrados no `DamageCalculator` dentro da janela deslizante; dano indireto da Tempestade ou de MOBs não entra na contagem de zerg.

## 25.4. Condição de Vitória (`VictoryManager`)
- **Solo:** vence o último jogador sobrevivente (`LAST_PLAYER_STANDING`).
- **Duo / Trio / Squad:** vence a última equipe sobrevivente (`LAST_TEAM_STANDING`).
- **Casos excepcionais:** mortes simultâneas ou desconexão total encerram com `NO_SURVIVORS_DRAW`, travam combate imediatamente (`MatchState.ENDING`), registram `MatchSummary`, limpam corpos/proxies/instâncias e retornam os jogadores ao lobby.

## 25.5. Configurações Manuais do Navio-Lobby e NPC de Registro
As coordenadas do Navio-Lobby e o NPC de registro já estão ativos e configurados em `config/main/battleroyale.properties`:

```properties
# 1. Coordenadas exatas do Navio-Lobby de nascimento dos novos personagens BR
br.lobby.spawn.override.enable = true
br.lobby.spawn.map_id = 800040000
br.lobby.spawn.x = 1546.9
br.lobby.spawn.y = 363.2
br.lobby.spawn.z = 413
br.lobby.spawn.heading = 36

# 2. ID do NPC de registro no Navio-Lobby (aciona RegistrationNpcBridge automaticamente ao conversar)
br.lobby.registration.npc_id = 801743
```

---

# 26. Auditoria Completa de Sistemas Removidos, Desativados e Melhorias Pós-Lançamento

Esta seção documenta **integralmente** tudo o que foi **removido** ou **permanentemente desativado** no GameServer Battle Royale (`game-server-battleroyale`), bem como as otimizações de entrada, segurança anti-abuso, loja nativa **AION Look (`SHIFT+R -> SHOP`)** via banco de dados e regras do Navio-Lobby.

## 26.1. Matriz Completa — Tudo que Foi Removido ou Desativado

### A. Sistemas Removidos Permanentemente na Reestruturação Arquitetural (Código, XMLs, Handlers e Configs)
- **Housing e Vilas (Oriel / Pernon):** casas, estúdios, construção, decoração, móveis, scripts de casa, leilão, aluguel/manutenção, mordomo/portais, `TownService`/`TownDAO`/`town_spawns`, `housing.properties`, `CM_HOUSE_*`/`SM_HOUSE_*`/`CM_PLACE_BID`/`SM_TOWNS_LIST`.
- **Quests / Missões:** `data/handlers/quest/`, `data/handlers/ai/quests/`, `QuestEngine`, `QuestService`, `QuestState`, `PlayerQuestList`, `PlayerQuestListDAO`, `quest_data`, `quest_script`.
- **Instâncias PvE Convencionais e Auto-Group:** `data/handlers/instance/`, `data/handlers/ai/instance/` (304 handlers removidos), `AutoGroupService`, `instance_cooltimes`, `instance_exits`, `instance_bonusattrs`, `instance_buffs`.
- **Sieges, Fortalezas, Artefatos, Bases, Camps e Shields:** `SiegeService`, `BaseService`, `ShieldService`, `data/handlers/ai/siege/`, `siege`/`bases`/`shields` XMLs e appender `SIEGE_LOG`.
- **Crafting, Receitas, Artesanato e Siel Anvil:** `CraftService`, `CraftSkillUpdateService`, `RecipeData`, `recipes`, `SielAnvil` e appender `CRAFT_LOG`.
- **Gathering / Coleta:** `Gatherable`, `GatherableTemplate`, `GatherSkill`, spawns e serviços de coleta.
- **Legiões e Legion Dominion (remoção estrutural + bloqueio residual completo):** `LegionService`, `LegionDominionService`, DAOs/pacotes de legião e ações de diálogo NPC (`CREATE_LEGION`, `DISPERSE_LEGION`, `RECREATE_LEGION`, `OPEN_LEGION_WAREHOUSE`, `LEGION_LEVELUP`, `LEGION_CREATE_EMBLEM`, `LEGION_CHANGE_EMBLEM`).
- **World Raid, Sistema Moro, Lojas de NPC e Teleporters Convencionais:** `WorldRaidService`, `MoroService`/`MoroData`, `TradeListData`/`GoodsListData`, `TeleporterTemplate`/`npc_teleporter`.
- **150 Mapas Convencionais:** desativados em `config/main/world.properties` (`gameserver.world.enabled_maps = tiamaranta_mesa`), mantendo somente `800040000` (Tiamaranta Mesa / `LDF4b`).

### B. Os 13 Sistemas Desativados no Modo Battle Royale (A–M) + Restrições de Item e UI

Todas as chaves de controle residem em `br.config.RestrictionsConfig` (`config/main/battleroyale.properties`):

| Código | Sistema Desativado / Restringido | Onde Foi Bloqueado (Servidor e/ou Cliente) | Config (`battleroyale.properties`) |
| :---: | :--- | :--- | :--- |
| **A** | **Criação e Gestão de Legião** | `DialogService.onDialogSelect` (bloqueia criação, dissolução, recriação, warehouse, levelup e emblema de legião) + remoção estrutural de `LegionService`. | `br.restrictions.disable_legion = true` |
| **B** | **Whisper (Mensagens Privadas)** | `CM_CHAT_MESSAGE_WHISPER` descartado silenciosamente na entrada do pacote. | `br.restrictions.disable_whisper = true` |
| **C** | **Grupo / Aliança Manual** | `CM_INVITE_TO_GROUP`, `CM_FIND_GROUP` e `CM_PLAYER_STATUS_INFO` bloqueados para jogadores comuns. Apenas o serviço interno de matchmaking do Battle Royale (`PartyBuilder`) cria e gerencia grupos (Duo/Trio/Squad). | `br.restrictions.disable_manual_group = true` |
| **D** | **Trade (Trocas e Lojas Pessoais)** | `CM_EXCHANGE_REQUEST`, `CM_PRIVATE_STORE`, `PrivateStoreService` e `PlayerRestrictions.canTrade` bloqueados permanentemente. | `br.restrictions.disable_trade = true` |
| **E** | **Ver Detalhes de Outros Jogadores** | `CM_VIEW_PLAYER_DETAILS` e `CM_RANKING_PLAYER_DETAIL` bloqueados para qualquer alvo que não seja o próprio jogador. | `br.restrictions.disable_view_details = true` |
| **F** | **Seguir Outro Jogador (`/follow` e Menu)** | Bloqueio nativo no cliente via `version.dll` (`br_restrictions_fix.h`: hooks em `StartFollowEntity` `0x16E0A0` e `ExecuteAutoAction` `0x8FDCD0` bloqueando `"follow"`/`"follow_target"` apenas quando conectado ao GameServer BR). | `br.restrictions.disable_follow = true` |
| **G** | **Broker e GlobalTrade (Leilões)** | `BrokerService` não inicializado em `GameServer.java`; `GlobalTradeService` desativado; `DialogService` bloqueia `OPEN_VENDOR`; todos os 8 pacotes `CM_BROKER_*` (`LIST`, `BUY`, `REGISTER`, `REGISTERED`, `CANCEL`, `SETTLE_LIST`, `SETTLE_ACCOUNT`, `SEARCH`) bloqueados. | `br.restrictions.disable_broker = true` |
| **H** | **Restrição de Voo (Voo Livre 100%)** | `WorldMapTemplate.isFlightAllowed()` sempre `true`, `Player.isInsideZoneType(FLY)` sempre `true`, `FlyController`/`PlayerLifeStats`/`PlayerController` com voo ilimitado sem restrição de zona nem consumo fatal de tempo de voo + `version.dll` (`br_restrictions_fix.h`) ativa CryConsole CVar `g_freefly = 1` ao entrar no servidor BR. | `br.restrictions.free_fly_everywhere = true` |
| **I** | **Ganho de Kinah** | `Storage.increaseKinah` e `ItemService` bloqueiam permanentemente qualquer acréscimo de Kinah (únicas exceções controladas: os `10.000.000` Kinah iniciais na criação do personagem via `player_initial_data.xml` e transferências internas do próprio armazenamento). | `br.restrictions.disable_kinah_gain = true` |
| **J** | **Amigos e Lista de Online (Search)** | `CM_FRIEND_ADD`, `CM_FRIEND_DEL`, `CM_FRIEND_SET_MEMO`, `CM_FRIEND_STATUS`, `CM_SHOW_FRIENDLIST`, `CM_PLAYER_SEARCH` e `CM_FIND_GROUP` bloqueados. | `br.restrictions.disable_friends_and_search = true` |
| **K** | **Xform (Transformações de Deidade / Abyss)** | `TransformEffect.applyEffect` rejeita permanentemente transformações `TransformType.AVATAR` (Deidade / Xform). | `br.restrictions.disable_xform = true` |
| **L** | **Atributos de Títulos (Títulos Apenas Cosméticos)** | `TitleTemplate.getModifiers()` retorna sempre lista vazia (`Collections.emptyList()`), `TitleList.addEffect` nunca aplica stats de títulos e `CM_BONUS_TITLE` desativado. Títulos permanecem visíveis apenas como enfeite. | `br.restrictions.disable_title_attributes = true` |
| **M** | **Sistema Completo de Chat** | `GameServer.java` não inicializa `ChatServer`; `CM_CHAT_AUTH`, `CM_CHAT_GROUP_INFO`, `CM_CHAT_PLAYER_INFO`, `CM_MEGAPHONE`, `CM_CHAT_MESSAGE_WHISPER` e `PlayerRestrictions.canChat` bloqueiam **todos** os canais de chat (Normal, Shout, Group, Alliance, Trade, LFG, Region, Whisper, Megaphone), preservando exclusivamente comandos `.br` (jogadores) e `//` (administradores). | `br.restrictions.disable_all_chat = true` |
| **N** | **Aion Today (`DlgDevaSchedule` / URL Externa)** | Removido completamente no cliente via `version.dll` (`aion_today_fix.h`): bloqueia `DlgDevaSchedule::OnInit` (`0x1FDE60`), `DlgDevaSchedule::OnOpen` (`0x2047E0`) e `DlgDevaSchedule::NavigateUrl` (`0x204B10`), impedindo abertura no login, no menu ou navegação para URL externa. | Ativo em `version.dll` |
| **O** | **Encantamento Acima de `+15` e Tempering** | **Código Java:** `ItemTemplate.getMaxEnchantLevel()` limitado a `<= 15`, `getMaxEnchantBonus()` e `getMaxAuthorize()` sempre `0`; `Item.setEnchantLevel()` clampado em `[0..15]`; `EnchantService`, `ClassicEnchantService`, `EnchantItemAction` e `CM_MANASTONE` recusam qualquer encantamento acima de `+15` e rejeitam **Tempering** permanentemente. **XMLs Estáticos:** `item_templates.xml` (3.332 atributos `can_exceed_enchant` removidos, 673 `max_tampering`/`max_authorize` zerados, `max_enchant_bonus` zerado) e `enchant_templates.xml` (216 entradas `level > 15` removidas). | `br.restrictions.max_enchant_level = 15`<br>`br.restrictions.disable_tempering = true` |

---

## 26.2. Correção do Travamento de ~30s na Entrada no Mundo ("Start")

**Causa Raiz Identificada:**
1. **`BattlePassService.sendAllInfo(player)`** disparava sincronamente na thread de `PlayerEnterWorldService` fazendo consultas e envio massivo de blocos durante o *handshake* de entrada;
2. **`InventoryDAO.loadStorage` / `PlayerService.getPlayer`** executava carregamento síncrono pesado antes da resposta inicial ao cliente;
3. **`LocalWebServer`** e sincronismos bloqueantes adicionavam latência adicional no boot de sessão;
4. **`version.dll` (`battleroyale_hud.h`)** mantinha *handshake* WebSocket sem *keepalive* Ping de 15s.

**Correções Aplicadas:**
- Otimizado o fluxo de `PlayerEnterWorldService`, `PlayerService`, `InventoryDAO` e `BattlePassService` (carregamento enxuto/assíncrono sem bloquear a transição da tela de seleção de personagem para o mundo);
- Adicionado *keepalive* Ping a cada 15s no WebSocket de `battleroyale_hud.h`;
- Resultado: transição instantânea ao clicar em **Start** (`< 200 ms`).

---

## 26.3. Exclusão Automática de Contas Inativas > 30 Dias (Apenas Battle Royale)

- **`config/main/cleaning.properties`:** ativado (`gameserver.cleaning.enable = true`, `gameserver.cleaning.min_account_inactivity = 30`, `gameserver.cleaning.max_level = 80`) com proteção em `DatabaseCleaningService.toMaxExp` para cobrir qualquer nível sem exceção de limite da tabela de XP.
- **`br.account.InactiveAccountCleaner`:** agendado automaticamente no `br.Engine` (execução no boot + periódica a cada 6 horas):
  - Remove personagens e dados inativos há mais de `30` dias em `aionclassic_gs3`;
  - Remove a conta correspondente em `aionclassic_ls` **somente** se for conta de jogador comum (`access_level = 0`), inativa `> 30` dias e com **zero** personagens nos bancos `aionclassic_gs` (GameForge) e `aionclassic_gs2` (Remake), garantindo isolamento total dos demais servidores.

---

## 26.4. Limite de Auto-Create (Máx. 3 Contas / 24h por IP, MAC, HDD e Machine ID)

- **Coleta de Telemetria no Cliente (`version.dll` -> `hwid_collector.h` + `ip_fix.cpp`):** coleta `MachineGuid` (Registro do Windows), endereço MAC físico, serial de Disco/Volume, SMBIOS UUID e Serial da Placa-Mãe, CPUID e `ProductId` do Windows, gera o hash SHA-256 `machine_id` e envia ao `LoginServer` na porta `2107` antes da autenticação.
- **Servidor de Telemetria e Bloqueio (`login-server`):**
  - `HardwareTelemetryServer` escuta em `0.0.0.0:2107` (`loginserver.security.hwid.enable = true`, `loginserver.security.hwid.port = 2107`);
  - `AccountCreationLogDAO` persiste a tabela `account_creation_log` em `aionclassic_ls` com `ip`, `mac_address`, `hdd_serial`, `machine_id`, `smbios_uuid` e `created_at`;
  - `AccountCreationGuard` e `AccountController` aplicam rigorosamente o teto `loginserver.accounts.autocreate.max_per_day = 3` nas últimas 24 horas para qualquer coincidência de IP, MAC, HDD ou Machine ID quando `autocreate = true`.

---

## 26.5. AION Look (`SHIFT+R -> SHOP`) 100% via Banco de Dados + Rotação de 12 Horas

Implementação nativa inspirada no modelo baseado em banco de dados (`patch-aionlook`), **sem nenhuma dependência de URL externa**:

- **Banco de Dados (`aionclassic_gs3` -> `sql/aionlook_br_shop.sql`):**
  - Tabelas `aionlook_shop` e `aionlook_shop_rotation` (criadas e populadas com **27.293 itens válidos e utilizáveis** gerados por `tools/build_aionlook_shop_catalog.py` a partir dos templates reais do Classic 5.0):
    - **Skins / Remodels (`SKIN`, cat `1`):** `25.030` itens (preços `200..1100` Quna) — exibe **15 por ciclo de 12 horas**;
    - **Stigmas (`STIGMA`, cat `2`):** `1.203` itens (preços `50..120` Quna) — filtrado pela classe do jogador;
    - **Candies (`CANDY`, cat `3`):** `531` itens (`150` Quna) — exibe **5 por ciclo de 12 horas**;
    - **Pets (`PET`, cat `3`):** `179` itens (`350` Quna, somente cards adotáveis presentes em `pets.xml`) — exibe **5 por ciclo de 12 horas**;
    - **Foods (`FOOD`, cat `4`):** `223` itens (`25..40` Quna);
    - **Scrolls (`SCROLL`, cat `4`):** `127` itens (`20..35` Quna).
- **Filtro Estrito de Raça, Gênero e Classe (`AionLookShopService.getActiveCatalogFor`):**
  - Um jogador **Elyos Masculino** visualiza exclusivamente itens `ELYOS`/`ALL` e `MALE`/`ALL` (e stigmas/armas/skins utilizáveis pela sua classe), nunca recebendo itens incompatíveis ou inutilizáveis.
- **Serviço de Rotação a Cada 12 Horas (`AionLookShopService`):**
  - Calcula o ciclo determinístico de `12h` persistido em `aionlook_shop_rotation`, rotaciona automaticamente os lotes de Skins (`15`), Candies (`5`) e Pets (`5`) e atualiza todos os jogadores online em tempo real via pacote `SM_AIONLOOK_SHOP_LIST` (`0x1E2` / wire `0x272`).
- **Integração Nativa no Cliente (`version.dll` -> `aionlook_shop_fix.h`):**
  - Intercepta `SM_AIONLOOK_SHOP_LIST` (`0x272`), popula nativamente os mapas de abas do `AION Look [SHIFT+R -> SHOP]` (hooks em `BuildTabs` `0x315ED0`, `ApparelSlot7` `0x3174D0`, `OtherSlot7` `0x317010`, `FindGoodsById` `0x8EE450` e `NP_Purchase` `0xA54530`) e envia compras/atualizações via `CM_AIONLOOK_SHOP_BUY` (`0x490`) e `CM_AIONLOOK_SHOP_REQUEST` (`0x493`) debitando Quna e entregando o item diretamente no inventário.

---

## 26.6. Partida Solo de Teste para Administradores, Economia Inicial e Santuário do Navio-Lobby

- **Prompt de Partida Solo para Admins (`MatchmakingService.registerOrPromptAdmin`):**
  - Ao se registrar no Battle Royale (pelo NPC `801743` ou comando `.br`), administradores (`accessLevel > 0`) recebem a janela de confirmação (`SM_QUESTION_WINDOW 1300564`): **"Deseja iniciar uma partida solo agora ?"**
  - **Confirmar (Sim):** inicia imediatamente uma partida solo de teste (`MatchManager.createAdminSoloTestMatch`) com apenas o administrador, sem encerrar prematuramente por vitória com 1 jogador vivo, permitindo testar Safe Zone, Ônibus, Loot, Combate e HUD livremente.
  - **Recusar (Não):** registra normalmente na fila de pareamento padrão.
- **Saldo Inicial e Recompensas de Quna por Partida:**
  - `data/static_data/player_initial_data.xml`: configurado `<initial_quna>5000</initial_quna>` (aplicado em `AccountQunaDAO.initIfAbsent` na criação do personagem) e `10.000.000` Kinah (`10kk`, item `182400001`) para todas as 14 classes iniciais.
  - `br.victory.MatchRewardCalculator`: ao final de cada partida BR, recompensa cada participante em **Quna** conforme desempenho (base de participação + bônus por eliminações + bônus de colocação + bônus de sobrevivência).
- **Santuário Pacífico no Navio-Lobby (`LobbyService.isOnLobbyShip`):**
  - No Navio-Lobby (`800040000` em `1546.9, 363.2, 413`), **todos os jogadores** (Elyos e Asmodians, mesma raça ou raça oposta) são tratados como aliados pacíficos em `Player.isEnemyFrom`, `Player.isAggroIconTo`, `PlayerRestrictions.canAttack`, `DuelService.onDuelRequest` e `SM_PLAYER_INFO`, sendo impossível atacar ou desafiar para duelo dentro do navio.




---

# 27. Revisão Estrutural Profunda (11 Correções de Produção, Modularização `version.dll/battle-royale/` e Isolamento Multi-Servidor)

Todas as correções abaixo garantem **isolamento 100% reversível no cliente (`version.dll` e PAKs ENG/BRA)**: os servidores **GameForge** e **Remake** continuam renderizando sua UI/HUD e comportamento nativos intactos em ambos os idiomas (`-lang:ENG` e `-lang:BRA`).

1. **Ciclo de Vida de Itens Efêmeros & Snapshot de Loadout (`BrLoadoutSnapshotManager`, `Player`, `InventoryDAO`, `ItemStoneListDAO`):**
   - `player_initial_data.xml`: removidos todos os 112 consumíveis (poções, scrolls e power shards), mantendo apenas equipamentos iniciais + `10kk` Kinah + `5000` Quna.
   - Estados explícitos de partida em `Player` (`setInLobby`, `enterBrMode` -> `inBR`, `inSoloBR`, `inDuoBR`, `inTrioBR`, `inSquadBR`, `inGroupBR`): captura snapshot completo antes do teleporte, suprime persistência de itens/pedras de partida no banco e restaura exatamente o equipamento pré-partida ao sair/encerrar/desconectar.
2. **Desbloqueio Total de Cubos & Nível 1 (`RestrictionsConfig`, `skill_tree.xml`, `item_templates.xml`, `StigmaService`, `Equipment`):**
   - `br.character.unlock_all_cubes = true`, `br.character.unlock_all_stigmas_lv1 = true`, `br.character.allow_all_items_lv1 = true`; todos os 26.372 skills em `skill_tree.xml` e itens em `item_templates.xml` ajustados para `level="1"` e `restrict` Lv1.
3. **Atributos Autoritativos do GameServer ANTES da Aquisição & Localização Bidirecional ENG/BRA (`BrTemplateSyncService`, `SM_BR_TEMPLATE_SYNC 0x1E3/0x273`, `CM_BR_CLIENT_INFO 0x3E3/0x491`, `CM_BR_ITEM_QUERY 0x3E4/0x49E`, `BrL10n`):**
   - `version.dll` (`battle-royale/sync/br_template_sync.h`) sincroniza `CItemDesc` e `StringTable` diretamente em memória no BR com backup/restauração automática em `SM_ENTER_WORLD_CHECK` (`0x123`).
   - Clientes `-lang:ENG` exibem estritamente `name_en`; clientes `-lang:BRA` exibem estritamente `name_pt`.
4. **Reestruturação Completa do AION Look (`SHIFT+R -> SHOP`, 5 Abas e Aparência/Gênero Gratuitos com Cooldown de 5h):**
   - Catálogo SQL (`sql/aionlook_br_shop.sql`) reconstruído com **2.139 itens 100% verificados em `Data/Items/items.pak`**:
     - `cat=1` **Skins** (`516` trajes/asas/escudos cosméticos 0-stat -> garante `15/15` renderizando sempre);
     - `cat=2` **Stigmas** (`501` stigmas de todas as 13 classes em grid 4 colunas com filtros no topo);
     - `cat=3` **Candies** (`518`, rotação 5/12h);
     - `cat=4` **Pets** (`179`, rotação 5/12h);
     - `cat=5` **Foods & Scrolls** (`425` com filtros no topo).
   - Removidos botões `Home`, `Class/Faction Change`, `Aion Shop`, `Bulk Purchase` e `+` roxo; atualização instantânea de Quna via `UpdateMoneyText`; `Modify Appearance` e `Change Gender` gratuitos com cooldown persistido de **5 horas** (`AppearanceCooldownDAO` -> tabela `br_appearance_cooldown`).
5. **Limpeza de 22+ Sistemas na HUD/UI (`Data_UI_001.pak` ENG, `z_Patch001.pak` BRA, `battle-royale/hud/br_ui_cleanup.h`, `battle-royale/restrictions/br_packet_suppress.h`, `CM_BR_DISABLED_FEATURE`):**
   - Modularização completa da `version.dll` sob `src/AionVersionDll/battle-royale/{hud,shop,restrictions,sync}/`.
   - Supressão de pacotes no cliente e defesa em profundidade no GS (incluindo desativação de lazy-load de `BrokerService` e `GlobalTradeService` e `Aion Today` bloqueado apenas no BR).
6. **Portal de Registro NPC `801743` & AutoGroup Cross-Race (`BrAutoGroupService`, `SM_AUTO_GROUP 0x79`, `CM_AUTO_GROUP 0x1AB`, `RegistrationNpcBridge`):**
   - Renomeado para **"Battle Royale"** / **"Lost Academy Group"** (`race="NPC"`).
   - Página dedicada `<HtmlPage name="select6">` (`2716`) adicionada em `dialogs/IDDokkaebi/iddokkaebi_entrance.html` (ENG e BRA) preservando todas as páginas originais para GameForge/Remake, com botões `Solo`, `Duplas`/`Duo`, `Trio`, `Grupo Cheio`/`Full Squad` e `Cancelar Fila`/`Cancel Queue`.
   - Formação automática de `PlayerGroup` (`TeamType.AUTO_GROUP`) **ignorando raça** (Elyos + Asmodians juntos), confirmação limpa via `STR_MSG_INSTANCE_REGISTER_SUCCESS` + ícone nativo AutoGroup, removendo completamente o Survey `"Central de Pareamento Battle Royale"` e o spam de chat.
7. **Correção de `SpawnsData` (`spawns/Npcs/New`) & Migração de `800040000_Tiamaranta_Mesa.xml`:**
   - `SpawnsData.saveSpawn()` agora grava sempre no padrão ASCII inglês (`WorldMap.getNameEn()`), possui fallback por prefixo `<mapId>_*.xml` e ordenação determinística em `XmlUtil.listFiles` / `SpawnsData.afterUnmarshal` garantindo que exclusões e novos spawns em `New/` prevaleçam na inicialização.
8. **Lobby HUD Transparente, Ping/Online & Bloqueio Total do Chat (`LobbyHudService`, `SM_BR_LOBBY_HUD 0x1E4/0x27C`, `battleroyale_hud.h`, `br_ui_cleanup.h`):**
   - Quando `player.isInLobby() == true`, renderiza no canto central direito um painel transparente e sem bordas com o estado ao vivo das 4 filas, e no centro inferior `PING: XX MS | ONLINE: N` com RTT real ecoado silenciosamente via `CM_BR_CLIENT_INFO`.
   - `DlgChatInput` (`0xAC`) bloqueado e `maxLen` (`+0x3D4`) zerado no BR (restaurado para `0x400` em outros servidores).
9. **Logs 100% Limpos (`AIEngine`, `PlayerNpcFactionsDAO`, `SurveyService`, Opcodes `0x014C`/`0x01BF`):**
   - Corrigidos NPE de `PlayerNpcFactionsDAO`, pacotes desconhecidos `0x014C`/`0x01BF` e fallback silencioso de AIs ausentes para `aggressive` em `log.debug`.
