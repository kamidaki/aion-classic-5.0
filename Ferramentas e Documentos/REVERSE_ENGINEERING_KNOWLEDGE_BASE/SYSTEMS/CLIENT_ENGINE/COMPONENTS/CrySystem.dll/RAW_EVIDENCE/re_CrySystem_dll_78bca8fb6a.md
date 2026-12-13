# Relatório de Engenharia Reversa — CrySystem.dll

- **Sessão:** `re-234fee50b7be498da3d7393577ed7dc7`
- **Arquivo:** `\\?\D:\GameForge\aionclassic\bin64\CrySystem.dll`
- **SHA-256:** `78bca8fb6a0067d52ffd151e3d2987bdaa534f7d7961afee1890fc56c3962224`
- **Tamanho:** 8079136 bytes
- **Arquitetura:** `x86_64` (PE64=true)
- **Entropia Global:** `6.3713`
- **Protegido/Empacotado:** `true`
- **Ghidra Executado:** `false` (versão `12.1.4`)
- **Totais Extraídos:** funções=0, símbolos=0, strings=0, xrefs=0, structs=0, call_edges=0, decompiled_fns=0, packet_flows=0, opcodes=0

> **Limitação de Empacotamento:** Binário 'CrySystem.dll' está protegido/empacotado em disco (Seção PE com nome anômalo/ofuscado: '   ' (entropia 6.32); Seção PE com nome anômalo/ofuscado: 'uacpcrod' (entropia 6.23); Seção PE com nome anômalo/ofuscado: 'rsxihxgf' (entropia 3.84); Seção padrão '.text' ausente (indício de packer/protetor); Tabela de imports extremamente reduzida (110 bytes) para binário de 8079136 bytes (IAT possivelmente protegida)). Ghidra Headless foi pulado automaticamente para evitar resultados incompletos; forneça um dump desempacotado ou utilize correlação PCAP/CSV/Java AST.

## Avisos e Evidências de Proteção
- Binário 'CrySystem.dll' apresenta indícios de proteção/empacotamento: Seção PE com nome anômalo/ofuscado: '   ' (entropia 6.32); Seção PE com nome anômalo/ofuscado: 'uacpcrod' (entropia 6.23); Seção PE com nome anômalo/ofuscado: 'rsxihxgf' (entropia 3.84); Seção padrão '.text' ausente (indício de packer/protetor); Tabela de imports extremamente reduzida (110 bytes) para binário de 8079136 bytes (IAT possivelmente protegida)
- Para extração completa de funções e opcodes internos, recomenda-se fornecer também um dump desempacotado ou tabela de opcodes no perfil.

## Seções PE
| Seção | VirtualAddr | RawSize | Entropia |
|---|---|---:|---:|
| `   ` | `0x1000` | 2895872 | 6.3222 |
| `.rsrc` | `0x2C4000` | 52736 | 4.4952 |
| `.idata  ` | `0x2D1000` | 512 | 0.8175 |
| `uacpcrod` | `0x2D2000` | 5001216 | 6.2262 |
| `rsxihxgf` | `0x797000` | 512 | 3.8405 |
| `.pdata` | `0x798000` | 99840 | 6.2656 |
| `.taggant` | `0x7B1000` | 8704 | 3.6899 |
