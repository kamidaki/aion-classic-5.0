# Aion Classic 5.0 EU — Emulador Java (Java 25 LTS)

Ecossistema multi-servidor **Aion Classic 5.0 EU** do **Lost Academy Group**, construído em **Java 25 (LTS)** com supervisor nativo em **Rust**, conector de cliente **`Version.dll` (C++/MASM x64/x86)**, protocolo alinhado ao binário oficial `Game.dll` e capturas Wireshark Classic 5.0, dados estáticos 5.0 validados por XSD, alta disponibilidade com fallback automático para SQLite, Firewall GeoIP e navegação 3D (`PathDat` + `NavMesh` + `GeoEngine`).

---

> [!CAUTION]
> # DIRETRIZES MANDATÓRIAS E REGRAS INEGOCIÁVEIS DE DESENVOLVIMENTO
> **ESTAS REGRAS SÃO ESTRITAMENTE OBRIGATÓRIAS PARA TODOS OS DESENVOLVEDORES E AGENTES DE IA NESTE PROJETO.**
> **QUALQUER VIOLAÇÃO OU WORKAROUND QUEBRA A ARQUITETURA E NÃO SERÁ TOLERADA.**

### 1. Isolamento Absoluto entre GameServers (Regra Inegociável de Servidores)
* **Validação Prévia Obrigatória:** Antes de qualquer alteração ou leitura relacionada a um GameServer, é OBRIGATÓRIO validar em qual GameServer específico será efetuada a ação (`game-server-gameforge`, `game-server-remake` ou `game-server-battleroyale`). **É inaceitável ler ou alterar todos os GameServers genericamente.**
* **Servidores Totalmente Isolados e Independentes:** Cada GameServer é um servidor totalmente isolado e independente. Eles possuem e possuirão sistemas, regras de negócio e mecânicas diferentes um do outro.
* **Proibição Absoluta de Consulta Cruzada:** NUNCA corrigir um problema de um GameServer consultando outro GameServer, exceto quando isso for estritamente solicitado pelo usuário.
* **Pergunta Obrigatória ao Usuário:** Sempre pergunte ao usuário em qual servidor será feita a alteração caso não tenha sido explicitamente fornecido, **mesmo sob permissão máxima de autonomia e alterações**.
* **Auditoria de Integridade ao Fim de Cada Tarefa:** No encerramento de cada tarefa, confirme formalmente se não alterou ou excluiu arquivos de outros GameServers sem autorização.
* **Arquitetura de Serviços Compartilhados (`chat-server`, `login-server` e `Version.dll`):** Toda e qualquer alteração no `chat-server`, `login-server` e `Version.dll` deve ser arquitetada pensando sempre no funcionamento em conjunto com cada GameServer isoladamente, garantindo que uma alteração não cause o mau funcionamento de outros GameServers. Se uma alteração for afetar outros GameServers, este é o **único momento autorizado** em que se pode alterar os outros GameServers para compatibilizá-los também, **desde que a alteração afete apenas conectividade e comunicação, NUNCA gameplay**.
* **Proibição de Commits Globais de GameServers:** NUNCA subir alterações em todos os GameServers simultaneamente. Cada alteração deve ser isolada, atômica e direcionada ao servidor correto.
* **Regra de Privacidade Git do Battle Royale (`.gitignore` regra 10):** As pastas `Código Fonte - Emulador/game-server-battleroyale/*` e `Emulador - Produto Final/GameServer-BattleRoyale/*` são mantidas privadas fora do Git (exceto seus respectivos `README.md`).

---

### 2. Evidência Concreta com Servidor Oficial, Ghidra e Wireshark
* **Proibição de Pull Requests sem Testes e Imagens:** Não são aceitos Pull Requests sem testes práticos e imagens/capturas comprovando o funcionamento real (seguindo o padrão de documentação de engenharia reversa).
* **Validação Obrigatória no Servidor Oficial Aion Classic Gameforge:** Toda mecânica, pacote, fórmula de dano, cálculo ou comportamento deve ser testado e validado contra o **servidor oficial Gameforge** (em vez de emuladores secundários ou conjecturas).
* **Evidências Concretas Obrigatórias:** É inaceitável qualquer correção ou ajuste sem evidências concretas de que o valor e a lógica estão idênticos ao oficial.
* **Ferramentas Mandatórias de Engenharia Reversa:** É obrigatório utilizar **Ghidra** / **REA** (análise e descompilação de módulos PE32+ de 64 bits em `bin64`) e **Wireshark** (capturas oficiais de pacotes em `Ferramentas e Documentos/Client e Coletas/Wireshark - Oficial Classic 5.0/`) para confirmação de opcodes, estruturas e dados.
* **Pull Requests Pequenos, Mínimos e Atômicos:** Cada Pull Request deve ser pequeno e mínimo, com escopo único. **Não misture diversas alterações em sistemas e mecânicas diferentes num único Pull Request.**

---

### 3. Portabilidade Absoluta e Proibição de Caminhos Hardcoded
* **Este repositório é compartilhado e executado em múltiplos ambientes, computadores, discos e sistemas operacionais.**
* **É TERMINANTEMENTE PROIBIDO fixar letras de unidade de disco (ex.: `<unidade>:\...`) ou caminhos absolutos locais em qualquer arquivo do projeto** (código Java, C++, Rust, scripts Python, arquivos `.bat`, `.ps1`, `.json`, `.xml` ou documentos `.md`).
* Todas as referências devem ser **estritamente relativas** ou dinamicamente resolvidas via raiz do projeto (ex.: `Código Fonte - Emulador`, `Emulador - Produto Final`, `Ferramentas e Documentos`).
* **NUNCA FAZER WORKAROUND (GAMBIARRAS OU ATALHOS TEMPORÁRIOS).**
* O estado atual do projeto em **Java 25 LTS** é definitivo e consolidado. **NUNCA recupere arquivos, dados ou referências a versões legadas obsoletas.**
* Use exclusivamente as capturas de rede de `Ferramentas e Documentos/Client e Coletas/Wireshark - Oficial Classic 5.0/` e dados extraídos em `Ferramentas e Documentos/Client e Coletas/Client 5.0 - Dados Extraidos/`.

---

### 4. A Regra Principal de Arquitetura

O desenvolvimento e a evolução do emulador seguem rigorosamente a cadeia causal de eventos:

$$\mathbf{Captura\ (PCAP)} \longrightarrow \mathbf{Protocolo\ (Wire)} \longrightarrow \mathbf{Evento} \longrightarrow \mathbf{Estado\ (World/Entity)} \longrightarrow \mathbf{Sistema\ (Gameplay\ Service)} \longrightarrow \mathbf{Resposta\ (Broadcast)}$$

> [!IMPORTANT]
> ### Princípios Inegociáveis de Engenharia:
> 1. **Não implementar pacotes isoladamente:** Cada pacote recebido do cliente deve alimentar um evento de domínio, atualizar o estado persistente/em memória e acionar o sistema correspondente, que por sua vez gera as respostas e broadcasts necessários.
> 2. **Evidência Real Baseada em PCAPs e Memória:** Não fazer suposições quando a informação puder ser extraída diretamente das capturas oficiais (`Ferramentas e Documentos/Client e Coletas/Wireshark - Oficial Classic 5.0/`) ou dos dados extraídos do cliente oficial (`Ferramentas e Documentos/Client e Coletas/Client 5.0 - Dados Extraidos/`).
> 3. **Purga Completa do Javolution e Adoção Nativa Java 25:** Toda a stack do emulador utiliza coleções nativas do Java 25 (`java.util`, `java.util.concurrent`), eliminando classes legadas (`javolution.*`).
> 4. **Sincronização Código-Fonte <-> Produto Final:** Sempre que uma alteração for realizada no GameServer específico em `Código Fonte - Emulador`, deve-se compilar, testar e sincronizar o respectivo JAR (`game-server-LostAcademyGroup.jar` no GameForge, `game-server-remake-LostAcademyGroup.jar` no Remake, `game-server-battleroyale-LostAcademyGroup.jar` no BattleRoyale) e os arquivos de `data/` / `sql/` em `Emulador - Produto Final` para aquela instância.

---

### 5. Regra Rígida de Dados XML — NUNCA Fazer Bypass de Código por Dados Faltantes
> [!WARNING]
> **É TERMINANTEMENTE PROIBIDO CRIAR BYPASS NO JAVA PARA SUPRIR FALTA DE DADOS ESTÁTICOS!**
> Quando não houver definição de item, NPC, monstros, magias, skills ou atributos nos XMLs:
> - **NÃO crie fallbacks hardcoded, valores mágicos fictícios ou pontes que ignoram os templates.**
> - **A ÚNICA abordagem correta e obrigatória é CORRIGIR OS XMLs.**
> - Todas as correções de XML devem utilizar os scripts e utilitários reais em:
>   `Ferramentas e Documentos/Programas e Automações/parsersXML/` e `Ferramentas e Documentos/Programas e Automações/Ferramentas Python/aion_bxml.py`
> - A fonte canônica de dados oficiais do cliente 5.0 está em:
>   `Ferramentas e Documentos/Client e Coletas/Client 5.0 - Dados Extraidos/data`
> - Os templates do Java devem permanecer sincronizados na pasta do GameServer específico:
>   `Código Fonte - Emulador/game-server-<instancia>/data/static_data` e `Emulador - Produto Final/GameServer-<Instancia>/data/static_data`

---

### 6. Padrão Obrigatório de Commits
Para manter o histórico do repositório organizado, rastreável e padronizado:
- **Idioma Estritamente em Português:** Mensagens de commit nunca devem ser escritas em inglês.
- **Formato de Uma Linha por Alteração:** Cada modificação relevante deve ser descrita de forma concisa, técnica e objetiva, sem emojis.
- **Escopo Explícito:** Commits de GameServers devem especificar o servidor afetado (ex.: `fix(gameforge): ...`, `feat(remake): ...`, `docs: ...`). NUNCA agrupar alterações de múltiplos GameServers no mesmo commit.

---

## Estrutura Oficial do Repositório

```text
./
├── .github/                                   # Governança, templates e automação GitHub Actions
│   ├── workflows/                             # ci-backend.yml, commitlint.yml, pr-autofix.yml, pr-bot-reviewer.yml, pr-review-checks.yml, release.yml
│   ├── scripts/                               # pr_analyzer.py, pr_autofix.py, pr_bot.js
│   ├── ISSUE_TEMPLATE/                        # bug_report.yml, feature_request.yml, security_vulnerability.yml, config.yml
│   └── CODEOWNERS, dependabot.yml, pull_request_template.md
├── Código Fonte - Emulador/                   # Código-fonte multi-módulo Maven (Java 25 LTS)
│   ├── pom.xml                                # POM pai (default: commons, chat-server, login-server, game-server-gameforge; perfis: -Premake, -Pbattleroyale, -Pall-servers)
│   ├── commons/                               # 99 .java | 4 testes — NIO, Blowfish/RSA, GeoIPFilterService, DatabaseFactory, HA SQLite (com.lostacademy.ha)
│   ├── login-server/                          # 91 .java — Autenticação RSA/Blowfish, HWID telemetry (porta 2107), lista de servidores
│   ├── chat-server/                           # 65 .java — Canais de chat em tempo real multi-GS (cliente 10241, GS 9021)
│   ├── game-server-gameforge/                 # 2.600 .java | 54 testes | 699 XMLs — GameServer 1: GameForge (GSID 1, porta 7777, WS 2130)
│   ├── game-server-remake/                    # 2.600 .java | 53 testes | 699 XMLs — GameServer 2: Remake (GSID 2, porta 7778, WS 2131)
│   └── game-server-battleroyale/              # 2.193 .java | 54 testes | 394 XMLs — GameServer 3: BattleRoyale (GSID 3, porta 7779, WS 2132) [PRIVADO no Git]
├── Emulador - Produto Final/                  # Distribuição pronta para execução
│   ├── Aion Classic - EMULADOR.exe            # Supervisor e inicializador nativo compilado em Rust (painel WebView/HTTP 18080)
│   ├── Config/                                # Configurações centralizadas e runtime embutido
│   │   ├── config-example.json                # Modelo versionado com credenciais genéricas e definição dos 5 serviços
│   │   ├── config.json                        # [LOCAL / GITIGNORED] Credenciais privadas e overrides do supervisor
│   │   ├── GeoIP/                             # Tabelas IPv4/IPv6 do Firewall GeoIP
│   │   ├── java-deployment/                   # Runtime Java 25 LTS embutido para execução determinística
│   │   └── sqlite_ha/                         # [LOCAL / GITIGNORED] Espelhos SQLite HA (auth_security, chat_messaging, gs1_gameforge, gs2_remake, gs3_battleroyale)
│   ├── ChatServer/                            # config/, libs/, log/, sql/ (aion_cs.sql)
│   ├── LoginServer/                           # config/, libs/, log/, sql/ (aion_ls.sql)
│   ├── GameServer-GameForge/                  # config/, data/, libs/, log/, sql/ (aion_gs.sql + 13 scripts de migração/rollback)
│   ├── GameServer-Remake/                     # config/, data/, libs/, log/, sql/ (aion_gs.sql + 13 scripts de migração/rollback)
│   └── GameServer-BattleRoyale/               # config/, data/, libs/, log/, sql/ [PRIVADO no Git exceto README.md]
└── Ferramentas e Documentos/                  # Hub de engenharia reversa, geradores, plugins, patches e relatórios
    ├── Aion Emulator Generator - Lost Academy Group/  # Plataforma desktop/CLI em Rust v3.1.0 (16 crates) para auditoria 30 domínios, RTTI/Ghidra e geração isolada
    ├── Auditorias e Relatórios/               # Relatórios consolidados, matrizes CSV e resumos JSON das auditorias Classic 5.0 e EGM
    ├── Banner/                                # logo-512x512.png
    ├── Blender - Plugins/                     # Add-ons Python nativos (Blender 4.0-5.2+): importador-mapas-lostacademy e importador-modelos3d-lostacademy (+ .zip)
    ├── Client e Coletas/                      # [LOCAL / GITIGNORED] Client 5.0 - Dados Extraidos/, Tradução - Português Brasil/, Wireshark - Oficial Classic 5.0/, Wireshark - Emulador/, Outros/
    ├── Códigos bin64/                         # Módulos nativos C++/MASM reconstruídos via Ghidra/REA
    │   ├── README.md                          # Regras mandatórias de paridade binária da pasta bin64
    │   ├── Código Fonte - Version.dll/        # Conector oficial Client-Emulador (AionVersionDll.sln/.vcxproj + suíte tests/)
    │   ├── Código Fonte - Game.dll (INCOMPLETO - 3%)/  # [INCOMPLETO — NUNCA USAR NO CLIENTE ATÉ PARIDADE 100% COM 31,8 MB]
    │   └── Código Fonte - Cry*.dll/ (10 DLLs) # Cry3DEngine, CryAnimation, CryEntitySystem, CryFont, CryInput, CryMovie, CryPhysics, CryScriptSystem, CrySoundSystem, Crysystem [SÓ USAR SE 100% IDÊNTICAS]
    ├── Documentação/                          # guia_daeva_pass_e_aion_look_static_data.md
    ├── Geo and Nav Builder - Official Client/ # Gerador nativo Java 25 + Recast4j + oxipng para .geo/.mesh/.png e .nav (sem Blender)
    ├── Opcodes Oficiais - Classic 5.0/        # Referências históricas CSV/MD de opcodes (o código Java + Game.dll são a fonte autoritativa)
    ├── Patch final - Client 5.0/              # bin32/, bin64/ (version.dll compilada) e README.md
    └── Programas e Automações/                # Ferramentas de suporte e automação
        ├── Código Fonte - Executável Rust do Emulador/  # Workspace Rust do supervisor (Cargo.toml, src/*.rs, Build.bat)
        ├── Ferramentas Python/                # 73 itens (aion_bxml.py, aion_pak.py, aion_unpak.py, aion_pcap.py, pathdat/, etc.)
        ├── parsersXML/                        # 223 scripts/utilitários de auditoria, sincronização e geração de static_data
        └── scratch/                           # Scripts auxiliares de análise
```

---

## Compilação Maven (Java 25 LTS)

O agregador `Código Fonte - Emulador/pom.xml` fixa `<maven.compiler.release>25</maven.compiler.release>`:
- **Build padrão (`commons`, `chat-server`, `login-server`, `game-server-gameforge`):**
  `mvn test package` dentro de `Código Fonte - Emulador/`
- **Build isolado de um GameServer específico** (recomendado pela Regra 1):
  - GameForge: `cd "Código Fonte - Emulador/game-server-gameforge" && mvn test package`
  - Remake: `cd "Código Fonte - Emulador/game-server-remake" && mvn test package` (ou perfil `-Premake` na raiz)
  - BattleRoyale: `cd "Código Fonte - Emulador/game-server-battleroyale" && mvn test package "-Dtest=!NpcAttackReplayTest"` (ou perfil `-Pbattleroyale` na raiz)
- **Artefatos gerados por GameServer:** `target/game-server-LostAcademyGroup.jar` (GameForge), `target/game-server-remake-LostAcademyGroup.jar` (Remake) e `target/game-server-battleroyale-LostAcademyGroup.jar` (BattleRoyale), que devem ser copiados para `Emulador - Produto Final/GameServer-<Instancia>/libs/` com conferência de SHA-256.

---

## Arquitetura Multi-GameServer e Mapeamento de Portas

O ecossistema executa até **5 processos Java** orquestrados pelo Supervisor Rust (`Aion Classic - EMULADOR.exe`):

| Porta TCP | Serviço / Origem | Protocolo | Finalidade |
| :---: | :--- | :---: | :--- |
| **2106** | LoginServer (Cliente) | Aion TCP (Blowfish/RSA) | Autenticação de conta, handshake GameGuard e listagem/seleção de GameServers. |
| **2107** | LoginServer (HWID) | TCP interno (`hwid_collector.h`) | Telemetria de fingerprint de hardware enviada pela `Version.dll` (`loginserver.security.hwid.port`). |
| **9014** | LoginServer (GS -> LS) | TCP interno | Canal de controle e validação de sessões entre os GameServers e o LoginServer. |
| **10241** | ChatServer (Cliente) | Aion TCP | Canais de chat em tempo real (região, comércio, LFG, classe) para todos os GameServers. |
| **9021** | ChatServer (GS -> CS) | TCP interno | Canal de autenticação de tokens de chat e moderação (gag/logout) entre GameServers e ChatServer. |
| **7777** | GameServer-GameForge (`GSID 1`) | Aion TCP (Rolling XOR) | Mundo principal oficial Classic 5.0 (`enabled: true` por padrão em `config-example.json`). |
| **7778** | GameServer-Remake (`GSID 2`) | Aion TCP (Rolling XOR) | Servidor Remake balanceado (`enabled: false` por padrão em `config-example.json`). |
| **7779** | GameServer-BattleRoyale (`GSID 3`) | Aion TCP (Rolling XOR) | Servidor Battle Royale competitivo em Tiamaranta Mesa (`enabled: false` por padrão). |
| **2130** | Telemetria WebSocket — GameForge | WS (`LostSocket`) | `gameserver.telemetry.websocket.port` em `GameServer-GameForge/config/main/custom.properties` (`enable = false` por padrão; opcional para integrações externas). |
| **2131** | Telemetria WebSocket — Remake | WS (`LostSocket`) | `gameserver.telemetry.websocket.port` em `GameServer-Remake/config/main/custom.properties` (`enable = false` por padrão). |
| **2132** | Telemetria WebSocket — BattleRoyale | WS (`LostSocket`) | `gameserver.telemetry.websocket.port` em `GameServer-BattleRoyale/config/main/custom.properties` (`enable = true`; obrigatório para HUD/SafeZone/Radar/Mapa `M` via `Version.dll` `battleroyale_hud.h`). |
| **17777 / 17779** | LocalWebServer / Cloud Control API (GF / BR) | HTTP REST (`127.0.0.1`) | Painel `/`, `/shop`, `/today`, `/api/status` e controle seguro de reinício por GameServer (`basePort + 10000`; não utiliza WebSocket). |
| **18080** | Supervisor Rust (`Aion Classic - EMULADOR.exe`) | HTTP / WebView2 (`127.0.0.1`) | Painel administrativo local e controle de processos (`gui.http_port`; HTTP REST puro, sem WebSocket). |
| **3306** | MySQL / MariaDB | SQL TCP | Banco relacional primário (com fallback automático para SQLite HA local). |

### Ordem Estrita de Inicialização (Supervisor Rust)
`ChatServer (10241/9021)` -> `LoginServer (2106/2107/9014)` -> `GameServer-GameForge (7777)` (e opcionalmente `Remake (7778)` e `BattleRoyale (7779)` quando habilitados).

---

## Banco de Dados, Migrações e Alta Disponibilidade (MySQL + SQLite HA)

O emulador opera com **5 schemas MySQL/MariaDB isolados** e **5 espelhos locais SQLite HA** (`Emulador - Produto Final/Config/sqlite_ha/`):

| Serviço | Schema MySQL | Espelho SQLite HA | Script Base (`Emulador - Produto Final/.../sql/`) | Tabelas Base (MySQL) / HA (SQLite) |
| :--- | :--- | :--- | :--- | :---: |
| **LoginServer** | `aionclassic_ls` | `auth_security.db` | `LoginServer/sql/aion_ls.sql` | **8** MySQL / **13** SQLite (`schema_ls.sql`) |
| **ChatServer** | `aionclassic_cs` | `chat_messaging.db` | `ChatServer/sql/aion_cs.sql` | **1** MySQL / **5** SQLite (`schema_cs.sql`) |
| **GameForge (`GSID 1`)** | `aionclassic_gs` | `gs1_gameforge.db` | `GameServer-GameForge/sql/aion_gs.sql` | **68** MySQL / **80** SQLite (`schema_gs.sql`) |
| **Remake (`GSID 2`)** | `aionclassic_gs2` | `gs2_remake.db` | `GameServer-Remake/sql/aion_gs.sql` | **68** MySQL / **80** SQLite (`schema_gs.sql`) |
| **BattleRoyale (`GSID 3`)** | `aionclassic_gs3` | `gs3_battleroyale.db` | `GameServer-BattleRoyale/sql/aion_gs.sql` | **68** MySQL / **80** SQLite (`schema_gs.sql`) |

### Detalhamento Real dos Schemas
1. **LoginServer (`aion_ls.sql` — 8 tabelas):** `account_data`, `account_login_history`, `account_time`, `banned_hdd`, `banned_ip`, `banned_mac`, `gameservers`, `player_transfers`. (SQLite `commons/resources/sqlite/schema_ls.sql` acrescenta `account_creation_log`, `local_outbox`, `reconcile_conflicts`, `schema_meta`, `sync_checkpoint`.)
2. **ChatServer (`aion_cs.sql` — 1 tabela):** `chatlog`. (SQLite `schema_cs.sql` acrescenta as 4 tabelas de controle HA.)
3. **GameServers (`aion_gs.sql` — 68 tabelas base):**
   - **Núcleo:** `players`, `player_appearance`, `player_life_stats`, `inventory`, `item_stones`, `player_skills`, `player_quests`, `player_titles`, `player_recipes`, `player_settings`, `player_macrosses`, `player_motions`, `player_emotions`, `player_effects`, `player_cooldowns`, `item_cooldowns`, `craft_cooldowns`, `portal_cooldowns`, `player_bind_point`, `player_pets`, `player_punishments`, `player_passkey`, `player_equipment_setting`, `player_npc_factions`, `friends`, `blocks`, `mail`, `broker`, `abyss_rank`, `siege_locations`, `legions`, `legion_members`, `legion_emblems`, `legion_announcement_list`, `legion_history`, `legion_applicant`, `legion_craft`, `legion_donation`, `legion_growth`, `legion_mission`, `player_legion_donation`, `announcements`, `bookmark`, `commands_access`, `custom_instance`, `custom_instance_records`, `event`, `guides`, `old_names`, `server_variables`, `surveys`.
   - **Sistemas Classic 5.0 no schema base:** `account_blackcloud_goods`, `account_quna`, `global_trade_listings`, `legion_buff_trees`, `player_battle_pass`, `player_battle_pass_quest`, `player_battle_pass_reward`, `player_combat_power`, `player_combat_talent_rewards`, `player_legion_buffs`, `player_login_event`, `player_moros`, `player_siel_anvil`, `player_storybook_finished`, `player_storybook_items`, `player_wardrobe`, `ranking_comments`.
   - **Scripts de migração em `GameServer-*/sql/`:** `update_2026-09-14_player_life_stats_sp_ep.sql` (colunas SP/EP em `player_life_stats`), `update_2026-09-17_siel_anvil.sql`, `update_2026-09-19_combat_talent_rewards.sql`, `update_2026-09-21_blackcloud_goods.sql`, `update_2026-09-21_global_trade.sql`, `update_2026-09-21_quna.sql`, `update_2026-09-21_wardrobe.sql`, `update_2026-09-27_classic_titles.sql` (+ `rollback_2026-09-27_classic_titles.sql`), `update_2026-09-30_face_expression.sql`, `update_2026-10-01_custom_systems.sql`, `update_2026-12-03_main_menu_systems.sql` (consolida as 8 tabelas dos sistemas do Main Menu 5.0) e `update_static_data_daevapass_shop.sql` (remove tabelas aposentadas `daeva_pass_*` e `aionlook_shop*`, preservando progresso individual dos jogadores).
   - **Espelho SQLite HA (`commons/resources/sqlite/schema_gs.sql` — 80 tabelas / 118 statements):** consolida as `68` tabelas base + `8` tabelas de sistemas custom (`appearance_cooldown`, `br_appearance_cooldown`, `player_alter_stats`, `player_appearance_cooldown`, `player_hairstyle`, `player_hits`, `player_participation_points`, `player_secure_area_log`) + `4` tabelas de controle HA (`local_outbox`, `reconcile_conflicts`, `schema_meta`, `sync_checkpoint`).
4. **Fallback e Reconciliação Automática (`DatabaseFactory` + `com.lostacademy.ha` + Rust `db_manager.rs`):**
   - Prioridade: `config/network/database.properties` -> fallback automático para `Emulador - Produto Final/Config/config.json` -> se o MySQL estiver indisponível, fallback transparente para SQLite HA com tradução de dialeto, journal ACID (`local_outbox`) e reconciliação idempotente ao retorno do MySQL.

---

## Arquitetura de Módulos Nativos do Cliente (C/C++ — `Códigos bin64`)

### 1. Reconstrução CryEngine & `Game.dll` via Ghidra 12.1.4 e REA
- **Regra Estrita para as 10 DLLs CryEngine (`Cry3DEngine`, `CryAnimation`, `CryEntitySystem`, `CryFont`, `CryInput`, `CryMovie`, `CryPhysics`, `CryScriptSystem`, `CrySoundSystem`, `Crysystem`):** NUNCA substituir uma DLL CryEngine no cliente operacional enquanto não houver garantia de paridade binária/funcional 100% idêntica ao original.
- **Regra Inviolável para `Código Fonte - Game.dll (INCOMPLETO - 3%)`:** Está apenas em ~3% de reconstrução em relação ao binário oficial de ~31,8 MB (`SHA-256: 26dc343465c976c0c0cb81e5fe274811f5cb1ba090fcf7e44f3c7768defbe8e2`). **NUNCA colocar no cliente operacional.**

### 2. `Version.dll` (`Ferramentas e Documentos/Códigos bin64/Código Fonte - Version.dll/`)
Proxy DLL de sistema (`AionVersionDll.sln` / `AionVersionDll.vcxproj`, compilável via `build.bat`, distribuída em `Ferramentas e Documentos/Patch final - Client 5.0/bin64/`). É o **único hub homologado** para conexão e customizações do cliente oficial:
- **Núcleo de Rede & Estabilidade:** `ip_fix.cpp` (No-IP / redirecionamento WinSock), `multiserver_fix.h` (roteamento multi-GameServer preservando IPs de `SM_SERVER_LIST`), `hwid_collector.h` (telemetria HWID na porta `2107`), `shader_fix.cpp`, `stack_fix_x64.cpp` + `asmfix64.asm` (estabilidade x64/VEH Windows 11), `exports.cpp`/`version.cpp`.
- **Correções Classic 5.0:** `charge_fix.h`, `globaltrade_fix.h`, `hair_color_fix.h`, `harp_fix.h`, `inventory_fix.h`, `quna_fix.h`, `siel_hammer_fix.h`.
- **Módulo Battle Royale & Sync (`battle-royale/`):** `br_module.h`, `hud/aion_today_fix.h`, `hud/battleroyale_hud.h`, `hud/br_black_smoke_tex.h` (extração nativa de `deva_fountainwave01a.dds` de `deva_Textures.pak`), `hud/br_ui_cleanup.h` (reflow HUD + restauração de `default_exchange`/`default_highcraft` fora do BR), `restrictions/br_packet_suppress.h`, `restrictions/br_restrictions_fix.h` (`BrApplyChatInputLock` respeitando `isStaff`), `shop/aionlook_shop_fix.h`, `sync/br_template_sync.h`, `sync/daevapass_sync.h` (sincronização multi-chunk `SM_DAEVAPASS_SYNC` + ocultação recursiva de widgets Premium no Daeva Pass).
- **Testes C++ em `tests/`:** `globaltrade_fix_checks.cpp`, `multiserver_fix_checks.cpp`, `quna_fix_checks.cpp`, `siel_hammer_fix_checks.cpp`.

---

## Subsistema de Navegação, Geodata e Pathfinding

O emulador combina três camadas coordenadas diretamente em `NpcMoveController.java`, configuradas em `config/main/geodata.properties` (`GeoDataConfig.java`) e `NativePathConfig.java`:

1. **Camada Primária — Grade Oficial CryEngine (`PathDatService` em `com.lostacademy.nativepath`):**
   - Consome diretamente os arquivos `*-path.dat` extraídos do cliente oficial em `data/native-path/` (`118` mapas catalogados sob demanda com cache LRU e resolução de 0,5 m).
   - Usada primariamente em perseguição e retorno ao spawn quando `gameserver.geodata.pathdat.enable = true` e o mapa possui grade (`usaGrade`).
   - Parâmetros reais em `geodata.properties` (`GeoDataConfig`):
     - `gameserver.geodata.pathdat.enable = true`
     - `gameserver.geodata.pathdat.dir = data/native-path/`
     - `gameserver.geodata.pathdat.follow_floor = true`
     - `gameserver.geodata.pathdat.max_nodes = 100000`
     - `gameserver.geodata.pathdat.max_path_length = 100`
     - `gameserver.geodata.pathdat.allow_drop = false`
   - Parâmetros de cache em `NativePathConfig`: `gameserver.nativepath.enable = true`, `dir = data/native-path/`, `inactive_timeout_ms = 180000`, `cleanup_interval_ms = 60000`, `max_search_nodes = 3000`, `debug = false`.
2. **Camada de Fallback — NavMesh Recast4j (`NavService` / `NavData` em `com.lostacademy.nav`):**
   - Malhas trianguladas `.nav` geradas sem Blender pelo `Ferramentas e Documentos/Geo and Nav Builder - Official Client/` (`data/nav/`, cache LRU de 15 mapas + cache negativo `missingNavMaps`).
   - Atende mapas sem `*-path.dat`, cálculo de superfície `getNavSurfaceZ`, movimentos forçados (`gameserver.geodata.forced_move.nav_fallback = true`, Fear/Dash/Pull/Stumble) e fallback quando `pathdat.enable = false`.
3. **Camada de Geometria e Colisão (`GeoService` em `com.aionemu.gameserver.world.geo` + `geoEngine/`):**
   - Arquivos `.geo`, `models.mesh` e heightmaps `.png` (`gameserver.geodata.enable`, `cansee.enable`, `fear.enable`, `npc.move`, `materials.enable`, `shields.enable`) para linha de visão (`canSee`), altura Z, portas dinâmicas e escudos.

---

## Firewall GeoIP (`commons`)

Implementado em `com.aionemu.commons.network.GeoIPFilterService` (`GeoFirewallConfig`):
- Bloqueia conexões TCP fora dos países permitidos ainda no handshake NIO antes da criptografia.
- Carrega tabelas IPv4/IPv6 de `Emulador - Produto Final/Config/GeoIP/`.
- Propriedades (`geo_firewall.properties`): `geo.firewall.enable`, `geo.firewall.allowed_countries`, `geo.firewall.manual_whitelist_ips`.

---

## Arquitetura de Rede, Criptografia e Opcodes Reais (Classic 5.0)

### 1. Criptografia Real por Servidor
- **LoginServer (`CryptEngine.java`):** Cifra **Blowfish** com chave inicial estática + troca de chave de sessão + criptografia **RSA** para credenciais no `CM_LOGIN` + verificação de checksum 32-bit.
- **GameServers (`Crypt.java` e `EncryptionKeyPair.java`):** **NÃO usam Blowfish.** Utilizam **cifra de fluxo Rolling XOR** com chave estática de 64 bytes (`staticKey`) + chaves dinâmicas de 8 bytes (`clientPacketKey` / `serverPacketKey`) inicializadas a partir do seed aleatório enviado em claro no `SM_KEY` (`(key ^ 0xCD92E451) + 0x3FF2CC87`).
  - **Enquadramento:** `[u16 length (inclusive)][corpo cifrado]`
  - **Cabeçalho decifrado (5 bytes):** `[u16 wireOp][1 byte staticCode][u16 ~wireOp]`
  - **Código estático:** Cliente -> Servidor `staticClientPacketCode = 0x6F`; Servidor -> Cliente `staticServerPacketCode = 0x65`.
- **Fórmulas Exatas de Ofuscação de Opcodes no GameServer (`Game.dll` Classic 5.0):**
  - **Client -> Server (C -> S, fórmula exata do `Game.dll 0x1801D32C0`):**
    $$\text{wireOp} = (((( \text{nativeOp} + \text{0xC4} ) \oplus \text{0xE5}) + \text{0x0C}) \oplus \text{0xDF}) \bmod \text{0x10000}$$
    *(Implementada com bijeção exata em `Crypt.encodeClientPacketOpcode` e `Crypt.decodeClientPacketOpcode` e utilizada por `AionPacketHandler` para logging; o despacho continua ocorrendo pelo `wireOp` exato registrado em `AionPacketHandlerFactory`.)*
  - **Server -> Client (S -> C, exata em `Crypt.encodeOpcodec` e `Game.dll`, serializada em 16 bits no `writeH`):**
    $$\text{wireOp} = (\text{op} + \text{0xC4}) \oplus \text{0xD4}$$

---

### 2. Opcodes Verificados: LoginServer (`login-server`)

| Direção | Opcode | Classe | Descrição |
| :---: | :---: | :--- | :--- |
| C -> S | `0x00` / `0x0B` | `CM_LOGIN` | Envio de credenciais criptografadas via RSA |
| C -> S | `0x02` | `CM_PLAY` | Seleção do GameServer e pedido de chave de entrada |
| C -> S | `0x05` | `CM_SERVER_LIST` | Requisição da lista de GameServers |
| C -> S | `0x07` | `CM_AUTH_GG` | Handshake GameGuard |
| C -> S | `0x08` | `CM_UPDATE_SESSION` | Sincronização de sessão |
| S -> C | `0x00` | `SM_INIT` | Handshake inicial (Session ID + chave RSA + chave Blowfish) |
| S -> C | `0x01` | `SM_LOGIN_FAIL` | Falha de autenticação |
| S -> C | `0x02` | `SM_ACCOUNT_BANNED` | Conta banida |
| S -> C | `0x03` | `SM_LOGIN_OK` | Login aprovado (`loginOk1`, `loginOk2`) |
| S -> C | `0x04` | `SM_SERVER_LIST` | Lista de GameServers (ID, IP, porta, população, status) |
| S -> C | `0x06` | `SM_PLAY_FAIL` | Falha ao entrar no GameServer |
| S -> C | `0x07` | `SM_PLAY_OK` | Autorização de entrada no GameServer (`playOk1`, `playOk2`) |
| S -> C | `0x08` | `SM_ACCOUNT_KICK` | Expulsão de sessão duplicada |
| S -> C | `0x09` | `SM_ACCOUNT_BANNED_2` | Notificação estendida de banimento |
| S -> C | `0x0B` | `SM_AUTH_GG` | Confirmação GameGuard |
| S -> C | `0x0C` | `SM_UPDATE_SESSION` | Confirmação de sessão |

*(Canal interno GS <-> LS na porta `9014`: opcodes `0..13` em `GsPacketHandlerFactory`.)*

---

### 3. Opcodes Verificados: ChatServer (`chat-server`)

| Direção | Opcode | Classe | Descrição |
| :---: | :---: | :--- | :--- |
| C -> S | `0x30` | `CM_CHAT_INI` | Inicialização de conexão TCP de chat |
| C -> S | `0x05` | `CM_PLAYER_AUTH` | Autenticação do jogador com token do GameServer |
| C -> S | `0x0B` | `CM_CHANNEL_CREATE` | Criação de canal |
| C -> S | `0x0D` | `CM_CHANNEL_JOIN` | Ingresso em canal |
| C -> S | `0x10` | `CM_CHANNEL_REQUEST` | Solicitação de canal aberto |
| C -> S | `0x12` | `CM_CHANNEL_LEAVE` | Saída de canal |
| C -> S | `0x18` | `CM_CHANNEL_MESSAGE` | Envio de mensagem em canal |
| C -> S | `0x2C` | `CM_PLAYER_INFO` | Atualização de dados de jogo do usuário |
| C -> S | `0xFF` | `CM_PING` | Keepalive de chat |
| S -> C | `0x31` | `SM_CHAT_INI` | Resposta de inicialização do chat |
| S -> C | `0x02` | `SM_PLAYER_AUTH_RESPONSE` | Resultado da autenticação de chat |
| S -> C | `0x11` | `SM_CHANNEL_RESPONSE` | Confirmação de canal |
| S -> C | `0x1A` | `SM_CHANNEL_MESSAGE` | Broadcast de mensagem em canal |

*(Canal interno GS <-> CS na porta `9021`: `0x00 CM_CS_AUTH`, `0x01 CM_PLAYER_AUTH`, `0x02 CM_PLAYER_LOGOUT`, `0x03 CM_PLAYER_GAG`.)*

---

### 4. Opcodes Principais Verificados: GameServer (`game-server-gameforge` & `game-server-remake`)

Totais reais auditados: **271 opcodes CM únicos** (`242` classes, `0` colisões de estado) e **359 SMs** em `ServerPacketsOpcodes` (incluindo extensões `Version.dll` `0x01E2`/`0x01E3`/`0x01E5`).

#### Principais `CM_*` (Client -> Server, por `wireOp` registrado em `AionPacketHandlerFactory`)

| WireOp | Classe | Estado(s) | Função |
| :---: | :--- | :---: | :--- |
| `0x00F2` | `CM_VERSION_CHECK` | `CONNECTED` | Validação de versão Classic 5.0 |
| `0x00E0` | `CM_TIME_CHECK` | `CONNECTED`, `AUTHED`, `IN_GAME` | Sincronização de relógio (`C_SYNC_TIME`) |
| `0x0182` | `CM_L2AUTH_LOGIN_CHECK` | `CONNECTED` | Autenticação de sessão vinda do LoginServer (`0x0117` alias) |
| `0x01AC` | `CM_MAC_ADDRESS` | `CONNECTED`, `AUTHED` | Informações de máquina / MAC |
| `0x0114` | `CM_CHARACTER_LIST` | `AUTHED` | Lista de personagens da conta |
| `0x0115` | `CM_CREATE_CHARACTER` | `AUTHED` | Criação de personagem |
| `0x011A` | `CM_DELETE_CHARACTER` | `AUTHED` | Exclusão de personagem |
| `0x011B` | `CM_RESTORE_CHARACTER` | `AUTHED` | Restauração de personagem |
| `0x00E5` | `CM_CHARACTER_EDIT` | `AUTHED` | Edição de aparência / gênero (`0x00ED` legado) |
| `0x0143` | `CM_CHECK_NICKNAME` | `AUTHED` | Verificação de disponibilidade de nome |
| `0x01A0` | `CM_CHARACTER_PASSKEY` | `AUTHED` | Senha secundária |
| `0x00EA` | `CM_ENTER_WORLD` | `AUTHED` | Entrada no mundo com personagem |
| `0x00EB` | `CM_LEVEL_READY` | `AUTHED`, `IN_GAME` | Conclusão do carregamento do mapa |
| `0x00FE` | `CM_PING` | `AUTHED`, `IN_GAME` | Keepalive `C_ALIVE` (a cada 180s -> `SM_PONG`) |
| `0x00F1` | `CM_QUIT` | `AUTHED`, `IN_GAME` | Saída do servidor (`C_ASK_QUIT`) |
| `0x0099` | `CM_CHAT_MESSAGE_PUBLIC` | `IN_GAME` | Chat público (`C_SAY`) |
| `0x00CE` | `CM_CHAT_MESSAGE_WHISPER` | `IN_GAME` | Sussurro privado |
| `0x00C2` | `CM_MOVE` | `IN_GAME` | Movimentação 3D (`C_MOVE_NEW`) |
| `0x00C3` | `CM_MOVE_IN_AIR` | `IN_GAME` | Voo / Windstream |
| `0x0161` | `CM_SPIN` | `IN_GAME` | Rotação de heading no lugar (`C_SPIN`) |
| `0x00D2` | `CM_ATTACK` | `IN_GAME` | Ataque básico |
| `0x00D3` | `CM_CASTSPELL` | `IN_GAME` | Conjuração de habilidade (`C_USE_SKILL`) |
| `0x00C6` | `CM_TURN_OFF_MAINTAIN_SKILL` | `IN_GAME` | Cancelamento de skill mantida por índice |
| `0x0160` | `CM_REJECT_REVIVE` | `IN_GAME` | Recusa de ressurreição por outro jogador |
| `0x00CD` | `CM_TARGET_SELECT` | `IN_GAME` | Seleção de alvo |
| `0x00F6` | `CM_SHOW_DIALOG` | `IN_GAME` | Interação com NPC / objeto (`C_USE_OBJECT`) |
| `0x00F4` | `CM_DIALOG_SELECT` | `IN_GAME` | Seleção de opção em diálogo HTML |
| `0x00C1` | `CM_BUY_ITEM` | `IN_GAME` | Compra / venda em mercador NPC |
| `0x011F` | `CM_CRAFT` | `IN_GAME` | Crafting / Morph Classic 5.0 (`C_COMBINE`) |
| `0x0135` | `CM_PRIVATE_STORE` | `IN_GAME` | Loja pessoal (preço 4 bytes) |
| `0x02DE` | `CM_LEGION_WH_KINAH` | `IN_GAME` | Depósito / saque de Kinah no Armazém de Legion |
| `0x019C` | `CM_LEGION_BUY_BUFF` | `IN_GAME` | Compra de buffs da Legion Buff Tree 5.0 (`2.200` Mint Coins por árvore) |
| `0x019D` | `CM_LEGION_ACTIVE_TREE` | `IN_GAME` | Ativação de árvore da Legion Buff Tree (`1` Legion Essence) |
| `0x019F` | `CM_LEGION_OPEN_BUFF` | `IN_GAME` | Abertura/encantamento de nó da Legion Buff Tree (16B: `tree/step/choice/enchant`) |
| `0x0181` | `CM_RANKING_SUBSCRIBE` | `AUTHED`, `IN_GAME` | Inscrição no Combat Power Ranking |
| `0x01B6` | `CM_RANKING_INFO` | `IN_GAME` | Consulta de ranking (abas `1000..1003`) |
| `0x022D` | `CM_REQ_LOGIN_EVENT_REWARD` | `IN_GAME` | Resgate diário do Login Reward Event (`nat 0x013F`, `Game.dll 0x1802B03A0 -> 0x1801D32C0`; `0x0232` inarow, `0x0233` replenish) |
| `0x03DD` | `CM_CHANGE_SKILL_SKIN` | `IN_GAME` | Troca de Skill Skin 5.0 |

#### Principais `SM_*` (Server -> Client, por `op` pré-ofuscação em `ServerPacketsOpcodes`)

| Opcode (`op`) | Classe | Nome `Game.dll` / Função |
| :---: | :--- | :--- |
| `0x000E` (`14`) | `SM_NPC_INFO` | `S_PUT_NPC` — Spawn de NPC |
| `0x000F` (`15`) | `SM_PLAYER_SPAWN` | `S_WORLD` — Transição/entrada de mundo |
| `0x0018` (`24`) | `SM_MESSAGE` | `S_MESSAGE` — Mensagem de chat/sistema |
| `0x0019` (`25`) | `SM_SYSTEM_MESSAGE` | `S_MESSAGE_CODE` — Mensagem por ID de string |
| `0x0020` (`32`) | `SM_PLAYER_INFO` | `S_PUT_USER` — Spawn de jogador |
| `0x0021` (`33`) | `SM_CASTSPELL` | `S_USE_SKILL` — Início de conjuração |
| `0x002B` (`43`) | `SM_CASTSPELL_RESULT` | `S_SKILL_SUCCEDED` — Resultado da habilidade |
| `0x002F` (`47`) | `SM_ADD_MAINTAIN_SKILL` | `S_ADD_MAINTAIN_SKILL` — Registra skill mantida (2B) |
| `0x0030` (`48`) | `SM_DELETE_MAINTAIN_SKILL` | `S_DELETE_MAINTAIN_SKILL` — Remove skill mantida (3B) |
| `0x0036` (`54`) | `SM_ATTACK` | `S_ATTACK` — Animação e resultado de ataque |
| `0x0037` (`55`) | `SM_MOVE` | `S_MOVE_NEW` — Movimento de entidade |
| `0x003C` (`60`) | `SM_DIALOG_WINDOW` | `S_NPC_HTML_MESSAGE` — Diálogo HTML de NPC |
| `0x0047` (`71`) | `SM_KEY` | `S_KEY` — Seed criptográfico inicial (em claro) |
| `0x005F` (`95`) | `SM_SPECIAL_CURRENCY_SLOTS` | `S_SPECIAL_CURRENCY_SLOTS` — Moedas especiais 5.0 |
| `0x008D` (`141`) | `SM_PONG` | `S_ALIVE` — Resposta de keepalive |
| `0x00C6` (`198`) | `SM_L2AUTH_LOGIN_CHECK` | `S_L2AUTH_LOGIN_CHECK` — Resposta de auth no GS |
| `0x00C7` (`199`) | `SM_CHARACTER_LIST` | `S_CHARACTER_LIST` — Lista de personagens |
| `0x0110` (`272`) | `S_PROGRESS_ACHIEVEMENT` | `S_PROGRESS_ACHIEVEMENT` — Progresso de conquistas/missões |
| `0x0117` (`279`) | `S_BATTLEPASS_LIST` | `S_BATTLEPASS_LIST` — Estado da temporada do Daeva Pass |
| `0x0118` (`280`) | `S_BATTLEPASS_UPDATED` | `S_BATTLEPASS_UPDATED` — Atualização de nível/EXP do Daeva Pass |
| `0x0130` (`304`) | `SM_RANK_LIST` | `S_RANK_LIST` — Lista paginada do Combat Power Ranking |
| `0x0131` (`305`) | `SM_RANK_INFO` | `S_RANK_INFO` — Posição do jogador no Ranking |
| `0x0133` (`307`) | `SM_ENTER_WORLD_CHECK` | `S_ENTER_WORLD_CHECK` — Confirmação de entrada no mundo |
| `0x019F` (`415`) | `S_DAEVA_PASS_DATA` | `S_COMBAT_POWER_BUFF_LIST` — Lista de buffs de Combat Power (nome legado de classe `S_DAEVA_PASS_DATA`) |
| `0x01AA` (`426`) | `SM_LOGIN_EVENT_INFO` | `S_LOGIN_EVENT_INFO` (`Game.dll 0x1808D0240`) — Eventos ativos de Login Reward Event (`3 + 34*n` bytes) |
| `0x01AC` (`428`) | `SM_MAP_ZONE_BOUNDS` | `S_COMBAT_POWER_TOP_USER_LIST` (`Game.dll 0x1808D5FE0`) — Lista de Top Users (nome legado de classe `SM_MAP_ZONE_BOUNDS` / comentário `[S_MAP_ZONE_BOUNDS]` em `ServerPacketsOpcodes`) |
| `0x01BD` (`445`) | `SM_HUNT_OBJECTIVE_PROGRESS` | `S_HUNT_OBJECTIVE_PROGRESS` — Progresso de objetivo (27B exatos) |
| `0x01E5` (`485`) | `SM_DAEVAPASS_SYNC` | Extensão `Version.dll` (wire `0x027D`) — Sync bilíngue do Daeva Pass |

---

## Sistemas Consolidados Classic 5.0

1. **Alta Disponibilidade de Banco (`com.lostacademy.ha`):** Fallback automático MySQL <-> SQLite por domínio (`auth_security`, `chat_messaging`, `gs1_gameforge`, `gs2_remake`, `gs3_battleroyale`) com outbox ACID e reconciliação automática.
2. **Membership Unificado (Sem VIP/Premium):** `Account.DEFAULT_MEMBERSHIP = 5` em todos os servidores; remoção completa de camadas legadas VIP/Premium.
3. **Daeva Pass (12 Temporadas) & Aion Look Shop 100% em `static_data`:** Fonte única de verdade em `data/static_data/battle_pass/` (`battle_pass.xsd`, `policy.xml`, `actions.xml`, `temporada_01..12/{season,missions,rewards}.xml`) e `data/static_data/aion_look_shop/` (`1.640` itens, rotação 12h em `America/Sao_Paulo`, bloqueio automático de 3 meses em `CosmeticExclusivityIndex`). Daeva Pass estritamente `STANDARD` desde o nível 1 (ocultação recursiva de controles Premium na `Version.dll` `daevapass_sync.h`) e perfil exclusivo no Battle Royale (zero PvE/craft/gather/mercador, 9 setores de Tiamaranta Mesa, 60 skins únicas, asas somente no nível 40, suporte a revive de grupo em `BR_WIN_NO_TRUE_DEATH`). Ver `Ferramentas e Documentos/Documentação/guia_daeva_pass_e_aion_look_static_data.md`.
4. **Cooldowns Independentes de Edição de Personagem:** `Modify Appearance` e `Change Gender` com cooldowns separados de 5 horas (`last_appearance_ms` e `last_gender_ms`) validados em `CM_CHARACTER_EDIT`.
5. **Interface, Localização BRA e Classe Bard:** Ajustes via XMLs oficiais de PAK e `Version.dll` (reflow HUD, aviso `WHITE_CENTER` de Quna, ocultação/ajuste de barras no BR).
6. **Battle Royale (`game-server-battleroyale`):** Safe Zone e rota integradas aos mapas reais (`M`/`N`/Radar), gás 3D volumétrico usando a textura oficial `deva_fountainwave01a.dds` extraída em memória (`br_black_smoke_tex.h`), ônibus aéreo (`npc_id = 700639`), chat bloqueado para jogadores comuns e liberado exclusivamente para `isStaff = true`.
7. **Auditoria Completa Classic 5.0 (GameForge & Remake):** Paridade 100% de NPCs (`40.723`), lojas (`1.015`), diálogos, `3.312` rotas de patrulha, `6.124` missões, `94` cooltimes, `103` handlers `@InstanceID`, `151/151` mapas em `WorldMapType`, recalibração `.geo` de `4.448` rotas `WALK_TEMPLATE`, saneamento de diálogos `Load Fail` e correção wire de Grupo/Aliança/Liga. Ver `Ferramentas e Documentos/Auditorias e Relatórios/relatorio_auditoria_completa_classic_50.md`.
8. **Auditoria Completa de Protocolo CM / SM + Hardening de Segurança EGM:** Cobertura de 100% dos CMs ativos nomeados de gameplay EU 5.0 em GameForge e Remake (e subset compartilhado ativo no BR), incluindo hardening de segurança contra exploits em `LegionBuffService`, `CraftService`, `CM_LEGION_UPLOAD_EMBLEM`/`LegionService`, `CM_LEGION_WH_KINAH`, `RankingService`, `CM_CAPTCHA`, `CM_PRIVATE_STORE`, `CM_LEGION_CLEAN_LOBBY` e correções de ciclo de vida (`PlayerEffectController`, `PlayerReviveService`, `CM_REJECT_REVIVE`, `SkillSkinService`, `BlackCloudMailService`, `LegionApplicantService`). Ver `Ferramentas e Documentos/Auditorias e Relatórios/AUDITORIA_PACOTES_CM_SM_CLASSIC_5_0.md` e `Ferramentas e Documentos/Auditorias e Relatórios/AUDITORIA_EGM_CONSOLIDADA_CLASSIC_5_0.md`.
9. **Auditoria Completa de Todas as Classes e Magias Classic 5.0 (`15` Classes, `12.532` Skills, `153` Skill Boosters, `500` Motion Times):** Auditoria ponta a ponta (XML + Java + fórmulas + efeitos + chains + animações) comparando todas as 15 classes jogáveis (incluindo classes exclusivas Classic 5.0: Executioner, Brawler, Luminess, Soul Reaper e Bard) contra o cliente oficial e `Game.dll` (`REA ev_e62f8d763fdb70cdf1711e3f91454ec8f7d8ac5b0272d19e37ed8e0c6ec5cea9`), com implementação de `skill_boosters.xml/.xsd` (`SkillBoosterData`), sincronização integral de `skill_templates.xml`, `motion_times.xml` e `skill_tree.xml`, propagação nos 3 servidores (`GameForge`, `Remake` e `BattleRoyale`) e 15 inventários individuais em `Ferramentas e Documentos/Auditorias e Relatórios/Auditoria_Skills_Classic_5_0/`. Ver `Ferramentas e Documentos/Auditorias e Relatórios/RELATORIO_FINAL_AUDITORIA_SKILLS_CLASSIC_5_0.md`.
10. **Auditoria Completa das 17 Funções do Main Menu Classic 5.0 + Validação de Boot Ao Vivo (Zero-ERROR / Zero-WARN):** Auditoria ponta a ponta das 17 funções do Main Menu (`Rank/Competition`, `Reassign`, `Moreth`, `Book of Legends`, `Instance Queue Info`, `Siel's Anvil`, `Manastone/Godstone Removal`, `Altar of Transcendence`, `Abyss Ranking`, `Ranking`, `Combat Talent`, `Legion`, `Find Legion`, `Alliance`, `League`, `Macro`, `Login Reward Event`) com 4 novos/atualizados catálogos canônicos validados em XSD (`ranking_badges.xml` 53 badges, `legion_buffs.xml` 3×20×5, `legion_donation.xml` 6 marcos, `login_events.xml` 71 eventos), correção de opcodes/wires verificados em `Game.dll` (`C 0x022D` Login Event, `S 0x01AA` 34B/entrada, `C 0x019F` 16B Legion Buff, `S 0x00F5` League 40B loot / `+0x47 leagueId`, `S 0x014C`/`0x014E` Storybook, `S 0x008C` 22B Instance Info, `S 0x013A` ordem `BadgeEntry`), persistência dual MySQL (`68` tabelas) + SQLite HA (`80` tabelas / `118` statements), correção da colisão `@XmlType` no `JAXBContext` global do `StaticData` (`LegionDonationData$Reward` vs `SielHammerTable$Reward`) detectada em boot ao vivo, suíte `MainMenuClassic50AuditTest` nos 2 servidores principais e validação ao vivo de `ChatServer -> LoginServer -> GameServer-GameForge` com **0 `ERROR` e 0 `WARN`**. Ver `Ferramentas e Documentos/Auditorias e Relatórios/RELATORIO_FINAL_AUDITORIA_MAIN_MENU_CLASSIC_5_0.md` e os 17 inventários individuais em `Ferramentas e Documentos/Auditorias e Relatórios/Auditoria_MainMenu_Classic_5_0/`.
11. **Auditoria Sistêmica Classic 5.0 — GameForge, Remake & Subsistemas Aplicáveis do BattleRoyale (10 Sistemas + Protocolo Binário `Game.dll` + EGM):** Correção sistêmica de `SM_TRADE_IN_LIST` (remoção de `writeD(100)` 4.5 que causava crash no Scobi `207019` e todos os NPCs `TRADE_IN`) e validação de ObjectIds negativos (`0x80000000+`, correção `SM_PET` / `CM_QUESTIONNAIRE` / `Info`); limpeza de `21` blocos de spawns de raça oposta/reaproveitados em `9` mapas e alinhamento de `48` templates em `npc_templates.xml`; eliminação do desync de cooldown/AutoCast (`SM_SUMMON_PANEL_REMOVE` + `SM_SKILL_COOLDOWN` com arredondamento ceil, namespace isolado `PRIVATE_COOLDOWN_ID_OFFSET = 1_000_000` corrigindo `63` colisões, re-sync auto-curativo em `Player.isSkillDisabled` e correção da skill `50052`); aplicação de níveis mínimos oficiais em `39` rotas de `portal_template2.xml`, `4` hotspots de Teva (`Lv 65`) e `126` rotas de `npc_teleporter.xml` com bypass GM consistente (`AdminConfig.INSTANCE_ENTER_ALL`); correção dos `2` itens sem nome na loja Internet Cafe Trade (`5234`/`5235`) e distribuição de `Extra Coin` (`186000153`, GF/Remake) e `Stigma Shards` (`141000001` x20, GF/Remake/BattleRoyale) nas `12` temporadas do Daeva Pass; ativação completa do Rift `803571` (`IDED_Entrance_01_AI` -> Arena of Fate `330040000`, duração `180s`); correção completa das campanhas `10153`/`20153` (destino Jucleas `1397, 1687, 573.123`, entrega idempotente de Stigma inicial + Shards para todas as classes e abertura automática de `DialogPage.STIGMA`); correção de `CM_REQ_LOGIN_EVENT_REWARD` (`0x022D`) e bijeção exata `Crypt.decodeClientPacketOpcode`; correção de `selfcount` em `26` skills (`4283 Bloodsword Slash I` = 3) e equipamentos de polimorfismo (`202692..202717`) com resolução thread-safe em `NpcEquippedGear`, `WeaponCondition` e `LeftHandCondition`; propagação seletiva de todos os subsistemas existentes ao `game-server-battleroyale` (excluindo missões/tutorial, `TRADE_IN`/`goodslists`, `npc_teleporter`, `LoginEvent` e Arena of Fate ausentes no BR) com endurecimento EGM de persistência de recompensas do Daeva Pass no Lobby (`BattlePassService`, `InventoryDAO`, `BrLoadoutSnapshotManager`, `Creature.skillCoolDowns`). Ver `Ferramentas e Documentos/Auditorias e Relatórios/AUDITORIA_SISTEMICA_CLASSIC_5_0_GF_REMAKE.md`.
12. **Auditoria Geral, Correção de Bugs e Validação Ao Vivo Classic 5.0 (GameForge, ChatServer, Version.dll & BattleRoyale — 2026-12-11):** Validação universal server-side de requisitos de equipamentos sem bypass administrativo (`Equipment.java`, `ItemGroup.java`, `WeaponDualEffect.java`, `StigmaService.java`, `ArmsfusionService.java`, `PlayerEnterWorldService.java` e correção de `155` `item_group` inválidos em `item_templates.xml`); auditoria completa da engine do Daeva Pass com trigger `INSTANCE_ENTER` (`action_id=405`, missão `201` da Temporada 12 sem progressão fantasma por `ONLINE_TIME`), persistência de janelas `SLIDING_WINDOW` em `quest.meta`, contabilização exclusiva de PvP em `PvpService.java` (removida de `PlayerController.java`), correção binária dos pacotes `S_PROGRESS_ACHIEVEMENT` (`34B/entrada`, corrigindo truncamento de 1 byte a cada 60s) e `S_REWARD_ACHIEVEMENT_EVENT_RESULT` (`15B`), hooks `ScheduledMissionAction::GetTitle/GetDesc/GetIndicatorDesc` e isolamento da telemetria BR/GPU readback na `Version.dll` (`daevapass_sync.h`, `shader_fix.cpp`, `battleroyale_hud.h`, `br_module.h`, `charge_fix.h`, `br_template_sync.h`, `version.cpp`); auditoria de WebSockets (portas `2130` vs `2132`, processos isolados sem redundância); correção dos portais Sanctum/Kaisinel -> Inggison (`10156 step 8`, estátua `804457`) e Pandaemonium/Marchutan -> Gelkmaros (`20156 step 6`, estátua `804458`); reconstrução de `625` missões secundárias Classic 5.0 em todas as categorias visuais (`QUEST`, `IMPORTANT`, `SIGNIFICANT`, `SEEN_MARKER`, `GROUP`, `NON_COUNT`, `EVENT`), suporte a reporte remoto e fallback de diálogos legados (`QuestEngine.java`, `DialogService.java`, `AbstractQuestHandler.java`, `ReportTo.java`, `MonsterHunt.java`, `ItemCollecting.java`, `global_types.xsd`, `quest_data.xml`, `QuestTemplate.java`); higienização dos logs do `ChatServer` (`ChatClientPool`, reclassificação para `DEBUG` e confirmação da legitimidade de `AION.KOR` em `Game.dll @ 0xE42708`); sincronização das `.properties` do Battle Royale (`world.properties`, `battleroyale.properties`) e validação opcional de `.png` em `EnabledMapsManager.java` (mantendo `.geo`, `.nav`, `.dat` obrigatórios; `210080000` Lacrima sem `.png` e `800040000` Tiamaranta Mesa com `.png` carregados ao vivo sem erros). Ver `Ferramentas e Documentos/Auditorias e Relatórios/auditoria_geral_classic_5.0_2026-12-11.md`.

---

## Procedimento de Push para Repositórios com Delta Grande (Resolução HTTP 408)

Se o `git push` padrão sofrer erro `HTTP 408 Request Timeout` ao reempacotar grandes deltas:
1. Liste os objetos pendentes: `git rev-list --objects HEAD ^origin/main`
2. Empacote apenas o delta com `git pack-objects --stdout`.
3. Envie o pacote ao endpoint `/git-receive-pack` usando credenciais do Git Credential Manager (`git credential fill`) e atualize `refs/remotes/origin/main` com `git update-ref`.
