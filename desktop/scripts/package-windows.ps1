# Explicit packaging only; never signs or publishes.
[CmdletBinding()]
param([Parameter(Mandatory=$true)][string]$OutputDirectory, [switch]$IncludeInstaller)
$ErrorActionPreference = 'Stop'
if ($env:OS -ne 'Windows_NT') { throw 'Windows packaging requires Windows' }
$root = (Resolve-Path (Join-Path $PSScriptRoot '..')).Path
$project = Join-Path $root 'src-tauri'
$output = [IO.Path]::GetFullPath($OutputDirectory)
if (Test-Path $output) { throw 'Output directory must not already exist' }
$previousMarker = $env:SPARK_DISTRIBUTION
$previousTarget = $env:CARGO_TARGET_DIR
function Run-Cargo {
    & cargo @args
    if ($LASTEXITCODE -ne 0) { throw "Cargo failed: $LASTEXITCODE" }
}
Push-Location $root
try {
    New-Item -ItemType Directory -Path $output | Out-Null
    $env:SPARK_DISTRIBUTION = 'portable'
    $env:CARGO_TARGET_DIR = Join-Path $project 'target/packaging-portable'
    Run-Cargo build --release --locked --manifest-path (Join-Path $project 'Cargo.toml')
    Copy-Item (Join-Path $env:CARGO_TARGET_DIR 'release/SPARK.exe') (Join-Path $output 'SPARK-windows-x64.exe')
    $names = @('SPARK-windows-x64.exe')
    if ($IncludeInstaller) {
        $env:SPARK_DISTRIBUTION = 'installed'
        $env:CARGO_TARGET_DIR = Join-Path $project 'target/packaging-installed'
        Run-Cargo tauri build --ci --bundles nsis --config src-tauri/tauri.windows-installer.conf.json
        $installers = @(Get-ChildItem (Join-Path $env:CARGO_TARGET_DIR 'release/bundle/nsis') -Filter '*-setup.exe' -File)
        if ($installers.Count -ne 1) { throw 'Expected exactly one NSIS installer; inspect build directory' }
        Copy-Item $installers[0].FullName (Join-Path $output 'SPARK-windows-x64-setup.exe')
        $names += 'SPARK-windows-x64-setup.exe'
    }
    $lines = foreach ($name in $names) {
        $file = Join-Path $output $name
        if ((Get-Item $file).Length -le 0) { throw "Empty artifact: $name" }
        $hash = (Get-FileHash $file -Algorithm SHA256).Hash.ToLowerInvariant()
        "$hash  $name"
    }
    $lines | Set-Content -Encoding ascii (Join-Path $output 'SHA256SUMS.txt')
} finally {
    $env:SPARK_DISTRIBUTION = $previousMarker
    $env:CARGO_TARGET_DIR = $previousTarget
    Pop-Location
}
