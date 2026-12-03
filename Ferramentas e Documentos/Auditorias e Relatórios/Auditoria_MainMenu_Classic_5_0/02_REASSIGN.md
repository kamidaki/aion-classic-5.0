# Auditoria Técnica Classic 5.0 — Função 02: Reassign

## 1. Identificação da Função

- **Função no Main Menu:** `Reassign`
- **Categoria UI:** `Character`
- **Widget Oficial (`game_menu_dialog.xml`):** `item_skill_enchant`
- **Status Final:** **100% Auditado, Corrigido, Validado e Sincronizado (Classic 5.0)**

## 2. Evidência Oficial do Cliente & Engenharia Reversa (REA / Ghidra)

- **REA Evidence ID:** `ev_e62f8d763fdb70cdf1711e3f91454ec8f7d8ac5b0272d19e37ed8e0c6ec5cea9`
- **Binário Analisado:** `bin64/Game.dll` (`SHA-256: 26dc343465c976c0c0cb81e5fe274811f5cb1ba090fcf7e44f3c7768defbe8e2`)
- **Arquivos BXML Oficiais do Cliente 5.0:**
  - `items/client_item_skill_enchant.xml`
  - `items/client_item_skill_enchant_cost.xml`
- **Endereços Virtuais (VAs) e Contratos Verificados no `Game.dll`:**
  - **C_ITEM_SKILL_ENCHANT (0x0107):** Solicitação de retune/reassign de skill de equipamento consumindo Kinah ou Quna (SM_QUNA code 0x15C)
  - **S_QUNA (0x011B):** Sincronização imediata de saldo Quna após reassign sem mensagem duplicada 1401574

## 3. Protocolo de Rede (CM / SM)

| Pacote | Opcode | Tamanho Wire | Descrição |
| :--- | :--- | :--- | :--- |
| `CM_ITEM_SKILL_REASSIGN` | `C 0x0107` | `Variável` | Solicita troca/re-sorteio da skill vinculada ao equipamento |
| `SM_UPDATE_PLAYER_ITEM` | `S 0x001D` | `Variável` | Atualiza `item_skill_id` e contagem de reassign no item |
| `SM_QUNA` | `S 0x011B` | `10 bytes` | Atualiza saldo Quna (`CODE_ITEM_SKILL_REASSIGN = 0x15C`) |

## 4. Arquitetura no Emulador (Código, XML/XSD e SQL)

### Arquivos Principais (GameForge — Referência)
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/services/item/ItemSkillService.java`

### Dados Estáticos e Persistência (MySQL + SQLite HA)
- data/static_data/items/item_skill_enchant.xml e item_skill_enchant.xsd
- Colunas de skill de item em `inventory` e tabela `account_quna`

## 5. Divergências Identificadas na Auditoria (incluindo EGM)

- **Remoção indevida de `buffSkill` ao desequipar item duplicado:** Ao desequipar um equipamento que concedia `buffSkill`, o serviço removia o efeito mesmo quando outro equipamento equipado ainda concedia a mesma skill.
- **Falta de trava de estado e concorrência no Reassign:** Faltavam verificações centralizadas `canReassign` (bloqueando jogador morto, em trade, loja privada ou durante shutdown) e sincronização `synchronized (player)` contra race condition de cliques rápidos.

## 6. Correções Implementadas

- Corrigido `ItemSkillService.onUnequip` para checar se outro equipamento equipado ainda concede o mesmo `buffSkill` antes de remover o efeito ativo.
- Adicionado `canReassign(Player)` (online, spawned, vivo, sem trade, sem loja privada, sem shutdown iminente) e exclusão mútua `synchronized (player)` no fluxo de Reassign.

## 7. Propagação nos 3 Game Servers

- **Fase 1 — GameForge (Referência):** 100% aplicado, compilado e validado na suíte GameForge.
- **Fase 2 — Remake:** 100% propagado (0 divergências) e validado na suíte Remake.
- **Fase 3 — Battle Royale (Privado / Gitignored):** 100% propagado (`ItemSkillService.java`) e validado no build Battle Royale.

## 8. Validação Automatizada

- Suíte completa GameForge (251/251), Remake (247/247) e Battle Royale validando compilação e regressão de `ItemSkillService`.
