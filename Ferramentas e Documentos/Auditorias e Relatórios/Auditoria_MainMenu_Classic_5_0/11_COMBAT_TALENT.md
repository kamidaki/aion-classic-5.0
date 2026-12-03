# Auditoria Técnica Classic 5.0 — Função 11: Combat Talent (Combat Power)

## 1. Identificação da Função

- **Função no Main Menu:** `Combat Talent (Combat Power)`
- **Categoria UI:** `Community`
- **Widget Oficial (`game_menu_dialog.xml`):** `menu_ranking03`
- **Status Final:** **100% Auditado, Corrigido, Validado e Sincronizado (Classic 5.0)**

## 2. Evidência Oficial do Cliente & Engenharia Reversa (REA / Ghidra)

- **REA Evidence ID:** `ev_e62f8d763fdb70cdf1711e3f91454ec8f7d8ac5b0272d19e37ed8e0c6ec5cea9`
- **Binário Analisado:** `bin64/Game.dll` (`SHA-256: 26dc343465c976c0c0cb81e5fe274811f5cb1ba090fcf7e44f3c7768defbe8e2`)
- **Arquivos BXML Oficiais do Cliente 5.0:**
  - `gamedata/client_combat_power_rule.xml`
  - `PC/combat_power_reward.xml`
  - `system/client_combat_power_rank_buff.xml`
- **Endereços Virtuais (VAs) e Contratos Verificados no `Game.dll`:**
  - **S_RANK_LIST (0x0130) / S_RANK_INFO (0x0131):** Ranking inter-servidor (1000/1001) e local (1002/1003) alimentado pelo Combat Power
  - **S_COMBAT_POWER_BUFF_LIST (0x019F / S_DAEVA_PASS_DATA):** Lista de buffs concedidos aos líderes de Combat Talent

## 3. Protocolo de Rede (CM / SM)

| Pacote | Opcode | Tamanho Wire | Descrição |
| :--- | :--- | :--- | :--- |
| `SM_RANK_LIST` | `S 0x0130 (304)` | `Paginado` | Lista de jogadores por aba de Combat Talent (1000..1003) |
| `SM_RANK_INFO` | `S 0x0131 (305)` | `20 bytes` | Posição e pontuação individual do jogador |
| `S_DAEVA_PASS_DATA` | `S 0x019F (415)` | `Variável` | Lista de buffs de ranking de Combat Power |

## 4. Arquitetura no Emulador (Código, XML/XSD e SQL)

### Arquivos Principais (GameForge — Referência)
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/services/CombatTalentService.java`
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/model/items/RandomBonusEffect.java`
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/dao/CombatPowerDAO.java`
- `Emulador - Produto Final/GameServer-GameForge/sql/aion_gs.sql`

### Dados Estáticos e Persistência (MySQL + SQLite HA)
- data/static_data/items/classic_item_systems.xml (todas as 10 categorias oficiais de `client_combat_power_rule.xml`)
- Tabela `player_combat_power` em `aion_gs.sql`, `update_2026-12-03_main_menu_systems.sql` e `schema_gs.sql`

## 5. Divergências Identificadas na Auditoria (incluindo EGM)

- **5 das 10 categorias de `client_combat_power_rule.xml` ignoradas:** `CombatTalentService` não contabilizava `moros_level` (até +17.412 pontos), `additional_option` (random bonus stats), `enchant_option`, `character_exp` (marcos Lv66+) e `title`.
- **`RandomBonusEffect` não expunha os `StatFunction`s** necessários para somar `additional_option`.
- **`CombatPowerDAO` com DDL somente MySQL** incompatível com SQLite HA e tabela `player_combat_power` ausente no `aion_gs.sql`.

## 6. Correções Implementadas

- Adicionado `RandomBonusEffect.getStats()` retornando lista imutável dos bônus.
- Expandido `CombatTalentService.calculateCombatPower` para cobrir todas as 10 categorias oficiais de `client_combat_power_rule.xml` com soma 64-bit segura.
- Atualizado `CombatPowerDAO` com detecção de dialeto SQLite HA/MySQL e `REPLACE INTO` compatível, além da DDL em `aion_gs.sql`.

## 7. Propagação nos 3 Game Servers

- **Fase 1 — GameForge (Referência):** 100% aplicado, testado (`MainMenuClassic50AuditTest` validando +2186 pontos exatos para Moreth Lv5) e sincronizado.
- **Fase 2 — Remake:** 100% propagado e validado na suíte Remake.
- **Fase 3 — Battle Royale (Privado / Gitignored):** Propagado com adaptação limpa para as 9 categorias aplicáveis ao Battle Royale (sem `PlayerMoros`).

## 8. Validação Automatizada

- MainMenuClassic50AuditTest#function09_10_11_rankingBadgeWireAndCombatTalentCategories (confirma valor canônico 0 para Lv60 nu e exatamente 2186 com Moreth nível 5).
