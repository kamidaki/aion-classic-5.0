# Integração REA

REA 6.8.0 está conectado no ambiente atual. A auditoria `binary_session` encontrou Ghidra 12.1.4 disponível no host Windows, mas nenhum binário estava aberto durante a migração. Assim, nenhuma operação nova de busca/decompilação foi executada para reconstruir os resultados antigos.

## Consultar antes de REA

Use [MASTER_INDEX](../MASTER_INDEX.md), [catálogo](../KNOWLEDGE_CATALOG.json), `query` e `cache-check` antes de qualquer operação REA. O registro de cada cache contém um fingerprint de escopo; uma correspondência por nome não basta.

## Preservar uma nova investigação REA

1. Depois de terminar a análise, exporte o bundle completo com `mcp__rea__export_evidence_bundle`, usando caminho absoluto novo em `REA/EVIDENCE_BUNDLES/`.
2. Importe o arquivo exportado e vincule-o ao binário local por SHA-256:

```powershell
python "Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/tools/re_knowledge.py" ingest-rea `
  --bundle "D:\AION CLASSIC 5.0 - EMULADOR\Ferramentas e Documentos\REVERSE_ENGINEERING_KNOWLEDGE_BASE\REA\EVIDENCE_BUNDLES\<bundle>.json" `
  --artifact "D:\AION CLASSIC 5.0 - EMULADOR\Ferramentas e Documentos\Patch final - Client 5.0\bin64\<binario>" `
  --system CLIENT_ENGINE --provider Ghidra --tool-version 12.1.4 --ghidra-version 12.1.4 --program-id <id-do-programa>
```

O importador preserva o bundle byte por byte, grava cada Evidence reconhecido, atualiza o catálogo, histórico, documentação do sistema, índices globais e SQLite. Evidência fica `COMPLETE` só quando a cobertura do próprio registro está completa e não há limitações; por padrão é `PARTIAL`.

Se a análise foi feita pelo `Aion Emulator Generator`, use a migração/sincronização a partir de seu SQLite/runtime existente, sem reexecutar o Ghidra. O comando `migrate-generator` é idempotente e lê o banco em modo somente leitura.

## Fingerprint reutilizável para export Ghidra recuperado

O cache foi semeado para pseudocódigos presentes em `GHIDRA/EXPORTS/`. Os parâmetros a seguir identificam o formato salvo e não afirmam que configurações de decompilação ausentes foram recuperadas. Exemplo para CryScriptSystem:

```powershell
python "Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/tools/re_knowledge.py" cache-check `
  --artifact "Ferramentas e Documentos/Patch final - Client 5.0/bin64/CryScriptSystem.dll" `
  --system CLIENT_ENGINE --provider Ghidra --tool-version 12.1.4-export-schema2 `
  --program-id 45cffb70e2733c01 --ghidra-version 12.1.4 `
  --operation procedure_pseudo_code --target 180001000 `
  --config '{"source":"persisted-ghidra-export","schema_version":2}' `
  --parameters '{"selector":"entry-address","representation":"c_pseudocode"}' `
  --require pseudocode
```

`list_procedures` e `list_strings` também têm perfis documentados no código de migração; consulte a saída de `cache-check` antes de repetir operação. Pseudocódigo conhecido não prova que XREFs ou assembly também foram capturados.

## Recuperar uma função de projeto Ghidra persistente

Para uma função cujo pseudocódigo não está nos exports migrados, use `ghidra-function`. O comando valida o SHA-256, o projeto catalogado e o fingerprint. Se encontrar pseudocódigo anterior, retorna a evidência sem iniciar o Ghidra; caso contrário, faz backup e abre o projeto existente com `-noanalysis`, exportando somente o endereço solicitado:

```powershell
python "Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/tools/re_knowledge.py" ghidra-function `
  --artifact "Ferramentas e Documentos/Patch final - Client 5.0/bin64/CryScriptSystem.dll" `
  --address 180001000 --require pseudocode,assembly,xrefs
```

Se o pseudocódigo já existir mas faltarem assembly ou XREFs, `--require` pede apenas essa cobertura complementar. O comando armazena pseudocódigo, instruções, referências de entrada/saída, log e perfil do Ghidra. Ele não importa o binário nem executa análise geral.
