# Stage Windows packaging overrides without changing Cargo's checkout or other NSH apps.
param([string]$CargoExe = 'cargo.exe')
$ErrorActionPreference = 'Stop'
Push-Location (Join-Path $PSScriptRoot '..')
try {
    $config = 'target/nsh-gpu.toml'
    $root = 'target/nsh-gpu'
    if (Test-Path $config) { Remove-Item $config }
    $metadata = & $CargoExe metadata --format-version 1 --locked --manifest-path ext/dangofbt-native/Cargo.toml
    if ($LASTEXITCODE) { throw 'Cannot resolve the pinned NSH source' }
    $packages = ($metadata | ConvertFrom-Json).packages
    $paths = foreach ($name in 'nsh-engine', 'nsh-platform-windows') {
        $src = Split-Path ($packages | Where-Object name -eq $name).manifest_path
        $dest = "$root/$name"
        New-Item -ItemType Directory -Force -Path $dest | Out-Null
        Copy-Item "$src/src" -Destination $dest -Recurse -Force
        $package = Get-Content "$src/Cargo.toml" -Raw -Encoding UTF8
        [IO.File]::WriteAllText("$PWD/$dest/Cargo.toml", "$package`n[workspace]`n")
        "`"$dest`""
    }
    git apply --no-index --directory="$root/nsh-engine" scripts/patches/nsh-gpu-memory.patch
    if ($LASTEXITCODE) { throw 'Update the GpuView patch for this NSH revision' }
    git apply --no-index --directory=$root scripts/patches/nsh-windows-font.patch
    if ($LASTEXITCODE) { throw 'Update the file-backed font patch for this NSH revision' }
    git apply --no-index --directory=$root scripts/patches/nsh-windows-redraw.patch
    if ($LASTEXITCODE) { throw 'Update the native component redraw patch for this NSH revision' }
    [IO.File]::WriteAllText("$PWD/$config", "paths = [$($paths -join ', ')]")
} finally {
    Pop-Location
}
