# TESTING.md — Estratégia e Cobertura de Testes

## 1. Camadas de Teste

1. **Testes Unitários por Crate:**
   - `eg-core`: fórmulas de opcode `Crypt.java` Classic 5.0, SHA-256, bloqueio de path traversal, redação de chaves/tokens em texto e logs, ciclo de vida e cancelamento de tarefas.
   - `eg-database`: criação de schema SQLite WAL, seed de perfis, cache SHA-256 de engenharia reversa, persistência de decisões de diff, histórico com redação de segredos.
   - `eg-native`: C11 ABI FFI — reversibilidade XOR-32 de `.pak`, check-value IEEE CRC-32 (`0xCBF43926`), hash Aion FX CRC-32 case-insensitive, scanner ASCII `S_*`/`C_*`.
   - `eg-client-parser`: `.pak` ofuscado e plain ZIP com validação CRC-32, `BXML (0x80)` com texto antes de atributos (`flags=3`), XML UTF-16LE com BOM duplo (`FF FE FF FE`), streaming `extract_xml_records`, rejeição de binário desconhecido como XML, entropia de Shannon, cabeçalho FX (`CRY`/`FXC`), decifração de stream PCAPNG porta 7777.
   - `eg-reverse-engineering`: deploy do script `ExtractAionMetadata.java`.
   - `eg-emulator-analyzer`: AST Java 25 (`tree-sitter-java`) com `static void main()` compacto, `record`, `readImpl`/`writeImpl`, registros `AionClientPacketFactory` e `ServerPacketsOpcodes`, detecção de classe ausente, pacote órfão, método vazio e import `static_data` ausente.
   - `eg-protocol-engine`: recusa explícita de geração quando evidências estão ausentes; geração completa de `CM_*` e `SM_*` com registro.
   - `eg-static-data-engine`: fórmulas validadas de heading (`mission_mission0.xml`), cooldown de skills, alcance de armas em mm e SHA-1 de rotas walker.
   - `eg-diff-engine`: proteção de customizações intencionais do servidor e reacoplamento de decisões persistidas.
   - `eg-correction-engine`: simulação Dry-Run sem alterar arquivo original, aplicação atômica com backup, rollback exato com verificação SHA-256 e rejeição de Java malformado via AST.
   - `eg-emulator-generator`: geração modular Java 25 com `EVIDENCE_MANIFEST.json` distinguindo `OBSERVED_EVIDENCE`, `ARCHITECTURAL_TEMPLATE` e `INFERRED`.
   - `eg-ai-engine`: validação AST Java/XML pós-geração e operação completa em modo offline.
   - `eg-integrations`: detecção automática de JDK 25 e Apache Maven.

2. **Testes de Integração & E2E (`eg-integration-tests`):**
   - Geração real de emulador Java 25 multi-módulo + **compilação real com `mvn compile test-compile` (JDK 25)** + **execução real de `ProtocolSelfTest` via `java.exe`**!
   - Leitura real de `data\npcs\npcs.pak` + `bin64\Game.dll` do cliente `D:\GameForge\aionclassic` validando paridade com as evidências REA da Fase 0 (SHA-256, PE64, seção `"vdzakmlo"`, detecção de proteção).
   - Testes de segurança (path traversal bloqueado e redação de segredos) e concorrência (`TaskCancellation` thread-safe).

3. **Execução:**
```powershell
Set-Location "D:\AION CLASSIC 5.0 - EMULADOR\Ferramentas e Documentos\Aion Emulator Generator - Lost Academy Group\Código Fonte"
cargo test --workspace
```
