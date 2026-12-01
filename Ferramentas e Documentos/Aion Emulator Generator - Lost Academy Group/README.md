# Aion Emulator Generator — Lost Academy Group

Plataforma universal desktop e CLI em **Rust** (com camada nativa **C11 ABI** e automação **Ghidra Headless**) para **engenharia reversa, análise de clientes, auditoria AST Java 25, comparação semântica em 10 níveis, correção transacional com rollback e geração modular de novos emuladores**.

## Estrutura do Projeto

- **`Código Fonte/`** — Workspace Rust modular com 16 crates (`core`, `database`, `native`, `client-parser`, `reverse-engineering`, `emulator-analyzer`, `integrations`, `protocol-engine`, `static-data-engine`, `diff-engine`, `correction-engine`, `emulator-generator`, `ai-engine`, `engine`, `application`, `tests`) + `templates/`.
- **`Produto Compilado/`** — Distribuição independente contendo `Aion Emulator Generator - Lost Academy Group.exe`, `resources/`, `templates/`, `ghidra/`, `libraries/`, `config/` e `runtime/` (separando distribuição de artefatos gerados em uso).
- **`Documentos-Ferramentas-Utilidades/`** — Diagnósticos da Fase 0, inventário dos 268 scripts Python, scripts de build/empacotamento, referências técnicas e logs.

## Execução

### Interface Gráfica Desktop (0% CPU em Idle)
Execute diretamente o binário independente:
```powershell
& "Produto Compilado\Aion Emulator Generator - Lost Academy Group.exe"
```

### Modo CLI
O mesmo executável suporta automação via linha de comando:
```powershell
& "Produto Compilado\Aion Emulator Generator - Lost Academy Group.exe" --cli doctor
& "Produto Compilado\Aion Emulator Generator - Lost Academy Group.exe" --cli analyze-client --extract-entities
& "Produto Compilado\Aion Emulator Generator - Lost Academy Group.exe" --cli analyze-emulator
& "Produto Compilado\Aion Emulator Generator - Lost Academy Group.exe" --cli audit-protocol
& "Produto Compilado\Aion Emulator Generator - Lost Academy Group.exe" --cli audit-static-data
& "Produto Compilado\Aion Emulator Generator - Lost Academy Group.exe" --cli diff
& "Produto Compilado\Aion Emulator Generator - Lost Academy Group.exe" --cli generate-emulator --name MeuEmulador --output-dir .\saida --compile
```

## Configuração Inicial

Copie `.env.example` para `.env` (já ignorado pelo `.gitignore`) ou configure graficamente na aba **Configurações**:
- `CLIENT_PATH` (padrão inicial: `D:\GameForge\aionclassic`)
- `EMULATOR_PATH` (padrão inicial: `D:\AION CLASSIC 5.0 - EMULADOR\Código Fonte - Emulador\game-server-gameforge`)
- `GEMINI_API_KEY` (opcional — a aplicação funciona 100% offline sem chave)

## Documentação Técnica Completa

- [ARCHITECTURE.md](ARCHITECTURE.md)
- [ROADMAP.md](ROADMAP.md)
- [CHANGELOG.md](CHANGELOG.md)
- [CONTRIBUTING.md](CONTRIBUTING.md)
- [REVERSE_ENGINEERING.md](Documentos-Ferramentas-Utilidades/Referencias/REVERSE_ENGINEERING.md)
- [CLIENT_ANALYSIS.md](Documentos-Ferramentas-Utilidades/Referencias/CLIENT_ANALYSIS.md)
- [EMULATOR_ANALYSIS.md](Documentos-Ferramentas-Utilidades/Referencias/EMULATOR_ANALYSIS.md)
- [DIFF_ENGINE.md](Documentos-Ferramentas-Utilidades/Referencias/DIFF_ENGINE.md)
- [CORRECTION_ENGINE.md](Documentos-Ferramentas-Utilidades/Referencias/CORRECTION_ENGINE.md)
- [EMULATOR_GENERATOR.md](Documentos-Ferramentas-Utilidades/Referencias/EMULATOR_GENERATOR.md)
- [AI_INTEGRATION.md](Documentos-Ferramentas-Utilidades/Referencias/AI_INTEGRATION.md)
- [BUILD.md](Documentos-Ferramentas-Utilidades/Referencias/BUILD.md)
- [TESTING.md](Documentos-Ferramentas-Utilidades/Referencias/TESTING.md)
