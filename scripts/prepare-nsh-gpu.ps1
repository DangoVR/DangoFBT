# Apply DangoFBT's GpuView policy without changing Cargo's checkout or other NSH apps.
param([string]$CargoExe = 'cargo.exe')
$ErrorActionPreference = 'Stop'
Push-Location (Join-Path $PSScriptRoot '..')
try {
    $config = 'target/nsh-gpu.toml'
    $dest = 'target/nsh-gpu/nsh-engine'
    if (Test-Path $config) { Remove-Item $config }
    $metadata = & $CargoExe metadata --format-version 1 --locked --manifest-path ext/dangofbt-native/Cargo.toml
    if ($LASTEXITCODE) { throw 'Cannot resolve the pinned NSH source' }
    $engine = ($metadata | ConvertFrom-Json).packages | Where-Object name -eq 'nsh-engine'
    $src = Split-Path $engine.manifest_path
    New-Item -ItemType Directory -Force -Path $dest | Out-Null
    Copy-Item "$src/src" -Destination $dest -Recurse -Force
    $package = Get-Content $engine.manifest_path -Raw -Encoding UTF8
    [IO.File]::WriteAllText("$PWD/$dest/Cargo.toml", "$package`n[workspace]`n")
    git apply --no-index --directory=$dest scripts/patches/nsh-gpu-memory.patch
    if ($LASTEXITCODE) { throw 'Update the GpuView patch for this NSH revision' }
    [IO.File]::WriteAllText("$PWD/$config", 'paths = ["target/nsh-gpu/nsh-engine"]')
} finally {
    Pop-Location
}
