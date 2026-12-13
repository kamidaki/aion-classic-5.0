# Relatório de Engenharia Reversa — Game.dll

- **Sessão:** `re-7545088696214bd2b150b3bc594ae13b`
- **Arquivo:** `\\?\D:\GameForge\aionclassic\bin64\Game.dll`
- **SHA-256:** `26dc343465c976c0c0cb81e5fe274811f5cb1ba090fcf7e44f3c7768defbe8e2`
- **Tamanho:** 31753496 bytes
- **Arquitetura:** `x86_64` (PE64=true)
- **Entropia Global:** `5.0910`
- **Protegido/Empacotado:** `true`
- **Ghidra Executado:** `false` (versão `12.1.4`)
- **Totais Extraídos:** funções=0, símbolos=0, strings=603, xrefs=0, structs=0, call_edges=0, decompiled_fns=0, packet_flows=0, opcodes=603

> **Limitação de Empacotamento:** Binário 'Game.dll' está protegido/empacotado em disco (Seção PE com nome anômalo/ofuscado: '   ' (entropia 4.83); Seção PE com nome anômalo/ofuscado: 'vdzakmlo' (entropia 5.54); Seção PE com nome anômalo/ofuscado: 'ixwinryb' (entropia 5.14); Seção padrão '.text' ausente (indício de packer/protetor); Tabela de imports extremamente reduzida (128 bytes) para binário de 31753496 bytes (IAT possivelmente protegida)). Ghidra Headless foi pulado automaticamente para evitar resultados incompletos; forneça um dump desempacotado ou utilize correlação PCAP/CSV/Java AST.

## Avisos e Evidências de Proteção
- Binário 'Game.dll' apresenta indícios de proteção/empacotamento: Seção PE com nome anômalo/ofuscado: '   ' (entropia 4.83); Seção PE com nome anômalo/ofuscado: 'vdzakmlo' (entropia 5.54); Seção PE com nome anômalo/ofuscado: 'ixwinryb' (entropia 5.14); Seção padrão '.text' ausente (indício de packer/protetor); Tabela de imports extremamente reduzida (128 bytes) para binário de 31753496 bytes (IAT possivelmente protegida)
- Para extração completa de funções e opcodes internos, recomenda-se fornecer também um dump desempacotado ou tabela de opcodes no perfil.

## Seções PE
| Seção | VirtualAddr | RawSize | Entropia |
|---|---|---:|---:|
| `   ` | `0x1000` | 24518656 | 4.8298 |
| `.rsrc` | `0x1763000` | 4608 | 4.4301 |
| `.idata  ` | `0x1765000` | 512 | 1.2149 |
| `vdzakmlo` | `0x1766000` | 6628864 | 5.5414 |
| `ixwinryb` | `0x1DB9000` | 512 | 5.1365 |
| `.pdata` | `0x1DBA000` | 571904 | 6.5706 |
| `.taggant` | `0x1E46000` | 8704 | 3.6906 |
