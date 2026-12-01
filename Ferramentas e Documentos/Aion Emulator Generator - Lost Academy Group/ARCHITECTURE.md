# ARCHITECTURE.md — Aion Emulator Generator (Lost Academy Group)

## 1. Visão Arquitetural em 3 Camadas

O **Aion Emulator Generator - Lost Academy Group** separa estritamente a engine universal, as particularidades de versão do jogo e as convenções arquiteturais dos servidores gerados:

```mermaid
flowchart TD
    UI["application (Pure Rust eframe/egui GUI + CLI)"] --> ORCH["engine (Orchestrator + Event Bus + Task Manager)"]
    ORCH --> CP["client-parser (Parser Registry: PAK, BXML, XML, Strings, CAB, FX, PathDat, PCAPNG, PE)"]
    ORCH --> RE["reverse-engineering (Ghidra 12.1.4 Headless + PE Packer Detector + Opcode Scanner)"]
    ORCH --> EA["emulator-analyzer (Java 25 AST via tree-sitter-java + Maven/Handler/StaticData Auditor)"]
    ORCH --> SD["static-data-engine (Semantic Mapper Client DATA <-> Emulator static_data)"]
    ORCH --> PE["protocol-engine (CM/SM Wire Formulas + Evidence Correlator + Packet Generator)"]
    ORCH --> DE["diff-engine (10-Level Multi-Layer Semantic Diff + 3-Way Custom Guard)"]
    ORCH --> CE["correction-engine (Transactional Pipeline: Backup -> Stage -> Validate -> Compile -> Apply -> Rollback)"]
    ORCH --> EG["emulator-generator (3-Layer Java 25 Maven Emulator Generator)"]
    ORCH --> AI["ai-engine (Gemini REST Client + Secret Masker + Context Budget + Validator)"]
    ORCH --> INT["integrations (JDK 25 / Maven Runner + REA CLI Bridge + Isolated External Tools)"]
    CP --> NAT["native (C ABI High-Speed PAK XOR, CRC32 & PE64 Pattern Scanner)"]
    RE --> NAT
    ORCH --> DB["database (SQLite Persistence: Sessions, Hash Cache, Decisions, History, AI Cache)"]
    ORCH --> CORE["core (Domain Models, Profiles, Security/Path Traversal Guard, Errors, Logging)"]
```

## 2. Separação de Responsabilidades por Crate (`Código Fonte/`)

| Crate | Responsabilidade Única |
|---|---|
| `core` (`eg-core`) | Modelos de domínio (`ClientProfile`, `EmulatorProfile`, `GameVersionProfile`, `AnalysisSession`, `ReverseEngineeringSession`, `CompatibilityProfile`), validação segura de caminhos (anti-path-traversal), mascaramento de segredos, sistema de erros (`thiserror`), logging estruturado sem segredos, gerenciador de tarefas canceláveis e barramento de eventos assíncronos. |
| `database` (`eg-database`) | Persistência SQLite (`rusqlite` bundled em modo WAL): perfis salvos, sessões de análise e RE, cache de binários por SHA-256/tamanho/mtime para retomada incremental, decisões do usuário em divergências, histórico de correções/rollbacks e cache seguro de respostas Gemini. |
| `native` (`eg-native`) | Biblioteca C ABI (`eg_native.c` + `eg_native.h`) compilada com MSVC (`cc`) para operações intensivas de baixo nível: decifração XOR-32 de payloads Aion `.pak` com tabela de 1056 bytes, CRC-32 IEEE/FX e scanner binário RIP-relative x86-64 de strings `S_*`/`C_*`. Exposta por wrapper Rust seguro e testado. |
| `client-parser` (`eg-client-parser`) | Engine independente da GUI com `ParserRegistry` extensível. Implementa leitores nativos para Aion `.pak` (ofuscado XOR-FF + XOR-32 e plain ZIP), BXML (`0x80`, texto-antes-de-atributos, UTF-16LE), XML texto (UTF-16LE com BOM simples/duplo e UTF-8), tabelas de strings L10N, Quest HTML (`0x81`), `.cab` (`bncl`), `.prt`/`.fxc`, `*-path.dat`, PCAPNG (porta 7777) e cabeçalhos PE32/PE32+. |
| `reverse-engineering` (`eg-reverse-engineering`) | Gerenciamento autônomo do Ghidra dentro de `Produto Compilado/ghidra/`, validação de instalação/versão/JDK, detecção automática de binários empacotados/protegidos, geração e execução do script Java `ExtractAionMetadata.java` via `analyzeHeadless.bat`, extração de funções/símbolos/xrefs/strings/estruturas/opcodes e cache persistente retomável por SHA-256. |
| `emulator-analyzer` (`eg-emulator-analyzer`) | Análise sintática e semântica de projetos Java 25 usando `tree-sitter` + `tree-sitter-java`: pacotes, classes, interfaces, records, métodos, imports, anotações (`@AIName`, `@InstanceID`), `AionClientPacketFactory`, `ServerPacketsOpcodes`, `static_data.xml`, `pom.xml`, detecção de stubs/métodos vazios/TODOs/handlers não registrados/imports quebrados. |
| `static-data-engine` (`eg-static-data-engine`) | Mapeamento semântico bidirecional entre `DATA/` (+ precedência `data/europe/`) do cliente e `data/static_data/` do emulador (itens, NPCs, skills, quests, spawns, títulos, receitas, listas de comércio e sistemas Classic 5.0), navegação cliente ↔ servidor e geração de entradas XML ausentes. |
| `protocol-engine` (`eg-protocol-engine`) | Correlação de evidências de protocolo (Ghidra, CSVs oficiais, PCAPNG, `Crypt.java`, `AionClientPacketFactory`, `ServerPacketsOpcodes`), validação de fórmulas wire ↔ lógico, geração completa e funcional de classes Java `CM_*.java` e `SM_*.java` com leitura/escrita tipada, validações, registro e rastreabilidade de evidências (sinalizando lacunas em vez de inventar). |
| `diff-engine` (`eg-diff-engine`) | Comparação semântica em 10 níveis (Diretório, Arquivo, Estrutura, Campo, Identificador, Opcode, Classe, Método, Dependência, Comportamento), classificação por severidade (`CRITICAL`, `HIGH`, `MEDIUM`, `LOW`, `INFORMATIONAL`), grau de confiança, evidências técnicas, proteção contra falsos positivos em customizações intencionais e registro de decisões do operador. |
| `correction-engine` (`eg-correction-engine`) | Geração de patches propostos com preview visual linha-a-linha (`similar`), análise de imports/métodos/efeitos colaterais, modo de simulação (dry-run), pipeline transacional em 10 passos com backup automático, escrita atômica, validação de compilação (`javac`/`mvn`) e rollback completo. |
| `emulator-generator` (`eg-emulator-generator`) | Gerador modular em 3 camadas (Engine Universal + Game Version Profiles + Emulator Architecture Templates). Gera projetos Maven Java 25 compiláveis (`pom.xml` pai + `commons`, `game-server`, `login-server`, `chat-server`, rede, protocolos CM/SM, NPC, Quest, Instance, AI, Combat, Player, World, DB, Config, Events, StaticData, testes JUnit e scripts de build) com marcação explícita de fatos comprovados vs inferências. |
| `ai-engine` (`eg-ai-engine`) | Cliente REST Gemini independente, 100% opcional (modo offline completo). Lê credenciais apenas de `.env`/ambiente, mascara chaves em toda saída, implementa timeout, retry exponencial com backoff, cancelamento, limite de contexto/custo diário, cache local de respostas e validação estrutural pós-geração. |
| `integrations` (`eg-integrations`) | Adaptadores isolados para subprocessos externos: descoberta automática de JDK 25 + execução Maven/`javac`, integração CLI REA (quando disponível) e executor sand-boxed com contrato JSON para utilitários externos. |
| `engine` (`eg-engine`) | Fachada de orquestração que coordena sessões, perfis, pool de trabalho controlado (`tokio` + `rayon` com limite configurável), cancelamento cooperativo e emissão de eventos de progresso em tempo real sem polling. |
| `application` (`eg-app`) | Aplicação desktop nativa Rust (`eframe`/`egui` com `ControlFlow::Wait` → 0% CPU em idle), identidade visual Lost Academy (`logo.png`, `favicon.ico`), todas as 15 áreas funcionais, Diff Viewer lado a lado, Modal de Aprovação Explícita e modo CLI integrado (`--cli`). |
| `tests` (`eg-integration-tests`) | Suíte de testes de integração, segurança (path traversal, vazamento de segredos), concorrência, rollback transacional, geração e compilação real com `mvn compile` / `javac` Java 25. |

## 3. Separação Código-Fonte vs Produto Compilado

- **`Código Fonte/`**: Contém exclusivamente o workspace Rust, código C ABI, templates fonte e testes.
- **`Produto Compilado/`**: Distribuição autônoma contendo `Aion Emulator Generator - Lost Academy Group.exe`, `resources/`, `templates/`, `ghidra/`, `libraries/`, `config/` e `runtime/` (gerado em tempo de execução). O executável resolve todos os recursos relativamente ao próprio diretório do binário (`std::env::current_exe()`), operando independentemente do repositório de desenvolvimento.

## 4. Modelo de Concorrência e Performance (0% CPU Idle)

- Interface gráfica estritamente orientada a eventos: `eframe` suspende a thread de UI no loop de mensagens Win32 quando ociosa; nenhum `request_repaint_after` em idle.
- Operações pesadas rodam em runtime `tokio` / pool `rayon` limitado por `EG_MAX_WORKER_THREADS` (padrão: `min(num_cpus / 2, 8).max(2)`), enviando `TaskEvent` via canal assíncrono (`crossbeam-channel`) e chamando `egui::Context::request_repaint()` somente quando há mudança real de estado.
- Retomada e cache incremental baseados em SHA-256 + tamanho + mtime no SQLite evitam reprocessamento redundante.

## 5. Evolução v3 — Proteção Read-Only, Auditoria de 30 Domínios, RE Persistente & Runtime Independente

- **Proteção Estrutural (`eg_core::security`)**: `PROTECTED_REFERENCE_ROOTS` bloqueia de forma absoluta qualquer escrita, exclusão, renomeação ou symlink dentro de `Emulador - Produto Final` e `Código Fonte - Emulador`. Toda geração e correção é restrita a `Produto Compilado/runtime/generated/`.
- **Auditoria Granular & Grafo de Dependências (`eg-static-data-engine`)**: 30 domínios categorizados (`DomainCategory`) com suporte a overrides regionais (`*_europe.xml`), diffs multi-atributo (`PropertyDiff`), validação XSD real via JDK 25 `SchemaFactory`, reconstrução individual de Quests e Instances verificada via `javac` JDK 25, e `DependencyGraph` centralizado com análise de impacto BFS.
- **Engenharia Reversa Persistente (`eg-reverse-engineering`)**: `rtti_indexer.rs` + `evidence_index.rs` extraem 25.248 classes MSVC C++ RTTI/VTable de `ScriptDLL64.dll` (4.553 Quest IDs e 71 prefixos de Instance) e integram descompilação Ghidra 12.1.4 em DLLs desempacotadas, persistindo tudo em SQLite (`re_dll_inventory`, `re_evidence_index`). `Game.dll` e `CrySystem.dll` empacotadas são delimitadas honestamente sem tentativa de contorno de DRM ou fabricação de evidências.
- **Runtime Independente & Validação Real de Boot (`eg-emulator-generator`)**: `runtime_builder.rs` compila `commons` + `game-server-gameforge` com Maven JDK 25, isola `Config/GeoIP` (sem symlinks), gera `INICIAR EMULADOR.bat` (com detecção estrita de JDK 25) e `generation_manifest.json`; `boot_validator.rs` executa o GameServer gerado com `cache/` e `log/` limpos e exige estritamente `0 ERROR` e `0 WARN` sem supressão de logs.
