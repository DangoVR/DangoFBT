<#
.SYNOPSIS
Installs or checks ESP USB-to-Serial drivers (CH340/CH341, CP210x, CH343/CH9102x)
with on-demand UAC elevation and clean UTF-8 status output.
#>
[CmdletBinding()]
param(
    [ValidateSet("install", "status")]
    [string]$Action = "status",
    [string[]]$Drivers = @("CH340", "CP210x"),
    [string]$LocalDir = "",
    [string]$BaseUrl = "",
    [switch]$NoElevate
)

$ErrorActionPreference = "Stop"
$utf8NoBom = New-Object System.Text.UTF8Encoding $false
[Console]::OutputEncoding = $utf8NoBom
$OutputEncoding = $utf8NoBom

function Test-IsAdmin {
    $id = [Security.Principal.WindowsIdentity]::GetCurrent()
    $principal = New-Object Security.Principal.WindowsPrincipal($id)
    return $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
}

if ([string]::IsNullOrWhiteSpace($LocalDir)) {
    $appRoot = Split-Path -Parent $PSScriptRoot
    $LocalDir = Join-Path $appRoot "drivers\esp"
}

$catalog = [ordered]@{
    "CH340" = @{
        DisplayName  = "CH340 / CH341 (WCH)"
        RemoteFolder = "CH341SER"
        LocalFolders = @("CH341SER", "CH340")
        InfName      = "CH341SER.INF"
        Files        = @("CH341PT.DLL", "CH341S64.SYS", "CH341S98.SYS", "CH341SER.INF", "CH341SER.SYS", "CH341SER.VXD", "ch341SER.CAT")
        VendorUrl    = "https://www.wch-ic.com/downloads/CH341SER_ZIP.html"
    }
    "CP210x" = @{
        DisplayName  = "CP210x (Silicon Labs)"
        RemoteFolder = "CP201x"
        LocalFolders = @("CP201x", "CP210x")
        InfName      = "silabser.inf"
        Files        = @("silabser.cat", "silabser.inf", "x64/silabser.sys", "x86/silabser.sys", "arm/silabser.sys", "arm64/silabser.sys")
        VendorUrl    = "https://www.silabs.com/developers/usb-to-uart-bridge-vcp-drivers"
    }
    "CH343" = @{
        DisplayName  = "CH343 / CH9102x (WCH)"
        RemoteFolder = "CH343SER"
        LocalFolders = @("CH343SER", "CH343")
        InfName      = "CH343SER.INF"
        Files        = @("CH343PORTS.dll", "CH343PORTSA64.dll", "CH343PT.DLL", "CH343S64.sys", "CH343SER.CAT", "CH343SER.INF", "CH343SER.sys")
        VendorUrl    = "https://www.wch-ic.com/downloads/CH343SER_ZIP.html"
    }
}

if ($Action -eq "status") {
    $enumRaw = ""
    try {
        $enumRaw = (& pnputil.exe /enum-drivers 2>$null | Out-String)
    } catch {}
    foreach ($key in $catalog.Keys) {
        $entry = $catalog[$key]
        $installed = $enumRaw -match [regex]::Escape($entry.InfName)
        Write-Host "$($entry.DisplayName) [$($entry.InfName)]: $(if ($installed) { 'Installed in driver store' } else { 'Not found in driver store' })"
    }
    exit 0
}

# Normalize requested driver list
$selected = New-Object System.Collections.Generic.List[string]
foreach ($item in $Drivers) {
    foreach ($part in ($item -split ",")) {
        $norm = $part.Trim()
        if ([string]::IsNullOrWhiteSpace($norm)) { continue }
        if ($norm.Equals("all", [System.StringComparison]::OrdinalIgnoreCase)) {
            foreach ($k in $catalog.Keys) {
                if (-not $selected.Contains($k)) { $selected.Add($k) }
            }
            continue
        }
        $matched = $catalog.Keys | Where-Object { $_.Equals($norm, [System.StringComparison]::OrdinalIgnoreCase) } | Select-Object -First 1
        if ($matched -and -not $selected.Contains($matched)) {
            $selected.Add($matched)
        }
    }
}
if ($selected.Count -eq 0) {
    Write-Host "No ESP drivers selected."
    exit 0
}

$resolvedBaseUrl = if (-not [string]::IsNullOrWhiteSpace($BaseUrl)) {
    $BaseUrl.Trim()
} elseif (-not [string]::IsNullOrWhiteSpace($env:DANGOFBT_ESP_DRIVERS_URL)) {
    $env:DANGOFBT_ESP_DRIVERS_URL.Trim()
} else {
    "https://updates.dangovr.dev/dangofbt/esp-drivers"
}
$resolvedBaseUrl = $resolvedBaseUrl.TrimEnd('/')

if (-not (Test-IsAdmin)) {
    if ($NoElevate) {
        Write-Error "Administrator privileges are required to install ESP USB-to-Serial drivers."
        exit 1
    }
    $driversArg = ($selected -join ",")
    $argList = @(
        "-NoLogo", "-NoProfile", "-ExecutionPolicy", "Bypass",
        "-File", "`"$PSCommandPath`"",
        "-Action", "install",
        "-Drivers", "`"$driversArg`"",
        "-LocalDir", "`"$LocalDir`"",
        "-BaseUrl", "`"$resolvedBaseUrl`"",
        "-NoElevate"
    )
    try {
        $proc = Start-Process -FilePath "powershell.exe" -ArgumentList $argList -Verb RunAs -Wait -PassThru
        exit $proc.ExitCode
    } catch {
        Write-Warning "UAC elevation was cancelled or failed: $($_.Exception.Message)"
        exit 1
    }
}

[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
$tempRoot = Join-Path $env:TEMP ("dangofbt-esp-drivers-" + [guid]::NewGuid().ToString("N"))
$hadError = $false

try {
    foreach ($key in $selected) {
        $entry = $catalog[$key]
        Write-Host "== Installing $($entry.DisplayName) =="
        $infPath = $null

        foreach ($folder in $entry.LocalFolders) {
            $cand = Join-Path (Join-Path $LocalDir $folder) $entry.InfName
            if (Test-Path -LiteralPath $cand -PathType Leaf) {
                $infPath = $cand
                Write-Host "Using local driver package: $infPath"
                break
            }
        }

        if (-not $infPath) {
            $dlDir = Join-Path $tempRoot $entry.RemoteFolder
            New-Item -ItemType Directory -Path $dlDir -Force | Out-Null
            try {
                foreach ($relFile in $entry.Files) {
                    $dest = Join-Path $dlDir ($relFile -replace "/", "\")
                    $destParent = Split-Path -Parent $dest
                    if (-not (Test-Path -LiteralPath $destParent -PathType Container)) {
                        New-Item -ItemType Directory -Path $destParent -Force | Out-Null
                    }
                    $url = "$resolvedBaseUrl/$($entry.RemoteFolder)/$relFile"
                    Invoke-WebRequest -Uri $url -OutFile $dest -Headers @{ "User-Agent" = "DangoFBT-Installer" } -UseBasicParsing -TimeoutSec 20
                }
                $infPath = Join-Path $dlDir $entry.InfName
            } catch {
                Write-Warning "Failed to download $($entry.DisplayName): $($_.Exception.Message)"
                Write-Host "Offline? Place driver files under '$LocalDir\$($entry.RemoteFolder)' or download from: $($entry.VendorUrl)"
                $hadError = $true
                continue
            }
        }

        $p = Start-Process -FilePath "pnputil.exe" -ArgumentList @("/add-driver", "`"$infPath`"", "/install") -NoNewWindow -Wait -PassThru -RedirectStandardOutput (Join-Path $env:TEMP "pnputil-out.tmp") -RedirectStandardError (Join-Path $env:TEMP "pnputil-err.tmp")
        Remove-Item -LiteralPath (Join-Path $env:TEMP "pnputil-out.tmp"), (Join-Path $env:TEMP "pnputil-err.tmp") -Force -ErrorAction SilentlyContinue
        switch ($p.ExitCode) {
            0 { Write-Host "Result: Installed successfully." }
            259 { Write-Host "Result: Driver staged / already up-to-date (no matching device currently connected, or newer driver present)." }
            3010 { Write-Host "Result: Installed successfully (system reboot recommended)." }
            default {
                Write-Warning "Result: pnputil exited with code $($p.ExitCode)."
                $hadError = $true
            }
        }
    }
} finally {
    Remove-Item -LiteralPath $tempRoot -Recurse -Force -ErrorAction SilentlyContinue
}

if ($hadError) { exit 1 }
exit 0
