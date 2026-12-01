# CHANGELOG.md — Aion Emulator Generator (Lost Academy Group)

Todas as alterações verificadas do projeto são registradas neste arquivo.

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
