# Auditoria Técnica Classic 5.0 — Função 06: Siel's Anvil

## 1. Identificação da Função

- **Função no Main Menu:** `Siel's Anvil`
- **Categoria UI:** `Contents`
- **Widget Oficial (`game_menu_dialog.xml`):** `menu_highcraft`
- **Status Final:** **100% Auditado, Corrigido, Validado e Sincronizado (Classic 5.0)**

## 2. Evidência Oficial do Cliente & Engenharia Reversa (REA / Ghidra)

- **REA Evidence ID:** `ev_e62f8d763fdb70cdf1711e3f91454ec8f7d8ac5b0272d19e37ed8e0c6ec5cea9`
- **Binário Analisado:** `bin64/Game.dll` (`SHA-256: 26dc343465c976c0c0cb81e5fe274811f5cb1ba090fcf7e44f3c7768defbe8e2`)
- **Arquivos BXML Oficiais do Cliente 5.0:**
  - `items/client_item_special_craft.xml`
  - `europe/Items/client_item_special_craft.xml`
- **Endereços Virtuais (VAs) e Contratos Verificados no `Game.dll`:**
  - **S_SIEL_ANVIL_POINTS_INFO (0x01AB):** Pontos acumulados de Siel's Anvil por receita/tier
  - **C_SIEL_ANVIL_CRAFT:** Execução de craft especial com consumo de materiais e fallback de pontos

## 3. Protocolo de Rede (CM / SM)

| Pacote | Opcode | Tamanho Wire | Descrição |
| :--- | :--- | :--- | :--- |
| `SM_SIEL_ANVIL_POINTS_INFO` | `S 0x01AB (427)` | `Variável` | Sincronização de pontos acumulados no Siel's Anvil |
| `SM_SIEL_ANVIL_RESULT` | `S 0x0174` | `Variável` | Resultado do craft no Siel's Anvil |

## 4. Arquitetura no Emulador (Código, XML/XSD e SQL)

### Arquivos Principais (GameForge — Referência)
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/services/craft/SielAnvilService.java`

### Dados Estáticos e Persistência (MySQL + SQLite HA)
- data/static_data/items/siel_anvil.xml e siel_anvil.xsd
- Tabela `player_siel_anvil` em `update_2026-09-17_siel_anvil.sql` e `schema_gs.sql`

## 5. Divergências Identificadas na Auditoria (incluindo EGM)

- **Bug de rollback em pilhas parcialmente debitadas (`refundDebits`):** Ao reembolsar um item stackable que fora apenas parcialmente decrementado (não removido do inventário), tentar re-anexar a instância existente de `Item` podia duplicar/falhar na pilha.
- **Chamada desnecessária de `ItemService.addItem` com contagem zero:** Falta de guarda `if (count > 0)` antes de adicionar resultados/reembolsos.

## 6. Correções Implementadas

- Corrigido `SielAnvilService.refundDebits` para reembolsar pilhas parcialmente debitadas por `itemId` + `count` via `ItemService.addItem` com guarda `count > 0`, preservando rollback atômico de itens não-empilháveis.
- Adicionada guarda `if (count > 0)` antes de entregas de item no fluxo de craft.

## 7. Propagação nos 3 Game Servers

- **Fase 1 — GameForge (Referência):** 100% aplicado, compilado e validado na suíte GameForge.
- **Fase 2 — Remake:** 100% propagado e validado na suíte Remake.
- **Fase 3 — Battle Royale (Privado / Gitignored):** Siel's Anvil desabilitado por design no Battle Royale (`siel_anvil.xml` removido).

## 8. Validação Automatizada

- Suíte completa GameForge (251/251) e Remake (247/247).
