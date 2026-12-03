# Auditoria Técnica Classic 5.0 — Função 01: Rank / Competition

## 1. Identificação da Função

- **Função no Main Menu:** `Rank / Competition`
- **Categoria UI:** `Character`
- **Widget Oficial (`game_menu_dialog.xml`):** `cha_rank (atalho P)`
- **Status Final:** **100% Auditado, Corrigido, Validado e Sincronizado (Classic 5.0)**

## 2. Evidência Oficial do Cliente & Engenharia Reversa (REA / Ghidra)

- **REA Evidence ID:** `ev_e62f8d763fdb70cdf1711e3f91454ec8f7d8ac5b0272d19e37ed8e0c6ec5cea9`
- **Binário Analisado:** `bin64/Game.dll` (`SHA-256: 26dc343465c976c0c0cb81e5fe274811f5cb1ba090fcf7e44f3c7768defbe8e2`)
- **Arquivos BXML Oficiais do Cliente 5.0:**
  - `world/client_abyss_rank.xml`
  - `world/client_pvp_rank.xml`
- **Endereços Virtuais (VAs) e Contratos Verificados no `Game.dll`:**
  - **S_ABYSS_RANK (0x00ED):** 69 bytes exatos: [Q curAP][D curRank][D curRating][D percent][D allKill][D maxRank][D dayKill][Q dayAP][D weekKill][Q weekAP][D laterKill][Q laterAP][C 0][D 0]
  - **C_ABYSS_RANKING_PLAYERS (0x01AF):** Consulta paginação de classificação de Abyss Rank no cliente Classic 5.0

## 3. Protocolo de Rede (CM / SM)

| Pacote | Opcode | Tamanho Wire | Descrição |
| :--- | :--- | :--- | :--- |
| `SM_ABYSS_RANK` | `S 0x00ED (237)` | `69 bytes` | Estado pessoal de Abyss Rank, AP, kills diários/semanais e progresso percentual |
| `CM_ABYSS_RANKING_PLAYERS` | `C 0x01AF` | `4+ bytes` | Solicitação de página de jogadores do Abyss Ranking |

## 4. Arquitetura no Emulador (Código, XML/XSD e SQL)

### Arquivos Principais (GameForge — Referência)
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/utils/stats/AbyssRankEnum.java`
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/network/aion/serverpackets/SM_ABYSS_RANK.java`
- `Código Fonte - Emulador/game-server-gameforge/config/main/ranking.properties`
- `Emulador - Produto Final/GameServer-GameForge/config/main/ranking.properties`

### Dados Estáticos e Persistência (MySQL + SQLite HA)
- config/main/ranking.properties (cotas oficiais Classic 5.0 de STAR1_OFFICER..SUPREME_COMMANDER)
- Tabela `abyss_rank` em aion_gs.sql e commons/resources/sqlite/schema_gs.sql

## 5. Divergências Identificadas na Auditoria (incluindo EGM)

- **Thresholds de AP incorretos (resíduo 4.x):** `AbyssRankEnum.java` exigia valores herdados divergentes de `world/client_abyss_rank.xml` (ex.: `GRADE1_SOLDIER` = `153600`, `STAR1_OFFICER`..`SUPREME_COMMANDER` = `205824` no Classic 5.0).
- **Cotas de ranking (`require_order`) divergentes:** `config/main/ranking.properties` usava cotas 4.x (`1000/700/500/300`) em vez das cotas oficiais Classic 5.0 (`700/500/300/200/100/30/10/3/1`).
- **Overflow de inteiro 32-bit em `SM_ABYSS_RANK`:** O cálculo `(100 * rank.getAp()) / apRequired` estourava `int` quando `ap > 21.474.836`, produzindo barra percentual negativa no cliente.

## 6. Correções Implementadas

- Atualizado `AbyssRankEnum.java` com os 18 limiares exatos de `require_point` de `world/client_abyss_rank.xml` (`0` até `205824`).
- Atualizado `config/main/ranking.properties` (código-fonte e `Emulador - Produto Final`) com as cotas oficiais Classic 5.0 (`700/500/300/200/100/30/10/3/1`).
- Alterado `SM_ABYSS_RANK.java` para aritmética 64-bit `(100L * rank.getAp()) / apRequired` com clamp estrito `[0, 100]`.

## 7. Propagação nos 3 Game Servers

- **Fase 1 — GameForge (Referência):** 100% aplicado, testado (`MainMenuClassic50AuditTest.function01_abyssRankThresholdsAnd64BitProgressPercent`) e sincronizado via SHA-256.
- **Fase 2 — Remake:** 100% propagado (0 divergências), validado na suíte JUnit e sincronizado via SHA-256.
- **Fase 3 — Battle Royale (Privado / Gitignored):** 100% propagado (`AbyssRankEnum`, `SM_ABYSS_RANK`, `ranking.properties`) preservando regras específicas do Battle Royale.

## 8. Validação Automatizada

- MainMenuClassic50AuditTest#function01_abyssRankThresholdsAnd64BitProgressPercent (verifica limiares 0/1200/153600/205824, payload de 69 bytes e clamp 100% sem overflow com 50.000.000 AP).
