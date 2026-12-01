# ROADMAP.md — Emulador Generator (Lost Academy Group)

| Fase | Nome | Escopo Principal | Status |
|---|---|---|---|
| **FASE 0** | Auditoria e Planejamento | Auditoria do cliente, emulador Java 25, binários via REA, 268 scripts Python, UX do Publicador, assets Browser Port e arquitetura. | **Concluída** |
| **FASE 1** | Fundação | Workspace Rust, `eg-core`, `eg-database` (SQLite WAL), `eg-native` (C11 ABI), `.env`/`.gitignore`, logging sem segredos, gerenciador de tarefas, GUI desktop com identidade visual Lost Academy e perfis configuráveis. | **Concluída** |
| **FASE 2** | Client Analyzer | `ParserRegistry` extensível + parsers nativos Rust para `.pak` (XOR-FF/XOR-32 e plain ZIP), BXML (`0x80`), XML UTF-16LE/duplo BOM/UTF-8, L10N Strings, Quest HTML (`0x81`), `.cab`, `.prt`/`.fxc`, `*-path.dat`, PCAPNG 7777 e PE32/PE32+. | **Concluída** |
| **FASE 3** | Ghidra Engine | Distribuição gerenciada do Ghidra 12.1.4 + JDK portátil em `Produto Compilado/ghidra/`, detecção de packers PE, `ExtractAionMetadata.java` headless, extração de funções/símbolos/xrefs/strings/opcodes e cache retomável por SHA-256. | **Concluída** |
| **FASE 4** | Emulator Analyzer | Análise AST Java 25 (`tree-sitter-java`), Maven `pom.xml`, `AionClientPacketFactory`, `ServerPacketsOpcodes`, `static_data.xml`, handlers (`ai`, `quest`, `instance`), detecção de stubs/TODOs/métodos vazios/imports inválidos. | **Concluída** |
| **FASE 5** | Diff Engine | Comparação semântica em 10 níveis Cliente ↔ Emulador, severidades (`CRITICAL`..`INFORMATIONAL`), evidências técnicas, proteção de customizações intencionais e registro de decisões do operador. | **Concluída** |
| **FASE 6** | Correction Engine | Geração de correções com preview lado-a-lado, análise de efeitos colaterais, modo simulação (dry-run), pipeline transacional de 10 etapas com backup, validação/compilação e rollback. | **Concluída** |
| **FASE 7** | Protocol Engine | Correlação de opcodes/payloads (Ghidra + CSV + PCAPNG + Emulador), validação de fórmulas `Crypt.java` e geração funcional de pacotes Java 25 `CM_*.java` e `SM_*.java` com registro automático e recusa quando sem evidências. | **Concluída** |
| **FASE 8** | Static Data Engine | Mapeamento semântico bidirecional `DATA/` (+ `data/europe/`) ↔ `data/static_data/`, navegação cliente→servidor e regras validadas Classic 5.0 (masks, heading, cooldown, weapon range, walker SHA-1). | **Concluída** |
| **FASE 9** | Emulator Generator | Arquitetura em 3 camadas (Universal Engine + Game Version Profiles + Emulator Architecture Templates), geração completa e modular de projetos Maven Java 25 compiláveis com `EVIDENCE_MANIFEST.json`. | **Concluída** |
| **FASE 10** | AI Engine | Integração Gemini AI opcional (modo offline completo), mascaramento de credenciais, retry/backoff, orçamento de contexto/custo, cache SQLite e validador estrutural AST Java/XML pós-geração. | **Concluída** |
| **FASE 11** | Otimização e Testes | Suíte completa de testes unitários, integração, segurança (path traversal, redação de segredos), concorrência, performance (0% CPU idle) e compilação real Java 25 via Maven. | **Concluída** |
| **FASE 12** | Distribuição | Build release do executável standalone em `Produto Compilado/Emulador Generator - Lost Academy Group.exe`, empacotamento completo de recursos/templates/Ghidra e validação executando isoladamente do código-fonte. | **Concluída** |
