# AI_INTEGRATION.md — Integração Gemini AI (`eg-ai-engine`)

## 1. Princípio de Governança

A IA **não é a fonte primária da verdade**. Todo pedido envia as evidências reais coletadas (Cliente, Emulador, Ghidra, Diff, Protocolo) com instrução de sistema proibindo fabricação de opcodes, campos ou métodos ausentes e exigindo marcação explícita `[OBSERVED]` vs `[INFERRED]`.

## 2. Segurança de Credenciais

- A chave é lida exclusivamente de `GEMINI_API_KEY` (carregada do arquivo local `.env`, ignorado pelo `.gitignore`).
- Enviada via cabeçalho HTTP `x-goog-api-key` (nunca na URL).
- Nunca gravada em código-fonte, binários compilados, SQLite, logs ou relatórios (`eg_core::security::redact_secrets` e `mask_secret` aplicados em todas as camadas).

## 3. Resiliência, Custos, Cache e Modo Offline

- **Modo Offline Completo:** Quando `GEMINI_API_KEY` está vazia, `GeminiClient::execute` retorna resposta de diagnóstico offline sem erro e todos os motores locais permanecem 100% operacionais.
- **Retry com Backoff Exponencial:** Retenta automaticamente erros HTTP 429/5xx e falhas transitórias de rede até `GEMINI_MAX_RETRIES`, respeitando `GEMINI_TIMEOUT_SECONDS` e `TaskCancellation`.
- **Controle de Contexto e Custos:** Trunca contexto acima de `max_context_chars` com aviso explícito e bloqueia novas chamadas quando o gasto diário estimado no SQLite (`ai_cache`) atinge `GEMINI_MAX_DAILY_COST_USD`.
- **Validação Pós-Geração:** Todo bloco ```` ```java ```` ou ```` ```xml ```` na resposta passa automaticamente pelo parser AST `tree-sitter-java` e `quick-xml` antes de ser aprovado.
