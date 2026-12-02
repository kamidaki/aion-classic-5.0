# Aion-Version-Dll — Módulo Standalone de Conexão com Emulador & Hub de Customs (x64 & x86)

DLL nativa (`version.dll`) desenvolvida como proxy DLL de sistema para o cliente **Aion Classic 5.0 (Gameforge / Oficial)**.

> [!IMPORTANT]
> ### PAPEL ARQUITETURAL FUNDAMENTAL:
> 1. **Responsável pela Conexão Client-Emulador e Multi-GameServer**: A `version.dll` é a responsável exclusiva por conectar o cliente oficial ao emulador. Ela faz o **bypass dos sistemas oficiais de validação e autenticação** (NCSoft / Gameforge) e direciona todas as conexões de rede do cliente para o emulador local/privado (`127.0.0.1:2106`, `127.0.0.1:7777`, `7778`, `7779`).
> 2. **Hub Homologado de Customizações ("Customs")**: A `version.dll` é o componente arquitetural correto, modular e seguro para implementação de funcionalidades personalizadas e ajustes no cliente sem alterar os binários originais da CryEngine.
> 3. **Independência Completa**: Opera de maneira 100% autônoma e independente, sem qualquer dependência de bibliotecas externas de serviço e sem necessidade de infraestrutura WebSocket.
> 4. **Isolamento e Compatibilidade Multi-GameServer**: Toda alteração na `version.dll` deve ser arquitetada pensando sempre no funcionamento em conjunto com cada GameServer isoladamente (`game-server-gameforge`, `game-server-remake`, `game-server-battleroyale`), garantindo que uma alteração não cause mau funcionamento em outros servidores.

---

## Recursos e Funcionalidades

### 1. Conexão No-IP Oficial & Bypass de Validação de Servidor
* Permite que o cliente oficial conecte-se a servidores locais (`127.0.0.1`) ou privados sem erros de autorização (`No game server is available to the authorization server (6)`).
* **Hooks de Rede (WinSock)**:
  * `zzinet_ntoa`: Registra os endereços IP candidatos recebidos na lista de servidores (`SM_SERVER_LIST`) no pool dinâmico thread-safe `s_candidateIps`.
  * `zzlstrcpynA`: Substitui dinamicamente o IP para `"70.5.0.18"` durante a validação interna do cliente no `game.dll`, mantendo a integridade do fluxo sem alterar arquivos `hosts`.
  * **Preservação de Múltiplos GameServers**: O pool de candidatos `s_candidateIps` não é esvaziado prematuramente dentro de `zzlstrcpynA`, permitindo que os 3 GameServers (GameForge, Remake e BattleRoyale) sejam validados simultaneamente.
  * **Proteção de Boot do LoginServer**: A verificação `IsCandidateGameServerIp` é condicionada à presença de candidatos já deserializados de `SM_SERVER_LIST` (`s_candidateIpCount > 0`), impedindo que o argumento de inicialização do cliente (`-ip:127.0.0.1`) seja sequestrado no boot, prevenindo o erro *"Não tem servidor de autenticação disponível"*.
  * `zzconnect`: Conecta diretamente ao IP e porta requisitados, interceptando portas 80/443 para redirecionamento ao webshop local (`127.0.0.1:8080`) e redefinindo o pool de candidatos ao conectar no mundo.
  * `zzgethostbyname`: Redireciona domínios oficiais (`plaync`, `ncsoft`, `gameforge`) para `127.0.0.1`.

### 2. Desbloqueio Gráfico em Alta Resolução (4096×4096)
* Remove as travas de resolução padrão do `crysystem` (1920×1200 e 2560×1600), liberando todas as opções gráficas (sombras, água, efeitos) em resoluções Ultrawide e 4K.
* `shader_fix`: Corrige flickering e artefatos de renderização com placas NVIDIA e AMD sob DirectX 9 / DXVK.

### 3. Estabilidade e Compatibilidade Windows 10/11 (x64)
* **Fix de Stack 64-bit e VEH**: Estabiliza a execução do binário de 64 bits (`Aion.bin`) sob proteção Themida no Windows 11 (24H2+) através de hooks em `CloseHandle`, `RtlAddVectoredExceptionHandler`, `CreateFileA` e `LoadLibraryA`. O `Install64BitStackFix()` é aplicado em uma segunda transação Detours separada, mantendo o stub assembly `asmfix64::zzLoadLibraryA` na camada externa (alinhando `RSP` antes de encadear para o `zzLoadLibraryA` da `version.cpp` sem colisão na mesma transação).
* **Afinidade de CPUs de Alto Desempenho (32+ Threads)**: Limita de forma segura a máscara de afinidade em processadores com 32 ou mais núcleos lógicos, prevenindo travamentos conhecidos da CryEngine legada.

### 4. Injeção Dinâmica de Idioma (PT-BR) e Bypass de Região
* Varre dinamicamente todas as sub-regiões de memória comitadas das seções PE (`VirtualQuery` iterativo) nos módulos carregados (`Aion.bin` pós-unpack, `CrySystem.dll`, `XRenderD3D9.dll`, `CryFont.dll`, `CryMovie.dll`, `CrySoundSystem.dll`, `Game.dll`, etc.) e injeta o suporte ao idioma `BRA` de forma síncrona logo no carregamento via `LoadLibraryA/W/Ex`.
* Contorna as verificações de país 32-bit e 64-bit (`3B C1 0F 85 ... 83 FB FF 0F 84` e `3B C1 0F 85 ... 41 83 FE FF 0F 84`) e suprime caixas de diálogo de bloqueio de país (`"unavailable in your country"`).
* Normaliza argumentos de linha de comando (`-lang:BRA`, `-cc:2`, `-classic`, `-probability`, etc.).

### 5. Correções de Gameplay no Cliente 5.0 (Customs Homologadas)
* **Quna Balance Fix & Detecção Antecipada de GSID (`quna_fix.h`)**: Intercepta pacotes de saldo de Quna recebidos do emulador e detecta antecipadamente o `GSID` em `SM_VERSION_CHECK` (`wire 0x0010`) para habilitar regras específicas por servidor já na tela de criação de personagem.
* **Siel Hammer Fix (`siel_hammer_fix.h`)**: Evita o travamento do diálogo de desmonte e cancelamento de progresso de quebra de itens (`DlgItemCrushResult`).
* **Telemetria HWID Anti-Abuso (`hwid_collector.h`)**: Envia identificadores de hardware (MAC, serial de volume, MachineGuid) ao `HardwareTelemetryServer` (`LoginServer:2107`) para suportar o limite diário de criação automática de contas.
* **FreeFly Global (`g_freefly = 1`)**: Habilita voo irrestrito em conjunto com a autorização server-side nos 3 GameServers.
* **AION Look Static-Data Shop Unificado (`battle-royale/shop/aionlook_shop_fix.h`)**: Substitui o catálogo web externo pelo catálogo estático unificado de 5 abas (`Skins`, `Stigmas`, `Candies`, `Pets`, `Foods & Scrolls`) carregado exclusivamente de `/data/static_data/aion_look_shop/` com rotação determinística de 12h em `America/Sao_Paulo` e exclusividade dinâmica de 3 meses do Daeva Pass via `SM_AIONLOOK_SHOP_LIST` (`0x1E2`), ocultando imediatamente `HOME`, `AION Shop`, `+` (comprar Quna) e `Bulk Purchase` já na abertura (`OnShow` + `UpdateTopBarLayout`) em todos os servidores (`Class/Faction Change` oculto apenas no Battle Royale). Libera **Modify Appearance** e **Change Gender** em qualquer mapa (patch da verificação Sanctum/Pandaemonium em `0x31493C`), exibe contagem regressiva ao vivo por extenso da rotação de 12h (`AionLookTile1/2::SetItem` + `PurchasePopup::SetItem` + ticker de 1s na thread de UI) e inclui dedup de 300 ms em `NP_Purchase`.
* **Sincronização de Daeva Pass Standard-Only (`battle-royale/sync/daevapass_sync.h`)**: Intercepta `SM_DAEVAPASS_SYNC` (`0x1E5` / wire `0x27D`), atualiza dinamicamente em memória as tabelas `BattlePassSeason`, `BattlePassReward` (zerando incondicionalmente slots Premium/Unlock), `ScheduledMissionEvent` e `ScheduledMissionAction` com textos localizados ENG/BRA a partir das 12 temporadas mensais de `/data/static_data/battle_pass/`, e percorre recursivamente toda a árvore de widgets de `DlgBattlePass` (`UIWidget::GetChildren` vtable `+0x2F8`) em `DlgBattlePass::Refresh` para ocultar e desabilitar todos os elementos Premium/monetização (`btn_open_advanced`, `STR_DEVAPASS_DIALOG_UNLOCK_ACTIVATION`, `reward_list_p`, `buy_level_popup_btn`, `buy_personalpass_popup_btn`, `bp_charge`, `end_buypass_*`, `bp_tab_2..6` e popups de compra) em todos os 3 GameServers.
* **Sincronização de Templates e L10n (`battle-royale/sync/br_template_sync.h`)**: Aplica nomes de itens/NPCs coerentes com o idioma do cliente (`-lang:ENG` / `-lang:BRA`) em todos os servidores, restringindo o override de nível mínimo Lv1 exclusivamente ao Battle Royale e sincronizando `BrApplyServerCapabilities(flags)` antes de `BrOnServerActivated()` com `BrApplyChatInputLock` imediato.
* **Gás Volumétrico de Fumaça Negra Oficial (`battle-royale/hud/br_black_smoke_tex.h` + `battleroyale_hud.h`)**: Extrai sob demanda (1× por ciclo de dispositivo D3D9, <200 KB de leitura, zero DLLs extras e zero arquivos avulsos em disco) a textura oficial `deva_fountainwave01a.dds` (`A_E_Start01a.cgf`, `shiftspeedY = -0.20`) diretamente de `Objects/npc/event_object/deva/deva_Textures.pak`, decodifica DXT1 em memória e renderiza o gás do Battle Royale com 5 frentes concêntricas escalonadas, 3 dosséis horizontais sobre a zona tomada pelo gás, 4 cápsulas 3D ancoradas na câmera (mantendo raio interno livre de `7.5m` para combate legível) e vinheta/volutas na viewport + sombreamento no mapa `M`/`N`.
* **Limpeza Global de UI/HUD, Reflow Sem Buracos & Supressão de Pacotes (`battle-royale/hud/br_ui_cleanup.h`, `battle-royale/hud/aion_today_fix.h`, `battle-royale/hud/battleroyale_hud.h`, `battle-royale/restrictions/br_packet_suppress.h`)**:
  * **Global (todos os 3 GameServers):** remove `AION Today` (`0x17F` + bloqueio de `NavigateUrl`), `Use Level` (`0x17E`), `Change Channel` (`0x0EB`), `AION Shop` (`0x107`/`0x090`/`0x088`, `btn_web_shop`, `menu_quna`, `default_quna`, `item_shop`), botão `+` de comprar Quna (`DlgInventory`, `DlgAionLook`, `DlgBattlePass`), reorganiza dinamicamente sem espaços vazios os ícones do canto inferior direito (`DlgGameMenuBookmark::UpdateButtons`) e as seções do Game Menu (`DlgGameMenu::RebuildButtons`), restaura explicitamente `VISIBLE` + `ENABLED` em `default_exchange` e `default_highcraft` em GameForge/Remake (evitando estado acinzentado pós-BR validado via Ghidra em `0x180321dd0`), e suprime os respectivos pacotes `CM_*` (`0x0146`, `0x0147`, `0x01B0`, `0x018C`, `0x018D`, `0x0192`).
  * **Exclusivo Battle Royale (`GSID == 3`):** oculta e desabilita a classe **Bard** (`class_14`) em `harp_fix.h`, restringe a HUD inferior direita exclusivamente a **Daeva Pass**, **Aion Look** e **Game Menu** (mantendo `default_exchange` e `default_highcraft` estritamente ocultos no BR), mantém **Daeva Pass** ativo no Game Menu compactado, oculta **Extra Cube** (`inv_to_coin` + `DlgInventoryCoin`) e aba **Account Information** (`tabbtn_account_info`), desbloqueia digitação e envio de chat (`dlg`, `chat_input`, `chat_whisper`, `chat_emotion`, `chat_ime`) estritamente para contas `isStaff = true` mantendo o bloqueio para jogadores comuns, renderiza o painel transparente de Filas BR com **Ping/Online integrados** usando a fonte nativa TrueType registrada pelo `CryFont.dll` via textura D3D9 cacheada em `CUIGraphic::Begin2D` (Z-order estritamente **abaixo** de todas as janelas e tooltips) e suprime todos os pacotes `CM_*` removidos do servidor BR.

### 6. Modo Dual e Interoperabilidade WebPort (`-webPort`)
* **Detecção Automática de Modo**: O hook em `GetCommandLineA/W` detecta a presença da flag `-webPort` e expõe a função exportada `IsWebPortClient()` (ordinal 17).
* **Redirecionamento Gráfico Offscreen**: Intercepta `CreateWindowExA/W`, `ShowWindow` e `SetWindowPos` para forçar coordenadas `-32000, -32000` e estilo `SW_HIDE`, viabilizando captura headless sem janela na tela.
* **Preservação de Processo Hospedeiro Compartilhado**: Intercepta chamadas de saída limpa (`ExitProcess(0)` e `TerminateProcess(0)`) originadas por logout web ou timeout de rede, finalizando a thread chamadora (`ExitThread(0)`) sem derrubar o processo hospedeiro `Aion.bin`. Falhas anômalas (código != 0) são repassadas ao SO.
* **Encerramento Administrativo Seguro**: Exporta `RequestHostShutdown(UINT uExitCode)` (ordinal 18) para encerramento gracioso via chamadas RPC do orquestrador Node.js.
* **Preservação do Modo Windows Desktop**: Sem a flag `-webPort`, o cliente opera normalmente em modo janela/tela cheia com encerramento convencional.

---

## Validação Obrigatória com Evidências Oficiais (Ghidra & Wireshark)

> [!CAUTION]
> Toda alteração nesta DLL deve ser estritamente validada e comprovada:
> 1. **Ghidra**: Análise estática das rotinas do `Aion.bin` e `Game.dll` (PE32+ x64).
> 2. **Wireshark**: Análise das capturas de rede oficiais do Aion Classic Gameforge (`.pcap`).
> 3. **Imagens Comprobatórias**: Capturas de tela demonstrando o teste em execução real.
> 4. **Isolamento de Servidores**: Alterações que afetem GameServers são permitidas apenas para conectividade e comunicação de rede, nunca gameplay.

---

## Como Compilar

### Pré-requisitos:
* Visual Studio 2022 Community com as ferramentas de compilação C++ (v143).
* Pacote Microsoft Detours (restaurado automaticamente via NuGet).

### Comando Automatizado:
Execute o script `build.bat` na raiz do diretório do código-fonte:
```cmd
build.bat
```

Os binários compilados são gerados em:
* `src\x64\Release\version.dll` (64-bit)
* `src\Release\version.dll` (32-bit)

E sincronizados automaticamente para:
* `Ferramentas e Documentos\Patch final - Client 5.0\bin64\`
* `Ferramentas e Documentos\Patch final - Client 5.0\bin32\`
* Pasta do cliente Aion Classic (`%AION_CLIENT_DIR%\bin64` e `bin32`, quando definida).
