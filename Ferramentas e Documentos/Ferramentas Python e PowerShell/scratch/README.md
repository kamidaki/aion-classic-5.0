# Utilitários de Auditoria e Refinamento de Tradução PT-BR (`scratch`)

Este diretório preserva exclusivamente os utilitários reutilizáveis de auditoria léxica, validação estrutural XML, refinamento gramatical e empacotamento da tradução PT-BR do cliente Aion Classic 5.0. Experimentos pontuais obsoletos e dumps locais foram removidos.

## Configuração Portável

Todos os scripts resolvem automaticamente a raiz do repositório a partir de sua própria localização relativa (`../../..`). Caso deseje apontar para outro diretório de trabalho, defina a variável de ambiente:

```bash
AION_REPO_ROOT=/caminho/para/o/repositorio
```

## Scripts Preservados

| Script | Finalidade |
| :--- | :--- |
| `wide_translation_scanner.py` | Varredura ampla de anomalias em toda a base de tradução PT-BR. |
| `survey_translation_dirs.py` | Inventário estatístico dos arquivos XML de strings traduzidas. |
| `deep_audit.py` | Auditoria profunda de inconsistências gerais em arquivos de strings. |
| `deep_ui_audit.py` | Diagnóstico forense de strings de interface (`UI`, `MSG`, `ETC`). |
| `audit_orthography.py` | Verificação ortográfica e léxica sistemática em `UI`, `MSG` e `ETC`. |
| `audit_ui_strings.py` | Auditoria forense focada em strings de interface e mensagens. |
| `audit_ui_duplications.py` | Detecção de palavras duplicadas em `UI`, `MSG`, `ETC` e `DIC_ETC`. |
| `audit_items_deep.py` | Auditoria aprofundada de nomes e descrições de itens. |
| `audit_monsters_deep.py` | Auditoria aprofundada de nomes de monstros. |
| `audit_npcs_deep.py` | Auditoria aprofundada de nomes e títulos de NPCs. |
| `audit_skills_deep.py` | Auditoria aprofundada de habilidades e descrições. |
| `audit_msgs_tips_deep.py` | Auditoria de mensagens de sistema, dicas (`tips`), níveis e diálogos. |
| `map_strings_anomalies.py` | Mapeamento de anomalias por arquivo na pasta `strings/`. |
| `check_tags.py` | Validação de integridade de tags XML e placeholders nas strings traduzidas. |
| `refine_comprehensive_grammar.py` | Aplicação automatizada de regras de refinamento gramatical PT-BR. |
| `rebuild_data_pak.py` | Empacotamento do diretório de tradução PT-BR em arquivo `.pak`. |
