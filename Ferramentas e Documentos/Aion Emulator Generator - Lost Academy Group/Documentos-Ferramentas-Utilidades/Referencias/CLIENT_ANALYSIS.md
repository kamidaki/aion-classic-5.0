# CLIENT_ANALYSIS.md — Engine de Análise do Cliente (`eg-client-parser`)

A engine é totalmente independente da interface gráfica e utiliza um **`ParserRegistry`** extensível (`trait ClientFormatParser`) onde novos formatos são registrados sem alterar o núcleo. Arquivos binários desconhecidos nunca são interpretados como XML ou texto (`ArtifactKind::UnknownBinary` com magic hex + entropia de Shannon).

## Formatos Suportados Nativamente em Rust + C ABI

| Formato | ID no Registro | Implementação & Validação |
|---|---|---|
| Aion `.pak` (Ofuscado & Plain ZIP) | `aion_pak` | Busca segura de EOCD (`AF B4 FA F9` ou `PK\x05\x06`), leitura do Central Directory sem substituição global de bytes, decifração XOR-32 via C ABI (`eg_pak_xor_prefix` com tabela de 1056 bytes em `comp_len & 0x3FF`), Stored/raw DEFLATE + verificação de tamanho e CRC-32 IEEE. |
| Aion Binary XML (`0x80`) | `aion_bxml` | Varint LEB128, string table UTF-16LE indexada por code-units de 16-bit (`idx * 2`), leitura na ordem validada: **texto (`flags & 1`) ANTES de atributos (`flags & 2`)** ANTES de filhos (`flags & 4`). |
| XML Texto / L10N Strings | `xml_text` | Remoção iterativa de BOM duplo UTF-16LE (`FF FE FF FE`), BOM simples, UTF-8 BOM, normalização de `encoding="utf-16"`, streaming via `quick-xml` e índice case-insensitive `<string><id>/<name>/<body>`. |
| Quest Dialog HTML (`0x81`) | `aion_quest_html_0x81` | Detecção de magic `0x81` e metadados de payload cifrado. |
| Animation Lists `.cab` | `aion_cab` | Validação de alinhamento 16 bytes (Twofish-128 ECB `bncl`). |
| Effects `.prt` / `.fxc` | `aion_fx` | Cabeçalho 15 bytes (`CRY`/`FXC`, versão, subtipo, contagem) + hash Aion FX CRC-32 (`init=0`, sem XOR final via `eg_crc32_aion_fx`). |
| Navigation Grid `*-path.dat` | `aion_path_dat` | Leitura de cabeçalho 128B e contagens de blocos de grafo/setores. |
| Binários PE32 / PE32+ | `pe_binary` | Inspeção de cabeçalhos, diretórios, seções, entropia e detecção automática de empacotamento/ofuscação. |
| Capturas PCAPNG (Porta 7777) | `pcapng` | Decifração de stream Aion Classic 5.0 (`S_KEY`, `STATIC_KEY` 64B, checksum `~raw_op`, censo de opcodes). |
| Configurações & Tabelas | `config_ini`, `csv_table` | Leitura de `cc.ini`, `.properties`, `.csv`. |

## Precedência Regional e Localizações

Detecta automaticamente `cc.ini` (`cc = 2` → `europe`), prioriza `data/europe/` sobre `data/` e descobre dinamicamente todas as localizações em `L10N/` (`ENG`, `ENU`, `DEU`, `FRA`, etc.).
