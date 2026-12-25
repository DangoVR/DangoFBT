# Stage Windows packaging overrides without changing Cargo's checkout or other NSH apps.
param([string]$CargoExe = 'cargo.exe')
$ErrorActionPreference = 'Stop'
Push-Location (Join-Path $PSScriptRoot '..')
try {
    $config = 'target/nsh-gpu.toml'
    $root = 'target/nsh-gpu'
    $stamp = "$root/.stamp"
    $crates = 'nsh-engine', 'nsh-platform-windows'
    $patches = @(
        'scripts/patches/nsh-gpu-memory.patch',
        'scripts/patches/nsh-windows-font.patch'
    )
    $inputs = @($PSCommandPath, 'ext/dangofbt-native/Cargo.toml', 'ext/dangofbt-native/Cargo.lock') + $patches
    $fresh = Test-Path -LiteralPath $stamp -PathType Leaf
    if ($fresh) {
        foreach ($name in $crates) {
            if (-not (Test-Path -LiteralPath "$root/$name/Cargo.toml" -PathType Leaf)) {
                $fresh = $false
                break
            }
        }
    }
    if ($fresh) {
        $stampTime = (Get-Item -LiteralPath $stamp).LastWriteTimeUtc
        foreach ($inputPath in $inputs) {
            if ((Test-Path -LiteralPath $inputPath -PathType Leaf) -and (Get-Item -LiteralPath $inputPath).LastWriteTimeUtc -gt $stampTime) {
                $fresh = $false
                break
            }
        }
    }
    $paths = foreach ($name in $crates) { "`"$root/$name`"" }
    if (-not $fresh) {
        if (Test-Path -LiteralPath $config) { Remove-Item -LiteralPath $config -Force }
        if (Test-Path -LiteralPath $root) { Remove-Item -LiteralPath $root -Recurse -Force }
        $metadata = & $CargoExe metadata --format-version 1 --locked --manifest-path ext/dangofbt-native/Cargo.toml --features windows-desktop
        if ($LASTEXITCODE) { throw 'Cannot resolve the pinned NSH source' }
        $packages = ($metadata | ConvertFrom-Json).packages
        foreach ($name in $crates) {
            $src = Split-Path ($packages | Where-Object name -eq $name).manifest_path
            $dest = "$root/$name"
            New-Item -ItemType Directory -Force -Path $dest | Out-Null
            Copy-Item "$src/src" -Destination $dest -Recurse -Force
            if (Test-Path -LiteralPath "$src/build.rs" -PathType Leaf) {
                Copy-Item "$src/build.rs" -Destination $dest -Force
            }
            $package = Get-Content "$src/Cargo.toml" -Raw -Encoding UTF8
            [IO.File]::WriteAllText("$PWD/$dest/Cargo.toml", "$package`n[workspace]`n")
        }
        $utf8NoBom = [Text.UTF8Encoding]::new($false)
        foreach ($step in @(
            @{ Dir = "$root/nsh-engine"; Patch = 'scripts/patches/nsh-gpu-memory.patch'; Msg = 'Update the GpuView patch for this NSH revision' },
            @{ Dir = $root; Patch = 'scripts/patches/nsh-windows-font.patch'; Msg = 'Update the file-backed font patch for this NSH revision' }
        )) {
            $tmpPatch = "$root/.patch.tmp"
            $patchText = [IO.File]::ReadAllText("$PWD/$($step.Patch)", $utf8NoBom).Replace("`r`n", "`n")
            [IO.File]::WriteAllText("$PWD/$tmpPatch", $patchText, $utf8NoBom)
            try {
                git apply --no-index --directory=$($step.Dir) $tmpPatch
                if ($LASTEXITCODE) { throw $step.Msg }
            } finally {
                if (Test-Path -LiteralPath $tmpPatch) { Remove-Item -LiteralPath $tmpPatch -Force }
            }
        }
        [IO.File]::WriteAllText("$PWD/$stamp", "ok`n")
    }
    [IO.File]::WriteAllText("$PWD/$config", "paths = [$($paths -join ', ')]")
} finally {
    Pop-Location
}
