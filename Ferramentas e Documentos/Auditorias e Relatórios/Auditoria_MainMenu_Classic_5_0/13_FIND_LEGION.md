# Auditoria Técnica Classic 5.0 — Função 13: Find Legion

## 1. Identificação da Função

- **Função no Main Menu:** `Find Legion`
- **Categoria UI:** `Community`
- **Widget Oficial (`game_menu_dialog.xml`):** `menu_region_search (atalho SHIFT+G)`
- **Status Final:** **100% Auditado, Corrigido, Validado e Sincronizado (Classic 5.0)**

## 2. Evidência Oficial do Cliente & Engenharia Reversa (REA / Ghidra)

- **REA Evidence ID:** `ev_e62f8d763fdb70cdf1711e3f91454ec8f7d8ac5b0272d19e37ed8e0c6ec5cea9`
- **Binário Analisado:** `bin64/Game.dll` (`SHA-256: 26dc343465c976c0c0cb81e5fe274811f5cb1ba090fcf7e44f3c7768defbe8e2`)
- **Arquivos BXML Oficiais do Cliente 5.0:**
  - `guild/client_guild_setting.xml`
- **Endereços Virtuais (VAs) e Contratos Verificados no `Game.dll`:**
  - **C_GUILD_SEARCH (0x0118) -> S_GUILD_SEARCH_LIST (0x0150):** Busca paginada de até 50 Legions (34/pacote) filtradas pela raça do solicitante
  - **C_GUILD_APPLY (0x0119) -> S_GUILD_APPLICATION (0x0151):** Envio de candidatura ou entrada direta (`joinType == 1`)

## 3. Protocolo de Rede (CM / SM)

| Pacote | Opcode | Tamanho Wire | Descrição |
| :--- | :--- | :--- | :--- |
| `CM_LEGION_SEARCH` | `C 0x0118` | `Variável` | Busca Legions por nome ou texto de apresentação |
| `CM_LEGION_APPLY` | `C 0x0119` | `Variável` | Candidatura à Legion pelo `legionId` |
| `SM_LEGION_SEARCH_LIST` | `S 0x0150` | `Paginado` | Resultados da busca |
| `SM_LEGION_APPLICATION` | `S 0x0151` | `Variável` | Confirmação da candidatura |

## 4. Arquitetura no Emulador (Código, XML/XSD e SQL)

### Arquivos Principais (GameForge — Referência)
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/model/team/legion/LegionMember.java`
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/services/LegionApplicantService.java`

### Dados Estáticos e Persistência (MySQL + SQLite HA)
- Tabela `legion_applicants` em `aion_gs.sql` e `schema_gs.sql`

## 5. Divergências Identificadas na Auditoria (incluindo EGM)

- **Vulnerabilidade crítica de infiltração cross-faction em `LegionApplicantService.apply`:** Embora `search()` filtrasse pela raça do jogador, um cliente modificado enviando `C 0x0119` diretamente com o `legionId` da facção inimiga conseguia se candidatar ou entrar diretamente (`joinType == 1`) em uma Legion da raça oposta!

## 6. Correções Implementadas

- Armazenada `Race` em `LegionMember` (populada a partir de `PlayerCommonData`).
- Adicionado `LegionApplicantService.resolveLegionRace(legion, leader)` e bloqueio estrito de facção oposta em `apply()` respondendo `STR_MSG_GUILD_CANT_JOIN` (1401878).

## 7. Propagação nos 3 Game Servers

- **Fase 1 — GameForge (Referência):** 100% aplicado, testado (`MainMenuClassic50AuditTest.function12_13_legionBuffCanonicalRulesBoundedPacketsAndSameRaceApplicant`) e sincronizado.
- **Fase 2 — Remake:** 100% propagado e validado na suíte Remake.
- **Fase 3 — Battle Royale (Privado / Gitignored):** Sistema de Legion desativado por design no Battle Royale.

## 8. Validação Automatizada

- MainMenuClassic50AuditTest#function12_13_legionBuffCanonicalRulesBoundedPacketsAndSameRaceApplicant.
