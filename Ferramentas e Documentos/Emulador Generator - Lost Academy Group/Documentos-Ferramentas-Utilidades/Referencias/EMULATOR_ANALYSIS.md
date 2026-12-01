# EMULATOR_ANALYSIS.md — Auditoria Estrutural e Semântica Java 25 (`eg-emulator-analyzer`)

## 1. Parser AST Java 25 Real

Utiliza **`tree-sitter` + `tree-sitter-java`** em pool paralelo limitado (`rayon`) sobre `src/` e `data/handlers/` (4.271 arquivos `.java` no perfil `game-server-gameforge`), compreendendo recursos Java 25 como `record`, `enum`, anotações (`@AIName`, `@InstanceID`) e `static void main()` compacto (JEP 512).

## 2. Componentes Auditados

- **Maven `pom.xml` (módulo e parent):** `groupId`, `artifactId`, `version`, `maven.compiler.release` (25), dependências e `finalName`.
- **Protocolo:** `AionClientPacketFactory.java` (`packets[op]`, estados `CONNECTED`/`AUTHED`/`IN_GAME`, comentários `[C_*]` e labels Ghidra), `ServerPacketsOpcodes.java` (`addPacketOpcode`, `[S_*]`), `Crypt.java` (constantes XOR/offset/static byte) e extração AST da sequência exata de chamadas `read*`/`write*` em `readImpl()` e `writeImpl()`.
- **Static Data:** Parsing de `data/static_data/static_data.xml` (`<import file="..." singleRootTag="..."/>`), verificação de existência física, variantes `*_europe.xml` e schemas `.xsd`.
- **Qualidade Semântica:**
  - `SyntaxError` (nós `ERROR`/`MISSING` no AST)
  - `MissingPacketClass` (opcode registrado apontando para classe inexistente)
  - `UnregisteredPacket` (arquivo `CM_*`/`SM_*` presente em disco sem registro)
  - `BrokenInternalImport` (import `com.aionemu.gameserver.*` sem definição correspondente)
  - `EmptyMethod` (`runImpl`/`writeImpl`/`onDialogEvent` vazios ou apenas comentados)
  - `StubOrTodo` (`UnsupportedOperationException`, stubs e marcadores `TODO`/`FIXME`)
  - `UnannotatedHandler` (handlers em `data/handlers/ai/` sem `@AIName`)
  - `MissingStaticDataImport`
