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
    $manifestPath = Join-Path $Dir "driver.vrdrivermanifest"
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
    $leaf = Split-Path -Leaf $Dir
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
            $leaf = Split-Path -Leaf $entry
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
        if ($null -ne $Body) {
            $bytes = $utf8NoBom.GetBytes($Body)
            $req.ContentType = "application/json"
            $req.ContentLength = $bytes.Length
            $stream = $req.GetRequestStream()
            try { $stream.Write($bytes, 0, $bytes.Length) } finally { $stream.Dispose() }
        }
        $resp = $req.GetResponse()
        try {
            $reader = New-Object System.IO.StreamReader($resp.GetResponseStream(), $utf8NoBom)
            try { return $reader.ReadToEnd() } finally { $reader.Dispose() }
        } finally {
            $resp.Close()
        }
    } catch {
        return $null
    }
}

function Set-SteamVrDriverEnableDisk {
    param(
        [string]$SettingsPath,
        [string]$DriverId,
        [bool]$Enable
    )
    if ([string]::IsNullOrWhiteSpace($SettingsPath)) {
        return $false
    }
    $parent = Split-Path -Parent $SettingsPath
    if ($parent -and -not (Test-Path -LiteralPath $parent -PathType Container)) {
        New-Item -ItemType Directory -Path $parent -Force | Out-Null
    }
    if (Test-Path -LiteralPath $SettingsPath -PathType Leaf) {
        $raw = Get-Content -LiteralPath $SettingsPath -Raw -Encoding UTF8
        if ([string]::IsNullOrWhiteSpace($raw)) {
            $obj = New-Object PSObject
        } else {
            $obj = $raw | ConvertFrom-Json
        }
    } else {
        $obj = New-Object PSObject
    }

    $targetKey = "driver_$DriverId"
    $existingProp = $obj.PSObject.Properties | Where-Object {
        $_.Name.Equals($targetKey, [System.StringComparison]::OrdinalIgnoreCase)
    } | Select-Object -First 1

    if ($null -ne $existingProp) {
        $targetKey = $existingProp.Name
        $section = $existingProp.Value
        if ($null -eq $section -or -not ($section -is [PSCustomObject])) {
            $section = New-Object PSObject
            $obj.PSObject.Properties.Remove($targetKey)
            $obj | Add-Member -NotePropertyName $targetKey -NotePropertyValue $section
        }
    } else {
        $section = New-Object PSObject
        $obj | Add-Member -NotePropertyName $targetKey -NotePropertyValue $section
    }

    if ($section.PSObject.Properties["enable"]) {
        $section.enable = $Enable
    } else {
        $section | Add-Member -NotePropertyName "enable" -NotePropertyValue $Enable
    }

    if ($Enable -and $section.PSObject.Properties["blocked_by_safe_mode"]) {
        $section.blocked_by_safe_mode = $false
    }

    $json = $obj | ConvertTo-Json -Depth 32
    [System.IO.File]::WriteAllText($SettingsPath, $json, $utf8NoBom)
    return $true
}

function Set-SteamVrDriverEnable {
    param(
        [string]$SettingsPath,
        [string]$DriverId,
        [bool]$Enable
    )
    if (-not $NoHttpApi) {
        $list = Invoke-SteamVrHttp -Method "GET" -Path "/drivers/list.json"
        if ($null -ne $list) {
            if ($Enable) {
                $null = Invoke-SteamVrHttp -Method "POST" -Path "/drivers/unblock" -Body "{`"driver`":`"$DriverId`"}"
            }
            $enableStr = if ($Enable) { "true" } else { "false" }
            $res = Invoke-SteamVrHttp -Method "POST" -Path "/drivers/setenable" -Body "{`"driver`":`"$DriverId`",`"enable`":$enableStr}"
            if ($null -ne $res) {
                return "http"
            }
        }
    }
    if (Set-SteamVrDriverEnableDisk -SettingsPath $SettingsPath -DriverId $DriverId -Enable $Enable) {
        return "file"
    }
    return "none"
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
    $mode1 = Set-SteamVrDriverEnable -SettingsPath $settingsPath -DriverId "slimevr" -Enable $true
    $mode2 = Set-SteamVrDriverEnable -SettingsPath $settingsPath -DriverId $BundledDriverId -Enable $false
    $null = Set-SteamVrDriverEnable -SettingsPath $settingsPath -DriverId $LegacyDriverId -Enable $false
    if ($drivers.OfficialPaths.Count -eq 0) {
        Write-Warning "SlimeVR driver was not detected in SteamVR config; settings were still updated."
    }
    Write-Host "Switched SteamVR settings to official 'slimevr' (enabled) and disabled '$BundledDriverId'/'$LegacyDriverId' (via $mode1/$mode2)."
    if (Test-SteamVrRunning) {
        Write-Host "Note: Restart SteamVR for driver changes to take effect."
    }
    exit 0
}

if ($Action -eq "switch-dango" -or $Action -eq "switch-rust") {
    if ((Test-Path -LiteralPath (Join-Path $DriverDir "driver.vrdrivermanifest") -PathType Leaf) -and $vrpathreg) {
        $resolved = (Resolve-Path -LiteralPath $DriverDir).Path
        foreach ($legacy in $drivers.LegacyRustPaths) {
            & $vrpathreg removedriver $legacy
            Write-Host "Migrated (unregistered legacy): $legacy"
        }
        $alreadyRegistered = $drivers.DangoPaths | Where-Object { $_.Equals($resolved, [System.StringComparison]::OrdinalIgnoreCase) }
        if (-not $alreadyRegistered) {
            Assert-ManagedDriverDir -Dir $DriverDir -RequireManifest $true -AllowLegacy $false
            & $vrpathreg adddriver $resolved
            if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
        }
    }
    $mode1 = Set-SteamVrDriverEnable -SettingsPath $settingsPath -DriverId $BundledDriverId -Enable $true
    $null = Set-SteamVrDriverEnable -SettingsPath $settingsPath -DriverId $LegacyDriverId -Enable $false
    $mode2 = Set-SteamVrDriverEnable -SettingsPath $settingsPath -DriverId "slimevr" -Enable $false
    Write-Host "Switched SteamVR settings to '$BundledDriverId' (enabled) and disabled official 'slimevr' (via $mode1/$mode2)."
    if (Test-SteamVrRunning) {
        Write-Host "Note: Restart SteamVR for driver changes to take effect."
    }
    exit 0
}

if ($Action -eq "register") {
    Assert-ManagedDriverDir -Dir $DriverDir -RequireManifest $true -AllowLegacy $false
    if (-not $pathsData) {
        Write-Host "SteamVR not detected ($OpenVrPathsFile not found); skipping register."
        exit 0
    }
    if (-not $vrpathreg) {
        Write-Host "SteamVR vrpathreg.exe not found; skipping register."
        exit 0
    }
    $resolvedDir = (Resolve-Path -LiteralPath $DriverDir).Path
    foreach ($legacy in $drivers.LegacyRustPaths) {
        & $vrpathreg removedriver $legacy
        Write-Host "Unregistered legacy $LegacyDriverId driver: $legacy"
    }
    foreach ($old in $drivers.DangoPaths) {
        if (-not $old.Equals($resolvedDir, [System.StringComparison]::OrdinalIgnoreCase)) {
            & $vrpathreg removedriver $old
        }
    }
    & $vrpathreg adddriver $resolvedDir
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    Write-Host "Registered SteamVR driver: $resolvedDir"

    $null = Set-SteamVrDriverEnable -SettingsPath $settingsPath -DriverId $BundledDriverId -Enable $true
    $null = Set-SteamVrDriverEnable -SettingsPath $settingsPath -DriverId $LegacyDriverId -Enable $false
    if (-not $KeepOfficialEnabled -and $drivers.OfficialPaths.Count -gt 0) {
        $null = Set-SteamVrDriverEnable -SettingsPath $settingsPath -DriverId "slimevr" -Enable $false
        Write-Host "Enabled '$BundledDriverId' and disabled official 'slimevr' in SteamVR settings."
    } else {
        Write-Host "Enabled '$BundledDriverId' in SteamVR settings."
    }
    exit 0
}

if ($Action -eq "unregister") {
    Assert-ManagedDriverDir -Dir $DriverDir -RequireManifest $false -AllowLegacy $true
    if (-not $pathsData) {
        Write-Host "SteamVR not detected ($OpenVrPathsFile not found); skipping unregister."
        exit 0
    }
    if (-not $vrpathreg) {
        Write-Host "SteamVR vrpathreg.exe not found; skipping unregister."
        exit 0
    }
    $resolvedDir = if (Test-Path -LiteralPath $DriverDir) { (Resolve-Path -LiteralPath $DriverDir).Path } else { $DriverDir }
    $targets = New-Object System.Collections.Generic.HashSet[string]([System.StringComparer]::OrdinalIgnoreCase)
    [void]$targets.Add($resolvedDir)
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
    $null = Set-SteamVrDriverEnable -SettingsPath $settingsPath -DriverId $BundledDriverId -Enable $false
    $null = Set-SteamVrDriverEnable -SettingsPath $settingsPath -DriverId $LegacyDriverId -Enable $false
    if ($RestoreOfficial -and $drivers.OfficialPaths.Count -gt 0) {
        $null = Set-SteamVrDriverEnable -SettingsPath $settingsPath -DriverId "slimevr" -Enable $true
        Write-Host "Re-enabled official 'slimevr' driver in SteamVR settings."
    }
    exit 0
}
