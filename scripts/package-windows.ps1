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

Write-Host "`n== $CargoExe build --release -p slimevr-bindings-provider -p slimevr-openvr-driver" -ForegroundColor Cyan
& $CargoExe build --release -p slimevr-bindings-provider -p slimevr-openvr-driver
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$metadata = (& $CargoExe metadata --format-version 1 --no-deps) | ConvertFrom-Json
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
$helperBin = Join-Path $metadata.target_directory "release\slimevr-bindings-provider.exe"
$driverDll = Join-Path $metadata.target_directory "release\slimevr_openvr_driver.dll"
if (-not (Test-Path -LiteralPath $helperBin -PathType Leaf)) {
    throw "Missing built binary: $helperBin"
}
if (-not (Test-Path -LiteralPath $driverDll -PathType Leaf)) {
    throw "Missing built OpenVR driver: $driverDll"
}

$manifest = Get-Content -LiteralPath "nsh.json" -Raw | ConvertFrom-Json
$appName = $manifest.name
if ([string]::IsNullOrWhiteSpace($appName)) {
    throw "Missing 'name' in nsh.json"
}

$appDir = Join-Path $OutDir $appName
if (-not (Test-Path -LiteralPath $appDir -PathType Container)) {
    throw "Missing staged Windows app directory: $appDir"
}

Write-Host "`n== stage slimevr-bindings-provider.exe and slimevr_rust OpenVR driver into $appDir" -ForegroundColor Cyan
Copy-Item -LiteralPath $helperBin -Destination (Join-Path $appDir "slimevr-bindings-provider.exe") -Force
Copy-Item -LiteralPath "scripts\steamvr-driver.ps1" -Destination (Join-Path $appDir "steamvr-driver.ps1") -Force

$driverStage = Join-Path $appDir "drivers\slimevr_rust"
if (Test-Path -LiteralPath $driverStage) {
    Remove-Item -LiteralPath $driverStage -Recurse -Force
}
New-Item -ItemType Directory -Path (Join-Path $driverStage "bin\win64") -Force | Out-Null
Copy-Item -LiteralPath "crates\slimevr-openvr-driver\resources\driver.vrdrivermanifest" -Destination (Join-Path $driverStage "driver.vrdrivermanifest") -Force
Copy-Item -LiteralPath "crates\slimevr-openvr-driver\resources\resources" -Destination (Join-Path $driverStage "resources") -Recurse -Force
Copy-Item -LiteralPath $driverDll -Destination (Join-Path $driverStage "bin\win64\driver_slimevr_rust.dll") -Force

if (Test-Path -LiteralPath "third_party\openvr\LICENSE" -PathType Leaf) {
    Copy-Item -LiteralPath "third_party\openvr\LICENSE" -Destination (Join-Path $appDir "LICENSE-OPENVR.txt") -Force
}

$openvrSrc = $env:SLIMEVR_OPENVR_LIB
if ([string]::IsNullOrWhiteSpace($openvrSrc) -and (Test-Path -LiteralPath "third_party\openvr\win64\openvr_api.dll" -PathType Leaf)) {
    $openvrSrc = "third_party\openvr\win64\openvr_api.dll"
}
if (-not [string]::IsNullOrWhiteSpace($openvrSrc)) {
    if (-not (Test-Path -LiteralPath $openvrSrc -PathType Leaf)) {
        throw "SLIMEVR_OPENVR_LIB not found: $openvrSrc"
    }
    Copy-Item -LiteralPath $openvrSrc -Destination (Join-Path $appDir "openvr_api.dll") -Force
    Write-Host "staged OpenVR runtime: $(Join-Path $appDir 'openvr_api.dll')"
} else {
    Write-Host "note: openvr_api.dll not staged (set SLIMEVR_OPENVR_LIB to bundle it alongside slimevr-bindings-provider.exe)"
}

$zipPath = Join-Path $OutDir "$appName.zip"
Write-Host "`n== rebuild $zipPath with bundled slimevr-bindings-provider.exe" -ForegroundColor Cyan
if (Test-Path -LiteralPath $zipPath) {
    Remove-Item -LiteralPath $zipPath -Force
}
Compress-Archive -Path $appDir -DestinationPath $zipPath -Force

$issPath = Join-Path $OutDir "$appName.iss"
if (Test-Path -LiteralPath $issPath -PathType Leaf) {
    $issContent = Get-Content -LiteralPath $issPath -Raw
    if ($issContent -notmatch 'Name:\s*"steamvrdriver"') {
        $issContent = $issContent -replace '(\[Tasks\]\r?\n)', "`$1Name: `"steamvrdriver`"; Description: `"Register SteamVR virtual tracker driver (slimevr_rust)`"; GroupDescription: `"SteamVR Integration:`"`r`n"
    }
    if ($issContent -notmatch 'steamvr-driver\.ps1.*-Action register') {
        $issContent = $issContent -replace '(\[Run\]\r?\n)', "`$1Filename: `"powershell.exe`"; Parameters: `"-NoProfile -ExecutionPolicy Bypass -File `"`"`{app}\steamvr-driver.ps1`"`" -Action register -DriverDir `"`"`{app}\drivers\slimevr_rust`"`"`"; Tasks: steamvrdriver; Flags: runhidden waituntilterminated`r`n"
    }
    if ($issContent -notmatch '\[UninstallRun\]') {
        $issContent = $issContent -replace '(\[Code\]\r?\n)', "[UninstallRun]`r`nFilename: `"powershell.exe`"; Parameters: `"-NoProfile -ExecutionPolicy Bypass -File `"`"`{app}\steamvr-driver.ps1`"`" -Action unregister -DriverDir `"`"`{app}\drivers\slimevr_rust`"`"`"; RunOnceId: `"UnregisterSlimeVrRustDriver`"; Flags: runhidden waituntilterminated`r`n`r`n`$1"
    }
    Set-Content -LiteralPath $issPath -Value $issContent -NoNewline
}
$isccExe = $null
$isccCmd = Get-Command ISCC.exe -ErrorAction SilentlyContinue
if ($isccCmd) {
    $isccExe = $isccCmd.Source
} else {
    foreach ($candidate in @(
        (Join-Path $env:LOCALAPPDATA "Programs\Inno Setup 6\ISCC.exe"),
        (Join-Path $env:USERPROFILE "AppData\Local\Programs\Inno Setup 6\ISCC.exe"),
        (Join-Path ${env:ProgramFiles(x86)} "Inno Setup 6\ISCC.exe"),
        (Join-Path $env:ProgramFiles "Inno Setup 6\ISCC.exe")
    )) {
        if ($candidate -and (Test-Path -LiteralPath $candidate -PathType Leaf)) {
            $isccExe = $candidate
            break
        }
    }
}
if ($isccExe -and (Test-Path -LiteralPath $issPath -PathType Leaf)) {
    $resolvedOut = (Resolve-Path -LiteralPath $OutDir).Path
    Write-Host "`n== compile $issPath -> $resolvedOut" -ForegroundColor Cyan
    & $isccExe "/O$resolvedOut" $issPath
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
} elseif (Test-Path -LiteralPath $issPath -PathType Leaf) {
    Write-Warning "ISCC.exe not found; $OutDir\$appName-setup.exe was NOT rebuilt with staged SteamVR driver/bindings files."
}

Write-Host "`npackaged: $appDir and $zipPath" -ForegroundColor Green
