# Projetos Ghidra existentes

Os bancos originais não foram movidos, recriados nem adicionados ao Git. Eles permanecem sob `Ferramentas e Documentos/Aion Emulator Generator - Lost Academy Group/Produto Compilado/runtime/ghidra_projects/<id>/`. Na validação, o projeto CryScriptSystem existente foi aberto com `-noanalysis` para exportar duas funções/endereço de forma direcionada. Cada `<id>.manifest.json` registra o caminho, identidade SHA-256 do binário, SHA-256 da árvore do projeto, arquivos, export e backup ZIP; o comando salva um novo backup antes e depois de uma abertura que altere o banco.

Os backups ficam no diretório ignorado `Produto Compilado/runtime/backups/re_knowledge/ghidra/`. Para cadastrar outro projeto já existente sem analisá-lo, use `tools/re_knowledge.py ghidra-register-project`; para verificar ou restaurar, consulte [ANALYSIS_POLICIES.md](../../ANALYSIS_POLICIES.md) e use `backup-ghidra` / `restore-ghidra`.
