# BUILD.md — Compilação e Distribuição Independente

## 1. Requisitos de Build

- Rust / Cargo (`rustc >= 1.85`, validado em `1.95.0` `x86_64-pc-windows-msvc`)
- Visual Studio 2022 Build Tools / MSVC (para compilação da biblioteca C11 `eg-native` e linkagem `rusqlite`)
- JDK 25 (`C:\Program Files\Java\jdk-25.0.2`) + Apache Maven 3.9.9 (para validar projetos Java 25 gerados)
- Ghidra 12.1.4 (`C:\tools\ghidra_12.1.4_PUBLIC`) para empacotamento autônomo em `Produto Compilado/ghidra/dist/`

## 2. Build de Desenvolvimento e Testes

```powershell
Set-Location "D:\AION CLASSIC 5.0 - EMULADOR\Ferramentas e Documentos\Aion Emulator Generator - Lost Academy Group\Código Fonte"
cargo test --workspace
```

## 3. Build Release e Empacotamento em `Produto Compilado/`

Execute o script automatizado de distribuição:
```powershell
& "D:\AION CLASSIC 5.0 - EMULADOR\Ferramentas e Documentos\Aion Emulator Generator - Lost Academy Group\Documentos-Ferramentas-Utilidades\Scripts\package_release.ps1"
```

O script executa:
1. `cargo build --release --bin aion_emulator_generator`
2. Copia o binário compilado para `Produto Compilado\Aion Emulator Generator - Lost Academy Group.exe` (com ícone Lost Academy embutido via `winresource`)
3. Sincroniza `Produto Compilado\resources\`, `Produto Compilado\templates\`, `Produto Compilado\config\`, `Produto Compilado\libraries\LICENSES.md` e `Produto Compilado\ghidra\scripts\ExtractAionMetadata.java`
4. Empacota o Ghidra 12.1.4 gerenciado (e sua `LICENSE` Apache 2.0) + JDK compatível em `Produto Compilado\ghidra\` (sem incluir código-fonte Rust ou `.env` com credenciais!)
5. Valida a execução independente do executável fora da árvore de código-fonte.
