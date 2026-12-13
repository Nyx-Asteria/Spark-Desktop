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
    Run-Cargo build --release --locked --target x86_64-pc-windows-msvc --manifest-path (Join-Path $project 'Cargo.toml')
    $portable = Join-Path $env:CARGO_TARGET_DIR 'x86_64-pc-windows-msvc/release/SPARK.exe'
    # Confirm a real x64 PE GUI image before copying or hashing it.
    $stream = [IO.File]::OpenRead($portable)
    try {
        $reader = [IO.BinaryReader]::new($stream)
        if ($stream.Length -lt 64 -or $reader.ReadUInt16() -ne 0x5a4d) { throw 'Invalid DOS image header' }
        $stream.Position = 60
        $pe = $reader.ReadUInt32()
        if ($pe -lt 64 -or [long]$pe + 94 -gt $stream.Length) { throw 'Invalid PE header offset' }
        $stream.Position = $pe
        if ($reader.ReadUInt32() -ne 0x4550 -or $reader.ReadUInt16() -ne 0x8664) { throw 'Expected x64 PE executable' }
        $stream.Position = [long]$pe + 24
        if ($reader.ReadUInt16() -ne 0x20b) { throw 'Expected PE32+ executable' }
        $stream.Position = [long]$pe + 24 + 68
        if ($reader.ReadUInt16() -ne 2) { throw 'Expected Windows GUI subsystem' }
    } finally { $stream.Dispose() }
    Copy-Item $portable (Join-Path $output 'SPARK-windows-x64.exe')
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
