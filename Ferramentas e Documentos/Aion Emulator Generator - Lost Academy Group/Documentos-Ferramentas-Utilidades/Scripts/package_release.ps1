# package_release.ps1 — Build & Packaging Standalone (Aion Emulator Generator - Lost Academy Group)
param(
    [switch]$SkipGhidraCopy
)

$ErrorActionPreference = 'Stop'
$ProjectRoot = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$SrcRoot = Join-Path $ProjectRoot 'Código Fonte'
$DistRoot = Join-Path $ProjectRoot 'Produto Compilado'

Write-Host "=== [1/5] Compilando Release Rust (x86_64-pc-windows-msvc) ==="
Push-Location $SrcRoot
try {
    cargo build --release --bin aion_emulator_generator
    if ($LASTEXITCODE -ne 0) { throw "cargo build --release falhou com exit $LASTEXITCODE" }
} finally {
    Pop-Location
}

Write-Host "=== [2/5] Copiando executável independente para Produto Compilado ==="
$ExeSrc = Join-Path $SrcRoot 'target\release\aion_emulator_generator.exe'
$ExeDst = Join-Path $DistRoot 'Aion Emulator Generator - Lost Academy Group.exe'
Copy-Item -Path $ExeSrc -Destination $ExeDst -Force

Write-Host "=== [3/5] Sincronizando templates, recursos e metadados de licenças ==="
$TplSrc = Join-Path $SrcRoot 'templates'
$TplDst = Join-Path $DistRoot 'templates'
New-Item -ItemType Directory -Force -Path $TplDst | Out-Null
Copy-Item -Path (Join-Path $TplSrc '*') -Destination $TplDst -Recurse -Force

$LibDst = Join-Path $DistRoot 'libraries'
New-Item -ItemType Directory -Force -Path $LibDst | Out-Null
@"
# Third-Party Components & Licenses

- **Ghidra 12.1.4 PUBLIC** — Apache License 2.0 (`ghidra/dist/LICENSE`)
- **Rust Crates** (`eframe`/`egui`, `rusqlite`/SQLite Public Domain, `tree-sitter`, `quick-xml`, `flate2`, `reqwest`, `tokio`, `rayon`, `similar`) — MIT / Apache-2.0 / Public Domain
- **Lost Academy Visual Identity Assets** — Copied from Aion Classic Browser Port (`resources/branding/`)
"@ | Set-Content -Path (Join-Path $LibDst 'LICENSES.md') -Encoding UTF8

$CfgDst = Join-Path $DistRoot 'config'
New-Item -ItemType Directory -Force -Path $CfgDst | Out-Null
@"
{
  "distribution": "Aion Emulator Generator - Lost Academy Group",
  "standalone": true,
  "read_only_default": true,
  "simulation_default": true
}
"@ | Set-Content -Path (Join-Path $CfgDst 'distribution.json') -Encoding UTF8

if (-not $SkipGhidraCopy) {
    Write-Host "=== [4/5] Provisionando Ghidra 12.1.4 gerenciado e JDK compatível ==="
    $GhidraSrc = 'C:\tools\ghidra_12.1.4_PUBLIC'
    $GhidraDst = Join-Path $DistRoot 'ghidra\dist'
    if ((Test-Path $GhidraSrc) -and -not (Test-Path (Join-Path $GhidraDst 'support\analyzeHeadless.bat'))) {
        New-Item -ItemType Directory -Force -Path $GhidraDst | Out-Null
        robocopy $GhidraSrc $GhidraDst /E /NFL /NDL /NJH /NJS /NP /MT:8 | Out-Null
        if ($LASTEXITCODE -ge 8) { throw "Falha robocopy Ghidra (exit $LASTEXITCODE)" }
        $global:LASTEXITCODE = 0
    }
    $JdkSrc = 'C:\Program Files\Java\jdk-21'
    if (-not (Test-Path $JdkSrc)) { $JdkSrc = 'C:\Program Files\Java\jdk-25.0.2' }
    $JdkDst = Join-Path $DistRoot 'ghidra\jdk'
    if ((Test-Path $JdkSrc) -and -not (Test-Path (Join-Path $JdkDst 'bin\java.exe'))) {
        New-Item -ItemType Directory -Force -Path $JdkDst | Out-Null
        robocopy $JdkSrc $JdkDst /E /NFL /NDL /NJH /NJS /NP /MT:8 | Out-Null
        if ($LASTEXITCODE -ge 8) { throw "Falha robocopy JDK (exit $LASTEXITCODE)" }
        $global:LASTEXITCODE = 0
    }
}

Write-Host "=== [5/5] Validando executável standalone (modo CLI doctor) ==="
$p = Start-Process -FilePath $ExeDst -ArgumentList '--cli', 'doctor' -NoNewWindow -Wait -PassThru
if ($p.ExitCode -ne 0) { throw "Falha na validação do executável standalone (exit $($p.ExitCode))!" }
Write-Host "Empacotamento concluído com sucesso: $ExeDst"
