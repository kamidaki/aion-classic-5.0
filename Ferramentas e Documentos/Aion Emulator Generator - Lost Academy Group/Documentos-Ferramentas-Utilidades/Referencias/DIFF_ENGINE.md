# DIFF_ENGINE.md — Motor de Comparação Multi-Nível (`eg-diff-engine`)

## 1. Os 10 Níveis de Comparação

1. `DIRECTORY` — Estrutura de diretórios e precedência regional (`data/europe/` ↔ `*_europe.xml`).
2. `FILE` — Arquivos declarados ausentes ou órfãos.
3. `STRUCTURE` — Domínios inteiros de `static_data` ausentes ou erros sintáticos estruturais.
4. `FIELD` — Campos/IDs exclusivos do servidor e diferenças de atributos.
5. `IDENTIFIER` — IDs de itens, NPCs, skills, quests, worlds, gatherables, recipes, titles, pets e goodslists.
6. `OPCODE` — Divergências entre opcodes cliente/PCAP/Ghidra e registros `AionClientPacketFactory` / `ServerPacketsOpcodes`.
7. `CLASS` — Classes ausentes, pacotes não registrados ou handlers sem anotação.
8. `METHOD` — Métodos críticos vazios (`runImpl`, `writeImpl`, `onDialogEvent`) ou stubs provisórios.
9. `DEPENDENCY` — Imports internos quebrados e dependências ausentes.
10. `BEHAVIOR` — Divergências em `Crypt.java` ou pacotes comentados/desativados.

## 2. Severidades e Proteção de Customizações Intencionais

Categorias: `CRITICAL`, `HIGH`, `MEDIUM`, `LOW`, `INFORMATIONAL`.

IDs presentes apenas no emulador ou recursos removidos intencionalmente (ex.: Housing no Classic 5.0, itens customizados Lost Academy) são sinalizados com `possible_intentional_custom = true` e severidade `INFORMATIONAL` — **nunca classificados automaticamente como erro**.

## 3. Decisões Persistentes do Operador

Cada item recebe um `diff_id` determinístico (SHA-256) e permite persistir no SQLite:
- **Corrigir (`FIX`)** — Aciona o preview no `Correction Center` via botão **ACEITAR CORREÇÃO**.
- **Ignorar (`IGNORE`)**
- **Customização Intencional (`INTENTIONAL_CUSTOM`)**
- **Investigar Posteriormente (`INVESTIGATE_LATER`)**
