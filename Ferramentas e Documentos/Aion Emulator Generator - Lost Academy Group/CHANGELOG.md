# CHANGELOG.md — Aion Emulator Generator (Lost Academy Group)

Todas as alterações verificadas do projeto são registradas neste arquivo.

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
