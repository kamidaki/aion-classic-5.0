# Auditoria Técnica Classic 5.0 — Função 16: Macro

## 1. Identificação da Função

- **Função no Main Menu:** `Macro`
- **Categoria UI:** `Support`
- **Widget Oficial (`game_menu_dialog.xml`):** `menu_macro (atalho U)`
- **Status Final:** **100% Auditado, Corrigido, Validado e Sincronizado (Classic 5.0)**

## 2. Evidência Oficial do Cliente & Engenharia Reversa (REA / Ghidra)

- **REA Evidence ID:** `ev_e62f8d763fdb70cdf1711e3f91454ec8f7d8ac5b0272d19e37ed8e0c6ec5cea9`
- **Binário Analisado:** `bin64/Game.dll` (`SHA-256: 26dc343465c976c0c0cb81e5fe274811f5cb1ba090fcf7e44f3c7768defbe8e2`)
- **Arquivos BXML Oficiais do Cliente 5.0:**
  - `UI/macro_dialog.xml (slot_num="12")`
- **Endereços Virtuais (VAs) e Contratos Verificados no `Game.dll`:**
  - **C_ADD_MACRO / S_MACRO_LIST @ 0x1808C08C0:** Máximo oficial Classic 5.0: 12 slots (1..12) e XML limitado a 512 caracteres

## 3. Protocolo de Rede (CM / SM)

| Pacote | Opcode | Tamanho Wire | Descrição |
| :--- | :--- | :--- | :--- |
| `CM_MACRO_CREATE` | `C 0x0172` | `1B slot + String XML` | Cria ou sobrescreve macro do jogador |
| `CM_MACRO_DELETE` | `C 0x0173` | `1B slot` | Remove macro do slot |
| `SM_MACRO_LIST` | `S 0x00E7` | `Variável` | Envia todas as macros salvas no login |
| `SM_MACRO_RESULT` | `S 0x00E8` | `1 byte` | Resultado de criação/exclusão |

## 4. Arquitetura no Emulador (Código, XML/XSD e SQL)

### Arquivos Principais (GameForge — Referência)
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/model/gameobjects/player/Macros.java`
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/network/aion/clientpackets/CM_MACRO_CREATE.java`
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/network/aion/clientpackets/CM_MACRO_DELETE.java`
- `Código Fonte - Emulador/game-server-gameforge/src/com/aionemu/gameserver/dao/PlayerMacrosDAO.java`

### Dados Estáticos e Persistência (MySQL + SQLite HA)
- Tabela `player_macros` em `aion_gs.sql` e `schema_gs.sql`

## 5. Divergências Identificadas na Auditoria (incluindo EGM)

- **Falta de validação de slot (`1..12`) e limite de XML (`512` chars):** Um pacote manipulado podia gravar slots negativos/altos (`255`) ou XMLs gigantes no banco de dados.
- **Linha corrompida em `PlayerMacrosDAO` abortava o carregamento de todas as macros do personagem.**

## 6. Correções Implementadas

- Definidos `Macros.MAX_SLOTS = 12` e `Macros.MAX_XML_LENGTH = 512` com validação estrita em `Macros.add`, `CM_MACRO_CREATE` e `CM_MACRO_DELETE`.
- Adicionado tratamento `try/catch` por linha em `PlayerMacrosDAO.restore` para que uma entrada corrompida não interrompa o carregamento das demais macros.

## 7. Propagação nos 3 Game Servers

- **Fase 1 — GameForge (Referência):** 100% aplicado, testado (`MainMenuClassic50AuditTest.function16_macrosEnforceOfficialSlotAndXmlLengthBounds`) e sincronizado.
- **Fase 2 — Remake:** 100% propagado e validado na suíte Remake.
- **Fase 3 — Battle Royale (Privado / Gitignored):** 100% propagado (`Macros`, `CM_MACRO_CREATE`, `CM_MACRO_DELETE`, `PlayerMacrosDAO`) e validado no Battle Royale.

## 8. Validação Automatizada

- MainMenuClassic50AuditTest#function16_macrosEnforceOfficialSlotAndXmlLengthBounds (testa rejeição de slot 0, 13, null XML, truncamento para 512 chars e remoção).
