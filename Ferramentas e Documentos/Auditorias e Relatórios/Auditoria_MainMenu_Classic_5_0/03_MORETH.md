# Auditoria Técnica Classic 5.0 — Função 03: Moreth (Chronicle of Time)

## 1. Identificação da Função

- **Função no Main Menu:** `Moreth (Chronicle of Time)`
- **Categoria UI:** `Contents`
- **Widget Oficial (`game_menu_dialog.xml`):** `menu_moros`
- **Status Final:** **100% Auditado, Corrigido, Validado e Sincronizado (Classic 5.0)**

## 2. Evidência Oficial do Cliente & Engenharia Reversa (REA / Ghidra)

- **REA Evidence ID:** `ev_e62f8d763fdb70cdf1711e3f91454ec8f7d8ac5b0272d19e37ed8e0c6ec5cea9`
- **Binário Analisado:** `bin64/Game.dll` (`SHA-256: 26dc343465c976c0c0cb81e5fe274811f5cb1ba090fcf7e44f3c7768defbe8e2`)
- **Arquivos BXML Oficiais do Cliente 5.0:**
  - `PC/client_moros_point.xml`
  - `PC/client_moros_setting.xml`
- **Endereços Virtuais (VAs) e Contratos Verificados no `Game.dll`:**
  - **S_MOROS_INFO (0x0169):** Envia nível Moreth, pontos acumulados no nível e registros disponíveis (máx. 20, restauração 1 a cada 30 min)
  - **C_MOROS_RECORD (0x022C):** Registra itens elegíveis no Moreth convertendo em pontos e avançando passivas

## 3. Protocolo de Rede (CM / SM)

| Pacote | Opcode | Tamanho Wire | Descrição |
| :--- | :--- | :--- | :--- |
| `SM_MOROS_INFO` | `S 0x0169` | `16 bytes` | Estado do Moreth (level, points, records disponíveis) |
| `CM_MOROS_RECORD` | `C 0x022C` | `Variável` | Lista de objetos e quantidades para registrar no Moreth |

## 4. Arquitetura no Emulador (Código, XML/XSD e SQL)

### Arquivos Principais (GameForge — Referência)
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/services/player/MorosService.java`
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/dao/PlayerMorosDAO.java`
- `Emulador - Produto Final/GameServer-GameForge/sql/aion_gs.sql`
- `Emulador - Produto Final/GameServer-GameForge/sql/update_2026-12-03_main_menu_systems.sql`

### Dados Estáticos e Persistência (MySQL + SQLite HA)
- data/static_data/moros/moros.xml e moros.xsd
- Tabela `player_moros` presente em `aion_gs.sql`, `update_2026-12-03_main_menu_systems.sql` e `commons/resources/sqlite/schema_gs.sql`

## 5. Divergências Identificadas na Auditoria (incluindo EGM)

- **Vulnerabilidade de overflow e entrada malformada em `MorosService.record`:** Quantidades `<= 0` ou somas que estouravam `long`/`int` (ex.: `Long.MAX_VALUE` repetido no mapa) não eram rejeitadas antes da validação de saldo.
- **DDL ausente no `aion_gs.sql` e dialeto SQLite HA no `PlayerMorosDAO`:** A tabela `player_moros` não constava no script base MySQL `aion_gs.sql` e `ensureTable` precisava detectar SQLite HA vs MySQL.

## 6. Correções Implementadas

- Blindado `MorosService.record` contra mapa `null`/vazio, quantidades `<= 0` e overflow aritmético usando `Math.addExact` e `Math.multiplyExact`.
- Atualizado `PlayerMorosDAO.ensureTable` com DDL dual (MySQL InnoDB + SQLite HA) e adicionada tabela `player_moros` em `aion_gs.sql` e `update_2026-12-03_main_menu_systems.sql`.

## 7. Propagação nos 3 Game Servers

- **Fase 1 — GameForge (Referência):** 100% aplicado, testado (`MorosServiceTest` + `MainMenuClassic50AuditTest.function03_morethRejectsInvalidCountsAndOverflow`) e sincronizado.
- **Fase 2 — Remake:** 100% propagado + SQL atualizado e testado.
- **Fase 3 — Battle Royale (Privado / Gitignored):** Recurso desativado por design no Battle Royale (`PlayerMoros` ausente); DDL mantido para compatibilidade de schema SQLite/MySQL.

## 8. Validação Automatizada

- MorosServiceTest (4/4), MorosPassiveSkillTest e MainMenuClassic50AuditTest#function03_morethRejectsInvalidCountsAndOverflow.
