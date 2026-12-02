# Aion Emulator Generator — Lost Academy Group (v3.1.0)

Plataforma universal desktop e CLI em **Rust** (com camada nativa **C11 ABI**, indexação **MSVC RTTI/VTable + Ghidra 12.1.4 Headless v3**, **Auditoria Granular de 30 Domínios + Auditoria Profunda Classic 5.0 (`audit-deep` / `compare-clients`) + Grafo de Dependências**, **Reconstrução de Quests & Instances verificada via JDK 25 `javac`**, **Agente Autônomo Gemini AI** e **Construtor de Runtime Independente com Validação Real de Boot `0 ERROR / 0 WARN`**).

## Principais Recursos (v3.1.0)

- **Proteção Absoluta de Pastas Originais**: Bloqueio estrutural impedindo qualquer escrita, exclusão ou movimentação em `Emulador - Produto Final` e `Código Fonte - Emulador`. Todas as reconstruções e artefatos gravam exclusivamente em `Produto Compilado/runtime/generated/`.
- **Auditoria Granular por Domínio (30 Domínios) + Diff Multi-Atributo**: Navegação dedicada por domínio (`Items`, `NPCs`, `Skills`, `Classes`, `Maps`, `Regions`, `Spawns`, `Teleports`, `Flypaths`, `Windstreams`, `Shops` com override `*_europe.xml`, `Menus`, 6 subdomínios de `Quests`, 4 de `Instances`, e sistemas Classic 5.0), detecção de atributos divergentes, IDs duplicados e validação XSD via JDK 25 `SchemaFactory`.
- **Inspetor Individual de Quests (11 abas) & Instances (7 abas)**: Reconstrução XML/Java 25 com dedup automático Java+XML, poda de pré-requisitos órfãos, verificação via `javac` JDK 25 e classificação epistêmica honesta em 5 níveis.
- **Engenharia Reversa Persistente (`ScriptDLL64.dll` + Ghidra 12.1.4 + SQLite)**: Extração de 25.248 classes RTTI (`12.225` classes de Quest em `4.553` IDs + `3.437` classes de Instance em `71` prefixos) + análise Ghidra Headless em DLLs desempacotadas, com delimitação honesta para `Game.dll` e `CrySystem.dll` empacotadas.
- **Grafo Centralizado de Dependências**: Validação cruzada de referências entre domínios e análise de impacto BFS antes de remoções destrutivas.
- **Runtime Independente & Validador Real de Boot (`0 ERROR / 0 WARN`)**: Compila `commons` + `game-server-gameforge` com Maven JDK 25, isola `Config/GeoIP`, gera `INICIAR EMULADOR.bat` na raiz de `runtime/generated/` e executa boot real completo comparando métricas com a referência original.
- **Interface Profissional (Nano Banana) + `[ Modo Acessível | Técnico ]` + Pipeline Automático (8 Etapas)** com cache SHA-256 em SQLite WAL, 0 janelas CMD e 0% CPU em idle.

## Estrutura do Projeto

- **`Código Fonte/`** — Workspace Rust modular com 16 crates (`core`, `database`, `native`, `client-parser`, `reverse-engineering`, `emulator-analyzer`, `integrations`, `protocol-engine`, `static-data-engine`, `diff-engine`, `correction-engine`, `emulator-generator`, `ai-engine`, `engine`, `application`, `tests`) + `templates/`.
- **`Produto Compilado/`** — Distribuição independente contendo `Aion Emulator Generator - Lost Academy Group.exe`, `resources/`, `templates/`, `ghidra/`, `libraries/`, `config/` e `runtime/` (ignorado no Git).
- **`Documentos-Ferramentas-Utilidades/`** — Referência visual Nano Banana, diagnósticos, scripts de empacotamento (`package_release.ps1`) e documentação técnica.

## Execução

### Interface Gráfica Desktop (0% CPU em Idle • 0 Janelas CMD)
```powershell
& "Produto Compilado\Aion Emulator Generator - Lost Academy Group.exe"
```

### Modo CLI & Automação
```powershell
& "Produto Compilado\Aion Emulator Generator - Lost Academy Group.exe" --cli doctor
& "Produto Compilado\Aion Emulator Generator - Lost Academy Group.exe" --cli index-re --ghidra
& "Produto Compilado\Aion Emulator Generator - Lost Academy Group.exe" --cli audit-domains
& "Produto Compilado\Aion Emulator Generator - Lost Academy Group.exe" --cli compare-clients --official-path <client-oficial> --modified-path <client-modificado> --output-json client_diff.json
& "Produto Compilado\Aion Emulator Generator - Lost Academy Group.exe" --cli audit-deep --client-path <client-oficial> --emulator-path <gameserver> --output-json deep_audit.json
& "Produto Compilado\Aion Emulator Generator - Lost Academy Group.exe" --cli build-runtime --reconstruct-quests 1053,1057 --reconstruct-instances 300500000,300490000
& "Produto Compilado\Aion Emulator Generator - Lost Academy Group.exe" --cli validate-boot --timeout 180
& "Produto Compilado\Aion Emulator Generator - Lost Academy Group.exe" --cli pipeline
& "Produto Compilado\Aion Emulator Generator - Lost Academy Group.exe" --capture-screenshots .\screenshots
```

## Configuração Inicial

Copie `.env.example` para `.env` (ignorado pelo `.gitignore`, nunca versionado) ou configure graficamente em **Configurações**:
- `CLIENT_PATH` (padrão inicial: `D:\GameForge\aionclassic`)
- `EMULATOR_PATH` (padrão inicial: `D:\AION CLASSIC 5.0 - EMULADOR\Código Fonte - Emulador\game-server-gameforge`)
- `GEMINI_API_KEY` (opcional — a aplicação funciona 100% offline sem chave; com chave ativa, faz fallback automático entre modelos Flash ativos caso o modelo configurado retorne HTTP 404/429/503)

## Documentação Técnica

- [ARCHITECTURE.md](ARCHITECTURE.md)
- [CHANGELOG.md](CHANGELOG.md)
- [VERIFICACAO_V2.md](Documentos-Ferramentas-Utilidades/Referencias/VERIFICACAO_V2.md)
- [ROADMAP.md](ROADMAP.md)
- [CONTRIBUTING.md](CONTRIBUTING.md)
- [REVERSE_ENGINEERING.md](Documentos-Ferramentas-Utilidades/Referencias/REVERSE_ENGINEERING.md)
- [DIFF_ENGINE.md](Documentos-Ferramentas-Utilidades/Referencias/DIFF_ENGINE.md)
- [CORRECTION_ENGINE.md](Documentos-Ferramentas-Utilidades/Referencias/CORRECTION_ENGINE.md)
- [EMULATOR_GENERATOR.md](Documentos-Ferramentas-Utilidades/Referencias/EMULATOR_GENERATOR.md)
- [AI_INTEGRATION.md](Documentos-Ferramentas-Utilidades/Referencias/AI_INTEGRATION.md)
