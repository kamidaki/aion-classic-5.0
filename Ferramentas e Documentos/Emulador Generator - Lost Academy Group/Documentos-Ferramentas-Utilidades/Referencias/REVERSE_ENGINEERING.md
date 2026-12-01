# REVERSE_ENGINEERING.md — Integração Ghidra & Análise Binária

## 1. Gerenciamento Autônomo do Ghidra (`eg-reverse-engineering`)

O módulo separa estritamente a **distribuição** dos **projetos gerados em execução**:
- **Distribuição gerenciada:** `Produto Compilado/ghidra/dist/` (Ghidra 12.1.4 + `LICENSE` Apache 2.0), `Produto Compilado/ghidra/jdk/` (JDK compatível) e `Produto Compilado/ghidra/scripts/ExtractAionMetadata.java`.
- **Projetos e artefatos de runtime:** `Produto Compilado/runtime/ghidra_projects/<sha256_prefix>/` e relatórios Markdown em `Produto Compilado/runtime/analyses/reverse_engineering/`.

## 2. Pipeline de Análise Binária

1. **Identidade Criptográfica:** Calcula SHA-256 e tamanho do binário (`Game.dll`, `Aion.bin`, `CrySystem.dll` ou dumps desempacotados).
2. **Cache Retomável (SQLite `binary_cache`):** Se `(sha256, tool_version)` já está `COMPLETED` e `force_reanalyze == false`, reutiliza o resultado instantaneamente sem reexecutar Ghidra. Se o binário mudou, invalida somente as entradas daquele caminho. Projetos `.gpr` já importados são retomados via `-process -noanalysis`.
3. **Pré-Análise PE32/PE32+ + C ABI (`eg-native`):**
   - Extrai arquitetura, seções, entropia de Shannon por seção e detecta automaticamente empacotadores/protetores (ex.: `Game.dll` GameForge 5.0 com seção `"vdzakmlo"` e IAT reduzida a `kernel32!lstrcpy`, conforme evidência REA da Fase 0).
   - Executa scanner C ABI `eg_scan_ascii_ident_prefix` para `S_*`/`C_*` + varredura x86-64 RIP-relative `LEA` (`[48|4C] 8D`) para recuperação de opcodes em binários desempacotados.
4. **Execução Headless Automatizada:** Invoca `analyzeHeadless.bat` com `-scriptPath` e `-postScript ExtractAionMetadata.java <output.json>`, extraindo funções, símbolos, strings relevantes ao protocolo, referências cruzadas (xrefs) e estruturas (`DataTypeManager`). Suporta timeout e cancelamento cooperativo.
