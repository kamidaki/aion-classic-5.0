# CORRECTION_ENGINE.md — Motor de Correção Transacional (`eg-correction-engine`)

## 1. Visualização Antes da Aprovação

Ao selecionar **ACEITAR CORREÇÃO** no `Diff Viewer` ou gerar um pacote no `Protocol Analyzer`, o motor produz uma `CorrectionProposal` contendo:
- Conteúdo original e conteúdo proposto completos;
- Diff linha a linha (`similar::TextDiff`) com numeração lado a lado;
- Análise estrutural automática (imports adicionados, classes adicionadas, métodos adicionados/modificados, dependências, efeitos colaterais e resultado esperado).

## 2. Pipeline Transacional em 10 Etapas

1. **Validação de Segurança:** `ensure_within_root` bloqueia qualquer tentativa de path traversal para fora da raiz do emulador.
2. **Backup Obrigatório:** Cópia integral do arquivo original + `manifest.json` com SHA-256 em `Produto Compilado/runtime/backups/<tx_id>/`.
3. **Validação de Contexto:** Confirma que o SHA-256 em disco não mudou desde a geração do preview.
4. **Geração & Staging Temporário:** Escreve primeiro em arquivo temporário isolado.
5. **Validação Estrutural:** Executa `tree-sitter-java` (para `.java`) ou `quick-xml` (para `.xml`), rejeitando qualquer sintaxe inválida antes de tocar o projeto.
6. **Integridade SHA-256:** Confirma hash do arquivo staged.
7. **Modo Simulação (Dry-Run):** Quando ativo, encerra limpando temporários e deixando o projeto original 100% intocado.
8. **Aplicação Atômica:** Escreve temporário irmão e aplica `rename` atômico (somente com `read_only_mode = false` e confirmação explícita do usuário).
9. **Compilação Opcional (Maven Java 25):** Se habilitada e falhar, executa **rollback automático imediato**.
10. **Registro SQLite & Rollback Sob Demanda:** `CorrectionEngine::rollback(tx_id)` restaura o backup exato e valida SHA-256 pós-restauração.
