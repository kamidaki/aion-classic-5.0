# Inventário Documentado dos Scripts Python Existentes (Auditoria FASE 0)

**Fontes Auditadas (Somente Leitura):**
1. `D:\AION CLASSIC 5.0 - EMULADOR\Ferramentas e Documentos\Programas e Automações\Ferramentas Python` — 80 `.py` (171 arquivos totais)
2. `D:\AION CLASSIC 5.0 - EMULADOR\Ferramentas e Documentos\Programas e Automações\parsersXML` — 172 `.py` + 7 `.cs` legados (416 arquivos totais)
3. `D:\AION CLASSIC 5.0 - EMULADOR\Ferramentas e Documentos\Programas e Automações\scratch` — 16 `.py` (39 arquivos totais)

**Total Auditado:** **268 scripts Python** analisados estaticamente (nenhum executado).

---

## 1. Matriz de Formatos e Algoritmos Canônicos Reaproveitados em Rust

| Formato | Script Canônico de Referência | Algoritmo / Especificação Validada | Armadilha Legada Evitada |
|---|---|---|---|
| **Aion `.pak` (Obfuscated ZIP)** | `Ferramentas Python/aion_pak.py`, `teste_harpa_58.py` | Assinaturas ZIP invertidas (`XOR 0xFF`: `AF B4 FC FB`, `AF B4 FE FD`, `AF B4 FA F9`, `AF B4 F9 F8`). Primeiros `min(32, comp_len)` bytes do stream comprimido XORed com tabela fixa de 1056 bytes a partir de `comp_len & 0x3FF`. Suporte a método `0` (stored) e `8` (raw DEFLATE). | `aion_unpak.py` faz replace global de bytes e corrompe streams DEFLATE. |
| **Plain ZIP `l10n` PAK** | `scratch/rebuild_data_pak.py` | ZIP padrão não ofuscado (assinatura `PK\x03\x04`) usado em pacotes de localização como `l10n/BRA/Data/Data.pak`. | Tratar todo `.pak` como ofuscado falha em arquivos plain ZIP. |
| **Aion BXML (`0x80`)** | `Ferramentas Python/aion_bxml.py`, `teste_harpa_58.py` | Magic `0x80`, LEB128 varint para comprimento da string table em bytes, strings UTF-16LE terminadas em `0x0000` indexadas por **code unit UTF-16 (`idx * 2` bytes)**. Ordem recursiva obrigatória: `tag_idx`, `flags`, **se `flags & 1` texto**, **se `flags & 2` atributos**, **se `flags & 4` filhos**. | Ler atributos antes de texto quebra 526/5.038 XMLs do Classic 5.0. |
| **XML Texto / Strings L10N** | `parsersXML/common_bxml.py`, `normalize_xml_dual_language.py`, `scratch/check_tags.py` | Detecção de BOM duplo UTF-16LE (`FF FE FF FE`), BOM simples (`FF FE`), UTF-8 BOM (`EF BB BF`), normalização de declaração `encoding="utf-16"` → `utf-8`, índice case-insensitive `<string><id>/<name>/<body>`. | BOM duplo quebra decodificadores simples. |
| **Quest Dialog HTML (`0x81`)** | `Ferramentas Python/aion_dialogo_quest.py` | Magic `0x81`, 1 byte seed + payload XORed com chave de 256 bytes por arquivo; plaintext UTF-16LE XML com BOM. | Tratar como HTML puro produz lixo binário. |
| **`.cab` Animation Lists** | `Ferramentas Python/aion_cab.py` | Twofish-128 ECB com chave fixa `28815719feef89c36a75ff384e60be03`, header `bncl` (`0x6C636E62`), registros de 200 bytes. | — |
| **`.prt` / `.fxc` & Índices FX** | `Ferramentas Python/aion_fx.py` | Header 15B (`CRY`/`FXC`, version=2, sub, count); hash CRC-32 `0xEDB88320` em `UPPERCASE` com `init=0` e **sem XOR final**. | CRC-32 padrão IEEE gera hashes incompatíveis com `namelist_*.index`. |
| **Navigation `*-path.dat`** | `Ferramentas Python/pathdat/pathdat_50.py` | Header 128B, blocos de grafos de navegação + setores 16m×16m (32×32 células de 0.5m) com tipos 0..16. | Mapas `310050000`, `330040000`, `800050000` possuem 512m reais apesar de `world_size=1024`. |
| **PCAPNG Porta 7777** | `Ferramentas Python/aion_pcap.py` | Frame `[u16 len][body]`; `S_KEY` cleartext (`len=11`, `seed @ +7`); key schedule `((seed - 0x3FF2CC87) ^ 0xCD92E451) ^ 0x87546CA1_00000000`; stream cipher reversa com `STATIC_KEY` 64B; header decifrado `[u16 raw_op][u8 dir (101/111)][u16 ~raw_op]`; C→S `((raw ^ 0x36) - 0xC4) & 0xFFFF`, S→C `((raw ^ 0xD4) - 0xC4) & 0xFFFF`. | `decode_50_packets.py` assume Blowfish erroneamente. |
| **PE64 `Game.dll` `S_*` Scanner** | `Ferramentas Python/gamedll_s_opcodes.py` | Mapeamento RVA via seções PE, localização de strings `S_[A-Z0-9_]{2,48}\0`, busca por instruções `LEA reg, [RIP+rel32]` (`[48|4C] 8D [05|0D|15|1D|25|2D|35|3D]`) e atribuição imediata de opcode `< 0x400` em janela `+7..+24` bytes. | Binários empacotados requerem dump em memória para recuperação completa. |

---

## 2. Regras de Mapeamento Semântico Cliente ↔ Emulador Extraídas

1. **Precedência Regional (EU `cc=2`):** `data/europe/Items/client_items.xml` prevalece sobre `data/items/client_items.xml`; `goodslists_europe.xml` e `data/europe/Npcs/` prevalecem sobre base.
2. **Itens (`item_templates.xml`):**
   - Identidade: `server/@cName.lower() == client/name.lower()` (detecta IDs reciclados entre versões).
   - Distinção crítica entre gameplay `mask` (`ItemMask.java`) e wire `client_mask` (`GENERAL_INFO`).
   - Restrições de classe (`restrict`/`restrict_max`, 25 ordinais): inversão obrigatória `cleric` ↔ `priest` nos ordinais 9 e 10.
   - `weapon_stats`: `attack_range * 1000` (m → mm), `attack_delay` → `attack_speed`.
   - Sistemas Classic 5.0: `decomposable_items`, `classic_item_systems`, `enchant_synergy`, `item_skill_sets`, `item_compose`, `item_upgrade`, `siel_anvil`, `siel_hammer`, `option_clear`, `global_trade`, `assembly_items`.
3. **Habilidades (`skill_templates.xml` & `skill_tree.xml`):**
   - `cooldown = delay_time // 100` (décimos de segundo), `casting_delay` → `duration`.
   - Aliases de tipos de efeito (`skillatkinstant→skillatk`, `amrmastery→armormastery`, etc.) e typos oficiais da NCsoft preservados (`client_bledingskill_combination.xml`, `ELEMENTALLIST`).
4. **NPCs, Diálogos e Comércio (`npc_templates.xml`, `npc_trade_list.xml`, `goodslists.xml`):**
   - Identidade via `n2id[client.desc.upper()] == server/@name_id`.
   - Campos ausentes no cliente (`level`, `maxHp`, `rank`, `rating`, `group_drop`, `attack`) **nunca** devem ser sobrescritos automaticamente.
   - `func_dialogs`: código `10256` (Purchase List Classic 5.0 substituiu `103` legado).
   - Taxas: `sell_price_rate = client // 10`.
5. **Missões (`quest_data.xml` & Handlers Java):**
   - Ordem estrita de elementos conforme `quest_data.xsd`; `minlevel_permitted=99` indica missão desativada/placeholder.
6. **Spawns & Walkers:**
   - Fórmula de heading validada (96.1% de precisão): `h = (floor((angles_z + 0.5) / 3) - 30) % 120`.
   - `route_id` de `waypoint.csv`: `SHA1(route_name.utf8).to_uppercase()`.
   - Isolamento de NPCs de Siege em `spawns/Sieges/`.
7. **Proteção contra Regressões (Diff 3-Way + Edição Cirúrgica):**
   - Preservar customizações intencionais do emulador, estilo de EOL (CRLF/LF), comentários XML e validar contra XSD antes da confirmação final.

---

## 3. Categorias de Scripts Inventariados

- **Core Binário (`Ferramentas Python/`):** 7 scripts (`aion_pak.py`, `aion_bxml.py`, `aion_cab.py`, `aion_fx.py`, `aion_dialogo_quest.py`, `extract_and_cleanup_all_paks.py`, `aion_unpak.py` [legado]).
- **Protocolo & PCAP (`Ferramentas Python/`):** 19 scripts (`aion_pcap.py`, `gamedll_s_opcodes.py`, `diff_pacotes_cliente.py`, etc.).
- **Navegação, Geodata & Spawns (`Ferramentas Python/` + `pathdat/`):** 21 scripts.
- **Diff & Patches Direcionados (`Ferramentas Python/`):** 9 scripts (`compara_dados.py`, `fix_50_*.py`).
- **Scanners de Memória Win32 & Inspeção (`Ferramentas Python/`):** 21 scripts (uso pontual de diagnóstico).
- **Pipelines de Assets/Modding (`Ferramentas Python/`):** 3 scripts (`teste_harpa_58.py`, `bard_skills_58.py`, `aion_exporta_fbx.py`).
- **Infraestrutura & Rebuilders Gen-2 (`parsersXML/`):** 172 scripts (4 core/backup, 12 `rebuild_50_*`, 15 `sync_50_*`, 20 sistemas Classic 5.0, ~78 patchers/geradores, 13 auditores/validadores, 11 normalizadores bilingues EN/PT-BR, 19 Gen-1).
- **QA de Tradução & Empacotamento L10N (`scratch/`):** 16 scripts.

---

## 4. Dependências e Limitações Encontradas nos Scripts Originais

- **Dependências principais:** stdlib Python + `lxml` (75 scripts), `Pillow` (5), `numpy` (2), `pyshark`/`scapy`/`blowfish` (legado), `javac` (1), `dumpcap` (1).
- **Limitações mapeadas:** 47 scripts possuem caminhos hardcoded pré-reorganização de pastas; 13 scripts de memória possuem PID hardcoded; implementações Gen-1 possuem bugs de máscara/skills; 5 HTMLs de campanha oficiais da NCsoft possuem tags malformadas.
- **Decisão:** Todo o motor principal de parsing e auditoria é implementado nativamente em Rust (`eg-client-parser`, `eg-static-data-engine`, `eg-protocol-engine`), mantendo um adaptador isolado por subprocesso (`eg-integrations`) caso o operador deseje acionar utilitários externos com contratos JSON explícitos.
