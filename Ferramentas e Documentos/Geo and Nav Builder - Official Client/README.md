# Geo & Nav Builder — Official Client (Grouped `.geo` + BANV v2 `.nav`)

Ferramenta oficial do ecossistema **Lost Academy Group** para extrair e compilar dados geográficos (**Geodata** em formato agrupado) e grafos de navegação 3D (**BANV v2**) diretamente a partir de clientes oficiais do Aion (Aion 4.8 Retail / Lost Academy e Aion Classic 5.0 EU) em **Java 25 LTS** — **100% nativo em Java, sem depender de Blender**.

---

## Sumário

1. [Arquitetura e Evolução (Sincronização 2026 + BANV v2)](#arquitetura-e-evolução-sincronização-2026--banv-v2)
2. [O que a Ferramenta FAZ e O que NÃO FAZ](#o-que-a-ferramenta-faz-e-o-que-não-faz)
3. [Pré-requisitos](#pré-requisitos)
4. [Como Compilar e Gerar os Arquivos](#como-compilar-e-gerar-os-arquivos)
5. [Parâmetros de Linha de Comando](#parâmetros-de-linha-de-comando)
6. [Onde Instalar e Configurar no Emulador](#onde-instalar-e-configurar-no-emulador)
7. [Especificação Técnica dos Formatos (`.geo` Agrupado e BANV v2 `.nav`)](#especificação-técnica-dos-formatos-geo-agrupado-e-banv-v2-nav)
8. [Créditos e Referências Técnicas](#créditos-e-referências-técnicas)

---

## Arquitetura e Evolução (Sincronização 2026 + BANV v2)

Esta versão incorpora integralmente todas as correções upstream de 2026 do `beyond-aion/aion-geobuilder` combinadas ao gerador nativo de arquivos `.nav` no formato binário **BANV v2** (totalmente compatível com `NavigationLoader` / `NavigationCodec` / `NavigationCache` do emulador):

1. **Correções de Geodata e Malhas (Commits 2026):**
   - Remoção de brushes com matriz de escala não uniforme e sem transformações degeneradas (`non-uniformly scaled brushes`, reduzindo entidades fantasma).
   - Omissão de portas fisicamente inalcançáveis (*unreachable doors*) e descarte automático de meshes sem entidades válidas.
   - Armazenamento de materiais de terreno em PNG otimizado com nomes consolidados (`<worldId[,...]>_materials.png` e `<worldId[,...]>.png`) e remoção de `oxipng` em PNGs já ótimos ou desabilitados (`-do`).
   - **Formato `.geo` agrupado por modelo (`210c7e6b8e` / `d218cc86c9`):** agrupa todas as instâncias de um mesmo `meshName` em um único cabeçalho `(meshName, entryCount)` e omite os 12 bytes de escala `(1, 1, 1)` quando o bit `0x80` do byte `type` está ativo — reduzindo o tamanho dos `.geo` em ~54% e acelerando o carregamento no `GeoWorldLoader`.
   - Tolerância segura para clientes sem `Levels/idabpro` e proteção explícita contra `brush.lst` truncado/corrompido (`BrushLstLoader`).
2. **Gerador Nativo BANV v2 (`BanvNavBuilder` + `BanvCodec`):**
   - Substitui integralmente o antigo formato de triângulos Recast (`data/nav/`) pelo formato canônico **BANV v2** em `out/navigation/<worldId>.nav`, com grade navegável em setores `32 × 32` células (`0,5 m` por célula, `16 m × 16 m` por tile), até múltiplas camadas verticais (*layers*) por tile, alturas `TERRAIN` / `OFFSET` / `EXACT`, conectividade 8-direções compactada em 4 bits por direção + links inter-tile, e mapa de `BlockedNodes` por objeto dinâmico (`(type, id)` -> índices de nós bloqueados para portas, casas, escudos e objetos colocáveis).
   - Suporte a modo seletivo via CLI (`-ng` para gerar apenas `.nav`, `-nn` para gerar apenas `.geo`, `-f` para sobrescrever saídas existentes).
3. **Zero dependência de Blender e Execução Paralela:**
   - Todo o pipeline roda diretamente na JVM lendo os `.pak` do cliente em modo somente leitura, compactando malhas em paralelo e emitindo diretamente `out/geo/` e `out/navigation/`.

---

## O que a Ferramenta FAZ e O que NÃO FAZ

### O que ela FAZ

- **Leitura direta dos pacotes do cliente (somente leitura):**
  - Suporta arquivos `.pak` em formato ZIP padrão e PAK ofuscado do Aion, aplicando prioridade automática de patch (`z_Level.pak` / `z_*.pak` sobre `Level.pak`).
  - Lê lista de mapas em `Data/World/World.pak` (`worldid.xml`) ou XML externo via `-w` (como `world_maps.xml` do emulador).
  - Lê materiais em `Data/Material/Material.pak` (`materials.xml`) e endereços de casas em `Data/Housing/Housing.pak` (`client_housing_address.xml`, opcional).
  - Lê dados de cada mapa em `Levels/<mapa>/`: `leveldata.xml`, `terrain/land_map.h32`, `mission_mission0.xml`, `brush.lst` / `brush.lstd` e `objects.lst`.
  - Lê malhas `.cgf` e `.cga` em `Levels/common/`, `Levels/idabpro/` (quando presente) e `Objects/`.
- **Geração de Geodata (`out/geo/`):**
  - `models.mesh`: geometria das malhas compactada e deduplicada com `materialId` e flags de colisão (`CollisionIntention`). Para portas (`Door`), extrai também a pose aberta no frame `999999` com sufixo `_state2`.
  - `<worldId>.geo`: instâncias agrupadas por modelo no formato otimizado com bit `0x80` de escala unitária omitida.
  - `<worldId[,...]>.png`: heightmaps de terreno em PNG 16-bit escala de cinza (deduplicados entre mapas com terreno idêntico e otimizados via `oxipng`).
  - `<worldId[,...]>_materials.png`: mapas de materiais de terreno em PNG 8-bit.
- **Geração de Navegação BANV v2 (`out/navigation/`):**
  - `<worldId>.nav`: container binário `BANV` v2 contendo setores de navegação em grade de `0,5 m`, conexões intra-tile e inter-tile, e índices de `BlockedNodes` para objetos dinâmicos (`Door`, `PlaceableObject`, `AbyssShield`, `TownObject`, `HousingBuilding`, etc.).

### O que ela NÃO FAZ

- **Não mistura clientes de versões diferentes:** arquivos `.geo` e `.nav` devem sempre ser gerados exclusivamente a partir do cliente correspondente à versão do emulador de destino (4.8 para Lost Academy 4.8; Classic 5.0 para Aion Classic 5.0).
- **Não edita arquivos do cliente nem gera XMLs do emulador:** opera estritamente em modo somente leitura sobre a pasta do cliente.
- **Não depende de Blender nem gera arquivos legados `data/nav/` ou `path.dat`.**

---

## Pré-requisitos

- **Java Development Kit (JDK) 21 ou superior** (recomendado **JDK 25 LTS**).
- **Apache Maven 3.9+** (para compilar, testar e montar `target/geobuilder.jar`, `target/lib/` e `target/oxipng/`).
- **Cliente oficial do Aion** correspondente à versão alvo em disco local (contendo `Data/`, `Levels/` e `Objects/`).

---

## Como Compilar e Gerar os Arquivos

### 1. Compilar e Executar Testes Unitários

Na pasta raiz desta ferramenta:

```powershell
mvn clean test package
```

O build gera em `target/`:
- `target/geobuilder.jar`
- `target/lib/` (dependências runtime: `recast-1.5.7`, `jdom2`, `jcommander`)
- `target/oxipng/` (binários `oxipng.exe` / `oxipng` para compressão lossless de PNGs)

### 2. Gerar Geodata (`.geo`) e Navegação BANV v2 (`.nav`)

```powershell
java -Xmx8G -jar target/geobuilder.jar "<caminho-do-cliente-aion>" -w "<caminho-para-world_maps.xml>" -o "./out"
```

### 3. Gerar Apenas `.geo` ou Apenas `.nav`

**Somente `.geo` (`out/geo/`):**
```powershell
java -Xmx8G -jar target/geobuilder.jar "<caminho-do-cliente-aion>" -w "<caminho-para-world_maps.xml>" -o "./out" -nn -f
```

**Somente `.nav` BANV v2 (`out/navigation/`) com poda BFS a partir dos spawns reais do servidor:**
```powershell
java -Xmx12G -jar target/geobuilder.jar "<caminho-do-cliente-aion>" -w "<caminho-para-world_maps.xml>" -s "<caminho-para-data/static_data>" -o "./out" -ng -f
```

**Mapas específicos (`-lvl`):**
```powershell
java -Xmx4G -jar target/geobuilder.jar "<caminho-do-cliente-aion>" -lvl 110010000 -lvl 120010000 -o "./out-parcial" -ng -f
```

> [!WARNING]
> **Cuidado ao usar `-lvl` ao gerar `.geo`:**
> `out/geo/models.mesh` conterá apenas as malhas referenciadas pelos mapas listados em `-lvl`. Use sempre uma pasta separada (`-o "./out-parcial"`) para não sobrescrever um `models.mesh` completo.

---

## Parâmetros de Linha de Comando

| Argumento | Obrigatório | Padrão | Descrição |
| :--- | :---: | :--- | :--- |
| `<client path>` | Sim | — | Diretório raiz do cliente oficial do Aion. |
| `-lvl` | Não | Todos os mapas | Restringe a geração aos IDs de mapa informados (pode ser repetido). |
| `-w` | Não | `worldid.xml` do cliente | Caminho para `world_maps.xml` do emulador ou `WorldId.xml` customizado. |
| `-o` | Não | `./out` | Pasta de destino (cria `geo/` e/ou `navigation/`). |
| `-ng`, `--no-geo` | Não | `false` | Pula a geração de arquivos `.geo`, `.png` e `models.mesh` (gera somente `.nav` BANV v2). |
| `-nn`, `--no-nav` | Não | `false` | Pula a geração de arquivos `.nav` BANV v2 (gera somente `.geo`, `.png` e `models.mesh`). |
| `-f`, `--force` | Não | `false` | Sobrescreve arquivos `.geo`, `.png` e `.nav` já existentes no destino. |
| `-s`, `--spawns` | Não | — | Diretório `data/static_data` do emulador (lê `spawns/`, `portals/portal_loc.xml` e `teleport_location.xml`) para poda BFS mantendo todos os componentes caminháveis alcançáveis a partir de spawns reais (com fallback seguro se o mapa não possuir seeds). |
| `-am` | Não | `false` | Gera todos os materiais de terreno em `*_materials.png`. |
| `-do` | Não | `false` | Desativa a otimização `oxipng` ao salvar os `.png` de terreno. |
| `-dc` | Não | `false` | Desativa a compactação de malhas em `models.mesh`. |
| `-ds` | Não | `false` | Desativa a ordenação de vértices/faces das malhas. |
| `-v` | Não | `false` | Ativa logs detalhados (*verbose*). |

---

## Onde Instalar e Configurar no Emulador

| Conteúdo Gerado | Destino no GameServer |
| :--- | :--- |
| `out/geo/*` (`models.mesh`, `*.geo`, `*.png`) | `data/geo/` |
| `out/navigation/*.nav` (BANV v2) | `data/navigation/` |

Configuração correspondente em `config/main/geodata.properties` (`GeoDataConfig.java`):

```properties
# Geodata (data/geo/)
gameserver.geodata.enable = true
gameserver.geodata.cansee.enable = true
gameserver.geodata.fear.enable = true
gameserver.geodata.npc.move = true
gameserver.geodata.materials.enable = true
gameserver.geodata.shields.enable = true

# Navegação BANV v2 sob demanda com Cache LRU + FFM (data/navigation/)
gameserver.navigation.enable = true
gameserver.navigation.directory = data/navigation
gameserver.navigation.lazy.enable = true
gameserver.navigation.cache.max_maps = 15
gameserver.navigation.cache.idle_unload_seconds = 300
```

---

## Especificação Técnica dos Formatos (`.geo` Agrupado e BANV v2 `.nav`)

### 1. Formato `.geo` Agrupado (`GeoWorldLoader`)

Cada `<worldId>.geo` armazena grupos sequenciais por modelo (big-endian):
- `meshName`: `uint16 length` + bytes ASCII
- `entryCount`: `uint16`
- Para cada uma das `entryCount` instâncias:
  - `pos`: `3 × float32` (`x, y, z`)
  - `rotation`: `9 × float32` (matriz 3×3)
  - `typeAndFlags`: `uint8` — bits `0..6` = `EntryType`; bit `7` (`0x80`) = `1` quando a escala é unitária `(1, 1, 1)` (omitida do stream), ou `0` seguido de `scale` (`3 × float32`)
  - `id`: `uint16` (identificador de porta, casa, cidade, evento ou objeto colocável)
  - `level`: `uint8`

### 2. Formato Binário BANV v2 (`<worldId>.nav` — `BanvCodec` / `NavigationCodec`)

Container big-endian compatível com decodificação zero-copy via **JDK 25 Foreign Function & Memory (`NavigationLoader`)**:

| Campo | Tipo | Descrição |
| :--- | :--- | :--- |
| `magic` | `byte[4]` | Assinatura ASCII `"BANV"`. |
| `version` | `int32` | Versão do formato (`2`). |
| `tileCount` | `int32` | Quantidade de tiles no mapa (`16 m × 16 m` cada). |
| `fingerprint` | `int64` | Assinatura de integridade dos dados geográficos de origem. |
| `payloadLength` | `int32` | Tamanho em bytes do payload codificado de setores. |
| `payload` | `byte[payloadLength]` | Varints/zigzag com `sectorCount`, `nodeCount`, setores (`UNIFORM` / `PARTIAL`, `RULE_OPEN`, `RULE_WHOLE_CENTIMETRES`, alturas `TERRAIN`/`OFFSET`/`EXACT`, links intra-setor 4-bit e links inter-tile em 16 bytes de borda). |
| `blockedCount` | `int32` | Quantidade de objetos dinâmicos que bloqueiam nós da malha. |
| `blockedEntries[i]` | `uint8 type`, `uint16 id`, `varint count`, `varint[count] nodeIds` | Índices dos nós bloqueados enquanto o objeto `(type, id)` estiver ativo na instância. |

---

## Créditos e Referências Técnicas

- **Upstream GeoBuilder:** [beyond-aion/aion-geobuilder](https://github.com/beyond-aion/aion-geobuilder)
- **Emulador Lost Academy / Aion Classic 5.0:** Lost Academy Group
- **Bibliotecas e utilitários:** [Recast4j](https://github.com/recast4j/recast4j) (voxelização de `Heightfield`/`CompactHeightfield` para BANV v2), [oxipng](https://github.com/shssoichiro/oxipng), JDOM2 e JCommander.
- **Bases técnicas de formato:** [PyFFI](https://github.com/niftools/pyffi) e [Cryengine-Converter](https://github.com/Markemp/Cryengine-Converter).
