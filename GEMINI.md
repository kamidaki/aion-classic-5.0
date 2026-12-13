# Instruções persistentes para Gemini

Antes de chamar REA, Ghidra, realizar extração de PAK ou repetir análise binária, consulte obrigatoriamente `Ferramentas e Documentos/REVERSE_ENGINEERING_KNOWLEDGE_BASE/MASTER_INDEX.md`, `KNOWLEDGE_CATALOG.json` e `ANALYSIS_POLICIES.md`. Pesquise o índice por hash, sistema, nome/endereço da função, string, procedimento e palavras da solicitação. Verifique o fingerprint de cache para a versão atual do arquivo e da operação.

Reutilize resultados compatíveis; se o estado for `PARTIAL`, peça somente as evidências que faltam. Se o hash divergir, marque apenas o escopo do binário afetado como `STALE`, preserve os resultados antigos e investigue somente o que mudou. Após cada investigação REA, exporte o bundle e execute `tools/re_knowledge.py ingest-rea` com o binário original. Não dependa do histórico da conversa.
