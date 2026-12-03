# Auditoria Técnica Classic 5.0 — Função 07: Manastone / Godstone Removal

## 1. Identificação da Função

- **Função no Main Menu:** `Manastone / Godstone Removal`
- **Categoria UI:** `Contents`
- **Widget Oficial (`game_menu_dialog.xml`):** `menu_option_clear`
- **Status Final:** **100% Auditado, Corrigido, Validado e Sincronizado (Classic 5.0)**

## 2. Evidência Oficial do Cliente & Engenharia Reversa (REA / Ghidra)

- **REA Evidence ID:** `ev_e62f8d763fdb70cdf1711e3f91454ec8f7d8ac5b0272d19e37ed8e0c6ec5cea9`
- **Binário Analisado:** `bin64/Game.dll` (`SHA-256: 26dc343465c976c0c0cb81e5fe274811f5cb1ba090fcf7e44f3c7768defbe8e2`)
- **Arquivos BXML Oficiais do Cliente 5.0:**
  - `items/client_option_clear.xml`
- **Endereços Virtuais (VAs) e Contratos Verificados no `Game.dll`:**
  - **C_ITEM_OPTION_CLEAR / CM_MANASTONE case 3 (0x02EA):** 26 bytes no cliente Classic 5.0: [C action=3][D itemObjId][C unused][D unused][flags por slot]
  - **C_GODSTONE_CLEAR (CM_GODSTONE_CLEAR):** Remoção direta de Godstone pela janela do menu sem NPC, regida por option_clear.xml

## 3. Protocolo de Rede (CM / SM)

| Pacote | Opcode | Tamanho Wire | Descrição |
| :--- | :--- | :--- | :--- |
| `CM_MANASTONE` | `C 0x02EA` | `26 bytes (case 3)` | Remoção em lote de Manastones pela janela Option Clear |
| `CM_GODSTONE_CLEAR` | `C 0x02ED` | `4 bytes` | Remoção de Godstone pela janela Option Clear |
| `SM_UPDATE_PLAYER_APPEARANCE` | `S 0x0024 (36)` | `Variável` | Atualiza brilho visual da arma equipada ao remover Godstone |

## 4. Arquitetura no Emulador (Código, XML/XSD e SQL)

### Arquivos Principais (GameForge — Referência)
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/model/gameobjects/Item.java`
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/services/item/ItemSocketService.java`
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/network/aion/clientpackets/CM_MANASTONE.java`
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/network/aion/clientpackets/CM_GODSTONE_CLEAR.java`

### Dados Estáticos e Persistência (MySQL + SQLite HA)
- data/static_data/items/option_clear.xml e option_clear.xsd
- Tabela `item_stones` em `aion_gs.sql` e `schema_gs.sql`

## 5. Divergências Identificadas na Auditoria (incluindo EGM)

- **NPE em `Item.setGodStone(null)`:** Se chamado quando `this.godStone` já era `null`, lançava `NullPointerException`.
- **Cobrança de Kinah sem verificar espaço de inventário no modo `OptionClearType.RETURN`:** Em `clearManastones` e `clearGodstone`, se o cubo estivesse cheio, a Kinah e a pedra eram consumidas antes de constatar falta de espaço.
- **Falta de atualização visual ao remover Godstone de arma equipada:** `clearGodstone` não enviava `SM_UPDATE_PLAYER_APPEARANCE`, mantendo o brilho visual da Godstone nos clientes vizinhos.
- **Leitura sem limite de buffer em `CM_MANASTONE` case 3 e ausência de guarda `hasStore()`:** Pacote truncado ou com flags extras podia gerar `BufferUnderflowException` ou deixar bytes residuais.

## 6. Correções Implementadas

- Corrigido `Item.setGodStone(null)` para checar `if (godStone == null && this.godStone != null)`.
- Adicionado `ItemSocketService.hasInventorySpace` antes do débito de Kinah em `clearManastones` e `clearGodstone`, `Math.addExact` no somatório de Kinah e broadcast de `SM_UPDATE_PLAYER_APPEARANCE` quando o item está equipado.
- Blindados `CM_MANASTONE` (leitura limitada por `getRemainingBytes()`, dreno de cauda e guarda `player.hasStore()`) e `CM_GODSTONE_CLEAR` (guardas de estado).

## 7. Propagação nos 3 Game Servers

- **Fase 1 — GameForge (Referência):** 100% aplicado, testado (`MainMenuClassic50AuditTest.function07_manastoneGodstoneNullSafetyAndBoundedRead`) e sincronizado.
- **Fase 2 — Remake:** 100% propagado e validado na suíte Remake.
- **Fase 3 — Battle Royale (Privado / Gitignored):** 100% propagado (`Item`, `ItemSocketService`, `CM_GODSTONE_CLEAR`, `CM_MANASTONE` preservando bloqueio de amplificação <= +15).

## 8. Validação Automatizada

- MainMenuClassic50AuditTest#function07_manastoneGodstoneNullSafetyAndBoundedRead (verifica `setGodStone(null)` sem NPE e leitura limitada de `CM_MANASTONE` case 3 com pacote malformado).
