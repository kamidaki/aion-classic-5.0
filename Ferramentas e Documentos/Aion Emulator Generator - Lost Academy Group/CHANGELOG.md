# CHANGELOG.md — Aion Emulator Generator (Lost Academy Group)

Todas as alterações verificadas do projeto são registradas neste arquivo.

## [2.0.0] — Reengenharia Completa: UI Nano Banana, Pipeline Progressivo Automático, Zero Falsos Positivos, Ghidra v2, Terreno Z-Height, Agente Gemini Autônomo & Gerador Classic 5.0

### Interface Gráfica & Experiência Acessível (Nano Banana Reference)
- **Identidade Visual Reformulada**: Paleta obsidian/slate + ciano luminoso (`#0A101D`, `#0D1424`, `#11192B`, `#1F2D46`, `#22D3EE`, `#10B981`, `#F43F5E`, `#F59E0B`) ancorada à referência visual `Documentos-Ferramentas-Utilidades/Referencias/ui_reference_nano_banana.jpg`.
- **Modo Acessível vs Técnico**: Alternador segmentado `[ Modo Acessível | Técnico ]` na barra superior alternando títulos, explicações e recomendações em linguagem clara para não-programadores ou detalhamento completo técnico + fluxo de pacote.
- **Central de DIFF Unificada**: Layout 2 colunas (`Diagnósticos Prioritários` + `DIFF Granular & Correção Segura`) com badges de certeza epistêmica (`CONFIRMADO`, `PROVÁVEL`, `INCONCLUSIVO • SEM EVIDÊNCIA`, `CUSTOM / LEGADO`), checkboxes individuais por bloco/linha/método, dry-run, fila atômica multi-arquivo, rollback SHA-256 e gaveta expansível de fluxo `C <-> CM <-> Service <-> SM`.
- **Captura Determinística de Screenshots (`--capture-screenshots`)**: Suporte nativo para validar todas as 13 telas reais da interface desktop em PNG (1440×900).

### Pipeline Progressivo Automático & Cache SHA-256
- **8 Etapas Sequenciais com Checkpoints SQLite WAL**: Execução automática ao iniciar (`Identificação do Cliente` → `PAKs/BXML` → `AST Java 25` → `Binários & Ghidra` → `Fluxo de Pacotes` → `Static Data & Z-Height` → `Agente Gemini AI` → `Consolidação de DIFFs`), barra horizontal fixa de 6 pílulas com ícones vetoriais, progresso real (sem porcentagens fictícias), pausar/retomar/cancelar e reexecução parcial.
- **Reuso por Fingerprint Composto**: Reexecução em cache concluída em <300ms (etapa do Cliente de 16.7s para 15ms; Static Data + Z-Height de 17.1s para 1ms).

### Precisão Diagnóstica (Eliminação de Falsos Positivos)
- **Dispatcher Ativo Real**: Detecção automática via `AionConnection.java` -> `AionPacketHandlerFactory.java` (opcodes wire por estado + wraparound 16-bit + constantes multi-declarador) em vez do legado inativo `AionClientPacketFactory.java`.
- **Java 25 AST Completo**: Suporte a `@interface`, `record`, tipos aninhados, `import static`, construtores flexíveis JEP 513 (`Npc.java`, `FlagKnownList.java`), herança `ServerPacketsOpcodes` + `super(opCode)` e classes `S_*`/`C_*`.
- **Certeza Epistêmica Rigorosa**: Linhas `HIPÓTESE`/0 ocorrências nunca viram erro confirmado; classes ativas renomeadas viram `ReassignedOrRenamed (PROVÁVEL)`. Total de itens confirmados caiu de ~800 falsos positivos (v0.1.1) para 15 divergências confirmadas reais (466 pacotes sincronizados).

### Ghidra Headless v2 & Reconstrução Bidirecional de Fluxos
- **`ExtractAionMetadata.java` v2 (Ghidra 12.1.4)**: Extração real via `DecompInterface` (pseudocódigo C limitado com 10s/fn, máx. 80 funções e teto 90s), grafo de chamadas (`call_edges`), layouts de structs e fluxos nativos, com remoção automática de prefixo Windows `\\?\` e fast-path honesto para binários empacotados (`Game.dll`, `CrySystem.dll`). Validado ao vivo em `bin64\TextEngine.dll`: 240 funções, 1.462 símbolos, 75 call edges, 30 funções C descompiladas e 40 structs com 0 janelas CMD.
- **578 Fluxos Bidirecionais Reconstruídos**: Mapeamento `C_* <-> CM_* -> readImpl/writeImpl -> Services -> SM_* <-> S_*` com validação matemática de payload contra faixas PCAP (ignorando helpers delegados para evitar falsos positivos).

### Terreno Cliente (`land_map.h32`) vs Spawns NPCs & Patching Granular Atômico
- **Comparador Z-Height Real**: Leitura de `Levels/<cName>/*.pak` com precedência de patches CryEngine, layout column-major `y + x * N`, interpolação em 2 triângulos e exclusão de cutouts `0x3F` + `z <= 0`. Validado em 89.534 spots reais através de 29 mapas com terreno ativo (anomalias estritamente marcadas como `PROVÁVEL` devido a cavernas/CGF 3D).
- **Patching Granular & Rollback 2-Phase Multi-Arquivo**: Composição seletiva de hunks/linhas/métodos preservando BOM UTF-8, CRLF/LF e nova linha final; gravação atômica por temp-swap no mesmo diretório com verificação `post_apply_sha256` protegendo edições manuais contra sobrescrita no rollback.

### Agente Autônomo Gemini AI & Gerador Classic 5.0 Base Template
- **Agente Autônomo em Segundo Plano (Stage 7)**: Gatilhos priorizados, reserva pessimista de orçamento diário no SQLite (`BEGIN IMMEDIATE`), fallback automático de modelos Flash em HTTP 404/429/503, scrub de segredos, validação AST Java 25 + blocklist de APIs perigosas e staging isolado em `runtime/ai_staging/`. Validado ao vivo gerando 2 propostas `VALIDATED_READY` prontas no DIFF.
- **Gerador Classic 5.0 Base Template**: Reutilização direta dos módulos reais `commons/`, `login-server/` e `chat-server/` (excluindo `target/`, `.git/`, logs e credenciais) + parent `pom.xml` compatível + `game-server` adaptado sobre `BasePacket`/`BaseServerPacket` reais. Validado com compilação real Maven + JDK 25 (`exit=0`, 295 arquivos `.class` compilados em 9.3s).

## [0.1.1] — Estabilidade da GUI, Execução Invisível em Segundo Plano e Correção Gemini `.env`
- **Zero janelas CMD em primeiro plano (`CREATE_NO_WINDOW`)**: Criado `eg_core::process` com `hidden_command` (`0x08000000`), encerramento recursivo de árvore de processos (`kill_process_tree`) e resolução pura em Rust no `PATH` (`find_in_path`), eliminando completamente chamadas a `where.exe` e janelas CMD piscantes no Maven, Ghidra Headless e ferramentas externas.
- **Interface 100% assíncrona e responsiva (`UiReadCache` + `AsyncFilePicker`)**: Eliminadas todas as chamadas síncronas por frame na thread da GUI (detecção de toolchain, health check do Ghidra, consultas SQLite, leitura de documentação Markdown e diálogos de seleção de pasta/arquivo). Ações de correção, rollback, validação, diff e geração de pacotes agora rodam integralmente em background thread-safe com atualização reativa via `RwLock` + throttle de repaint (~20 Hz).
- **Correção da detecção de `GEMINI_API_KEY` no `.env`**: Substituído parser estrito `dotenvy` por parser tolerante compatível com caminhos Windows não citados contendo espaços e barras invertidas (`EMULATOR_PATH=D:\AION CLASSIC 5.0 - EMULADOR\...`) e UTF-8 BOM, impedindo que a leitura do `.env` fosse interrompida antes da linha `GEMINI_API_KEY`. Adicionados botões **Recarregar .env** e **Testar Conexão Gemini** (assíncronos).

## [0.1.0] — Release Inicial Completa (Fases 0 a 12)

### Fase 0 — Auditoria e Planejamento
- Auditoria estática do cliente `D:\GameForge\aionclassic` (`bin32/`, `bin64/`, `data/`, `L10N/`, `cc.ini`).
- Inspeção de binários nativos via REA MCP (`bin64/Game.dll`, `bin64/Aion.bin`, `bin32/Game.dll`, `bin64/CrySystem.dll`) confirmando proteção PE, seção `"vdzakmlo"`, IAT reduzida, certificado NC Corporation e entropia.
- Auditoria do emulador Java 25 `game-server-gameforge` (2.511 classes core, 1.760 handlers, 669 XMLs `static_data`, 250 `CM_*`, 381 `SM_*`, `Crypt.java`, `AionClientPacketFactory.java`, `ServerPacketsOpcodes.java`).
- Inventário estático completo de 268 scripts Python em `Ferramentas Python`, `parsersXML` e `scratch`.
- Análise de padrões de UX do `Publicador` e incorporação dos assets originais de identidade visual do `AION CLASSIC - BROWSER PORT`.

### Fases 1 a 10 — Engenharia dos 16 Crates Rust + C11 ABI + Java 25
- **`eg-core` & `eg-database`**: Perfis configuráveis (`ClientProfile`, `EmulatorProfile`, `GameVersionProfile`, `CompatibilityProfile`), sessões persistidas, SQLite WAL, segurança anti-path-traversal, redação automática de segredos e gerenciador de tarefas canceláveis.
- **`eg-native`**: Biblioteca C11 ABI compilada com MSVC para XOR-32 de `.pak`, CRC-32 IEEE/Aion-FX e scanner ASCII de prefixos `S_*`/`C_*`.
- **`eg-client-parser`**: `ParserRegistry` extensível + parsers nativos para Aion `.pak` (XOR-FF/XOR-32 e plain ZIP), `BXML (0x80)` com texto-antes-de-atributos, XML UTF-16LE/duplo BOM, L10N Strings, Quest HTML `0x81`, `.cab`, `.prt`/`.fxc`, `*-path.dat`, PCAPNG 7777 e PE32/PE32+.
- **`eg-reverse-engineering`**: Gerenciamento autônomo do Ghidra 12.1.4 + JDK portátil, script `ExtractAionMetadata.java` headless, detecção de empacotamento PE, scanner RIP-relative x86-64 e cache retomável por SHA-256.
- **`eg-emulator-analyzer`**: Parser AST Java 25 real com `tree-sitter-java`, auditoria de Maven, registros CM/SM, `Crypt.java`, `static_data.xml` e detecção de métodos vazios/stubs/TODOs/imports quebrados/handlers sem anotação.
- **`eg-protocol-engine` & `eg-static-data-engine`**: Correlação multi-fonte de opcodes, gerador funcional de pacotes Java 25 `CM_*`/`SM_*` (recusando fabricação sem evidências) e mapeamento semântico bidirecional `DATA/` ↔ `static_data/`.
- **`eg-diff-engine` & `eg-correction-engine`**: Comparação em 10 níveis com proteção de customizações intencionais, preview visual lado-a-lado, modo Dry-Run, pipeline transacional em 10 etapas com backup SHA-256, validação AST/XML e rollback exato.
- **`eg-emulator-generator`**: Gerador em 3 camadas produzindo projetos Maven Java 25 multi-módulo compiláveis com `EVIDENCE_MANIFEST.json`.
- **`eg-ai-engine` & `eg-integrations`**: Cliente Gemini opcional (modo offline completo), retry/backoff, controle de custo/contexto, validador AST pós-geração e executor Maven/JDK 25 automático.
- **`eg-engine` & `eg-app`**: Interface desktop nativa Rust (`eframe`/`egui`, 0% CPU em idle) com todas as 15 áreas funcionais e modo `--cli` completo.

### Fases 11 e 12 — Testes e Distribuição Independente
- Suíte completa de testes unitários e E2E (`eg-integration-tests`), incluindo compilação Maven Java 25 real do emulador gerado e execução de `ProtocolSelfTest`.
- Empacotamento autônomo em `Produto Compilado/Aion Emulator Generator - Lost Academy Group.exe` com Ghidra 12.1.4 gerenciado, JDK portátil, templates e identidade visual Lost Academy.
