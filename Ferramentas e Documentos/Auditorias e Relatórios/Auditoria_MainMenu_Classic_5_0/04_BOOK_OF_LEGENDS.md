# Auditoria Técnica Classic 5.0 — Função 04: Book of Legends

## 1. Identificação da Função

- **Função no Main Menu:** `Book of Legends`
- **Categoria UI:** `Contents`
- **Widget Oficial (`game_menu_dialog.xml`):** `menu_storybook`
- **Status Final:** **100% Auditado, Corrigido, Validado e Sincronizado (Classic 5.0)**

## 2. Evidência Oficial do Cliente & Engenharia Reversa (REA / Ghidra)

- **REA Evidence ID:** `ev_e62f8d763fdb70cdf1711e3f91454ec8f7d8ac5b0272d19e37ed8e0c6ec5cea9`
- **Binário Analisado:** `bin64/Game.dll` (`SHA-256: 26dc343465c976c0c0cb81e5fe274811f5cb1ba090fcf7e44f3c7768defbe8e2`)
- **Arquivos BXML Oficiais do Cliente 5.0:**
  - `PC/client_storybook.xml`
  - `PC/client_storybook_reward.xml`
- **Endereços Virtuais (VAs) e Contratos Verificados no `Game.dll`:**
  - **S_USER_STORY_BOOK_FINISHED_LIST_LOAD (0x014C) @ 0x1808CB1B0..0x1808CB21E:** [D playerObjId][H count] + count * 9B ([D playerObjId][D storybookId][C 1])
  - **S_USER_STORY_BOOK_UPDATE_RESULT (0x014E) @ 0x1808CB520:** [D playerObjId][D storybookId][C finished (offset +8)][H count] + count * 12B ([D bookId][D itemId][D count])

## 3. Protocolo de Rede (CM / SM)

| Pacote | Opcode | Tamanho Wire | Descrição |
| :--- | :--- | :--- | :--- |
| `SM_STORYBOOK_FINISHED_LIST` | `S 0x014C (332)` | `6 + 9*n bytes` | Lista de livros concluídos enviada no login antes do 0x014D |
| `SM_STORYBOOK_LIST` | `S 0x014D (333)` | `Variável` | Progresso parcial de itens registrados nos livros |
| `SM_STORYBOOK_UPDATE` | `S 0x014E (334)` | `11 + 12*n bytes` | Confirmação de registro com flag `finished` em +8 que dispara conclusão na UI |
| `SM_STORYBOOK_RESET` | `S 0x014F (335)` | `8 bytes` | Reset de livro |

## 4. Arquitetura no Emulador (Código, XML/XSD e SQL)

### Arquivos Principais (GameForge — Referência)
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/network/aion/serverpackets/SM_STORYBOOK_FINISHED_LIST.java`
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/network/aion/serverpackets/SM_STORYBOOK_UPDATE.java`
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/services/player/StorybookService.java`
- `Emulador - Produto Final/GameServer-GameForge/sql/aion_gs.sql`

### Dados Estáticos e Persistência (MySQL + SQLite HA)
- data/static_data/storybook/storybook.xml e storybook.xsd
- Tabelas `player_storybook_finished` e `player_storybook_items` em `aion_gs.sql`, `update_2026-12-03_main_menu_systems.sql` e `schema_gs.sql`

## 5. Divergências Identificadas na Auditoria (incluindo EGM)

- **`SM_STORYBOOK_FINISHED_LIST` sempre vazio:** O pacote escrevia `[D objId][H 0]` fixo, ignorando todos os livros já concluídos pelo jogador no banco, impedindo que a UI exibisse livros completados após relogin.
- **`SM_STORYBOOK_UPDATE` sempre escrevia `finished = 0` no offset +8:** Comprovado via Ghidra (`0x1808CB520`) que o byte `+8` aciona o estado de conclusão do livro na UI; o servidor jamais enviava `1`.
- **Bug de espaço de inventário em `StorybookService.rewardItemsFit`:** Verificava cada recompensa isoladamente em vez de acumular slots por bag, podendo aprovar recompensas múltiplas que não cabiam juntas.
- **Tabelas ausentes no `aion_gs.sql`:** `player_storybook_finished` e `player_storybook_items` não estavam no script SQL base.

## 6. Correções Implementadas

- Corrigido `SM_STORYBOOK_FINISHED_LIST` para serializar `finishedStorybookIds` no layout exato de `Game.dll 0x1808CB1B0` (`[D objId][H n]` + `n * ([D objId][D bookId][C 1])`).
- Corrigido `SM_STORYBOOK_UPDATE` para aceitar e gravar `boolean finished` em `+8` e atualizado `StorybookService` para enviar lista de concluídos no login e `finished = true` ao completar um livro.
- Corrigido `StorybookService.rewardItemsFit` para somar todos os slots exigidos por bag via `fits()` antes de debitar fragmentos.
- Adicionadas tabelas `player_storybook_finished` e `player_storybook_items` no `aion_gs.sql` e na migração.

## 7. Propagação nos 3 Game Servers

- **Fase 1 — GameForge (Referência):** 100% aplicado, testado (`MainMenuClassic50AuditTest.function04_bookOfLegendsWireFormatMatchesGameDll`) e sincronizado.
- **Fase 2 — Remake:** 100% propagado e validado na suíte Remake.
- **Fase 3 — Battle Royale (Privado / Gitignored):** 100% propagado (`SM_STORYBOOK_FINISHED_LIST`, `SM_STORYBOOK_UPDATE`, `StorybookService`) e validado no Battle Royale.

## 8. Validação Automatizada

- MainMenuClassic50AuditTest#function04_bookOfLegendsWireFormatMatchesGameDll (valida exatamente 6 + 9*n bytes no 0x014C e flag finished=1 no offset +8 do 0x014E).
