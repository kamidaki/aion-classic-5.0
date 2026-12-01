# FASE 0 — Relatório Técnico de Auditoria e Planejamento
## Projeto: Aion Emulator Generator — Lost Academy Group

**Data da Auditoria:** 2026-11-30  
**Modo de Auditoria:** Somente Leitura (emulador original e cliente preservados sem modificações)  
**Ferramentas Utilizadas:** REA (Reverse Engineer Anything MCP), inspeção estática de diretórios/AST/POM/XML/PE, inventário estático de 268 scripts Python.

---

## 1. Ambiente e Toolchain Validados

| Componente | Versão / Localização | Status |
|---|---|---|
| Rust / Cargo | `rustc 1.95.0` / `cargo 1.95.0` (`x86_64-pc-windows-msvc`) | Disponível |
| MSVC / C Compiler | Visual Studio 2022 Community (`VC`, `MSBuild`, Windows SDK) | Disponível |
| Java (JDK 25) | `C:\Program Files\Java\jdk-25.0.2` (25.0.2+10 LTS) | Disponível |
| Java (JDK 21) | `C:\Program Files\Java\jdk-21` (`JAVA_HOME` atual do Maven) | Disponível *(atenção: forçar JDK 25 ao compilar projetos Java 25)* |
| Apache Maven | `C:\apache-maven-3.9.9\bin\mvn.cmd` (3.9.9) | Disponível |
| Ghidra | `C:\tools\ghidra_12.1.4_PUBLIC` (863.93 MB, `analyzeHeadless.bat`) | Disponível |
| REA MCP / CLI | `C:\tools\rea` + servidor MCP `rea` | Ativo e verificado |
| Espaço Livre (`D:`) | 80.99 GB | Adequado para distribuição portátil |

---

## 2. Auditoria do Cliente Alvo (`D:\GameForge\aionclassic`)

### 2.1 Estrutura Geral
- **Binários 64-bit (`bin64/`):** `Game.dll` (31.75 MB), `Aion.bin` (6.36 MB), `CrySystem.dll` (8.08 MB), `Cry3DEngine.dll`, `CryAnimation.dll`, `CryEntitySystem.dll`, `CryPhysics.dll`, `gameforge_api64.dll`, `libcrypto-3-x64.dll`, `beecrypt64.dll`, `CEF/aioncefprocess.exe`.
- **Binários 32-bit (`bin32/`):** `Game.dll` (26.41 MB), `AION.bin` (4.25 MB), módulos CryEngine 32-bit correspondentes.
- **Configuração regional:** `cc.ini` contém `cc = "2"` (Europa — define precedência de arquivos `*_europe.xml` e `data/europe/`).
- **Dados (`data/`):** 302 arquivos `.pak`, 3 `.xml`, 1 `.sig`, 1 `.dmp` (`data/dump/tables.dmp`), 1 `.ini` (`data/dump/config.ini`). Subdiretórios: `items/`, `npcs/`, `skills/`, `Quest/`, `europe/`, `PC/`, `Strings/`, `world/`, `Gather/`, `goods/`, `guild/`, `gamedata/`, `func_pet/`, `dialogs/`, `animations/`, `flightpath/`, `faction/`, `system/`, `ui/`, etc.
- **Localizações (`L10N/`):** `DEU`, `ENG`, `FRA` (cada um com `<LANG>.pak`, `Data/Data.pak` ~84–88 MB, `Textures/Textures.pak`, `sounds/`).

### 2.2 Evidências Binárias Coletadas via REA (Reverse Engineer Anything)

| Binário | Arquitetura / Formato | Tamanho | SHA-256 | Evidências REA Observadas |
|---|---|---:|---|---|
| `bin64/Game.dll` | `pe32-plus` (`x86_64`) | 31,753,496 B | `26dc343465c976c0c0cb81e5fe274811f5cb1ba090fcf7e44f3c7768defbe8e2` | **Imports (`ev_d10bb8e7...`):** apenas 1 import estático (`kernel32.dll!lstrcpy`). **Exports (`ev_906b4d32...`):** 2 (`CreateGameInstance` @ `0x180757e30`, `CryModuleGetMemoryInfo` @ `0x18085bc60`). **TLS/Sections (`ev_290e5df1...`):** seção ofuscada `"vdzakmlo"` e `"   "`. **Certificado (`ev_f8480fdf...`):** PKCS#7 assinado por `NC Corporation`. **Entropia (`ev_8fc04dbf...`):** `5.091` global, com blocos de alta entropia (`>= 7.2`) em offsets `27.3–28.8 MB`. |
| `bin64/Aion.bin` | `pe32-plus` (`x86_64`) | 6,364,960 B | `ad113f945fb6a3f740ee238a84e579829f0af729c62ee7c1214af7e8c540817a` | **Imports (`ev_1e902bf4...`):** apenas 1 import estático (`kernel32.dll!lstrcpy`). **Entropia (`ev_bfc3b7c1...`):** `6.3634`, múltiplos runs >= 7.2. |
| `bin32/Game.dll` | `pe32` (`x86`) | 26,414,872 B | `13f83097e3fbd5f1859ae732157a2ce6b8c21086ee16ba0b7194f0dfe27aee70` | **Imports (`ev_34508623...`):** apenas 1 import estático (`kernel32.dll!lstrcpy`). |
| `bin64/CrySystem.dll` | `pe32-plus` (`x86_64`) | 8,079,136 B | `78bca8fb6a0067d52ffd151e3d2987bdaa534f7d7961afee1890fc56c3962224` | **Entropia (`ev_e405874b...`):** `6.3713`. |

**Conclusão Técnica Crítica (Risco R1):** Os binários `Game.dll` e `Aion.bin` do cliente oficial GameForge 5.0 possuem **proteção/empacotamento (IAT ofuscada + nomes de seções aleatórios tipo Themida/WinLicense/NCSoft)**. Portanto, o módulo `reverse-engineering` deve:
1. Executar detecção automática de empacotamento/ofuscação PE (seções anômalas, contagem mínima de imports, entropia por blocos) e sinalizar explicitamente quando o binário em disco está protegido;
2. Suportar tanto análise direta em Ghidra Headless quanto análise de dumps desempacotados (`Game_unpacked.dll` / binários de clientes sem packer) e correlação com evidências oficiais (tabelas CSV de opcodes / capturas PCAPNG).

---

## 3. Auditoria do Emulador Alvo (`game-server-gameforge`)

### 3.1 Estrutura Maven & Java 25
- **Parent POM:** `com.aionemu:aion-server:5.0.0` (`<maven.compiler.release>25</maven.compiler.release>`, UTF-8, `maven-compiler-plugin 3.14.1`, `maven-jar-plugin 3.5.1`).
- **Módulos do Ecossistema:** `commons`, `login-server`, `chat-server`, `game-server-gameforge` (além de perfis `remake` e `battleroyale`).
- **Layout `game-server-gameforge`:** `<sourceDirectory>src</sourceDirectory>`, `<testSourceDirectory>test</testSourceDirectory>`, `<finalName>game-server-LostAcademyGroup</finalName>`.
- **Recursos Java 25 confirmados em uso:** JEP 512 (`static void main()` sem `String[] args` em `GameServer.java:86`), compilação com `--release 25`, JUnit Jupiter 6.0.1, Quartz 2.5.2, Commons Lang3 3.22.0, HikariCP 7.0.2, FastJSON2 2.0.66, Logback 1.5.38.

### 3.2 Métricas Reais de Código-Fonte e Dados
- **Classes Java core (`src/`):** 2,511 arquivos em 19 pacotes raiz (`ai`, `cache`, `configs`, `controllers`, `dao`, `dataholders`, `geoEngine`, `instance`, `model`, `network`, `questEngine`, `restrictions`, `services`, `skillengine`, `spawnengine`, `taskmanager`, `utils`, `web`, `world`).
- **Handlers dinâmicos (`data/handlers/`):** 1,760 arquivos `.java`:
  - `quest/`: 1,168 handlers (`extends AbstractQuestHandler`)
  - `ai/`: 418 handlers (`@AIName(...) extends GeneralNpcAI`)
  - `admincommands/`: 69
  - `instance/`: 56 (`@InstanceID(...) extends GeneralInstanceHandler`)
  - `consolecommands/`: 37
  - `playercommands/`: 9
  - `zone/`: 3
- **Protocolo (`network/aion/`):**
  - `AionClientPacketFactory.java`: array `PacketInfo<?>[900]`, 250 classes `CM_*.java`, com registro de estados (`State.CONNECTED`, `State.AUTHED`, `State.IN_GAME`) e comentários indicando nomes nativos (`[C_USE_SKILL]`) e labels Ghidra (`FUN_14060eed0`).
  - `ServerPacketsOpcodes.java`: `ConcurrentHashMap<Class<? extends AionServerPacket>, Integer>`, 381 classes `SM_*.java`.
  - `Crypt.java`: `staticServerPacketCode = 0x65`, chave de sessão `(key ^ 0xCD92E451) + 0x3FF2CC87`, ofuscação S→C `(op + 0xC4) ^ 0xD4`, deofuscação C→S `((wire ^ 0x36) - 0xC4) & 0xFFFF`.
  - **Divergência Real Já Observada na Auditoria:** Comparando `AionClientPacketFactory.java` com `Opcodes Oficiais - Classic 5.0/opcodes_game_client_5.0.csv`, há divergências reais de mapeamento (ex.: `CM_ENTER_WORLD` registrado em `8` vs `24` (`0x0018`, wire `0x00EA`) na tabela oficial; `CM_TARGET_SELECT` em `31` vs `55`; `CM_USE_ITEM` em `37` vs `45`).
- **Static Data (`data/static_data/`):** 669 XMLs + 110 XSDs orquestrados por `static_data.xml` (`<import file="..." singleRootTag="true"/>`) com resolução regional por `country.code` (`2` → `_europe`) e carregados via JAXB em `DataManager.java`.

---

## 4. Auditoria dos 268 Scripts Python Existentes

Inventário completo registrado em `Documentos-Ferramentas-Utilidades/Ferramentas/python_parsers_inventory.md`. Principais algoritmos absorvidos para reimplementação nativa em Rust:
1. **Aion `.pak` (Obfuscated ZIP):** Assinaturas invertidas (`XOR 0xFF`: `AF B4 FC FB`, `AF B4 FE FD`, `AF B4 FA F9`, `AF B4 F9 F8`) + primeiros 32 bytes do payload comprimido XORed com tabela fixa de 1056 bytes no índice `compressed_size & 0x3FF`. Suporte dual para PAKs plain ZIP (`l10n/`).
2. **Aion BXML (`0x80`):** Varint LEB128 + tabela de strings UTF-16LE indexada por **unidades de 16-bit (`idx * 2`)** + ordem obrigatória **texto (`flags & 1`) ANTES de atributos (`flags & 2`)** ANTES de filhos (`flags & 4`) — evita o bug clássico que quebra 526/5.038 XMLs do Classic 5.0.
3. **Plain XML / L10N Strings:** Tratamento de BOM duplo UTF-16LE (`FF FE FF FE`), BOM simples (`FF FE`), UTF-8 BOM (`EF BB BF`), reescrita de `encoding="utf-16"`, lookup case-insensitive `<string><id>/<name>/<body>`.
4. **Encrypted Quest HTML (`0x81`), `.cab` (Twofish-128 ECB `bncl`), `.prt`/`.fxc` (`CRY`/`FXC`), `*-path.dat` e PCAPNG (porta 7777 com stream cipher + keyless resync).**
5. **Regras Semânticas Cliente → Emulador:** Precedência EU (`data/europe/`), gameplay `mask` vs wire `client_mask`, 25 ordinais de `PlayerClass` com inversão `cleric`/`priest`, `SLOT_MAP`, `attack_range * 1000`, skill `cooldown = delay_time // 100`, NPC `func_dialogs` (`10256` purchase), fórmula de heading `((floor((az+0.5)/3) - 30) % 120)`, SHA1 para `route_id` de walkers, proteção 3-way contra sobrescrita de customizações intencionais.

---

## 5. Referência de UX (`Publicador`) e Identidade Visual (`AION CLASSIC - BROWSER PORT`)

- **Padrões de UX aproveitados do `Publicador`:**
  - Paleta dark slate profissional (`#0A0F1A`, `#0D131F`, `#0F1624`, `#111927`, `#161F31`), bordas `#1E293B`, acentos ciano (`#22D3EE` / `#38BDF8`), esmeralda (`#34D399`), âmbar (`#F59E0B`), rosa/vermelho (`#F43F5E`).
  - Sidebar fixa à esquerda com cabeçalho de marca, itens de navegação com badges numéricos reais e indicadores inferiores (`0% CPU Idle`, `Somente Leitura / Aprovação Explícita`).
  - TopBar com pills de status clicáveis (Cliente, Emulador, Ghidra, Gemini AI) e ações contextuais.
  - Split Diff Viewer lado a lado (texto linha-a-linha + metadados SHA-256/hex para binários).
  - Barra de pipeline transacional por etapas + Modal de Autorização Explícita + modo Simulação (Dry-Run).
- **Assets Originais Reutilizados de `D:\AION CLASSIC - BROWSER PORT\Compilação Final\frontend\`:**
  - `favicon.ico` (ícone do executável Windows via `winresource`)
  - `assets/logo.png` (512×512 — logo metálica oficial exibida na janela e sidebar)
  - `assets/icons/favicon-32x32.png`, `logo-192x192.png`, `apple-touch-icon.png`

---

## 6. Decisões Arquiteturais Adotadas

1. **Workspace 100% Rust + Camada Nativa C ABI (`eg-native`) + Scripts Java Ghidra:**
   - **GUI:** Pure Rust com `eframe`/`egui` + `egui_extras`, renderização estritamente orientada a eventos (**0% CPU em idle**, sem loops de polling), executável nativo único sem dependência de WebView2/Node.js, contendo modo GUI e modo CLI (`--cli`) no mesmo binário.
   - **C ABI (`native/`):** Biblioteca C compacta (`eg_native.c`) compilada via `cc` para decifração XOR de alta velocidade de buffers PAK, CRC32 IEEE e scanner binário RIP-relative PE64 para strings `S_*`/`C_*`, com contrato FFI seguro e testes unitários.
   - **Análise Java 25 (`emulator-analyzer/`):** Parser AST real com `tree-sitter` + `tree-sitter-java` (compreendendo recursos Java 25) combinado com integração `javac`/`mvn` para validação de compilação.
2. **Arquitetura em 3 Camadas para Geração de Emuladores:**
   - `Universal Engine` (análise, diff, correção transacional, geração e validação);
   - `Game Version Profiles` (constantes de criptografia, fórmulas de opcodes, mapeamentos de versão Aion Classic 5.0 e extensível a qualquer outra versão);
   - `Emulator Architecture Templates` (convenções modulares Java 25 Maven reproduzindo `aion-server`/`game-server-gameforge` sem cópia cega).
3. **Separação Estrita Distribuição vs Runtime (Ghidra & Persistência):**
   - `Produto Compilado/ghidra/` armazena a distribuição gerenciada do Ghidra + scripts de análise (somente leitura durante execução);
   - `Produto Compilado/runtime/` armazena projetos Ghidra gerados, banco SQLite, cache de hashes, backups e logs, permitindo retomada e invalidação seletiva por SHA-256.

---

## 7. Riscos e Limitações Documentados

| ID | Risco / Limitação | Mitigação Implementada |
|---|---|---|
| **R1** | `Game.dll` e `Aion.bin` oficiais vêm protegidos/empacotados (1 import `lstrcpy`, seções ofuscadas) | Pré-scanner PE detecta proteção automaticamente, alerta o operador com evidências REA/entropia, aceita dumps desempacotados e correlaciona CSVs oficiais/PCAPNG. |
| **R2** | `JAVA_HOME` global da máquina aponta para JDK 21 enquanto emulador exige Java 25 | Módulo `integrations` detecta automaticamente `jdk-25*` em `C:\Program Files\Java` ou runtime portátil em `Produto Compilado/runtime/jdk`, sobrescrevendo `JAVA_HOME` apenas no subprocesso Maven/javac. |
| **R3** | Dados ausentes no cliente (HP/nível/rank/drops/ataque de NPCs, `respawn_time`) | Diff Engine e Static Data Engine nunca fabricam ou sobrescrevem atributos exclusivos do servidor; sinalizam campos exclusivos como `INFORMATIONAL` / `IntentionalCustom`. |
| **R4** | Arquivos XML gigantes (`client_items.xml` ~220 MB, `item_templates.xml` ~58 MB) | Streaming XML com `quick-xml` e concorrência controlada (`rayon` com limite configurável de threads) evitando explosão de RAM. |
| **R5** | Proteção de credenciais e repositório Git pai (`D:\AION CLASSIC 5.0 - EMULADOR`) | `.gitignore` rigoroso na raiz do projeto, `.env` nunca versionado, mascaramento obrigatório de `GEMINI_API_KEY` em logs/UI/relatórios, e nenhuma alteração nos arquivos originais do emulador durante auditorias. |
