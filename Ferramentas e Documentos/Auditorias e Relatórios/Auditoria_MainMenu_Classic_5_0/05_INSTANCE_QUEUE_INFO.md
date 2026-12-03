# Auditoria Técnica Classic 5.0 — Função 05: Instance Queue Info

## 1. Identificação da Função

- **Função no Main Menu:** `Instance Queue Info`
- **Categoria UI:** `Contents`
- **Widget Oficial (`game_menu_dialog.xml`):** `menu_indun`
- **Status Final:** **100% Auditado, Corrigido, Validado e Sincronizado (Classic 5.0)**

## 2. Evidência Oficial do Cliente & Engenharia Reversa (REA / Ghidra)

- **REA Evidence ID:** `ev_e62f8d763fdb70cdf1711e3f91454ec8f7d8ac5b0272d19e37ed8e0c6ec5cea9`
- **Binário Analisado:** `bin64/Game.dll` (`SHA-256: 26dc343465c976c0c0cb81e5fe274811f5cb1ba090fcf7e44f3c7768defbe8e2`)
- **Arquivos BXML Oficiais do Cliente 5.0:**
  - `europe/World/client_instance_cooltime.xml`
  - `europe/World/client_instance_init.xml`
  - `europe/World/client_matchmaker.xml`
- **Endereços Virtuais (VAs) e Contratos Verificados no `Game.dll`:**
  - **S_INSTANCE_DUNGEON_COOLTIMES (0x008C) @ 0x18077CAF0..0x18077CB1D:** Header 9B + por jogador: [D objId][H validCount] + validCount * 22B ([D id][D 0][D remSec][H enterCount][H extra][H 0][D 0]) + [S name]
  - **C_MATCHMAKER_INFO (0x01AB / dec 0x00D9):** Registro, cancelamento e confirmação em filas de instâncias

## 3. Protocolo de Rede (CM / SM)

| Pacote | Opcode | Tamanho Wire | Descrição |
| :--- | :--- | :--- | :--- |
| `SM_INSTANCE_INFO` | `S 0x008C (140)` | `9 + player blocks` | Cooldowns e contagem de entradas de instâncias do jogador e grupo |
| `CM_INSTANCE_INFO` | `C 0x0183` | `8 bytes` | Consulta de cooldowns de instância |
| `CM_AUTO_GROUP` | `C 0x01AB` | `12 bytes` | Ações de matchmaker/fila de instâncias |

## 4. Arquitetura no Emulador (Código, XML/XSD e SQL)

### Arquivos Principais (GameForge — Referência)
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/network/aion/serverpackets/SM_INSTANCE_INFO.java`
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/network/aion/clientpackets/CM_INSTANCE_INFO.java`
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/network/aion/clientpackets/CM_AUTO_GROUP.java`
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/services/AutoGroupService.java`

### Dados Estáticos e Persistência (MySQL + SQLite HA)
- data/static_data/instance_cooltimes/instance_cooltimes.xml
- data/static_data/auto_group/auto_group.xml

## 5. Divergências Identificadas na Auditoria (incluindo EGM)

- **Overflow e sinal negativo em `SM_INSTANCE_INFO`:** `(int) (cooldown.getReuseTime() - now) / 1000` truncava para `int` **antes** de dividir por 1000, corrompendo cooldowns > 24 dias e permitindo valores negativos quando expirado.
- **Mapeamento de `enterCount` como `writeD` em vez de `writeH` + `writeH`:** Conforme `Game.dll 0x18077CAF0`, o registro de 22B usa `[H enterCount][H extraEnterCount][H 0][D 0]`.
- **NPE em `CM_INSTANCE_INFO`, `CM_AUTO_GROUP` e `AutoGroupService`:** Ausência de guarda `player == null` em `getSearchEntry`, `isSearching`, `cancelRegistration` e remoção não sincronizada em `removeSearchEntry`.

## 6. Correções Implementadas

- Corrigido `SM_INSTANCE_INFO` para calcular `(cooldown.getReuseTime() - now) / 1000L` em `long`, fazer clamp `[0, Integer.MAX_VALUE]` e serializar explicitamente `[D id][D 0][D remSec][H enterCount][H 0][H 0][D 0]`.
- Adicionadas guardas de `player == null` em `CM_INSTANCE_INFO`, `CM_AUTO_GROUP` e `AutoGroupService` (`isSearching`, `getSearchEntry`, `cancelRegistration`, `removeSearchEntry`).

## 7. Propagação nos 3 Game Servers

- **Fase 1 — GameForge (Referência):** 100% aplicado, testado (`MainMenuClassic50AuditTest.function05_instanceInfo22ByteEntryAndCooldownClamp`) e sincronizado.
- **Fase 2 — Remake:** 100% propagado e validado na suíte Remake.
- **Fase 3 — Battle Royale (Privado / Gitignored):** Propagado `CM_INSTANCE_INFO`; `CM_AUTO_GROUP` e `SM_INSTANCE_INFO` preservam `BrAutoGroupService` e modo vazio do Battle Royale.

## 8. Validação Automatizada

- MainMenuClassic50AuditTest#function05_instanceInfo22ByteEntryAndCooldownClamp (verifica entrada de 22B, clamp sem overflow de cooldown extremo e null-safety em `AutoGroupService.cancelRegistration`).
