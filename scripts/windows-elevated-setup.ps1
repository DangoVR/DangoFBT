<#
.SYNOPSIS
Single elevated entry point invoked on demand by the DangoFBT Inno Setup installer when
the user selects optional Windows Firewall exceptions and/or ESP USB drivers.
#>
[CmdletBinding()]
param(
    [string]$AppDir = "",
    [string]$AppExe = "",
    [switch]$Firewall,
    [string[]]$EspDrivers = @()
)

$ErrorActionPreference = "Stop"
$utf8NoBom = New-Object System.Text.UTF8Encoding $false
[Console]::OutputEncoding = $utf8NoBom
$OutputEncoding = $utf8NoBom

if ([string]::IsNullOrWhiteSpace($AppDir)) {
    $AppDir = Split-Path -Parent $PSScriptRoot
}
$toolsDir = Join-Path $AppDir "tools"
$hadError = $false

if ($Firewall) {
    $fwScript = Join-Path $toolsDir "windows-firewall.ps1"
    if (Test-Path -LiteralPath $fwScript -PathType Leaf) {
        Write-Host "== Configuring Windows Firewall ==" -ForegroundColor Cyan
        & $fwScript -Action add -AppExe $AppExe -NoElevate
        if ($LASTEXITCODE -ne 0) { $hadError = $true }
    }
}

$espList = @($EspDrivers | Where-Object { -not [string]::IsNullOrWhiteSpace($_) })
if ($espList.Count -gt 0) {
    $espScript = Join-Path $toolsDir "esp-drivers.ps1"
    if (Test-Path -LiteralPath $espScript -PathType Leaf) {
        Write-Host "`n== Installing ESP USB-to-Serial Drivers ==" -ForegroundColor Cyan
        & $espScript -Action install -Drivers $espList -LocalDir (Join-Path $AppDir "drivers\esp") -NoElevate
        if ($LASTEXITCODE -ne 0) { $hadError = $true }
    }
}

if ($hadError) {
    Write-Warning "One or more optional system tasks reported an error."
    Start-Sleep -Seconds 3
    exit 1
}
exit 0
