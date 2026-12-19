<#
.SYNOPSIS
Manages the bundled `dangofbt` driver in the OpenVR path registry,
auto-migrates legacy `slimevr_rust` registrations, and switches between `dangofbt`
and `slimevr` in SteamVR settings without changing the SlimeVR installation.
#>
[CmdletBinding()]
param(
    [Parameter(Mandatory = $true)]
    [ValidateSet("register", "unregister", "uninstall", "switch-dango", "switch-rust", "switch-official", "status")]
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
if ([Environment]::UserInteractive -and -not [Console]::IsOutputRedirected) {
    [Console]::OutputEncoding = $utf8NoBom
}
$OutputEncoding = $utf8NoBom

$BundledDriverId = "dangofbt"
$LegacyDriverId = "slimevr_rust"

$driversRoot = Join-Path $PSScriptRoot "drivers"
$pending = Join-Path $driversRoot "install.pending"
$keep = Join-Path $driversRoot "keep"
if ($Action -eq "uninstall") {
    if ([IO.File]::Exists($keep)) { exit 0 }
    $Action = "unregister"
    $RestoreOfficial = $true
}
if ([string]::IsNullOrWhiteSpace($DriverDir)) {
    $current = Join-Path $driversRoot "current.txt"
    $bundleRoot = $driversRoot
    if (Test-Path -LiteralPath $current -PathType Leaf) {
        $build = [IO.File]::ReadAllText($current, [Text.Encoding]::ASCII).Trim()
        if ($build -notmatch '^[A-Za-z0-9_+-][A-Za-z0-9_.+-]*$') {
            throw "Invalid driver build in $current"
        }
        $bundleRoot = Join-Path $driversRoot $build
    }
    $DriverDir = Join-Path $bundleRoot $BundledDriverId
}
if ([string]::IsNullOrWhiteSpace($OpenVrPathsFile)) {
    $OpenVrPathsFile = $env:VR_PATHREG_OVERRIDE
}
if ([string]::IsNullOrWhiteSpace($OpenVrPathsFile)) {
    $OpenVrPathsFile = Join-Path $env:LOCALAPPDATA "openvr\openvrpaths.vrpath"
}
$OpenVrPathsFile = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($OpenVrPathsFile)
if ($SteamVrSettingsFile) {
    $SteamVrSettingsFile = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($SteamVrSettingsFile)
}

function Get-OpenVrPathsData {
    if (-not (Test-Path -LiteralPath $OpenVrPathsFile -PathType Leaf)) {
        return $null
    }
    $raw = [IO.File]::ReadAllText($OpenVrPathsFile)
    if ($raw -notmatch '^\s*\{') { throw "Expected a JSON object in $OpenVrPathsFile" }
    $data = $raw | ConvertFrom-Json
    foreach ($key in @("runtime", "config", "external_drivers")) {
        $entries = $data.$key
        if ($null -eq $entries) { continue }
        if ($entries -isnot [array]) { throw "Invalid $key array in $OpenVrPathsFile" }
        foreach ($entry in $entries) {
            if ($entry -isnot [string] -or ($key -ne "external_drivers" -and $entry.Trim() -and
                -not [IO.Path]::IsPathRooted($entry))) {
                throw "Invalid $key path in $OpenVrPathsFile"
            }
        }
    }
    return $data
}

function Write-JsonFile {
    param([string]$Path, $Data)
    $json = ConvertTo-Json -InputObject $Data -Depth 100
    $temp = [IO.Path]::Combine([IO.Path]::GetDirectoryName($Path), [IO.Path]::GetRandomFileName())
    try {
        [IO.File]::WriteAllText($temp, $json, $utf8NoBom)
        if ([IO.File]::Exists($Path)) {
            [IO.File]::Replace($temp, $Path, [System.Management.Automation.Language.NullString]::Value)
        } else {
            [IO.File]::Move($temp, $Path)
        }
    } finally {
        [IO.File]::Delete($temp)
    }
}

function Get-SteamVrSettingsPath {
    param($PathsData)
    if (-not [string]::IsNullOrWhiteSpace($SteamVrSettingsFile)) {
        return $SteamVrSettingsFile
    }
    if ($null -ne $PathsData -and $null -ne $PathsData.config) {
        foreach ($cfgDir in @($PathsData.config)) {
            if ([string]::IsNullOrWhiteSpace($cfgDir)) { continue }
            $cand = [IO.Path]::Combine($cfgDir, "steamvr.vrsettings")
            if ([IO.File]::Exists($cand)) {
                return $cand
            }
        }
        foreach ($cfgDir in $PathsData.config) {
            if ([IO.Directory]::Exists($cfgDir)) {
                return [IO.Path]::Combine($cfgDir, "steamvr.vrsettings")
            }
        }
    }
    return $null
}

function Get-ManifestDriverName {
    param([string]$Dir)
    $manifestPath = [System.IO.Path]::Combine($Dir, "driver.vrdrivermanifest")
    if (-not [IO.File]::Exists($manifestPath)) {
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
            $builtinOfficial = [IO.Path]::Combine($rt, "drivers\slimevr")
            if ([IO.File]::Exists([IO.Path]::Combine($builtinOfficial, "driver.vrdrivermanifest"))) {
                $officialPaths.Add($builtinOfficial)
            }
        }
    }

    return [PSCustomObject]@{
        DangoPaths      = $dangoPaths.ToArray()
        LegacyRustPaths = $legacyRustPaths.ToArray()
        OfficialPaths   = $officialPaths.ToArray()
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

function Get-SteamVrSettings {
    if (Test-Path -LiteralPath $settingsPath -PathType Leaf) {
        $raw = Get-Content -LiteralPath $settingsPath -Raw -Encoding UTF8
        if (-not [string]::IsNullOrWhiteSpace($raw)) {
            if ($raw -notmatch '^\s*\{') { throw "Expected a JSON object in $settingsPath" }
            return ($raw | ConvertFrom-Json)
        }
    }
    return [PSCustomObject]@{}
}

function Test-RegistrationCurrent {
    param([string]$Target, $Changes)
    if ($drivers.DangoPaths.Count -ne 1 -or $drivers.LegacyRustPaths.Count -ne 0 -or
        $drivers.DangoPaths[0].TrimEnd('\', '/').Replace('/', '\') -ne $Target) {
        return $false
    }

    $settings = Get-SteamVrSettings
    foreach ($id in $Changes.Keys) {
        $key = "driver_$id"
        $section = $settings.$key
        if ($settings.PSObject.Properties[$key] -and $section -isnot [PSCustomObject]) { return $false }
        if ($Changes[$id]) {
            if ($section.enable -eq $false -or $section.blocked_by_safe_mode) { return $false }
        } elseif ($section.enable -or ($id -eq "slimevr" -and $drivers.OfficialPaths.Count -gt 0 -and
            $null -eq $section.enable)) {
            return $false
        }
    }
    return $true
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

    $obj = Get-SteamVrSettings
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
    Write-JsonFile $settingsPath $obj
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
    Write-Host "SlimeVR driver detected: $(if ($drivers.OfficialPaths.Count -gt 0) { $drivers.OfficialPaths -join '; ' } else { 'No' })"
    Write-Host "SlimeVR driver setting: $(Get-SteamVrDriverStateDisk -SettingsPath $settingsPath -DriverId 'slimevr')"
    exit 0
}

if (-not $settingsPath) { throw "Cannot locate SteamVR config in $OpenVrPathsFile" }

if ($Action -eq "switch-official") {
    Set-SteamVrDrivers ([ordered]@{ slimevr = $true; $BundledDriverId = $false; $LegacyDriverId = $false })
    if ($drivers.OfficialPaths.Count -eq 0) {
        Write-Warning "Updated SteamVR settings, but the SlimeVR driver was not found in the configuration."
    }
    if ([IO.File]::Exists($pending)) { [IO.File]::Delete($pending) }
    Write-Host "Enabled the SlimeVR driver in SteamVR and disabled '$BundledDriverId'/'$LegacyDriverId'."
    if (Test-SteamVrRunning) {
        Write-Host "Note: Restart SteamVR for driver changes to take effect."
    }
    exit 0
}

if (-not $pathsData -or -not ($pathsData.runtime | Where-Object { -not [string]::IsNullOrWhiteSpace($_) })) {
    throw "Cannot locate an OpenVR runtime in $OpenVrPathsFile. Start SteamVR once, then close it."
}

function Set-ExternalDrivers {
    param([string]$Target)
    $managed = $drivers.DangoPaths + $drivers.LegacyRustPaths
    $add = [bool]$Target
    $expected = @(foreach ($path in $pathsData.external_drivers) {
        if ($managed -notcontains $path) {
            $path
        } elseif ($Target -and $path.TrimEnd('\', '/').Replace('/', '\') -eq $Target) {
            if ($add) { $path; $add = $false }
        }
    })
    if (-not $add -and $expected.Count -eq $pathsData.external_drivers.Count) { return }
    if ($add) { $expected += $Target }
    $pathsData | Add-Member -NotePropertyName external_drivers -NotePropertyValue $expected -Force

    Write-JsonFile $OpenVrPathsFile $pathsData
    $actual = Get-OpenVrPathsData
    if (-not $actual -or (ConvertTo-Json -InputObject $actual.external_drivers -Compress) -cne
        (ConvertTo-Json -InputObject $expected -Compress)) {
        throw "Could not update external_drivers in $OpenVrPathsFile"
    }
}

$alreadyRegistered = $false
$changes = [ordered]@{ $BundledDriverId = ($Action -ne "unregister"); $LegacyDriverId = $false }
if ($Action -eq "unregister") {
    Assert-ManagedDriverDir -Dir $DriverDir -RequireManifest $false -AllowLegacy $true
    Set-ExternalDrivers
    if ($RestoreOfficial) { $changes.slimevr = $true }
} else {
    Assert-ManagedDriverDir -Dir $DriverDir -RequireManifest $true
    $binary = Join-Path $DriverDir "bin\win64\driver_$BundledDriverId.dll"
    if (-not [IO.File]::Exists($binary)) { throw "Missing SteamVR driver: $binary" }
    $resolved = (Resolve-Path -LiteralPath $DriverDir).ProviderPath.TrimEnd('\', '/')
    if ($Action -ne "register" -or -not $KeepOfficialEnabled) { $changes.slimevr = $false }
    if ($Action -eq "register") {
        $alreadyRegistered = Test-RegistrationCurrent $resolved $changes
        if (-not $alreadyRegistered -and (Test-SteamVrRunning)) {
            throw "Close SteamVR before registering the DangoFBT driver."
        }
    }
    if (-not $alreadyRegistered) { Set-ExternalDrivers $resolved }
}
if (-not $alreadyRegistered) { Set-SteamVrDrivers $changes }
if ([IO.File]::Exists($pending)) { [IO.File]::Delete($pending) }
if ([IO.File]::Exists($keep)) { [IO.File]::Delete($keep) }
if ($alreadyRegistered) {
    Write-Host "SteamVR driver already registered: $resolved"
    exit 0
}
if ($Action -ne "unregister") { Write-Host "Registered SteamVR driver: $resolved" }
foreach ($id in $changes.Keys) {
    Write-Host "SteamVR driver '$id': $(if ($changes[$id]) { 'enabled' } else { 'disabled' })"
}
if (Test-SteamVrRunning) {
    Write-Host "Note: Restart SteamVR for driver changes to take effect."
}
exit 0
