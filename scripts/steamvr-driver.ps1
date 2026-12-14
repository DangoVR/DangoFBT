<#
.SYNOPSIS
Manages the bundled `dangofbt` OpenVR driver with SteamVR via `vrpathreg.exe`,
auto-migrates legacy `slimevr_rust` registrations, and switches between `dangofbt`
and official `slimevr` in SteamVR settings without ever unregistering or modifying
the official `slimevr` driver installation.
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [ValidateSet("register", "unregister", "switch-dango", "switch-rust", "switch-official", "status")]
    [string]$Action,
    [string]$DriverDir = "",
    [switch]$KeepOfficialEnabled,
    [switch]$RestoreOfficial,
    [string]$OpenVrPathsFile = "",
    [string]$SteamVrSettingsFile = "",
    [switch]$NoHttpApi
)

$ErrorActionPreference = "Stop"
$utf8NoBom = New-Object System.Text.UTF8Encoding $false
[Console]::OutputEncoding = $utf8NoBom
$OutputEncoding = $utf8NoBom

$BundledDriverId = "dangofbt"
$LegacyDriverId = "slimevr_rust"

if ([string]::IsNullOrWhiteSpace($DriverDir)) {
    $DriverDir = Join-Path $PSScriptRoot "drivers\$BundledDriverId"
}
if ([string]::IsNullOrWhiteSpace($OpenVrPathsFile)) {
    $OpenVrPathsFile = Join-Path $env:LOCALAPPDATA "openvr\openvrpaths.vrpath"
}

function Get-OpenVrPathsData {
    if (-not (Test-Path -LiteralPath $OpenVrPathsFile -PathType Leaf)) {
        return $null
    }
    try {
        return (Get-Content -LiteralPath $OpenVrPathsFile -Raw -Encoding UTF8 | ConvertFrom-Json)
    } catch {
        return $null
    }
}

function Find-VrPathReg {
    param($PathsData)
    if ($null -eq $PathsData -or $null -eq $PathsData.runtime) {
        return $null
    }
    foreach ($rt in @($PathsData.runtime)) {
        if ([string]::IsNullOrWhiteSpace($rt)) { continue }
        foreach ($rel in @("bin\win64\vrpathreg.exe", "bin\win32\vrpathreg.exe", "bin\win64\vrpathreg.cmd")) {
            $cand = Join-Path $rt $rel
            if (Test-Path -LiteralPath $cand -PathType Leaf) {
                return $cand
            }
        }
    }
    return $null
}

function Get-SteamVrSettingsPath {
    param($PathsData)
    if (-not [string]::IsNullOrWhiteSpace($SteamVrSettingsFile)) {
        return $SteamVrSettingsFile
    }
    if ($null -ne $PathsData -and $null -ne $PathsData.config) {
        foreach ($cfgDir in @($PathsData.config)) {
            if ([string]::IsNullOrWhiteSpace($cfgDir)) { continue }
            $cand = Join-Path $cfgDir "steamvr.vrsettings"
            if (Test-Path -LiteralPath $cand -PathType Leaf) {
                return $cand
            }
        }
        $firstCfg = @($PathsData.config) | Where-Object { -not [string]::IsNullOrWhiteSpace($_) } | Select-Object -First 1
        if ($firstCfg) {
            return (Join-Path $firstCfg "steamvr.vrsettings")
        }
    }
    return $null
}

function Get-ManifestDriverName {
    param([string]$Dir)
    $manifestPath = [System.IO.Path]::Combine($Dir, "driver.vrdrivermanifest")
    if (-not (Test-Path -LiteralPath $manifestPath -PathType Leaf)) {
        return $null
    }
    try {
        $manifest = Get-Content -LiteralPath $manifestPath -Raw -Encoding UTF8 | ConvertFrom-Json
        return [string]$manifest.name
    } catch {
        return $null
    }
}

function Assert-ManagedDriverDir {
    param(
        [string]$Dir,
        [bool]$RequireManifest,
        [bool]$AllowLegacy = $false
    )
    $allowed = if ($AllowLegacy) { @($BundledDriverId, $LegacyDriverId) } else { @($BundledDriverId) }
    $name = Get-ManifestDriverName -Dir $Dir
    if ($null -ne $name) {
        if ($allowed -notcontains $name) {
            throw "Refusing to $Action driver '$name' (only $($allowed -join ', ') managed)"
        }
        return
    }
    if ($RequireManifest) {
        throw "Missing driver.vrdrivermanifest in $Dir"
    }
    $leaf = ($Dir.TrimEnd('\', '/') -split '[\\/]')[-1]
    if ($allowed -notcontains $leaf) {
        throw "Refusing to $Action unmanaged driver directory: $Dir"
    }
}

function Get-RegisteredDrivers {
    param($PathsData)
    $dangoPaths = New-Object System.Collections.Generic.List[string]
    $legacyRustPaths = New-Object System.Collections.Generic.List[string]
    $officialPaths = New-Object System.Collections.Generic.List[string]

    if ($null -ne $PathsData -and $null -ne $PathsData.external_drivers) {
        foreach ($entry in @($PathsData.external_drivers)) {
            if ([string]::IsNullOrWhiteSpace($entry)) { continue }
            $name = Get-ManifestDriverName -Dir $entry
            $leaf = ($entry.TrimEnd('\', '/') -split '[\\/]')[-1]
            if ($name -eq $BundledDriverId -or ($null -eq $name -and $leaf -eq $BundledDriverId)) {
                $dangoPaths.Add($entry)
            } elseif ($name -eq $LegacyDriverId -or ($null -eq $name -and $leaf -eq $LegacyDriverId)) {
                $legacyRustPaths.Add($entry)
            } elseif ($null -ne $name -and $name.Equals("slimevr", [System.StringComparison]::OrdinalIgnoreCase)) {
                $officialPaths.Add($entry)
            }
        }
    }

    if ($null -ne $PathsData -and $null -ne $PathsData.runtime) {
        foreach ($rt in @($PathsData.runtime)) {
            if ([string]::IsNullOrWhiteSpace($rt)) { continue }
            $builtinOfficial = Join-Path $rt "drivers\slimevr"
            if (Test-Path -LiteralPath (Join-Path $builtinOfficial "driver.vrdrivermanifest") -PathType Leaf) {
                $officialPaths.Add($builtinOfficial)
            }
        }
    }

    return [PSCustomObject]@{
        DangoPaths      = @($dangoPaths)
        LegacyRustPaths = @($legacyRustPaths)
        OfficialPaths   = @($officialPaths)
    }
}

function Test-SteamVrRunning {
    return ($null -ne (Get-Process -Name "vrserver" -ErrorAction SilentlyContinue))
}

function Invoke-SteamVrHttp {
    param(
        [string]$Method,
        [string]$Path,
        [string]$Body = $null
    )
    if ($NoHttpApi) { return $null }
    try {
        $uri = "http://127.0.0.1:27062$Path"
        $req = [System.Net.HttpWebRequest]::Create($uri)
        $req.Method = $Method
        $req.Timeout = 800
        $req.ReadWriteTimeout = 800
        $req.Referer = "http://127.0.0.1:27062/dashboard/index.html"
        if ($Method -eq "POST") {
            $bytes = $utf8NoBom.GetBytes($Body)
            $req.ContentType = "application/json"
            $req.ContentLength = $bytes.Length
            $stream = $req.GetRequestStream()
            try { $stream.Write($bytes, 0, $bytes.Length) } finally { $stream.Dispose() }
        }
        $resp = $req.GetResponse()
        try {
            if ([int]$resp.StatusCode -lt 200 -or [int]$resp.StatusCode -ge 300) { return $null }
            $reader = New-Object System.IO.StreamReader($resp.GetResponseStream(), $utf8NoBom)
            try { return ($reader.ReadToEnd() | ConvertFrom-Json) } finally { $reader.Dispose() }
        } finally {
            $resp.Close()
        }
    } catch {
        return $null
    }
}

function Test-SteamVrReply {
    param($Reply)
    return ($Reply -eq $true -or ($Reply -is [PSCustomObject] -and -not $Reply.error -and
        $Reply.success -ne $false -and $Reply.ok -ne $false))
}

function Set-SteamVrDrivers {
    param($Changes)
    $list = Invoke-SteamVrHttp -Method "GET" -Path "/drivers/list.json"
    $writeSettings = $false
    foreach ($id in $Changes.Keys) {
        $enable = $Changes[$id]
        if ($null -ne $list.drivers) {
            $unblocked = $true
            if ($enable) {
                $reply = Invoke-SteamVrHttp -Method "POST" -Path "/drivers/unblock" -Body "{`"driver`":`"$id`"}"
                $unblocked = Test-SteamVrReply $reply
            }
            $body = @{ driver = $id; enable = $enable } | ConvertTo-Json -Compress
            $reply = Invoke-SteamVrHttp -Method "POST" -Path "/drivers/setenable" -Body $body
            if ($unblocked -and (Test-SteamVrReply $reply) -and $list.drivers.manifest.name -contains $id) {
                continue
            }
        }
        $writeSettings = $true
    }
    if (-not $writeSettings) { return }
    if (-not $settingsPath) { throw "Cannot locate steamvr.vrsettings" }

    $obj = [PSCustomObject]@{}
    if (Test-Path -LiteralPath $settingsPath -PathType Leaf) {
        $raw = Get-Content -LiteralPath $settingsPath -Raw -Encoding UTF8
        if (-not [string]::IsNullOrWhiteSpace($raw)) {
            if ($raw -notmatch '^\s*\{') { throw "Expected a JSON object in $settingsPath" }
            $obj = $raw | ConvertFrom-Json
        }
    }
    foreach ($id in $Changes.Keys) {
        $key = "driver_$id"
        if (-not $obj.PSObject.Properties[$key]) {
            $obj | Add-Member -NotePropertyName $key -NotePropertyValue ([PSCustomObject]@{})
        }
        $section = $obj.$key
        if ($section -isnot [PSCustomObject]) { throw "Invalid $key section in $settingsPath" }
        $section | Add-Member -NotePropertyName enable -NotePropertyValue $Changes[$id] -Force
        if ($Changes[$id] -and $section.PSObject.Properties["blocked_by_safe_mode"]) {
            $section.blocked_by_safe_mode = $false
        }
    }
    $parent = Split-Path -Parent $settingsPath
    if ($parent -and -not (Test-Path -LiteralPath $parent -PathType Container)) {
        New-Item -ItemType Directory -Path $parent -Force | Out-Null
    }
    $json = $obj | ConvertTo-Json -Depth 100
    [System.IO.File]::WriteAllText($settingsPath, $json, $utf8NoBom)
}

function Get-SteamVrDriverStateDisk {
    param(
        [string]$SettingsPath,
        [string]$DriverId
    )
    if ([string]::IsNullOrWhiteSpace($SettingsPath) -or -not (Test-Path -LiteralPath $SettingsPath -PathType Leaf)) {
        return "default (enabled)"
    }
    try {
        $obj = Get-Content -LiteralPath $SettingsPath -Raw -Encoding UTF8 | ConvertFrom-Json
        $targetKey = "driver_$DriverId"
        $prop = $obj.PSObject.Properties | Where-Object {
            $_.Name.Equals($targetKey, [System.StringComparison]::OrdinalIgnoreCase)
        } | Select-Object -First 1
        if ($null -eq $prop -or $null -eq $prop.Value) {
            return "default (enabled)"
        }
        $blocked = ($prop.Value.PSObject.Properties["blocked_by_safe_mode"] -and $prop.Value.blocked_by_safe_mode -eq $true)
        if ($prop.Value.PSObject.Properties["enable"]) {
            $en = [bool]$prop.Value.enable
            if ($blocked) { return "$(if ($en) {'enabled'} else {'disabled'}) (blocked by safe mode)" }
            return $(if ($en) { "enabled" } else { "disabled" })
        }
        if ($blocked) { return "blocked by safe mode" }
        return "default (enabled)"
    } catch {
        return "unknown"
    }
}

$pathsData = Get-OpenVrPathsData
$settingsPath = Get-SteamVrSettingsPath -PathsData $pathsData
$drivers = Get-RegisteredDrivers -PathsData $pathsData
$vrpathreg = Find-VrPathReg -PathsData $pathsData

if ($Action -eq "status") {
    $running = Test-SteamVrRunning
    Write-Host "SteamVR running: $(if ($running) { 'Yes' } else { 'No' })"
    Write-Host "openvrpaths.vrpath: $OpenVrPathsFile ($(if (Test-Path -LiteralPath $OpenVrPathsFile) { 'found' } else { 'not found' }))"
    Write-Host "steamvr.vrsettings: $(if ($settingsPath) { $settingsPath } else { 'not found' })"
    Write-Host "$BundledDriverId registered: $(if ($drivers.DangoPaths.Count -gt 0) { $drivers.DangoPaths -join '; ' } else { 'No' })"
    Write-Host "$BundledDriverId setting: $(Get-SteamVrDriverStateDisk -SettingsPath $settingsPath -DriverId $BundledDriverId)"
    if ($drivers.LegacyRustPaths.Count -gt 0) {
        Write-Host "legacy $LegacyDriverId registered: $($drivers.LegacyRustPaths -join '; ')"
        Write-Host "legacy $LegacyDriverId setting: $(Get-SteamVrDriverStateDisk -SettingsPath $settingsPath -DriverId $LegacyDriverId)"
    }
    Write-Host "slimevr detected: $(if ($drivers.OfficialPaths.Count -gt 0) { $drivers.OfficialPaths -join '; ' } else { 'No' })"
    Write-Host "slimevr setting: $(Get-SteamVrDriverStateDisk -SettingsPath $settingsPath -DriverId 'slimevr')"
    exit 0
}

if ($Action -eq "switch-official") {
    Set-SteamVrDrivers ([ordered]@{ slimevr = $true; $BundledDriverId = $false; $LegacyDriverId = $false })
    if ($drivers.OfficialPaths.Count -eq 0) {
        Write-Warning "SlimeVR driver was not detected in SteamVR config; settings were still updated."
    }
    Write-Host "Switched SteamVR settings to official 'slimevr' (enabled) and disabled '$BundledDriverId'/'$LegacyDriverId'."
    if (Test-SteamVrRunning) {
        Write-Host "Note: Restart SteamVR for driver changes to take effect."
    }
    exit 0
}

if ($Action -eq "register" -or $Action -eq "unregister") {
    Assert-ManagedDriverDir -Dir $DriverDir -RequireManifest ($Action -eq "register") -AllowLegacy ($Action -eq "unregister")
    if (-not $pathsData) {
        Write-Host "SteamVR not detected ($OpenVrPathsFile not found); skipping $Action."
        exit 0
    }
    if (-not $vrpathreg) {
        Write-Host "SteamVR vrpathreg.exe not found; skipping $Action."
        exit 0
    }
}

$changes = [ordered]@{ $BundledDriverId = ($Action -ne "unregister"); $LegacyDriverId = $false }
if ($Action -eq "unregister") {
    $targets = New-Object System.Collections.Generic.HashSet[string]([System.StringComparer]::OrdinalIgnoreCase)
    foreach ($existing in $drivers.DangoPaths) {
        [void]$targets.Add($existing)
    }
    foreach ($legacy in $drivers.LegacyRustPaths) {
        [void]$targets.Add($legacy)
    }
    foreach ($t in $targets) {
        & $vrpathreg removedriver $t
        if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
        Write-Host "Unregistered SteamVR driver: $t"
    }
    if ($RestoreOfficial) { $changes.slimevr = $true }
} else {
    if ($vrpathreg -and (Test-Path -LiteralPath (Join-Path $DriverDir "driver.vrdrivermanifest") -PathType Leaf)) {
        if ($Action -ne "register") { Assert-ManagedDriverDir -Dir $DriverDir -RequireManifest $true }
        $resolved = (Resolve-Path -LiteralPath $DriverDir).Path.TrimEnd('\', '/')
        $current = @($drivers.DangoPaths | Where-Object {
            $_.TrimEnd('\', '/').Replace('/', '\') -eq $resolved.Replace('/', '\')
        })
        foreach ($old in ($drivers.LegacyRustPaths + $drivers.DangoPaths)) {
            if ($current.Count -eq 1 -and $old -eq $current[0]) { continue }
            & $vrpathreg removedriver $old
            if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
            Write-Host "Unregistered SteamVR driver: $old"
        }
        if ($current.Count -ne 1) {
            & $vrpathreg adddriver $resolved
            if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
            Write-Host "Registered SteamVR driver: $resolved"
        }
    }
    if ($Action -ne "register" -or -not $KeepOfficialEnabled) { $changes.slimevr = $false }
}
Set-SteamVrDrivers $changes
foreach ($id in $changes.Keys) {
    Write-Host "SteamVR driver '$id': $(if ($changes[$id]) { 'enabled' } else { 'disabled' })"
}
if (Test-SteamVrRunning) {
    Write-Host "Note: Restart SteamVR for driver changes to take effect."
}
exit 0
