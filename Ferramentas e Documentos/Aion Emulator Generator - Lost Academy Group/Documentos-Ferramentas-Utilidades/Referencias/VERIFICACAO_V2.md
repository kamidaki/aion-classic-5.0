# Relatório de Verificação Real — v2.0.0 (`Aion Emulator Generator - Lost Academy Group`)

Todas as métricas abaixo foram obtidas a partir de execuções reais sobre:
- **Cliente real:** `D:\GameForge\aionclassic` (Aion Classic 5.0 EU, `cc=2`)
- **Emulador real:** `D:\AION CLASSIC 5.0 - EMULADOR\Código Fonte - Emulador\game-server-gameforge` (Java 25 / Maven)
- **Toolchain local:** JDK `25.0.2`, Apache Maven `3.9.9`, Ghidra `12.1.4` standalone gerenciado, REA MCP

## 1. Suíte de Testes Automatizados (`cargo test --workspace`)
- **47 / 47 testes aprovados** (0 falhas, 0 warnings), cobrindo todos os 16 crates:
  - `eg-core` (9/9): roundtrip de criptografia Classic 5.0, path traversal guard, redação de segredos (`AIza*`, `AQ.*`, Bearer), parser tolerante de `.env`, `hidden_command` (`CREATE_NO_WINDOW`).
  - `eg-emulator-analyzer` (3/3): AST Java 25 (`@interface`, `record`, tipos aninhados, constantes multi-declarador, JEP 513), parser do dispatcher ativo `AionPacketHandlerFactory.java` com wraparound 16-bit e colisões por estado.
  - `eg-protocol-engine` (4/4): normalização `C_`/`S_`, `opcodes_game_server_5.0_nomes_gamedll.txt`, bloqueio de fabricação sem evidência.
  - `eg-static-data-engine` (2/2): interpolação column-major 2-triângulos de `land_map.h32`, exclusão de cutouts `0x3F`, fórmulas Classic 5.0.
  - `eg-correction-engine` (3/3): seleção granular por hunk preservando UTF-8 BOM + CRLF, rejeição de Java malformado, lote atômico multi-arquivo e rollback SHA-256 com guarda contra edição manual.
  - `eg-emulator-generator` (2/2) + `eg-integration-tests` (6/6): compilação real Maven JDK 25 tanto do template standalone quanto do **Template Oficial Classic 5.0** reutilizando `commons`, `login-server` e `chat-server` reais.

## 2. Queda Comprovada de Falsos Positivos (v0.1.1 -> v2.0.0)
- **v0.1.1 (baseline auditado):** ~800 falsos positivos no `game-server-gameforge` causados pelo dispatcher legado inativo `AionClientPacketFactory.java`, falta de suporte a JEP 513/`@interface`/herança `ServerPacketsOpcodes` e classificação de linhas `HIPÓTESE` como erro.
- **v2.0.0 (verificado ao vivo):**
  - **4.321 classes Java / 24.165 métodos** auditados em **1.66s** (51ms em cache SHA-256).
  - **466 pacotes sincronizados** via dispatcher ativo `AionPacketHandlerFactory.java` + `ServerPacketsOpcodes.java` (**578 fluxos bidirecionais reconstruídos**).
  - Apenas **15 itens `CONFIRMADO`** em todo o projeto (0 falsos positivos em JEP 513 / `@interface` / `S_SERVER_ENV` / `HIPÓTESE`).

## 3. Engenharia Reversa Real com Ghidra 12.1.4 Headless v2 & REA MCP
- **Auditoria REA MCP (`inspect_byte_entropy` + `inspect_pe_imports`):**
  - `bin64\Game.dll` (`31.7 MB`, SHA-256 `26dc3434...`) e `bin64\CrySystem.dll` (`8.08 MB`, SHA-256 `78bca8fb...`): confirmados **empacotados/protegidos** em disco (apenas 1 import `kernel32.dll!lstrcpy`, seções ofuscadas). O programa reporta a limitação honestamente sem fabricar dados e pula o Headless automaticamente.
  - `bin64\TextEngine.dll` (`78 KB`, SHA-256 `c967552a...`): confirmado **desempacotado** PE32+ x86_64 (7 DLLs, 53 imports).
- **Execução Real Ghidra Headless v2 (`ExtractAionMetadata.java`) em `bin64\TextEngine.dll`:**
  - `ghidra_exec=true | funcs=240 | syms=1462 | strings=78 | call_edges=75 | decompiled=30 | structs=40` com **0 janelas CMD**.

## 4. Auditoria de Terreno Cliente (`land_map.h32`) vs Spawns NPCs
- **89.534 spots verificados** em **29 mapas com terreno ativo** (7 mapas sem terreno/cutout pulados).
- **500 anomalias Z identificadas**, classificadas rigorosamente como **`PROVÁVEL`** (nunca `CONFIRMADO` sem malha 3D `.geo`/CGF), com linhas `<spot>` prontas para correção granular na Central de DIFF.

## 5. Pipeline Progressivo Automático & Cache SHA-256 SQLite WAL
- **1ª execução (`--force`):** Cliente (16.7s) + Emulador AST (1.66s) + Static Data & Z-Height (17.1s).
- **2ª execução (reuso de checkpoints SQLite):** Cliente **15ms**, Emulador AST **51ms**, Static Data & Z-Height **1ms**, Agente Gemini **3ms** (cache hit), total **<300ms**.

## 6. Agente Autônomo Gemini AI (Ao Vivo)
- Executado ao vivo com a chave do `.env` (mascarada em todos os logs).
- Fallback automático acionado em HTTP 404/429/503 até `gemini-flash-lite-latest`, produzindo **2 propostas `VALIDATED_READY`** gravadas isoladamente em `runtime/ai_staging/` (`S_PROGRESS_ACHIEVEMENT` e `SM_CONQUEROR_PROTECTOR`), validadas por AST Java 25 e blocklist de APIs perigosas (custo total: `\$0.00086`).

## 7. Gerador sobre Template Oficial Classic 5.0 + Compilação Maven JDK 25
- Comando real: `--cli generate-emulator --name aion-classic50-v2-verified --output-dir <temp> --compile`
- Resultado: `classic50_base=true | reused=["commons", "login-server", "chat-server"] | Maven exit=0 (9373 ms) | JDK 25.0.2`
- Artefatos `.class` verificados: `commons=103`, `login-server=103`, `chat-server=75`, `game-server=14` (`GameServer.class=True`, total **295 classes compiladas**).

## 8. Validação Visual da Interface Real (13 Screenshots Capturados e Inspecionados)
- Capturados via `Aion Emulator Generator - Lost Academy Group.exe --capture-screenshots` (1440×900) em todas as áreas (`Central de DIFF Acessível`, `Central de DIFF Técnico com Fluxo`, `Painel & Pipeline`, `Análise do Cliente`, `Análise do Emulador`, `Ghidra Reversa`, `Fluxo de Pacotes`, `Dados Estáticos & Z-Height`, `Agente Gemini AI`, `Gerar Emulador 5.0`, `Compilação Maven`, `Configurações`, `Histórico & Logs`) e inspecionados visualmente contra `Documentos-Ferramentas-Utilidades/Referencias/ui_reference_nano_banana.jpg`.
