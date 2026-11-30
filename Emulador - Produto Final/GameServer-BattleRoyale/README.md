# Aion Classic 5.0 — GameServer Battle Royale (Produto Final)

> [!IMPORTANT]
> **Aviso de Desenvolvimento Privado:** A partir deste ponto, **todo o desenvolvimento do modo Battle Royale seguirá de forma privada**. Tanto o diretório do produto final (`Emulador - Produto Final/GameServer-BattleRoyale/`) quanto o código-fonte (`Código Fonte - Emulador/game-server-battleroyale/`) foram adicionados ao `.gitignore` do repositório público e removidos do rastreamento ativo no GitHub, mantendo apenas este `README.md` público. Nenhuma nova alteração ou publicação futura deste servidor será enviada ao GitHub (a base arquitetural inicial reestruturada permanece apenas no histórico de commits anteriores).

> **Ambiente Publicado e Validado:** `GameServer-BattleRoyale` (GSID `3`, porta `7779`, memória `-Xms1G -Xmx6G`).  
> **Mapa Ativo Inicial:** **Tiamaranta Mesa (`800040000` / `LDF4b`)**.  
> **Estado Atual:** Infraestrutura reestruturada, higienizada e validada em inicialização real pelo executável `../Aion Classic - EMULADOR.exe` com **0 erros** em todos os serviços. O desenvolvimento contínuo do modo Battle Royale prossegue de forma **privada**.

---

## 1. Objetivo do GameServer Battle Royale

Este diretório contém a versão compilada, enxuta e pronta para execução do **GameServer Battle Royale** do Aion Classic 5.0. Ele foi reestruturado para operar de forma completamente independente dos demais GameServers do emulador, servindo exclusivamente como fundação limpa para o futuro modo **Battle Royale** (conceito estilo Fortnite, utilizando Tiamaranta Mesa como lobby/preparação inicial e partidas controladas futuramente pelo módulo Battle Royale).

---

## 2. Diferenças em Relação ao GameServer Convencional do Aion

- **Modo dedicado:** não executa sistemas de progressão MMO convencionais (quests, instâncias PvE, sieges, crafting, gather, legiões, housing/vilas Oriel-Pernon, lojas de NPCs, teleporters convencionais, world raids, auto-group).
- **Mapa único ativo por padrão:** carrega exclusivamente os mapas definidos em `config/main/world.properties` (`gameserver.world.enabled_maps = tiamaranta_mesa`), em vez dos 151 mapas do mundo completo.
- **Volume drasticamente reduzido:** todos os arquivos físicos (`.geo`, `.png`, `.nav`, `*-path.dat`) e XMLs de spawn dos 150 mapas desativados foram removidos fisicamente do produto final (~887 MB economizados em ativos de mapas; diretório publicado limpo com ~500 arquivos / ~247 MB antes do cache em tempo de execução).
- **Boot rápido e baixo uso de memória:** inicialização a frio completa em **15 segundos** (incluindo merge e validação XSD do `static_data.xml`), consumindo apenas **276 MiB** de heap dentro da alocação configurada de **1 GB mínimo / 6 GB máximo**.
- **Isolamento operacional:** no arquivo `../Config/config.json`, apenas `chat`, `login` e `battleroyale` ficam habilitados; `gameforge` e `remake` permanecem desativados e intocados.

---

## 3. Arquitetura Geral

Ao iniciar `../Aion Classic - EMULADOR.exe`, o orquestrador executa exatamente três serviços em sequência:

1. **ChatServer** (`../ChatServer/`, `-Xms72m -Xmx72m`, portas `10241` e `9021`);
2. **LoginServer** (`../LoginServer/`, `-Xms48m -Xmx48m`, portas `2106` e `9014`);
3. **GameServer-BattleRoyale** (`./`, `-Xms1G -Xmx6G`, GSID `3`, porta de clientes `7779`, Cloud Control API `127.0.0.1:17779`).

Internamente, o `GameServer-BattleRoyale` executa:
- `Config.load()` -> carrega `config/main/world.properties` e demais `.properties`;
- `EnabledMapsManager.init()` -> valida a propriedade `gameserver.world.enabled_maps` contra `data/static_data/world_maps.xml` e checa a integridade física dos arquivos de cada mapa habilitado;
- `DatabaseFactory.init("battleroyale")` -> conecta ao banco `aionclassic_gs3` com fallback automático `database.properties` -> `../Config/config.json`;
- `XmlMerger` + `DataManager` -> filtra XMLs de mapas desativados **antes** da leitura/hash/parse, gera `cache/static_data.xml` e valida o esquema XSD em segundo plano;
- `GeoService`, `NavService`, `PathDatService`, `World` e `SpawnEngine` -> carregam exclusivamente **Tiamaranta Mesa (`800040000`)** e seus **7.885 objetos / 7.876 spawns de NPCs**;
- Conexão e registro automático do **GSID 3** no `LoginServer` e no `ChatServer`.

---

## 4. Estrutura dos Diretórios

```text
GameServer-BattleRoyale/
├── README.md                              # Esta documentação (produto final)
├── cache/                                 # Gerado automaticamente em runtime (static_data.xml, classes compiladas, html.cache)
├── config/
│   ├── logback.xml                        # Configuração de logs do servidor
│   ├── mygs.properties                    # Overrides locais do GameServer (preservado)
│   ├── administration/                    # Níveis de acesso e comandos de GM
│   ├── main/
│   │   ├── world.properties               # Controle centralizado gameserver.world.enabled_maps
│   │   └── ...                            # Configurações operacionais preservadas
│   └── network/                           # network.properties, ipconfig.xml, geo_firewall.properties, database.properties
├── data/
│   ├── geo/
│   │   ├── models.mesh                    # Malhas 3D compartilhadas (obrigatório — nunca remover)
│   │   ├── 800040000.geo                  # Geometria de Tiamaranta Mesa
│   │   └── 800040000.png                  # Mapa de relevo/terreno de Tiamaranta Mesa
│   ├── nav/
│   │   └── 800040000.nav                  # NavMesh Recast/Detour de Tiamaranta Mesa
│   ├── native-path/
│   │   └── 800040000_ldf4b/ldf4b-path.dat # Dados nativos CryEngine de Tiamaranta Mesa
│   ├── handlers/                          # 193 handlers Java dinâmicos preservados
│   └── static_data/
│       ├── world_maps.xml                 # Catálogo completo dos 151 mapas (para validação e ativação futura)
│       ├── spawns/Npcs/                   # Apenas 800040000_Tiamaranta_Mesa.xml e 800040000_Tiamaranta_Mesa_Baus.xml
│       └── ...                            # Dados essenciais preservados (itens, skills, NPCs, combate, etc.)
├── libs/
│   ├── game-server-battleroyale-LostAcademyGroup.jar  # Build oficial deste servidor
│   ├── commons-LostAcademyGroup.jar                   # Biblioteca compartilhada atualizada (fallback DB corrigido)
│   └── ...                                            # Dependências runtime obrigatórias
├── log/                                   # Logs gerados em runtime (server_console.log, server_warnings.log, server_errors.log)
└── sql/                                   # Scripts SQL do banco aionclassic_gs3 (preservado)
```

---

## 5. Sistemas Removidos

Foram removidos permanentemente do código, dos handlers e dos dados estáticos publicados:

- Sistema completo de Housing e Vilas Oriel/Pernon (casas, estúdios, construção, decoração, móveis/objetos, scripts, leilão de casas, aluguel/manutenção, `ButlerAI`/`HouseSignAI`/`HouseGateAI`/`StudioPortalAI`/`FriendPortalAI`, `TownService`, `data/static_data/housing`, `data/static_data/town_spawns`, `config/main/housing.properties`, appender `HOUSE_AUCTION_LOG`);
- Instâncias convencionais (`data/handlers/instance`, `data/handlers/ai/instance`, `instance_cooltimes`, `instance_exits`, `instance_bonusattrs`, `instance_buffs`);
- Quests/missões (`data/handlers/quest`, `data/handlers/ai/quests`, `quest_data`, `quest_script`);
- Auto Group (`auto_group`), Arena/Harmony/Dredgion legados;
- Coleta (`gatherables`);
- Siege, fortalezas, bases, camps, shields (`siege`, `bases`, `shields`, `data/handlers/ai/siege`);
- Legiões e Legion Dominion (`legion`, `legion_dominion`);
- Moro (`moros`), World Raid (`world_raid`);
- Crafting, receitas e Siel Anvil (`recipes`, `SielAnvil`);
- Lojas de NPCs (`goodslists`, `npc_trade_list`) e teleporters convencionais (`teleport_location`, `npc_teleporter`);
- Todos os arquivos físicos e spawns de mapas desativados (`.geo`, `.png`, `.nav`, `*-path.dat`, `spawns/Rifts`, `spawns/Statics`, `spawns/Npcs/Custom`, além dos 35 XMLs de NPCs de outros mapas).

---

## 6. Sistemas Preservados

- Rede Aion Classic 5.0 (`NioServer`, porta `7779`), autenticação via `LoginServer`, integração com `ChatServer`, `GeoIPFilterService`, Cloud Control API (`127.0.0.1:17779`);
- Infraestrutura genérica de instâncias de mapas (`World`, `WorldMap`, `WorldMapInstance`, `WorldMapInstanceFactory`, `InstanceService`, `InstanceEngine`, `GeneralInstanceHandler`) e `TeleportService.teleportTo(...)`;
- Entidades, jogadores, combate, habilidades (`12.532` skills, `37.985` skill learn, `409` motion times), itens (`79.671` templates), NPCs (`39.019` templates), drop rules, efeitos e animações;
- Física e movimentação: `GeoService`/`GeoWorldLoader` (`19.337` meshes e `18.152` entidades carregadas em Tiamaranta Mesa), `NavService` (Recast/Detour sob demanda), `PathDatService` (`ldf4b-path.dat`), `SpawnEngine`, `AIEngine` (`84` handlers), `ChatProcessor` (`107` comandos).

---

## 7. Funcionamento do Carregamento de Mapas

O servidor lê `config/main/world.properties` no início do boot e carrega **somente** os mapas listados em `gameserver.world.enabled_maps`:

- **Validação de existência:** cada entrada precisa existir em `data/static_data/world_maps.xml` (por ID numérico, nome normalizado ou `cName`);
- **Validação de integridade física:** antes de abrir os dados estáticos, o `EnabledMapsManager` confirma a existência de `data/geo/models.mesh`, `data/geo/<id>.geo`, `data/geo/<id>.png`, `data/nav/<id>.nav` e `data/native-path/<id>_*/*.dat`;
- **Pré-filtragem de XMLs:** o `XmlMerger` descarta qualquer XML pertencente a mapa desativado **antes** de abrir ou ler o arquivo e grava a assinatura `__enabled_maps_signature__` em `cache/static_data.xml.properties`;
- **Transparência nos logs:** `EnabledMapsManager` registra claramente quais mapas foram ativados (`1 enabled`) e quantos foram ignorados (`150 disabled/ignored`).

---

## 8. Configuração do `world.properties`

Arquivo: `config/main/world.properties`

```properties
gameserver.world.enabled_maps = tiamaranta_mesa
```

- **Valor inicial obrigatório:** `tiamaranta_mesa` (ID `800040000`, `cName=LDF4b`).
- **Múltiplos mapas:** separe por vírgula (ex.: `tiamaranta_mesa, sanctum` ou `800040000, 110010000`).
- **Alteração sem recompilar:** basta editar o arquivo `.properties`, garantir os arquivos físicos do mapa e reiniciar o servidor.

---

## 9. Como Desativar um Mapa

1. Edite `config/main/world.properties` e remova o identificador do mapa da propriedade `gameserver.world.enabled_maps` (mantenha ao menos 1 mapa ativo).
2. Reinicie o emulador. O `XmlMerger` detectará a nova assinatura de mapas habilitados e reconstruirá automaticamente `cache/static_data.xml` sem o mapa removido.
3. *(Opcional)* Exclua os arquivos físicos do mapa desativado em `data/geo/`, `data/nav/`, `data/native-path/` e `data/static_data/spawns/Npcs/`, preservando **sempre** `data/geo/models.mesh` e todos os arquivos de `800040000`.

---

## 10. Como Ativar um Novo Mapa

1. Consulte `data/static_data/world_maps.xml` para identificar o `<id>`, `name` e `cName` do mapa desejado.
2. Copie manualmente os arquivos físicos obrigatórios (Seção 11) e os XMLs de spawn do mapa (Seção 12).
3. Adicione o identificador do mapa em `config/main/world.properties`:
   ```properties
   gameserver.world.enabled_maps = tiamaranta_mesa, <novo_mapa>
   ```
4. Reinicie o emulador via `../Aion Classic - EMULADOR.exe` e valide nos logs que o novo mapa foi carregado sem erros.

---

## 11. Como Adicionar Manualmente `.geo`, `.nav`, `.dat` e Demais Recursos

Para ativar um mapa `<mapId>` (`cName=<cname>`), adicione os arquivos abaixo neste diretório `GameServer-BattleRoyale/`:

- `data/geo/models.mesh` *(compartilhado — já existe, não substituir/excluir)*
- `data/geo/<mapId>.geo`
- `data/geo/<mapId>.png`
- `data/nav/<mapId>.nav`
- `data/native-path/<mapId>_<cname>/<cname>-path.dat`
- *(Opcional)* `data/static_data/zones/<mapId>.xml`

---

## 12. Como Adicionar os XMLs de Spawn de um Novo Mapa

1. Copie os XMLs de spawn do novo mapa para `data/static_data/spawns/Npcs/` usando o prefixo `<mapId>_` no nome do arquivo (exemplo: `data/static_data/spawns/Npcs/800040000_Tiamaranta_Mesa.xml`).
2. Verifique se o nó `<spawn_map map_id="<mapId>">` corresponde ao ID habilitado em `world.properties`.
3. Ao iniciar o servidor, o `XmlMerger` incluirá automaticamente esse arquivo no cache `cache/static_data.xml`.

---

## 13. Como Validar se os Arquivos de um Mapa Estão Completos

Não é necessário realizar checagem manual complexa: ao iniciar o servidor, o `EnabledMapsManager` valida automaticamente todos os arquivos físicos obrigatórios de cada mapa habilitado. Caso algum arquivo (`.geo`, `.png`, `models.mesh`, `.nav` ou `*-path.dat`) esteja ausente, o servidor **interrompe a inicialização imediatamente** e registra no `log/server_console.log` e `log/server_errors.log` a lista exata de arquivos faltantes.

---

## 14. Como Compilar o GameServer

A compilação ocorre no diretório irmão do código-fonte (`../Código Fonte - Emulador/`), utilizando **JDK 25** e **Maven 3.9+**:

```powershell
# A partir de ../Código Fonte - Emulador/
mvn -f pom.xml -pl commons clean install
mvn -f pom.xml -P battleroyale -pl game-server-battleroyale clean package
```

---

## 15. Como Publicar uma Nova Versão

1. Compile o projeto conforme a Seção 14.
2. Copie `../Código Fonte - Emulador/game-server-battleroyale/target/game-server-battleroyale-LostAcademyGroup.jar` para `./libs/`.
3. Se `commons` foi alterado, atualize também `commons-LostAcademyGroup.jar` em `./libs/`, `../ChatServer/libs/` e `../LoginServer/libs/`.
4. Sincronize eventuais alterações em `config/main/`, `data/handlers/` ou `data/static_data/` **preservando sempre** `config/network/*`, `config/mygs.properties` e `sql/`.
5. Remova o conteúdo de `./cache/` antes de reiniciar para garantir reconstrução limpa e validação XSD completa.
6. Nunca armazene arquivos `.bak` ou pastas de backup dentro de `GameServer-BattleRoyale/`.

---

## 16. Como Inicializar o Servidor

Execute o lançador principal na pasta raiz do produto final:

```text
../Aion Classic - EMULADOR.exe
```

A configuração em `../Config/config.json` já define:
- `servers.battleroyale.enabled = true` (`-Xms1G`, `-Xmx6G`, GSID `3`, porta `7779`);
- `servers.chat.enabled = true` (porta `10241`);
- `servers.login.enabled = true` (porta `2106`);
- `servers.gameforge.enabled = false` e `servers.remake.enabled = false`.

---

## 17. Como Acompanhar os Logs

- **Launcher:** `../logs/YYYY-MM-DD.log` — deve encerrar com `[OK] BattleRoyale (GSID 3) 100% operacional na porta 7779!` e `Todos os servidores habilitados inicializados com sucesso!`.
- **Console Battle Royale:** `./log/server_console.log` — confirme:
  - `Enabled map(s): 800040000 - Tiamaranta Mesa (cName=LDF4b)`
  - `World: 1 world maps created.`
  - `Max. memory allowed: 6.144 MiB` / `Allocated memory: 1.024 MiB`
  - `Listening on all addresses on port 7779 for Aion game clients`
  - `Game server started in ... seconds.`
  - `Connected to login server` e `Connected to chat server`
- **Erros e Avisos:** `./log/server_errors.log` (deve estar vazio: `0 bytes`) e `./log/server_warnings.log` (apenas o `WARN` esperado de fallback de banco quando `database.properties` local não estiver ativo).

---

## 18. Como Solucionar Problemas de Inicialização

- **Mapa não encontrado ou arquivos ausentes:** confira a mensagem do `EnabledMapsManager` em `log/server_console.log` e confirme `config/main/world.properties` + presença dos arquivos em `data/geo/`, `data/nav/` e `data/native-path/`.
- **Timeout na porta `7779` no launcher:** verifique `log/server_errors.log` para identificar a causa raiz (ex.: banco inacessível ou arquivo de mapa ausente).
- **Cache XML desatualizado após troca manual de XMLs:** exclua a pasta `./cache/` e reinicie o emulador.
- **Porta ocupada:** garanta que nenhum processo antigo `java.exe` ou `Aion Classic - EMULADOR.exe` permaneça aberto no Gerenciador de Tarefas.

---

## 19. Como Funciona a Conexão com o Banco de Dados

O `DatabaseFactory` (no `commons-LostAcademyGroup.jar`) tenta conectar em duas etapas claras:

1. **Fonte primária (`config/network/database.properties`):** testada primeiro via *probe* leve antes de subir o `HikariPool`.
2. **Fallback automático (`../Config/config.json`, seção `databases.battleroyale`):** caso a fonte primária esteja indisponível, o evento é registrado corretamente como **`WARN`** (sem falsos `ERROR` no `HikariPool`) e a conexão é estabelecida pela fonte de fallback, registrada em **`INFO`**.
3. **Falha definitiva:** se ambas as fontes falharem, o servidor registra **`ERROR`** detalhado e aborta a inicialização.

*(Caso deseje eliminar até mesmo o `WARN` esperado de fallback, basta configurar o host/porta/credenciais ativos do MySQL diretamente em `config/network/database.properties`.)*

---

## 20. Como Adicionar Futuramente os Módulos Battle Royale

Novas funcionalidades Battle Royale devem ser desenvolvidas no código-fonte em `../Código Fonte - Emulador/game-server-battleroyale/src/com/lostacademy/battle-royale/`, compiladas via Maven (Seção 14) e publicadas neste diretório substituindo `./libs/game-server-battleroyale-LostAcademyGroup.jar` (Seção 15). O núcleo preservado já oferece `WorldMapInstanceFactory`, `InstanceService`, `InstanceHandler`, `TeleportService`, `GeoService`, `NavService` e `EnabledMapsManager` prontos para integração.

---

## 21. Finalidade do Namespace `com.lostacademy.battle-royale`

No código-fonte (`../Código Fonte - Emulador/game-server-battleroyale/src/com/lostacademy/battle-royale/`), esse namespace reservado (preservado com `.gitkeep`) isola todas as futuras regras de negócio do modo Battle Royale da engine base do Aion Classic 5.0, mantendo a arquitetura limpa, modular e livre dos sistemas legados removidos.

---

## 22. Funcionalidades Ainda Não Implementadas

Esta publicação representa **exclusivamente** a reestruturação arquitetural e a preparação da infraestrutura com Tiamaranta Mesa. Ainda **não** foram implementados:

- Sistema de partidas Battle Royale e gerenciamento de estado de partida;
- Matchmaking e filas;
- Lobby funcional em Tiamaranta Mesa;
- Safe zones (zonas seguras progressivas) e ondas de gás;
- Sistema de eliminação e rastreamento de sobreviventes;
- Equipes/squads dedicados ao modo Battle Royale;
- Loot dinâmico, recompensas de partida, ranking e estatísticas Battle Royale.
