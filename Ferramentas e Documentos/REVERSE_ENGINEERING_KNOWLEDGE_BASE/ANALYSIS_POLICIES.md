# Políticas de evidência, cobertura e cache

## Estados de análise

- `COMPLETE`: a operação solicitada está coberta pelo resultado armazenado e a identidade/configuração coincidem. O estado vale apenas para aquela operação/escopo.
- `PARTIAL`: há dados reutilizáveis, mas faltam campos ou a fonte declara limites. Consulte `covered` e solicite somente `missing_operations`.
- `PENDING`: não existe resultado compatível ainda.
- `STALE`: o SHA-256 do artefato atual diverge do resultado anterior no mesmo caminho. Preserve o resultado antigo como histórico; gere evidência nova para o hash atual.
- `FAILED`: a operação foi registrada como falha; não a trate como resultado vazio ou evidência negativa.

## Identidade e fingerprint

`cache-check` usa SHA-256 do arquivo mais identificador do programa/projeto, versão de Ghidra, provedor e versão, perfil/configuração, operação, alvo/endereço e parâmetros. O nome do arquivo não demonstra equivalência. Sem hash, o resultado pode ser pesquisado como histórico, mas não autoriza reutilização como se fosse o mesmo binário.

Uma mudança de hash invalida apenas as entradas ligadas ao caminho daquele binário; nenhum sistema ou componente não relacionado é invalidado. Resultados antigos não são apagados. Uma operação diferente cria outro fingerprint. `cache-record` acumula cobertura no mesmo fingerprint e não rebaixa um resultado completo já armazenado.

## Confiança e evidência

Classifique cada conclusão como `CONFIRMED`, `STRONGLY_SUPPORTED`, `HYPOTHESIS`, `UNKNOWN` ou `INVALIDATED`. Preserve a referência ao Evidence original. Não transforme ausência de resultado em prova de ausência. Pseudocódigo do Ghidra é uma reconstrução do decompilador, não o código-fonte original. Inventário de PAK não equivale a extrair seus membros.

## Índices

SQLite FTS5 atende busca textual e ranking lexical. Hashes, endereços e IDs são consultados por campos exatos, sem aproximação. A base não tem embeddings ou modelo vetorial configurado; consultas com termos diferentes devem usar aliases/descrições e combinar palavras-chave com o índice exato. Os arquivos globais JSON permanecem a fonte explícita dos índices regeneráveis.

## Backup e restauração Ghidra

O backup grava um ZIP novo sob `Produto Compilado/runtime/backups/re_knowledge/ghidra/`, sem substituir arquivos existentes. O manifesto registra SHA-256 da árvore original e do ZIP. A restauração requer destino vazio e rejeita caminhos relativos inseguros. Mantenha o `.gpr` e `.rep` originais; valide hashes antes de restaurar.
