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
    if ($engine.source -notmatch '^git\+([^?]+)\?rev=\w+#(\w+)$') { throw 'Expected a pinned NSH Git dependency' }
    $pin = 'git = "{0}", rev = "{1}"' -f $Matches[1], $Matches[2]
    $src = Split-Path $engine.manifest_path
    $root = Split-Path (Split-Path $src)
    New-Item -ItemType Directory -Force -Path $dest | Out-Null
    Copy-Item "$src/src" -Destination $dest -Recurse -Force
    # Keep inherited versions and features, with sibling crates from the same Git source.
    $workspace = Get-Content "$root/Cargo.toml" -Raw -Encoding UTF8
    $workspace = $workspace.Substring($workspace.IndexOf("`n[workspace.package]"))
    $workspace = $workspace.Substring(0, $workspace.IndexOf("`n[patch.crates-io]"))
    $workspace = $workspace -replace 'path = "crates/nsh-[\w-]+"', $pin
    $package = Get-Content $engine.manifest_path -Raw -Encoding UTF8
    [IO.File]::WriteAllText("$PWD/$dest/Cargo.toml", "$package`n[workspace]`n$workspace")
    git apply --no-index --directory=$dest scripts/patches/nsh-gpu-memory.patch
    if ($LASTEXITCODE) { throw 'Update the GpuView patch for this NSH revision' }
    [IO.File]::WriteAllText("$PWD/$config", 'paths = ["target/nsh-gpu/nsh-engine"]')
} finally {
    Pop-Location
}
