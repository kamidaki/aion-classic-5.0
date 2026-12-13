# Índice mestre

O catálogo atualizado é [KNOWLEDGE_CATALOG.json](KNOWLEDGE_CATALOG.json). Para pesquisa textual e exata, use `tools/re_knowledge.py query`; a base também guarda seus resultados no SQLite FTS5 `SEARCH_INDEX.sqlite3`.

## Sistemas

| Sistema | Estado inicial | Conteúdo |
|---|---|---|
| CLIENT_ENGINE | PARTIAL | Nove DLLs do cliente, cinco projetos Ghidra, exports, pseudocódigos selecionados, strings, símbolos, call edges e RTTI recuperados. |
| PACK_FILES | PARTIAL | Inventário antigo com arquivos do cliente e membros de PAK. Muitos membros não têm SHA-256 nem bytes. |
| WEATHER_SYSTEM | PENDING | XMLs do servidor localizados/hashados e pacote `Sounds/weather/weather.pak` inventariado; extração de XMLs por Oriel, Poeta e Inggison não foi recuperada. |
| CHAT_SERVER, MISSIONS, VERSION_DLL, CLIENT_GRAPHICS, WORLD_SYSTEM, QUEST_SYSTEM, NETWORK, LOGIN_SERVER, GAME_SERVER, GEO_NAV, OTHER_SYSTEMS | PENDING | Pastas reservadas; não há evidência REA migrada atribuível com segurança na auditoria inicial. |

## Registros principais

- [Inventário binário](BINARY_DATABASE/BINARY_INVENTORY.md) e [hashes](BINARY_DATABASE/FILE_HASHES.json)
- [Projetos Ghidra](GHIDRA/PROJECT_REGISTRY.json) e [exports](GHIDRA/EXPORTS/)
- [Índice global de funções](CROSS_REFERENCES/GLOBAL_FUNCTION_INDEX.json), [strings](CROSS_REFERENCES/GLOBAL_STRING_INDEX.json), [símbolos](CROSS_REFERENCES/GLOBAL_SYMBOL_INDEX.json), [chamadas](CROSS_REFERENCES/GLOBAL_CALL_EDGE_INDEX.json), [evidências REA](CROSS_REFERENCES/GLOBAL_EVIDENCE_INDEX.json)
- [Índice global de binários e recursos](CROSS_REFERENCES/GLOBAL_BINARY_INDEX.json)
- [Histórico de sessões](SESSIONS/ANALYSIS_HISTORY.md)
- [Política de análise e invalidation](ANALYSIS_POLICIES.md)

## Ferramenta compartilhada

O arquivo [AGENTS.md](../../AGENTS.md) e [GEMINI.md](../../GEMINI.md) exigem consulta à base antes de REA/Ghidra. O CLI `tools/re_knowledge.py` mantém fingerprints, estados de cobertura e índice textual quando novos resultados são registrados.
