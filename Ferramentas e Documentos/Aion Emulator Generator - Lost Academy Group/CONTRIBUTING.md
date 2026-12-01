# CONTRIBUTING.md — Aion Emulator Generator (Lost Academy Group)

## Diretrizes de Engenharia

1. **Separação Código-Fonte vs Produto Compilado:** Todo código-fonte permanece em `Código Fonte/`. Nunca expor código-fonte dentro de `Produto Compilado/`.
2. **Segurança e Proteção de Segredos:**
   - Nunca incluir `GEMINI_API_KEY`, tokens ou senhas em código, logs, relatórios, testes ou commits.
   - Toda nova saída de log ou relatório deve passar por `eg_core::security::redact_secrets`.
   - Toda operação de filesystem envolvendo caminhos configuráveis deve validar path traversal via `eg_core::security::ensure_within_root`.
3. **Integridade do Emulador:**
   - Modo padrão de operação é **somente leitura**.
   - Qualquer alteração em arquivos do emulador deve passar pelo `eg-correction-engine` (preview + aprovação explícita + backup + validação + rollback).
4. **Concorrência e Performance:**
   - Proibido polling contínuo em background ou `request_repaint()` em loop ocioso na GUI (meta: 0% CPU em idle).
   - Operações paralelas devem respeitar `EG_MAX_WORKER_THREADS` e aceitar `TaskCancellation`.
5. **Rastreabilidade de Evidências:**
   - Nunca fabricar opcodes, campos ou estruturas ausentes; marcar explicitamente fatos observados vs inferências vs evidências ausentes.
6. **Validação Pré-Commit:**
   - Verificar `git status`, checar vazamento de segredos, executar `cargo test --workspace`, compilar release e validar execução independente em `Produto Compilado/`.
