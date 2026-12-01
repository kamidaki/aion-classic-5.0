# Referência Ghidra Headless — Aion Emulator Generator

O script `ExtractAionMetadata.java` é implantado automaticamente pelo módulo `eg-reverse-engineering` dentro de `Produto Compilado/ghidra/scripts/ExtractAionMetadata.java` e executado via `analyzeHeadless.bat` com o JDK portátil empacotado em `Produto Compilado/ghidra/jdk/`.

Os projetos `.gpr` e bancos de análise gerados permanecem isolados em `Produto Compilado/runtime/ghidra_projects/<sha256_prefix>/`, preservando a distribuição em `Produto Compilado/ghidra/dist/` limpa e somente leitura.
