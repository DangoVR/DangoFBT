<#
.SYNOPSIS
Packages SlimeVR for Windows and bundles `slimevr-bindings-provider.exe` alongside `SlimeVR.exe`.

.DESCRIPTION
Runs `nsh package . --target windows`, builds `slimevr-bindings-provider` in release mode,
stages it (plus optional `openvr_api.dll` from `$env:SLIMEVR_OPENVR_LIB` or
`third_party\openvr\win64\openvr_api.dll`) into `.nsh\out\SlimeVR`, rebuilds `.nsh\out\SlimeVR.zip`,
and compiles `.nsh\out\SlimeVR.iss` if Inno Setup (`ISCC.exe`) is installed.
#>
[CmdletBinding()]
param(
    [string]$OutDir = ".nsh\out",
    [string]$CargoExe = "cargo.exe",
    [string]$NshExe = "nsh.exe"
)

$ErrorActionPreference = "Stop"
Set-Location (Resolve-Path (Join-Path $PSScriptRoot ".."))

Write-Host "`n== $NshExe package . --target windows --out $OutDir" -ForegroundColor Cyan
& $NshExe package . --target windows --out $OutDir
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Write-Host "`n== $CargoExe build --release -p slimevr-bindings-provider" -ForegroundColor Cyan
& $CargoExe build --release -p slimevr-bindings-provider
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$metadata = (& $CargoExe metadata --format-version 1 --no-deps) | ConvertFrom-Json
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
$helperBin = Join-Path $metadata.target_directory "release\slimevr-bindings-provider.exe"
if (-not (Test-Path -LiteralPath $helperBin -PathType Leaf)) {
    throw "Missing built binary: $helperBin"
}

$appDir = Join-Path $OutDir "SlimeVR"
if (-not (Test-Path -LiteralPath $appDir -PathType Container)) {
    throw "Missing staged Windows app directory: $appDir"
}

Write-Host "`n== stage slimevr-bindings-provider.exe into $appDir" -ForegroundColor Cyan
Copy-Item -LiteralPath $helperBin -Destination (Join-Path $appDir "slimevr-bindings-provider.exe") -Force

$openvrSrc = $env:SLIMEVR_OPENVR_LIB
if ([string]::IsNullOrWhiteSpace($openvrSrc) -and (Test-Path -LiteralPath "third_party\openvr\win64\openvr_api.dll" -PathType Leaf)) {
    $openvrSrc = "third_party\openvr\win64\openvr_api.dll"
}
if (-not [string]::IsNullOrWhiteSpace($openvrSrc)) {
    if (-not (Test-Path -LiteralPath $openvrSrc -PathType Leaf)) {
        throw "SLIMEVR_OPENVR_LIB not found: $openvrSrc"
    }
    Copy-Item -LiteralPath $openvrSrc -Destination (Join-Path $appDir "openvr_api.dll") -Force
    if (Test-Path -LiteralPath "third_party\openvr\LICENSE" -PathType Leaf) {
        Copy-Item -LiteralPath "third_party\openvr\LICENSE" -Destination (Join-Path $appDir "LICENSE-OPENVR.txt") -Force
    }
    Write-Host "staged OpenVR runtime: $(Join-Path $appDir 'openvr_api.dll')"
} else {
    Write-Host "note: openvr_api.dll not staged (set SLIMEVR_OPENVR_LIB to bundle it alongside slimevr-bindings-provider.exe)"
}

$zipPath = Join-Path $OutDir "SlimeVR.zip"
Write-Host "`n== rebuild $zipPath with bundled slimevr-bindings-provider.exe" -ForegroundColor Cyan
if (Test-Path -LiteralPath $zipPath) {
    Remove-Item -LiteralPath $zipPath -Force
}
Compress-Archive -Path $appDir -DestinationPath $zipPath -Force

$issPath = Join-Path $OutDir "SlimeVR.iss"
$iscc = Get-Command ISCC.exe -ErrorAction SilentlyContinue
if ($iscc -and (Test-Path -LiteralPath $issPath -PathType Leaf)) {
    Write-Host "`n== compile $issPath" -ForegroundColor Cyan
    & $iscc.Source $issPath
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
}

Write-Host "`npackaged: $appDir and $zipPath" -ForegroundColor Green
