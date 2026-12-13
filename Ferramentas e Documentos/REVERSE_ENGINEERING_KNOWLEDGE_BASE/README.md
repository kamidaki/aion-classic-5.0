# Base de conhecimento de engenharia reversa

Esta pasta mantém evidências verificáveis e pesquisáveis de REA, Ghidra e da análise binária já existente no Aion Emulator Generator. O histórico da conversa não é uma fonte de persistência.

## Antes de investigar

1. Consulte [MASTER_INDEX.md](MASTER_INDEX.md) e [KNOWLEDGE_CATALOG.json](KNOWLEDGE_CATALOG.json).
2. Procure por hash, sistema, nome/endereço de função, string e palavra-chave usando `tools/re_knowledge.py query`.
3. Execute `cache-check` com a identidade e o perfil da operação pretendida. Reutilize evidência suficiente; quando for parcial, solicite somente o campo ausente.
4. Leia a política de cobertura e as limitações da evidência citada.
5. Só então use REA/Ghidra. Exporte o bundle REA e importe-o na base assim que a análise terminar.

## Comandos

Execute na raiz do repositório com Python 3.10 ou mais recente:

```powershell
python "Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/tools/re_knowledge.py" status
python "Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/tools/re_knowledge.py" query "clima Oriel Poeta Inggison"
python "Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/tools/re_knowledge.py" query --function FUN_180001000
python "Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/tools/re_knowledge.py" ghidra-function --artifact "Ferramentas e Documentos/Patch final - Client 5.0/bin64/CryScriptSystem.dll" --address 180001000
python "Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/tools/re_knowledge.py" ghidra-register-project --artifact "<binário>" --system GAME_SERVER --project-dir "<diretório .rep/.gpr>" --program-name "<nome do programa>"
```

O SQLite FTS5 fornece busca textual local; as consultas exatas por SHA-256, endereço e nome complementam a busca textual. Membros de PAK e inventários de alta cardinalidade continuam disponíveis para consulta exata, sem duplicação no índice FTS. Não há embeddings configurados, então a busca semântica vetorial não é anunciada.

## Conteúdo

- `SYSTEMS/`: documentação separada por sistema e componente.
- `BINARY_DATABASE/`: inventário, hashes e evidência original recuperada.
- `GHIDRA/`: registro, exports consultáveis e referências aos projetos originais.
- `REA/`: registros, evidências, bundles importados, procedimentos e histórico.
- `CROSS_REFERENCES/`: índices globais consultáveis por entidade.
- `SEARCH_INDEX.sqlite3`: índice textual/exato regenerável pela ferramenta.
- `tools/re_knowledge.py`: migração, pesquisa, fingerprint/cache, importação REA e backup/restauração.

Os projetos Ghidra continuam no runtime existente do gerador, fora do Git; o catálogo registra ID, hash do conteúdo, caminho e backup. Os exports JSON e dossiers recuperáveis ficam versionados nesta base.
