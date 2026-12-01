# EMULATOR_GENERATOR.md — Geração Modular de Emuladores (`eg-emulator-generator`)

## 1. Arquitetura em 3 Camadas

1. **Universal Engine (`eg-emulator-generator`):** Motor agnóstico de versão que valida opções, instancia módulos Maven, gera arquivos Java 25, scripts de build e o manifesto `EVIDENCE_MANIFEST.json`.
2. **Game Version Profiles (`templates/version_profiles/*.json`):** Encapsula particularidades de cada versão do Aion (constantes `Crypt.java`, `staticServerPacketCode`, fórmulas XOR/offset, `country_code`, tamanho máximo de pacote `8192`, `class_count`).
3. **Emulator Architecture Templates (`templates/architectures/*.json`):** Reproduz as convenções modulares de `aion-server` / `game-server-gameforge` sem cópia indiscriminada.

## 2. Subsistemas Gerados (Java 25 / Maven Multi-Módulo)

- **Parent `pom.xml`** (`<maven.compiler.release>25</maven.compiler.release>`, UTF-8)
- **`commons/`:** `BasePacket` (little-endian + UTF-16LE), `EventBus` (Java 25 unnamed lambda parameter), `PropertyLoader`
- **`game-server/`:** `GameServer`, `Crypt` (parametrizado pelo `GameVersionProfile`), `AionConnection`, `AionClientPacket`, `AionServerPacket`, `AionClientPacketFactory`, `ServerPacketsOpcodes`, `CM_VERSION_CHECK`, `CM_TIME_CHECK`, `CM_ENTER_WORLD`, `SM_VERSION_CHECK`, `SM_TIME_CHECK`, `SM_KEY`, `PlayerClass` (25 ordinais Classic 5.0), `Player`, `NpcTemplate` (`record`), `AIEngine`, `QuestEngine`, `InstanceEngine`, `CombatService`, `World`, `DatabaseConfig`, `StaticDataRegistry`, `static_data.xml`, `gameserver.properties`, `ProtocolSelfTest`
- **`login-server/`:** `LoginServer`, `pom.xml`
- **`chat-server/`:** `ChatServer`, `pom.xml`
- **Build & Documentação:** `build.bat`, `build.sh`, `README.md`, `EVIDENCE_MANIFEST.json`

## 3. Rastreabilidade de Evidências vs Inferências

Todo arquivo gerado é listado em `EVIDENCE_MANIFEST.json` com:
- `OBSERVED_EVIDENCE` — valores derivados diretamente do cliente, `GameVersionProfile` ou auditoria de protocolo;
- `ARCHITECTURAL_TEMPLATE` — estrutura modular de projeto/infraestrutura;
- `INFERRED` — comportamentos base provisórios (ex.: fórmulas de combate ou IA padrão) claramente sinalizados como inferências até evidência específica.
