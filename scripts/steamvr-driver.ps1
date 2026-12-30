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
    [switch]$SkipRestoreOfficial,
    [switch]$ScopeDriverToTarget,
    [switch]$FailOnCleanupError,
    [string]$OpenVrPathsFile = "",
    [string]$SteamVrSettingsFile = "",
    [switch]$NoHttpApi,
    [string]$TargetExe = "",
    [string]$ConfigDir = ""
)

$ErrorActionPreference = "Stop"
$utf8NoBom = New-Object System.Text.UTF8Encoding $false
if ([Environment]::UserInteractive -and -not [Console]::IsOutputRedirected) {
    [Console]::OutputEncoding = $utf8NoBom
}
$OutputEncoding = $utf8NoBom

$BundledDriverId = "dangofbt"
$LegacyDriverId = "slimevr_rust"
$ServerAppKey = "dev.dangovr.dangofbt.server"
$DashboardAppKey = "dev.dangovr.dangofbt.dashboard"
$BindingsProviderAppKey = "dev.dangovr.dangofbt.bindings-provider"
$LegacyServerAppKey = "io.slimevr-rust.server"

$driversRoot = Join-Path $PSScriptRoot "drivers"
$pending = Join-Path $driversRoot "install.pending"
$keep = Join-Path $driversRoot "keep"
$isUninstall = ($Action -eq "uninstall")
if ([string]::IsNullOrWhiteSpace($DriverDir)) {
    $current = Join-Path $driversRoot "current.txt"
    $bundleRoot = $driversRoot
    if (Test-Path -LiteralPath $current -PathType Leaf) {
        try {
            $build = [IO.File]::ReadAllText($current, [Text.Encoding]::ASCII).Trim()
            if ($build -notmatch '^[A-Za-z0-9_+-][A-Za-z0-9_.+-]*$') {
                throw "Invalid driver build in $current"
            }
            $bundleRoot = Join-Path $driversRoot $build
        } catch {
            if ($isUninstall) {
                Write-Warning "Ignoring invalid or unreadable driver build pointer ($current): $($_.Exception.Message)"
                $bundleRoot = $driversRoot
            } else {
                throw
            }
        }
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
        if ([IO.File]::Exists($temp)) {
            try { [IO.File]::Delete($temp) } catch { }
        }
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

$BundledHelperExeNames = @(
    "dangofbt-bindings-provider.exe",
    "slimevr-bindings-provider.exe",
    "dangofbt-overlay.exe"
)

function Strip-Win32DevicePrefix {
    param([string]$Path)
    if ([string]::IsNullOrWhiteSpace($Path)) { return $Path }
    if ($Path.StartsWith('\\?\UNC\', [System.StringComparison]::OrdinalIgnoreCase)) {
        return '\\' + $Path.Substring(8)
    }
    if ($Path.StartsWith('\\?\', [System.StringComparison]::Ordinal)) {
        if ($Path.Length -ge 6 -and $Path[5] -eq ':') {
            return $Path.Substring(4)
        }
        return $null
    }
    return $Path
}

function Resolve-FinalPath {
    param([string]$Path)
    if ([string]::IsNullOrWhiteSpace($Path)) { return $null }
    if (-not ('DangoFbtSteamVrPathNative' -as [type])) {
        try {
            Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
using System.Text;
using Microsoft.Win32.SafeHandles;

public static class DangoFbtSteamVrPathNative {
    private const uint FILE_SHARE_READ = 0x00000001;
    private const uint FILE_SHARE_WRITE = 0x00000002;
    private const uint FILE_SHARE_DELETE = 0x00000004;
    private const uint OPEN_EXISTING = 3;
    private const uint FILE_FLAG_BACKUP_SEMANTICS = 0x02000000;

    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    private static extern SafeFileHandle CreateFileW(
        string lpFileName,
        uint dwDesiredAccess,
        uint dwShareMode,
        IntPtr lpSecurityAttributes,
        uint dwCreationDisposition,
        uint dwFlagsAndAttributes,
        IntPtr hTemplateFile);

    [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
    private static extern uint GetFinalPathNameByHandleW(
        SafeFileHandle hFile,
        StringBuilder lpszFilePath,
        uint cchFilePath,
        uint dwFlags);

    public static string TryGetFinalPath(string path) {
        if (string.IsNullOrEmpty(path)) return null;
        using (SafeFileHandle handle = CreateFileW(
            path,
            0,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            IntPtr.Zero,
            OPEN_EXISTING,
            FILE_FLAG_BACKUP_SEMANTICS,
            IntPtr.Zero)) {
            if (handle == null || handle.IsInvalid) return null;
            StringBuilder sb = new StringBuilder(512);
            uint len = GetFinalPathNameByHandleW(handle, sb, (uint)sb.Capacity, 0);
            if (len == 0) return null;
            if (len >= sb.Capacity) {
                sb = new StringBuilder((int)len + 1);
                len = GetFinalPathNameByHandleW(handle, sb, (uint)sb.Capacity, 0);
                if (len == 0 || len >= sb.Capacity) return null;
            }
            return sb.ToString(0, (int)len);
        }
    }
}
"@ -ErrorAction Stop
        } catch {
            return $null
        }
    }
    try {
        $rawFinal = [DangoFbtSteamVrPathNative]::TryGetFinalPath($Path)
        if ([string]::IsNullOrWhiteSpace($rawFinal)) { return $null }
        return (Strip-Win32DevicePrefix $rawFinal)
    } catch {
        return $null
    }
}

function Normalize-FullPath {
    param(
        [string]$Path,
        [switch]$AllowRelative
    )
    if ([string]::IsNullOrWhiteSpace($Path)) { return $null }
    $p = Strip-Win32DevicePrefix ($Path.Trim())
    if ([string]::IsNullOrWhiteSpace($p)) { return $null }
    $p = $p.Replace('/', '\')
    try {
        if ([IO.Path]::IsPathRooted($p)) {
            $p = [IO.Path]::GetFullPath($p)
        } elseif ($AllowRelative) {
            $p = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($p)
            $p = [IO.Path]::GetFullPath($p)
        } else {
            return $null
        }
    } catch {
        return $null
    }
    if ($p.Length -gt 3 -or ($p.Length -gt 1 -and $p[1] -ne ':')) {
        $p = $p.TrimEnd('\')
    }

    try {
        $resolved = $null
        if ([IO.File]::Exists($p) -or [IO.Directory]::Exists($p)) {
            $resolved = Resolve-FinalPath $p
        } else {
            $probe = $p
            $suffixParts = New-Object System.Collections.Generic.List[string]
            while (-not [string]::IsNullOrWhiteSpace($probe)) {
                $parent = [IO.Path]::GetDirectoryName($probe)
                $leaf = [IO.Path]::GetFileName($probe)
                if ([string]::IsNullOrWhiteSpace($parent) -or [string]::IsNullOrWhiteSpace($leaf)) {
                    break
                }
                $suffixParts.Add($leaf)
                if ([IO.Directory]::Exists($parent)) {
                    $resolvedParent = Resolve-FinalPath $parent
                    if (-not [string]::IsNullOrWhiteSpace($resolvedParent)) {
                        $combined = $resolvedParent
                        for ($i = $suffixParts.Count - 1; $i -ge 0; $i--) {
                            $combined = [IO.Path]::Combine($combined, $suffixParts[$i])
                        }
                        $resolved = $combined
                    }
                    break
                }
                $probe = $parent
            }
        }
        if (-not [string]::IsNullOrWhiteSpace($resolved)) {
            $p = $resolved.Replace('/', '\')
            if ($p.Length -gt 3 -or ($p.Length -gt 1 -and $p[1] -ne ':')) {
                $p = $p.TrimEnd('\')
            }
        }
    } catch { }
    return $p
}

function Test-PathEquals {
    param([string]$Left, [string]$Right)
    if ([string]::IsNullOrWhiteSpace($Left) -or [string]::IsNullOrWhiteSpace($Right)) { return $false }
    return $Left.Equals($Right, [System.StringComparison]::OrdinalIgnoreCase)
}

function Resolve-UninstallTargets {
    param(
        [string]$ExplicitTargetExe,
        [string]$ExplicitConfigDir
    )
    $exe = if (-not [string]::IsNullOrWhiteSpace($ExplicitTargetExe)) {
        Normalize-FullPath $ExplicitTargetExe -AllowRelative
    } else {
        Normalize-FullPath (Join-Path $PSScriptRoot "DangoFBT.exe") -AllowRelative
    }

    $appRoot = if (-not [string]::IsNullOrWhiteSpace($exe)) {
        Normalize-FullPath ([IO.Path]::GetDirectoryName($exe))
    } else {
        Normalize-FullPath $PSScriptRoot -AllowRelative
    }

    $cfg = $ExplicitConfigDir
    if ([string]::IsNullOrWhiteSpace($cfg)) {
        $cfg = $env:DANGOFBT_CONFIG_DIR
    }
    if ([string]::IsNullOrWhiteSpace($cfg)) {
        $cfg = $env:SLIMEVR_CONFIG_DIR
    }
    if ([string]::IsNullOrWhiteSpace($cfg) -and -not [string]::IsNullOrWhiteSpace($env:APPDATA)) {
        $cfg = Join-Path $env:APPDATA "dangofbt"
    }
    $cfg = if (-not [string]::IsNullOrWhiteSpace($cfg)) {
        Normalize-FullPath $cfg -AllowRelative
    } else {
        $null
    }

    return [PSCustomObject]@{
        TargetExe = $exe
        AppRoot   = $appRoot
        ConfigDir = $cfg
    }
}

function Test-IsManagedAppKey {
    param([string]$AppKey)
    if ([string]::IsNullOrWhiteSpace($AppKey)) { return $false }
    return $AppKey.StartsWith("dev.dangovr.dangofbt.", [System.StringComparison]::OrdinalIgnoreCase) -or
        $AppKey.Equals("dev.dangovr.dangofbt", [System.StringComparison]::OrdinalIgnoreCase) -or
        $AppKey.StartsWith("io.slimevr-rust.", [System.StringComparison]::OrdinalIgnoreCase) -or
        $AppKey.Equals("io.slimevr-rust", [System.StringComparison]::OrdinalIgnoreCase)
}

function Test-IsServerManifestApp {
    param(
        [string]$AppKey,
        [string]$ManifestPath
    )
    if (-not [string]::IsNullOrWhiteSpace($AppKey) -and (
        $AppKey.Equals($ServerAppKey, [System.StringComparison]::OrdinalIgnoreCase) -or
        $AppKey.Equals($LegacyServerAppKey, [System.StringComparison]::OrdinalIgnoreCase))) {
        return $true
    }
    if (-not [string]::IsNullOrWhiteSpace($ManifestPath)) {
        try {
            if ([IO.Path]::GetFileName($ManifestPath).Equals("steamvr-app.vrmanifest", [System.StringComparison]::OrdinalIgnoreCase)) {
                return $true
            }
        } catch { }
    }
    return $false
}

function Test-IsBundledHelperBinary {
    param(
        [string]$BinaryPath,
        [string]$AppRootDir
    )
    if ([string]::IsNullOrWhiteSpace($BinaryPath) -or [string]::IsNullOrWhiteSpace($AppRootDir)) {
        return $false
    }
    try {
        $binDir = Normalize-FullPath ([IO.Path]::GetDirectoryName($BinaryPath))
        if (-not (Test-PathEquals $binDir $AppRootDir)) {
            return $false
        }
        $leaf = [IO.Path]::GetFileName($BinaryPath)
        foreach ($helperName in $BundledHelperExeNames) {
            if ($leaf.Equals($helperName, [System.StringComparison]::OrdinalIgnoreCase)) {
                return $true
            }
        }
    } catch { }
    return $false
}

function Test-AppBinaryMatchesTarget {
    param(
        $App,
        [string]$ManifestPath,
        [string]$TargetExePath,
        [string]$AppRootDir
    )
    if ($null -eq $App -or [string]::IsNullOrWhiteSpace($App.BinaryPath)) {
        return $false
    }
    if (Test-PathEquals $App.BinaryPath $TargetExePath) {
        return $true
    }
    if (Test-IsServerManifestApp -AppKey $App.AppKey -ManifestPath $ManifestPath) {
        return $false
    }
    return (Test-IsBundledHelperBinary -BinaryPath $App.BinaryPath -AppRootDir $AppRootDir)
}

function Get-ManifestInfo {
    param([string]$ManifestPath)
    if ([string]::IsNullOrWhiteSpace($ManifestPath) -or -not [IO.File]::Exists($ManifestPath)) {
        return $null
    }
    try {
        $raw = [IO.File]::ReadAllText($ManifestPath, [Text.Encoding]::UTF8)
        if ([string]::IsNullOrWhiteSpace($raw) -or $raw -notmatch '^\s*\{') { return $null }
        $doc = $raw | ConvertFrom-Json
    } catch {
        return $null
    }
    if ($null -eq $doc -or
        $doc -isnot [PSCustomObject] -or
        -not $doc.PSObject.Properties["applications"] -or
        $null -eq $doc.applications -or
        $doc.applications -isnot [array] -or
        $doc.applications.Count -eq 0) {
        return $null
    }
    $manifestDir = $null
    try { $manifestDir = [IO.Path]::GetDirectoryName($ManifestPath) } catch { }
    $apps = New-Object System.Collections.Generic.List[object]
    foreach ($app in $doc.applications) {
        if ($null -eq $app -or $app -isnot [PSCustomObject]) {
            return $null
        }
        $appKeyProp = $app.PSObject.Properties["app_key"]
        if ($null -eq $appKeyProp -or
            $appKeyProp.Value -isnot [string] -or
            [string]::IsNullOrWhiteSpace($appKeyProp.Value)) {
            return $null
        }
        $appKey = $appKeyProp.Value
        $isManagedKey = Test-IsManagedAppKey $appKey

        $binProp = $app.PSObject.Properties["binary_path_windows"]
        $rawBin = $null
        if ($null -ne $binProp -and $null -ne $binProp.Value) {
            if ($binProp.Value -isnot [string]) {
                return $null
            }
            $rawBin = $binProp.Value.Trim()
        }
        $resolvedBin = $null
        if (-not [string]::IsNullOrWhiteSpace($rawBin)) {
            try {
                if ($rawBin.StartsWith('\\?\UNC\', [System.StringComparison]::OrdinalIgnoreCase) -or
                    $rawBin.StartsWith('\\?\', [System.StringComparison]::Ordinal) -or
                    [IO.Path]::IsPathRooted($rawBin)) {
                    $resolvedBin = Normalize-FullPath $rawBin
                } elseif (-not [string]::IsNullOrWhiteSpace($manifestDir)) {
                    $resolvedBin = Normalize-FullPath ([IO.Path]::Combine($manifestDir, $rawBin))
                } else {
                    $resolvedBin = Normalize-FullPath $rawBin
                }
            } catch {
                $resolvedBin = $null
            }
        }
        if ($isManagedKey -and [string]::IsNullOrWhiteSpace($resolvedBin)) {
            return $null
        }
        $apps.Add([PSCustomObject]@{
            AppKey       = $appKey
            IsManagedKey = $isManagedKey
            BinaryPath   = $resolvedBin
            BinaryExists = (-not [string]::IsNullOrWhiteSpace($resolvedBin)) -and [IO.File]::Exists($resolvedBin)
        })
    }
    return [PSCustomObject]@{
        Path = $ManifestPath
        Apps = $apps.ToArray()
    }
}

function Test-ManifestMatchesUninstall {
    param(
        $ManifestInfo,
        [string]$TargetExePath,
        [string]$AppRootDir
    )
    if ($null -eq $ManifestInfo -or $ManifestInfo.Apps.Count -eq 0) {
        return $false
    }
    $manifestPath = $ManifestInfo.Path

    $managedCount = 0
    foreach ($app in $ManifestInfo.Apps) {
        if (-not $app.IsManagedKey) {
            return $false
        }
        if ([string]::IsNullOrWhiteSpace($app.BinaryPath)) {
            return $false
        }
        $managedCount++
        $matchesTarget = Test-AppBinaryMatchesTarget `
            -App $app `
            -ManifestPath $manifestPath `
            -TargetExePath $TargetExePath `
            -AppRootDir $AppRootDir
        if (-not $matchesTarget -and $app.BinaryExists) {
            return $false
        }
    }
    return ($managedCount -gt 0)
}

function Get-CandidateManagedManifestKey {
    param([string]$ManifestPath)
    if ([string]::IsNullOrWhiteSpace($ManifestPath)) { return @() }
    try {
        $fileName = [IO.Path]::GetFileName($ManifestPath)
        if ($fileName.Equals("steamvr-app.vrmanifest", [System.StringComparison]::OrdinalIgnoreCase)) {
            return @($ServerAppKey, $LegacyServerAppKey)
        }
        if ($fileName.Equals("dashboard.vrmanifest", [System.StringComparison]::OrdinalIgnoreCase)) {
            return @($DashboardAppKey)
        }
        if ($fileName.Equals("manifest.vrmanifest", [System.StringComparison]::OrdinalIgnoreCase)) {
            $parentDir = [IO.Path]::GetDirectoryName($ManifestPath)
            if (-not [string]::IsNullOrWhiteSpace($parentDir)) {
                $parentName = [IO.Path]::GetFileName($parentDir)
                if ($parentName.Equals("bindings-provider", [System.StringComparison]::OrdinalIgnoreCase)) {
                    return @($BindingsProviderAppKey)
                }
            }
        }
    } catch { }
    return @()
}

function Get-MissingManagedManifestKey {
    param(
        [string]$ManifestPath,
        [string]$AppRootDir,
        [string]$ConfigRootDir
    )
    if ([string]::IsNullOrWhiteSpace($ManifestPath)) { return $null }
    try {
        if (-not [string]::IsNullOrWhiteSpace($AppRootDir)) {
            $appDashboard = Normalize-FullPath ([IO.Path]::Combine($AppRootDir, "dashboard.vrmanifest"))
            if (Test-PathEquals $ManifestPath $appDashboard) {
                return $DashboardAppKey
            }
        }
        if (-not [string]::IsNullOrWhiteSpace($ConfigRootDir)) {
            $cfgServer = Normalize-FullPath ([IO.Path]::Combine($ConfigRootDir, "steamvr-app.vrmanifest"))
            if (Test-PathEquals $ManifestPath $cfgServer) {
                $cfgLeaf = [IO.Path]::GetFileName($ConfigRootDir)
                if ($cfgLeaf.Equals("slimevr-rust", [System.StringComparison]::OrdinalIgnoreCase)) {
                    return $LegacyServerAppKey
                }
                return $ServerAppKey
            }
            $cfgBindings = Normalize-FullPath ([IO.Path]::Combine($ConfigRootDir, "bindings-provider\manifest.vrmanifest"))
            if (Test-PathEquals $ManifestPath $cfgBindings) {
                return $BindingsProviderAppKey
            }
        }

        $fileName = [IO.Path]::GetFileName($ManifestPath)
        $parentDir = [IO.Path]::GetDirectoryName($ManifestPath)
        if ([string]::IsNullOrWhiteSpace($parentDir)) { return $null }
        $parentName = [IO.Path]::GetFileName($parentDir)

        if ($fileName.Equals("steamvr-app.vrmanifest", [System.StringComparison]::OrdinalIgnoreCase)) {
            if ($parentName.Equals("dangofbt", [System.StringComparison]::OrdinalIgnoreCase)) {
                return $ServerAppKey
            }
            if ($parentName.Equals("slimevr-rust", [System.StringComparison]::OrdinalIgnoreCase)) {
                return $LegacyServerAppKey
            }
        }
        if ($fileName.Equals("manifest.vrmanifest", [System.StringComparison]::OrdinalIgnoreCase) -and
            $parentName.Equals("bindings-provider", [System.StringComparison]::OrdinalIgnoreCase)) {
            $grandParentDir = [IO.Path]::GetDirectoryName($parentDir)
            if (-not [string]::IsNullOrWhiteSpace($grandParentDir)) {
                $grandParentName = [IO.Path]::GetFileName($grandParentDir)
                if ($grandParentName.Equals("dangofbt", [System.StringComparison]::OrdinalIgnoreCase) -or
                    $grandParentName.Equals("slimevr-rust", [System.StringComparison]::OrdinalIgnoreCase)) {
                    return $BindingsProviderAppKey
                }
            }
        }
    } catch { }
    return $null
}

function Remove-SteamVrAppRegistrations {
    param(
        $PathsData,
        [string]$TargetExePath,
        [string]$AppRootDir,
        [string]$ConfigRootDir
    )

    $hadErrors = $false
    $localManifestPath = if (-not [string]::IsNullOrWhiteSpace($ConfigRootDir)) {
        Normalize-FullPath ([IO.Path]::Combine($ConfigRootDir, "steamvr-app.vrmanifest"))
    } else {
        $null
    }
    $shouldRemoveLocalManifest = $false
    $localRemovedKeys = New-Object 'System.Collections.Generic.HashSet[string]' ([System.StringComparer]::OrdinalIgnoreCase)
    $localSurvivingKeys = New-Object 'System.Collections.Generic.HashSet[string]' ([System.StringComparer]::OrdinalIgnoreCase)

    if (-not [string]::IsNullOrWhiteSpace($localManifestPath) -and [IO.File]::Exists($localManifestPath)) {
        $localManifestInfo = Get-ManifestInfo -ManifestPath $localManifestPath
        if ($null -ne $localManifestInfo) {
            if (Test-ManifestMatchesUninstall `
                    -ManifestInfo $localManifestInfo `
                    -TargetExePath $TargetExePath `
                    -AppRootDir $AppRootDir) {
                $shouldRemoveLocalManifest = $true
                foreach ($app in $localManifestInfo.Apps) {
                    if ($app.IsManagedKey) { [void]$localRemovedKeys.Add($app.AppKey) }
                }
            } else {
                foreach ($app in $localManifestInfo.Apps) {
                    if ($app.IsManagedKey -and
                        -not [string]::IsNullOrWhiteSpace($app.BinaryPath) -and
                        $app.BinaryExists -and
                        -not (Test-AppBinaryMatchesTarget `
                            -App $app `
                            -ManifestPath $localManifestPath `
                            -TargetExePath $TargetExePath `
                            -AppRootDir $AppRootDir)) {
                        [void]$localSurvivingKeys.Add($app.AppKey)
                    }
                }
            }
        } else {
            foreach ($candKey in @(Get-CandidateManagedManifestKey -ManifestPath $localManifestPath)) {
                if (-not [string]::IsNullOrWhiteSpace($candKey)) {
                    [void]$localSurvivingKeys.Add($candKey)
                }
            }
        }
    }

    $steamVrConfigOverrideRaw = $env:DANGOFBT_STEAMVR_CONFIG_DIR
    if ([string]::IsNullOrWhiteSpace($steamVrConfigOverrideRaw)) {
        $steamVrConfigOverrideRaw = $env:SLIMEVR_STEAMVR_CONFIG_DIR
    }

    $configDirs = New-Object System.Collections.Generic.List[string]
    $seenConfigDirs = New-Object 'System.Collections.Generic.HashSet[string]' ([System.StringComparer]::OrdinalIgnoreCase)
    if (-not [string]::IsNullOrWhiteSpace($steamVrConfigOverrideRaw)) {
        $normOverride = Normalize-FullPath $steamVrConfigOverrideRaw -AllowRelative
        if (-not [string]::IsNullOrWhiteSpace($normOverride) -and
            [IO.Directory]::Exists($normOverride) -and
            $seenConfigDirs.Add($normOverride)) {
            $configDirs.Add($normOverride)
        }
    } elseif ($null -ne $PathsData -and $null -ne $PathsData.config) {
        foreach ($cfgDir in @($PathsData.config)) {
            if ([string]::IsNullOrWhiteSpace($cfgDir)) { continue }
            $normCfg = Normalize-FullPath $cfgDir
            if ([string]::IsNullOrWhiteSpace($normCfg)) { continue }
            if ([IO.Directory]::Exists($normCfg) -and $seenConfigDirs.Add($normCfg)) {
                $configDirs.Add($normCfg)
            }
        }
    }

    foreach ($cfgDir in $configDirs) {
        $removedKeys = New-Object 'System.Collections.Generic.HashSet[string]' ([System.StringComparer]::OrdinalIgnoreCase)
        foreach ($k in $localRemovedKeys) { [void]$removedKeys.Add($k) }
        $survivingKeys = New-Object 'System.Collections.Generic.HashSet[string]' ([System.StringComparer]::OrdinalIgnoreCase)
        foreach ($k in $localSurvivingKeys) { [void]$survivingKeys.Add($k) }

        $appConfigPath = [IO.Path]::Combine($cfgDir, "appconfig.json")
        $appConfigOk = $true
        if ([IO.File]::Exists($appConfigPath)) {
            $appConfig = $null
            try {
                $raw = [IO.File]::ReadAllText($appConfigPath, [Text.Encoding]::UTF8)
                if (-not [string]::IsNullOrWhiteSpace($raw)) {
                    if ($raw -notmatch '^\s*\{') { throw "Expected JSON object" }
                    $appConfig = $raw | ConvertFrom-Json
                    if ($appConfig -isnot [PSCustomObject]) { throw "Expected JSON object" }
                    if ($appConfig.PSObject.Properties["manifest_paths"] -and
                        $null -ne $appConfig.manifest_paths -and
                        $appConfig.manifest_paths -isnot [array]) {
                        throw "Expected manifest_paths array"
                    }
                }
            } catch {
                Write-Warning "Skipping SteamVR appconfig cleanup: could not parse $appConfigPath"
                $appConfigOk = $false
                $hadErrors = $true
            }

            if ($appConfigOk -and $null -ne $appConfig -and
                $appConfig.PSObject.Properties["manifest_paths"] -and
                $null -ne $appConfig.manifest_paths) {
                $keptPaths = New-Object System.Collections.Generic.List[object]
                $changed = $false

                foreach ($entry in @($appConfig.manifest_paths)) {
                    if ($entry -isnot [string] -or [string]::IsNullOrWhiteSpace($entry)) {
                        $keptPaths.Add($entry)
                        continue
                    }

                    $normEntry = Normalize-FullPath $entry
                    $removeEntry = $false
                    $entryInfo = $null
                    $missingKey = $null
                    $entryExists = (-not [string]::IsNullOrWhiteSpace($normEntry)) -and [IO.File]::Exists($normEntry)

                    if ($entryExists) {
                        $entryInfo = Get-ManifestInfo -ManifestPath $normEntry
                        if ($null -ne $entryInfo -and (Test-ManifestMatchesUninstall `
                                -ManifestInfo $entryInfo `
                                -TargetExePath $TargetExePath `
                                -AppRootDir $AppRootDir)) {
                            $removeEntry = $true
                        }
                    } elseif (-not [string]::IsNullOrWhiteSpace($normEntry)) {
                        $missingKey = Get-MissingManagedManifestKey `
                            -ManifestPath $normEntry `
                            -AppRootDir $AppRootDir `
                            -ConfigRootDir $ConfigRootDir
                        if (-not [string]::IsNullOrWhiteSpace($missingKey)) {
                            $removeEntry = $true
                        }
                    }

                    if ($removeEntry) {
                        $changed = $true
                        if ($null -ne $entryInfo -and $entryInfo.Apps.Count -gt 0) {
                            foreach ($app in $entryInfo.Apps) {
                                if ($app.IsManagedKey) { [void]$removedKeys.Add($app.AppKey) }
                            }
                        } elseif (-not [string]::IsNullOrWhiteSpace($missingKey)) {
                            [void]$removedKeys.Add($missingKey)
                        }
                    } else {
                        $keptPaths.Add($entry)
                        if ($entryExists) {
                            if ($null -ne $entryInfo) {
                                foreach ($app in $entryInfo.Apps) {
                                    if (-not $app.IsManagedKey) { continue }
                                    $isLiveOther = (-not [string]::IsNullOrWhiteSpace($app.BinaryPath)) -and
                                        $app.BinaryExists -and
                                        -not (Test-AppBinaryMatchesTarget `
                                            -App $app `
                                            -ManifestPath $normEntry `
                                            -TargetExePath $TargetExePath `
                                            -AppRootDir $AppRootDir)
                                    if ($isLiveOther) {
                                        [void]$survivingKeys.Add($app.AppKey)
                                    }
                                }
                            } else {
                                foreach ($candKey in @(Get-CandidateManagedManifestKey -ManifestPath $normEntry)) {
                                    if (-not [string]::IsNullOrWhiteSpace($candKey)) {
                                        [void]$survivingKeys.Add($candKey)
                                    }
                                }
                            }
                        } elseif ([string]::IsNullOrWhiteSpace($normEntry)) {
                            foreach ($candKey in @(Get-CandidateManagedManifestKey -ManifestPath $entry)) {
                                if (-not [string]::IsNullOrWhiteSpace($candKey)) {
                                    [void]$survivingKeys.Add($candKey)
                                }
                            }
                        }
                    }
                }

                if ($changed) {
                    $appConfig | Add-Member -NotePropertyName manifest_paths -NotePropertyValue ([object[]]$keptPaths.ToArray()) -Force
                    try {
                        Write-JsonFile $appConfigPath $appConfig
                    } catch {
                        Write-Warning "Skipping SteamVR vrappconfig cleanup ($cfgDir): could not write ${appConfigPath}: $($_.Exception.Message)"
                        $appConfigOk = $false
                        $hadErrors = $true
                    }
                }
            }
        }

        if ($appConfigOk) {
            $vrAppConfigDir = [IO.Path]::Combine($cfgDir, "vrappconfig")
            if ([IO.Directory]::Exists($vrAppConfigDir)) {
                foreach ($appKey in @($ServerAppKey, $DashboardAppKey, $BindingsProviderAppKey, $LegacyServerAppKey)) {
                    $vrAppCfg = [IO.Path]::Combine($vrAppConfigDir, "$appKey.vrappconfig")
                    if ([IO.File]::Exists($vrAppCfg) -and
                        $removedKeys.Contains($appKey) -and
                        -not $survivingKeys.Contains($appKey)) {
                        try {
                            [IO.File]::Delete($vrAppCfg)
                        } catch {
                            Write-Warning "Could not remove SteamVR app config ($vrAppCfg): $($_.Exception.Message)"
                            $hadErrors = $true
                        }
                    }
                }
            }
        }
    }

    if ($shouldRemoveLocalManifest -and [IO.File]::Exists($localManifestPath)) {
        try {
            [IO.File]::Delete($localManifestPath)
        } catch {
            Write-Warning "Could not remove local SteamVR manifest ($localManifestPath): $($_.Exception.Message)"
            $hadErrors = $true
        }
    }

    return $hadErrors
}

function Test-DriverPathBelongsToAppRoot {
    param(
        [string]$DriverPath,
        [string]$AppRootDir
    )
    if ([string]::IsNullOrWhiteSpace($DriverPath) -or [string]::IsNullOrWhiteSpace($AppRootDir)) {
        return $false
    }
    $normDriver = Normalize-FullPath $DriverPath
    $normAppRoot = Normalize-FullPath $AppRootDir
    if ([string]::IsNullOrWhiteSpace($normDriver) -or [string]::IsNullOrWhiteSpace($normAppRoot)) {
        return $false
    }
    $appRootPrefix = $normAppRoot.TrimEnd('\') + '\'
    if (-not $normDriver.StartsWith($appRootPrefix, [System.StringComparison]::OrdinalIgnoreCase)) {
        return $false
    }
    $rel = $normDriver.Substring($appRootPrefix.Length)
    $parts = @($rel -split '\\')
    if ($parts.Count -lt 2 -or -not $parts[0].Equals("drivers", [System.StringComparison]::OrdinalIgnoreCase)) {
        return $false
    }
    if ($parts.Count -eq 2) {
        return ($parts[1].Equals($BundledDriverId, [System.StringComparison]::OrdinalIgnoreCase) -or
            $parts[1].Equals($LegacyDriverId, [System.StringComparison]::OrdinalIgnoreCase))
    }
    if ($parts.Count -eq 3) {
        return (($parts[1] -match '^[A-Za-z0-9_+-][A-Za-z0-9_.+-]*$') -and
            ($parts[2].Equals($BundledDriverId, [System.StringComparison]::OrdinalIgnoreCase) -or
             $parts[2].Equals($LegacyDriverId, [System.StringComparison]::OrdinalIgnoreCase)))
    }
    return $false
}

function Get-LiveManagedDriverId {
    param([string]$DriverPath)
    if ([string]::IsNullOrWhiteSpace($DriverPath)) { return $null }
    $norm = Normalize-FullPath $DriverPath
    if ([string]::IsNullOrWhiteSpace($norm) -or -not [IO.Directory]::Exists($norm)) {
        return $null
    }
    $name = Get-ManifestDriverName -Dir $norm
    if ([string]::IsNullOrWhiteSpace($name)) {
        return $null
    }
    if ($name.Equals($BundledDriverId, [System.StringComparison]::OrdinalIgnoreCase)) {
        if ([IO.File]::Exists([IO.Path]::Combine($norm, "bin\win64\driver_$BundledDriverId.dll"))) {
            return $BundledDriverId
        }
        return $null
    }
    if ($name.Equals($LegacyDriverId, [System.StringComparison]::OrdinalIgnoreCase)) {
        if ([IO.File]::Exists([IO.Path]::Combine($norm, "bin\win64\driver_$LegacyDriverId.dll"))) {
            return $LegacyDriverId
        }
        return $null
    }
    return $null
}

function Test-IsLiveManagedDriverPath {
    param([string]$DriverPath)
    return ($null -ne (Get-LiveManagedDriverId -DriverPath $DriverPath))
}

function Set-ExternalDrivers {
    param(
        [string]$Target,
        [string]$ScopeAppRoot = ""
    )
    $managed = $drivers.DangoPaths + $drivers.LegacyRustPaths
    $add = [bool]$Target
    $existingDrivers = if ($null -ne $pathsData.external_drivers) { @($pathsData.external_drivers) } else { @() }
    $expected = @(foreach ($path in $existingDrivers) {
        if ($managed -notcontains $path) {
            $path
        } elseif (-not [string]::IsNullOrWhiteSpace($ScopeAppRoot) -and
            -not (Test-DriverPathBelongsToAppRoot -DriverPath $path -AppRootDir $ScopeAppRoot)) {
            $path
        } elseif ($Target -and $path.TrimEnd('\', '/').Replace('/', '\') -eq $Target) {
            if ($add) { $path; $add = $false }
        }
    })
    if (-not $add -and $expected.Count -eq $existingDrivers.Count) { return }
    if ($add) { $expected += $Target }
    $pathsData | Add-Member -NotePropertyName external_drivers -NotePropertyValue ([object[]]$expected) -Force

    Write-JsonFile $OpenVrPathsFile $pathsData
    $actual = Get-OpenVrPathsData
    if (-not $actual -or (ConvertTo-Json -InputObject $actual.external_drivers -Compress) -cne
        (ConvertTo-Json -InputObject $expected -Compress)) {
        throw "Could not update external_drivers in $OpenVrPathsFile"
    }
}

if ($isUninstall) {
    $uninstallHadErrors = $false
    $failOnCleanupErrorEffective = $ScopeDriverToTarget.IsPresent -or $FailOnCleanupError.IsPresent

    $pathsData = $null
    try {
        $pathsData = Get-OpenVrPathsData
    } catch {
        Write-Warning "Skipping unreadable or corrupt OpenVR paths file ($OpenVrPathsFile): $($_.Exception.Message)"
        $pathsData = $null
        $uninstallHadErrors = $true
    }

    $uninstallTargets = Resolve-UninstallTargets `
        -ExplicitTargetExe $TargetExe `
        -ExplicitConfigDir $ConfigDir

    $appRegHadErrors = Remove-SteamVrAppRegistrations `
        -PathsData $pathsData `
        -TargetExePath $uninstallTargets.TargetExe `
        -AppRootDir $uninstallTargets.AppRoot `
        -ConfigRootDir $uninstallTargets.ConfigDir
    if ($appRegHadErrors) {
        $uninstallHadErrors = $true
    }

    if ([IO.File]::Exists($keep)) {
        if ($failOnCleanupErrorEffective -and $uninstallHadErrors) { exit 1 }
        exit 0
    }

    if ($null -eq $pathsData) {
        if ([IO.File]::Exists($pending)) {
            try {
                [IO.File]::Delete($pending)
            } catch {
                Write-Warning "Could not remove pending marker ($pending): $($_.Exception.Message)"
                $uninstallHadErrors = $true
            }
        }
        if ($failOnCleanupErrorEffective -and $uninstallHadErrors) { exit 1 }
        exit 0
    }

    $settingsPath = Get-SteamVrSettingsPath -PathsData $pathsData
    $drivers = Get-RegisteredDrivers -PathsData $pathsData
    Assert-ManagedDriverDir -Dir $DriverDir -RequireManifest $false -AllowLegacy $true
    $scopeRoot = if ($ScopeDriverToTarget) { $uninstallTargets.AppRoot } else { "" }
    try {
        Set-ExternalDrivers -ScopeAppRoot $scopeRoot
    } catch {
        Write-Warning "Skipping OpenVR driver unregistration ($OpenVrPathsFile): $($_.Exception.Message)"
        $uninstallHadErrors = $true
    }

    $hasSurvivingLiveDango = $false
    $hasSurvivingLiveLegacy = $false
    if ($ScopeDriverToTarget) {
        $survivingDrivers = if ($null -ne $pathsData.external_drivers) { @($pathsData.external_drivers) } else { @() }
        foreach ($entry in $survivingDrivers) {
            if ([string]::IsNullOrWhiteSpace($entry)) { continue }
            if (Test-DriverPathBelongsToAppRoot -DriverPath $entry -AppRootDir $uninstallTargets.AppRoot) {
                continue
            }
            $liveDriverId = Get-LiveManagedDriverId -DriverPath $entry
            if ($liveDriverId -eq $BundledDriverId) {
                $hasSurvivingLiveDango = $true
            } elseif ($liveDriverId -eq $LegacyDriverId) {
                $hasSurvivingLiveLegacy = $true
            }
            if ($hasSurvivingLiveDango -and $hasSurvivingLiveLegacy) {
                break
            }
        }
    }

    if ($hasSurvivingLiveDango) {
        Write-Host "Preserved '$BundledDriverId' SteamVR driver setting because another live '$BundledDriverId' installation remains registered."
    }
    if ($hasSurvivingLiveLegacy) {
        Write-Host "Preserved '$LegacyDriverId' SteamVR driver setting because another live '$LegacyDriverId' installation remains registered."
    }

    $changes = [ordered]@{}
    if (-not $hasSurvivingLiveDango) {
        $changes[$BundledDriverId] = $false
    }
    if (-not $hasSurvivingLiveLegacy) {
        $changes[$LegacyDriverId] = $false
    }
    if (-not $hasSurvivingLiveDango -and -not $hasSurvivingLiveLegacy -and -not $SkipRestoreOfficial) {
        $changes.slimevr = $true
    }

    if ($changes.Count -gt 0 -and -not [string]::IsNullOrWhiteSpace($settingsPath) -and [IO.File]::Exists($settingsPath)) {
        try {
            Set-SteamVrDrivers $changes
            foreach ($id in $changes.Keys) {
                Write-Host "SteamVR driver '$id': $(if ($changes[$id]) { 'enabled' } else { 'disabled' })"
            }
        } catch {
            Write-Warning "Skipping unreadable or corrupt SteamVR settings ($settingsPath): $($_.Exception.Message)"
            $uninstallHadErrors = $true
        }
    }

    if ([IO.File]::Exists($pending)) {
        try {
            [IO.File]::Delete($pending)
        } catch {
            Write-Warning "Could not remove pending marker ($pending): $($_.Exception.Message)"
            $uninstallHadErrors = $true
        }
    }
    if (Test-SteamVrRunning) {
        Write-Host "Note: Restart SteamVR for driver changes to take effect."
    }
    if ($failOnCleanupErrorEffective -and $uninstallHadErrors) {
        exit 1
    }
    exit 0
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
