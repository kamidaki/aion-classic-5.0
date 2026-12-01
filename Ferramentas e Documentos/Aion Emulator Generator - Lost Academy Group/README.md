# Aion Emulator Generator — Lost Academy Group (v2.0.0)

Plataforma universal desktop e CLI em **Rust** (com camada nativa **C11 ABI**, automação **Ghidra 12.1.4 Headless v2**, **Agente Autônomo Gemini AI** e **Gerador sobre Template Oficial Classic 5.0**) para **engenharia reversa, análise de clientes, auditoria AST Java 25, reconstrução de fluxos de pacotes, comparação multi-nível com certeza epistêmica, patching granular atômico com rollback e geração compilável de novos emuladores**.

## Principais Recursos (v2.0.0)

- **Interface Profissional (Nano Banana) + `[ Modo Acessível | Técnico ]`**: Visual obsidian/slate + ciano luminoso com barra fixa do pipeline progressivo, explicações claras em português para leigos e visão técnica/fluxo expansível para engenheiros.
- **Análise Progressiva Automática em 8 Etapas**: Inicia automaticamente ao abrir em segundo plano (0 janelas CMD, 0% CPU em idle), com progresso real, pausar/retomar/cancelar e cache SHA-256 em SQLite WAL.
- **Precisão Diagnóstica (Zero Falsos Positivos)**: Detecta o dispatcher ativo (`AionConnection` -> `AionPacketHandlerFactory`), suporta Java 25 + JEP 513 + `@interface`/`record` e separa rigorosamente `CONFIRMADO`, `PROVÁVEL`, `INCONCLUSIVO • SEM EVIDÊNCIA` e `CUSTOM / LEGADO`.
- **Ghidra Headless v2 (`ExtractAionMetadata.java`)**: Descompilação C via `DecompInterface`, call graphs e structs para binários desempacotados (`TextEngine.dll`), com detecção honesta de empacotamento em `Game.dll`/`CrySystem.dll`.
- **Fluxo Bidirecional de Pacotes & Terreno Z-Height**: Reconstrução `C_* <-> CM_* -> readImpl/writeImpl -> Services -> SM_* <-> S_*` + comparador `land_map.h32` vs `spawns/Npcs/*.xml`.
- **Central de DIFF Granular & Rollback Atômico**: Seleção individual de blocos/linhas/métodos, Dry-Run, lote multi-arquivo 2-phase write-ahead e rollback SHA-256 protegido.
- **Agente Autônomo Gemini AI**: Executa em segundo plano sobre gatilhos reais, valida código com AST Java 25 + blocklist de APIs perigosas e grava apenas em `runtime/ai_staging/` para revisão humana no DIFF.
- **Gerador Classic 5.0 Base Template**: Reutiliza `commons/`, `login-server/` e `chat-server/` reais e gera `game-server` adaptado compilando em Maven + JDK 25 (`exit 0`).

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
& "Produto Compilado\Aion Emulator Generator - Lost Academy Group.exe" --cli pipeline
& "Produto Compilado\Aion Emulator Generator - Lost Academy Group.exe" --cli pipeline --force
& "Produto Compilado\Aion Emulator Generator - Lost Academy Group.exe" --cli re-binary --binary "D:\GameForge\aionclassic\bin64\TextEngine.dll" --headless
& "Produto Compilado\Aion Emulator Generator - Lost Academy Group.exe" --cli ai-autonomous --max-calls 2
& "Produto Compilado\Aion Emulator Generator - Lost Academy Group.exe" --cli diff
& "Produto Compilado\Aion Emulator Generator - Lost Academy Group.exe" --cli generate-emulator --name MeuEmulador50 --output-dir .\saida --compile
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
