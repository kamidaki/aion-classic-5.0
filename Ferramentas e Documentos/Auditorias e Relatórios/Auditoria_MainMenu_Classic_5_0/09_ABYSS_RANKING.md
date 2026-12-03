# Auditoria Técnica Classic 5.0 — Função 09: Abyss Ranking

## 1. Identificação da Função

- **Função no Main Menu:** `Abyss Ranking`
- **Categoria UI:** `Community`
- **Widget Oficial (`game_menu_dialog.xml`):** `menu_ranking01`
- **Status Final:** **100% Auditado, Corrigido, Validado e Sincronizado (Classic 5.0)**

## 2. Evidência Oficial do Cliente & Engenharia Reversa (REA / Ghidra)

- **REA Evidence ID:** `ev_e62f8d763fdb70cdf1711e3f91454ec8f7d8ac5b0272d19e37ed8e0c6ec5cea9`
- **Binário Analisado:** `bin64/Game.dll` (`SHA-256: 26dc343465c976c0c0cb81e5fe274811f5cb1ba090fcf7e44f3c7768defbe8e2`)
- **Arquivos BXML Oficiais do Cliente 5.0:**
  - `world/client_abyss_rank.xml`
  - `world/client_ranking_season.xml`
  - `world/client_ranking_reward.xml`
- **Endereços Virtuais (VAs) e Contratos Verificados no `Game.dll`:**
  - **C_ABYSS_RANKING_PLAYERS (0x01AF):** Consulta jogadores Elyos/Asmodians do Abyss Ranking
  - **C_ABYSS_RANKING_LEGIONS (0x0134):** Consulta Legions Elyos/Asmodians do Abyss Ranking

## 3. Protocolo de Rede (CM / SM)

| Pacote | Opcode | Tamanho Wire | Descrição |
| :--- | :--- | :--- | :--- |
| `CM_ABYSS_RANKING_PLAYERS` | `C 0x01AF` | `1 byte (raceId)` | Solicita páginas do Abyss Ranking de jogadores |
| `CM_ABYSS_RANKING_LEGIONS` | `C 0x0134` | `1 byte (raceId)` | Solicita páginas do Abyss Ranking de Legions |
| `SM_ABYSS_RANKING_PLAYERS` | `S 0x008A` | `Variável` | Lista paginada de jogadores ranqueados |
| `SM_ABYSS_RANKING_LEGIONS` | `S 0x008B` | `Variável` | Lista paginada de Legions ranqueadas |

## 4. Arquitetura no Emulador (Código, XML/XSD e SQL)

### Arquivos Principais (GameForge — Referência)
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/network/aion/clientpackets/CM_ABYSS_RANKING_LEGIONS.java`

### Dados Estáticos e Persistência (MySQL + SQLite HA)
- config/main/ranking.properties (cotas oficiais Classic 5.0 sincronizadas com a função #01)

## 5. Divergências Identificadas na Auditoria (incluindo EGM)

- **Ausência de guarda de jogador nulo em `CM_ABYSS_RANKING_LEGIONS`:** Se o pacote chegasse durante transição de conexão sem `activePlayer`, ocorria `NullPointerException` ao consultar o cache e enviar resposta.

## 6. Correções Implementadas

- Adicionada guarda `if (player == null) return;` e validação de `Race` em `CM_ABYSS_RANKING_LEGIONS.runImpl()`.

## 7. Propagação nos 3 Game Servers

- **Fase 1 — GameForge (Referência):** 100% aplicado, testado (`MainMenuClassic50AuditTest.function09_10_11_rankingBadgeWireAndCombatTalentCategories`) e sincronizado.
- **Fase 2 — Remake:** 100% propagado e validado na suíte Remake.
- **Fase 3 — Battle Royale (Privado / Gitignored):** Aba de Legions desativada por design no Battle Royale (`CM_ABYSS_RANKING_LEGIONS` ausente).

## 8. Validação Automatizada

- MainMenuClassic50AuditTest#function09_10_11_rankingBadgeWireAndCombatTalentCategories.
