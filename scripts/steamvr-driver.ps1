<#
.SYNOPSIS
Registers or unregisters the bundled `slimevr_rust` OpenVR driver with SteamVR via `vrpathreg.exe`.
Explicitly refuses to touch any other driver (such as upstream `slimevr`).
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [ValidateSet("register", "unregister")]
    [string]$Action,
    [string]$DriverDir = ""
)

$ErrorActionPreference = "Stop"

if ([string]::IsNullOrWhiteSpace($DriverDir)) {
    $DriverDir = Join-Path $PSScriptRoot "drivers\slimevr_rust"
}

$manifestPath = Join-Path $DriverDir "driver.vrdrivermanifest"
if (Test-Path -LiteralPath $manifestPath -PathType Leaf) {
    $manifest = Get-Content -LiteralPath $manifestPath -Raw | ConvertFrom-Json
    if ($manifest.name -ne "slimevr_rust") {
        throw "Refusing to $Action driver '$($manifest.name)' (only 'slimevr_rust' is managed)"
    }
} elseif ($Action -eq "register") {
    throw "Missing driver.vrdrivermanifest in $DriverDir"
} elseif ((Split-Path -Leaf $DriverDir) -ne "slimevr_rust") {
    throw "Refusing to unregister non-slimevr_rust directory: $DriverDir"
}

$vrpaths = Join-Path $env:LOCALAPPDATA "openvr\openvrpaths.vrpath"
if (-not (Test-Path -LiteralPath $vrpaths -PathType Leaf)) {
    Write-Host "SteamVR not detected ($vrpaths not found); skipping $Action."
    exit 0
}

$vrpathreg = $null
try {
    $data = Get-Content -LiteralPath $vrpaths -Raw | ConvertFrom-Json
    foreach ($rt in $data.runtime) {
        foreach ($rel in @("bin\win64\vrpathreg.exe", "bin\win32\vrpathreg.exe")) {
            $cand = Join-Path $rt $rel
            if (Test-Path -LiteralPath $cand -PathType Leaf) {
                $vrpathreg = $cand
                break
            }
        }
        if ($vrpathreg) { break }
    }
} catch {
    Write-Host "Could not parse $vrpaths; skipping $Action."
    exit 0
}

if (-not $vrpathreg) {
    Write-Host "SteamVR vrpathreg.exe not found; skipping $Action."
    exit 0
}

$resolvedDir = if (Test-Path -LiteralPath $DriverDir) { (Resolve-Path -LiteralPath $DriverDir).Path } else { $DriverDir }
if ($Action -eq "register") {
    & $vrpathreg adddriver $resolvedDir
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    Write-Host "Registered SteamVR driver: $resolvedDir"
} else {
    & $vrpathreg removedriver $resolvedDir
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    Write-Host "Unregistered SteamVR driver: $resolvedDir"
}
