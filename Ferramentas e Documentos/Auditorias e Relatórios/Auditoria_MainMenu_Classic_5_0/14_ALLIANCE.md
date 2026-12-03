# Auditoria Técnica Classic 5.0 — Função 14: Alliance

## 1. Identificação da Função

- **Função no Main Menu:** `Alliance`
- **Categoria UI:** `Community`
- **Widget Oficial (`game_menu_dialog.xml`):** `menu_force (atalho L)`
- **Status Final:** **100% Auditado, Corrigido, Validado e Sincronizado (Classic 5.0)**

## 2. Evidência Oficial do Cliente & Engenharia Reversa (REA / Ghidra)

- **REA Evidence ID:** `ev_e62f8d763fdb70cdf1711e3f91454ec8f7d8ac5b0272d19e37ed8e0c6ec5cea9`
- **Binário Analisado:** `bin64/Game.dll` (`SHA-256: 26dc343465c976c0c0cb81e5fe274811f5cb1ba090fcf7e44f3c7768defbe8e2`)
- **Arquivos BXML Oficiais do Cliente 5.0:**
  - `UI/force_dialog.xml`
- **Endereços Virtuais (VAs) e Contratos Verificados no `Game.dll`:**
  - **S_ALLIANCE_INFO (0x00F5) @ 0x1808B7F50:** 113 bytes base sem League verificados em PCAP oficial #1698 e #2008
  - **S_ALLIANCE_READY_CHECK (0x00FA):** Protocolo de verificação de prontidão iniciado exclusivamente por capitão/vice-capitão

## 3. Protocolo de Rede (CM / SM)

| Pacote | Opcode | Tamanho Wire | Descrição |
| :--- | :--- | :--- | :--- |
| `SM_ALLIANCE_INFO` | `S 0x00F5` | `113B (base)` | Estado da Alliance, loot rules (7 tiers incluindo Divinity) e grupos 1000..1003 |
| `SM_ALLIANCE_MEMBER_INFO` | `S 0x00F6` | `72..86B` | Entrada, saída, movimento e status offline de membros |
| `SM_ALLIANCE_READY_CHECK` | `S 0x00FA` | `5 bytes` | Controle de Ready Check da Alliance |

## 4. Arquitetura no Emulador (Código, XML/XSD e SQL)

### Arquivos Principais (GameForge — Referência)
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/model/team/alliance/events/CheckAllianceReadyEvent.java`

### Dados Estáticos e Persistência (MySQL + SQLite HA)
- N/A (estado volátil de equipe em memória)

## 5. Divergências Identificadas na Auditoria (incluindo EGM)

- **Quebra de autorização no Ready Check:** Qualquer membro comum conseguia disparar `ALLIANCE_CHECKREADY_START`, `CANCEL` ou `AUTOCANCEL` sem checagem `alliance.isSomeCaptain(player)`.
- **Underflow negativo de `allianceReadyStatus`:** Pacotes `READY`/`NOTREADY` repetidos ou enviados sem check ativo decrementavam `readyStatus` abaixo de 0, travando o encerramento automático (`== 0`).

## 6. Correções Implementadas

- Exigido `alliance.isSomeCaptain(player)` em `START`, `CANCEL` e `AUTOCANCEL` no `CheckAllianceReadyEvent`.
- Rejeitados `READY`/`NOTREADY` quando `readyStatus <= 0` e garantido clamp `>= 0` em todas as transições.

## 7. Propagação nos 3 Game Servers

- **Fase 1 — GameForge (Referência):** 100% aplicado, testado (`GroupAllianceLeagueWireTest` + `MainMenuClassic50AuditTest.function14_15_allianceReadyCaptainAndLeagueInviteAndLeadership`) e sincronizado.
- **Fase 2 — Remake:** 100% propagado e validado na suíte Remake.
- **Fase 3 — Battle Royale (Privado / Gitignored):** 100% propagado (`CheckAllianceReadyEvent.java`) e validado no Battle Royale.

## 8. Validação Automatizada

- MainMenuClassic50AuditTest#function14_15_allianceReadyCaptainAndLeagueInviteAndLeadership e GroupAllianceLeagueWireTest (6/6).
