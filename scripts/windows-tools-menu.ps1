<#
.SYNOPSIS
Interactive UTF-8 console menu for portable and installed DangoFBT builds:
manage SteamVR OpenVR drivers, switch between DangoFBT and SlimeVR,
configure Windows Firewall rules, install ESP USB-to-Serial drivers, and
clean up system integrations before deleting a portable folder.
#>
[CmdletBinding()]
param(
    [ValidateSet("menu", "cleanup")]
    [string]$Action = "menu",
    [switch]$NonInteractive,
    [switch]$RestoreOfficial,
    [switch]$RemoveFirewall,
    [string]$TargetExe = "",
    [string]$ConfigDir = "",
    [string]$RunRegPath = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run",
    [string]$OpenVrPathsFile = "",
    [string]$SteamVrSettingsFile = "",
    [switch]$NoHttpApi
)

$ErrorActionPreference = "Continue"
$utf8NoBom = New-Object System.Text.UTF8Encoding $false
try {
    if ([Environment]::UserInteractive -and -not [Console]::IsOutputRedirected) {
        [Console]::OutputEncoding = $utf8NoBom
    }
} catch { }
$OutputEncoding = $utf8NoBom

$isZh = (Get-UICulture).Name -like "zh*"
$appDir = Split-Path -Parent $PSScriptRoot
$driverScript = Join-Path $appDir "steamvr-driver.ps1"
$fwScript = Join-Path $PSScriptRoot "windows-firewall.ps1"
$espScript = Join-Path $PSScriptRoot "esp-drivers.ps1"

function Test-IsHostNonInteractive {
    foreach ($arg in [Environment]::GetCommandLineArgs()) {
        if ($arg -imatch '^[-/]noni') {
            return $true
        }
    }
    return (-not [Environment]::UserInteractive)
}

function Test-IsRootedAbsoluteWindowsPath {
    param([string]$Path)
    if ([string]::IsNullOrWhiteSpace($Path)) { return $false }
    $clean = $Path.Trim().Replace('/', '\')
    if ($clean -match '^[A-Za-z]:\\') {
        return $true
    }
    if ($clean.StartsWith('\\', [System.StringComparison]::Ordinal) -and $clean.Length -ge 5) {
        $rest = $clean.Substring(2)
        if ($rest[0] -eq '\' -or $rest[0] -eq '.' -or $rest[0] -eq '?') {
            return $false
        }
        $slashPos = $rest.IndexOf('\')
        if ($slashPos -gt 0 -and $slashPos -lt ($rest.Length - 1) -and $rest[$slashPos + 1] -ne '\') {
            return $true
        }
    }
    return $false
}

function ConvertTo-NormalizedWindowsPath {
    param([string]$Path)
    if ([string]::IsNullOrWhiteSpace($Path)) { return $null }
    $p = $Path.Trim()
    if ($p.StartsWith('\\?\UNC\', [System.StringComparison]::OrdinalIgnoreCase)) {
        $p = '\\' + $p.Substring(8)
    } elseif ($p.StartsWith('\\?\', [System.StringComparison]::Ordinal)) {
        if ($p.Length -ge 6 -and $p[5] -eq ':') {
            $p = $p.Substring(4)
        } else {
            return $null
        }
    }
    $p = $p.Replace('/', '\')
    if (-not (Test-IsRootedAbsoluteWindowsPath -Path $p)) {
        return $null
    }
    try {
        $p = [IO.Path]::GetFullPath($p)
    } catch {
        return $null
    }
    if ($p.Length -gt 3 -or ($p.Length -gt 1 -and $p[1] -ne ':')) {
        $p = $p.TrimEnd('\')
    }
    return $p
}

function Resolve-FinalWindowsPath {
    param([string]$Path)
    if ([string]::IsNullOrWhiteSpace($Path)) { return $null }
    if (-not ('DangoFbtMenuPathNative' -as [type])) {
        try {
            Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
using System.Text;
using Microsoft.Win32.SafeHandles;

public static class DangoFbtMenuPathNative {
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
        $rawFinal = [DangoFbtMenuPathNative]::TryGetFinalPath($Path)
        if ([string]::IsNullOrWhiteSpace($rawFinal)) { return $null }
        return (ConvertTo-NormalizedWindowsPath -Path $rawFinal)
    } catch {
        return $null
    }
}

function Resolve-CanonicalWindowsPath {
    param([string]$Path)
    $norm = ConvertTo-NormalizedWindowsPath -Path $Path
    if ([string]::IsNullOrWhiteSpace($norm)) { return $null }
    try {
        $resolved = $null
        if ([IO.File]::Exists($norm) -or [IO.Directory]::Exists($norm)) {
            $resolved = Resolve-FinalWindowsPath -Path $norm
        } else {
            $probe = $norm
            $suffixParts = New-Object System.Collections.Generic.List[string]
            while (-not [string]::IsNullOrWhiteSpace($probe)) {
                $parent = [IO.Path]::GetDirectoryName($probe)
                $leaf = [IO.Path]::GetFileName($probe)
                if ([string]::IsNullOrWhiteSpace($parent) -or [string]::IsNullOrWhiteSpace($leaf)) {
                    break
                }
                $suffixParts.Add($leaf)
                if ([IO.Directory]::Exists($parent)) {
                    $resolvedParent = Resolve-FinalWindowsPath -Path $parent
                    if (-not [string]::IsNullOrWhiteSpace($resolvedParent)) {
                        $combined = $resolvedParent
                        for ($i = $suffixParts.Count - 1; $i -ge 0; $i--) {
                            $combined = [IO.Path]::Combine($combined, $suffixParts[$i])
                        }
                        $resolved = ConvertTo-NormalizedWindowsPath -Path $combined
                    }
                    break
                }
                $probe = $parent
            }
        }
        if (-not [string]::IsNullOrWhiteSpace($resolved)) {
            return $resolved
        }
    } catch { }
    return $norm
}

function Test-PathIsEqualOrInsideDir {
    param(
        [string]$Path,
        [string]$ContainerDir
    )
    $canonPath = Resolve-CanonicalWindowsPath -Path $Path
    $canonContainer = Resolve-CanonicalWindowsPath -Path $ContainerDir
    if ([string]::IsNullOrWhiteSpace($canonPath) -or [string]::IsNullOrWhiteSpace($canonContainer)) {
        return $false
    }
    if ($canonPath.Equals($canonContainer, [System.StringComparison]::OrdinalIgnoreCase)) {
        return $true
    }
    $prefix = if ($canonContainer.EndsWith('\', [System.StringComparison]::Ordinal)) {
        $canonContainer
    } else {
        $canonContainer + '\'
    }
    return $canonPath.StartsWith($prefix, [System.StringComparison]::OrdinalIgnoreCase)
}

function ConvertTo-RegistryProviderPath {
    param([string]$RegPath)
    if ([string]::IsNullOrWhiteSpace($RegPath)) { return $RegPath }
    $p = $RegPath.Trim()
    if ($p -match '^(HKCU|HKLM|HKCR|HKU|HKCC)\\') {
        return ($p -replace '^(HKCU|HKLM|HKCR|HKU|HKCC)\\', '$1:\')
    }
    if ($p -match '^HKEY_CURRENT_USER\\') {
        return ($p -replace '^HKEY_CURRENT_USER\\', 'HKCU:\')
    }
    return $p
}

function Test-PathHasParentTraversal {
    param([string]$Path)
    if ([string]::IsNullOrWhiteSpace($Path)) { return $false }
    return ($Path.Replace('/', '\') -match '(^|\\)\.\.(\\|$)')
}

function Get-LeftToRightWhitespacePrefixes {
    param([string]$Text)
    $prefixes = New-Object System.Collections.Generic.List[string]
    if ([string]::IsNullOrEmpty($Text)) { return $prefixes }
    for ($i = 1; $i -lt $Text.Length; $i++) {
        if ($Text[$i] -eq ' ' -and $Text[$i - 1] -ne ' ') {
            $prefixes.Add($Text.Substring(0, $i))
        }
    }
    $prefixes.Add($Text)
    return $prefixes
}

function Resolve-ExistingExecutablePrefix {
    param([string]$Prefix)
    if ([string]::IsNullOrWhiteSpace($Prefix)) { return $null }
    if ($Prefix.Contains(' ') -and (Test-PathHasParentTraversal -Path $Prefix)) {
        return $null
    }
    $norm = ConvertTo-NormalizedWindowsPath -Path $Prefix
    if ([string]::IsNullOrWhiteSpace($norm)) { return $null }
    if ([IO.File]::Exists($norm)) {
        return $norm
    }
    $rawTrimmed = $Prefix.TrimEnd()
    if (-not $rawTrimmed.EndsWith('\', [System.StringComparison]::Ordinal) -and
        -not $rawTrimmed.EndsWith('/', [System.StringComparison]::Ordinal)) {
        $ext = $null
        try { $ext = [IO.Path]::GetExtension($norm) } catch { $ext = $null }
        if ([string]::IsNullOrEmpty($ext)) {
            $withExe = "$norm.exe"
            if ([IO.File]::Exists($withExe)) {
                return $withExe
            }
        }
    }
    return $null
}

function Test-NormalizedExecutableMatchesTarget {
    param(
        [string]$NormExe,
        [string]$NormTarget,
        [string]$CanonTarget,
        [string]$TargetLeaf
    )
    if ([string]::IsNullOrWhiteSpace($NormExe)) { return $false }
    if ($NormExe.Equals($NormTarget, [System.StringComparison]::OrdinalIgnoreCase) -or
        $NormExe.Equals($CanonTarget, [System.StringComparison]::OrdinalIgnoreCase)) {
        return $true
    }
    $exeLeaf = $null
    try { $exeLeaf = [IO.Path]::GetFileName($NormExe) } catch { }
    $shouldResolveCanonical = [IO.File]::Exists($NormExe) -or (
        -not [string]::IsNullOrWhiteSpace($TargetLeaf) -and
        -not [string]::IsNullOrWhiteSpace($exeLeaf) -and
        $exeLeaf.Equals($TargetLeaf, [System.StringComparison]::OrdinalIgnoreCase)
    )
    if ($shouldResolveCanonical) {
        $canonExe = Resolve-CanonicalWindowsPath -Path $NormExe
        if (-not [string]::IsNullOrWhiteSpace($canonExe) -and
            $canonExe.Equals($CanonTarget, [System.StringComparison]::OrdinalIgnoreCase)) {
            return $true
        }
    }
    return $false
}

function Get-CommandExecutablePath {
    param([string]$Command)
    if ([string]::IsNullOrWhiteSpace($Command)) { return $null }
    $trimmed = $Command.Replace("`t", " ").Trim()
    if ([string]::IsNullOrEmpty($trimmed)) { return $null }
    if ($trimmed.StartsWith('"', [System.StringComparison]::Ordinal)) {
        $rest = $trimmed.Substring(1)
        $endQuote = $rest.IndexOf('"')
        $exe = if ($endQuote -ge 0) { $rest.Substring(0, $endQuote) } else { $rest }
        $norm = ConvertTo-NormalizedWindowsPath -Path $exe
        if (-not [string]::IsNullOrWhiteSpace($norm) -and -not [IO.File]::Exists($norm)) {
            $rawTrimmed = $exe.TrimEnd()
            if (-not $rawTrimmed.EndsWith('\', [System.StringComparison]::Ordinal) -and
                -not $rawTrimmed.EndsWith('/', [System.StringComparison]::Ordinal)) {
                $ext = $null
                try { $ext = [IO.Path]::GetExtension($norm) } catch { $ext = $null }
                if ([string]::IsNullOrEmpty($ext) -and [IO.File]::Exists("$norm.exe")) {
                    return "$norm.exe"
                }
            }
        }
        return $norm
    }

    $prefixes = Get-LeftToRightWhitespacePrefixes -Text $trimmed
    foreach ($prefix in $prefixes) {
        $diskExe = Resolve-ExistingExecutablePrefix -Prefix $prefix
        if (-not [string]::IsNullOrWhiteSpace($diskExe)) {
            return $diskExe
        }
    }
    foreach ($prefix in $prefixes) {
        if ($prefix.Contains(' ') -and (Test-PathHasParentTraversal -Path $prefix)) { continue }
        if ($prefix.EndsWith(".exe", [System.StringComparison]::OrdinalIgnoreCase)) {
            $norm = ConvertTo-NormalizedWindowsPath -Path $prefix
            if (-not [string]::IsNullOrWhiteSpace($norm)) {
                return $norm
            }
        }
    }
    $spaceIdx = $trimmed.IndexOf(' ')
    $exe = if ($spaceIdx -ge 0) { $trimmed.Substring(0, $spaceIdx) } else { $trimmed }
    return (ConvertTo-NormalizedWindowsPath -Path $exe)
}

function Test-RunCommandMatchesExecutable {
    param(
        [string]$Command,
        [string]$TargetExe
    )
    $normTarget = ConvertTo-NormalizedWindowsPath -Path $TargetExe
    if ([string]::IsNullOrWhiteSpace($normTarget) -or [string]::IsNullOrWhiteSpace($Command)) {
        return $false
    }
    $canonTarget = Resolve-CanonicalWindowsPath -Path $normTarget
    if ([string]::IsNullOrWhiteSpace($canonTarget)) {
        $canonTarget = $normTarget
    }
    $targetLeaf = $null
    try { $targetLeaf = [IO.Path]::GetFileName($normTarget) } catch { }

    $candidates = New-Object System.Collections.Generic.List[string]
    $candidates.Add($Command)
    $expanded = [Environment]::ExpandEnvironmentVariables($Command)
    if (-not [string]::IsNullOrWhiteSpace($expanded) -and
        -not $expanded.Equals($Command, [System.StringComparison]::Ordinal)) {
        $candidates.Add($expanded)
    }

    foreach ($cand in $candidates) {
        $trimmedCand = $cand.Replace("`t", " ").Trim()
        if ([string]::IsNullOrEmpty($trimmedCand)) { continue }

        if ($trimmedCand.StartsWith('"', [System.StringComparison]::Ordinal)) {
            $rest = $trimmedCand.Substring(1)
            $endQuote = $rest.IndexOf('"')
            $exe = if ($endQuote -ge 0) { $rest.Substring(0, $endQuote) } else { $rest }
            $normExe = ConvertTo-NormalizedWindowsPath -Path $exe
            if (-not [string]::IsNullOrWhiteSpace($normExe)) {
                $resolvedQuoted = $normExe
                if (-not [IO.File]::Exists($normExe)) {
                    $rawTrimmed = $exe.TrimEnd()
                    if (-not $rawTrimmed.EndsWith('\', [System.StringComparison]::Ordinal) -and
                        -not $rawTrimmed.EndsWith('/', [System.StringComparison]::Ordinal)) {
                        $ext = $null
                        try { $ext = [IO.Path]::GetExtension($normExe) } catch { $ext = $null }
                        if ([string]::IsNullOrEmpty($ext) -and [IO.File]::Exists("$normExe.exe")) {
                            $resolvedQuoted = "$normExe.exe"
                        }
                    }
                }
                if (Test-NormalizedExecutableMatchesTarget -NormExe $resolvedQuoted -NormTarget $normTarget -CanonTarget $canonTarget -TargetLeaf $targetLeaf) {
                    return $true
                }
            }
            continue
        }

        # Unquoted Run commands follow Windows CreateProcessW left-to-right prefix resolution:
        # stop at the first whitespace-delimited prefix that exists as a file on disk (or <prefix>.exe).
        $prefixes = Get-LeftToRightWhitespacePrefixes -Text $trimmedCand
        $resolvedDiskExe = $null
        foreach ($prefix in $prefixes) {
            $diskExe = Resolve-ExistingExecutablePrefix -Prefix $prefix
            if (-not [string]::IsNullOrWhiteSpace($diskExe)) {
                $resolvedDiskExe = $diskExe
                break
            }
        }
        if (-not [string]::IsNullOrWhiteSpace($resolvedDiskExe)) {
            if (Test-NormalizedExecutableMatchesTarget -NormExe $resolvedDiskExe -NormTarget $normTarget -CanonTarget $canonTarget -TargetLeaf $targetLeaf) {
                return $true
            }
            continue
        }

        # Fallback when no prefix exists on disk: match non-traversal prefixes left-to-right.
        foreach ($prefix in $prefixes) {
            if (Test-PathHasParentTraversal -Path $prefix) { continue }
            $normExe = ConvertTo-NormalizedWindowsPath -Path $prefix
            if (Test-NormalizedExecutableMatchesTarget -NormExe $normExe -NormTarget $normTarget -CanonTarget $canonTarget -TargetLeaf $targetLeaf) {
                return $true
            }
        }
    }
    return $false
}

function Resolve-PortableExePath {
    param(
        [string]$ExplicitTargetExe = "",
        [string]$DefaultAppDir = ""
    )
    $raw = if (-not [string]::IsNullOrWhiteSpace($ExplicitTargetExe)) {
        $ExplicitTargetExe.Trim()
    } elseif (-not [string]::IsNullOrWhiteSpace($DefaultAppDir)) {
        Join-Path $DefaultAppDir "DangoFBT.exe"
    } else {
        $null
    }
    if ([string]::IsNullOrWhiteSpace($raw)) { return $null }
    $norm = ConvertTo-NormalizedWindowsPath -Path $raw
    if (-not [string]::IsNullOrWhiteSpace($norm)) {
        return $norm
    }
    try {
        $resolved = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($raw)
        return (ConvertTo-NormalizedWindowsPath -Path $resolved)
    } catch {
        return $null
    }
}

function Resolve-EffectiveConfigDir {
    param(
        [string]$ExplicitConfigDir = "",
        [string]$DangoConfigEnv = $env:DANGOFBT_CONFIG_DIR,
        [string]$SlimeVrConfigEnv = $env:SLIMEVR_CONFIG_DIR,
        [string]$AppDataDir = $env:APPDATA
    )
    $defaultDir = if (-not [string]::IsNullOrWhiteSpace($AppDataDir)) {
        ConvertTo-NormalizedWindowsPath -Path (Join-Path $AppDataDir "dangofbt")
    } else {
        $null
    }

    $override = $null
    $source = "default"
    if (-not [string]::IsNullOrWhiteSpace($ExplicitConfigDir)) {
        $override = $ExplicitConfigDir.Trim()
        $source = "-ConfigDir"
    } elseif (-not [string]::IsNullOrWhiteSpace($DangoConfigEnv)) {
        $override = $DangoConfigEnv.Trim()
        $source = "DANGOFBT_CONFIG_DIR"
    } elseif (-not [string]::IsNullOrWhiteSpace($SlimeVrConfigEnv)) {
        $override = $SlimeVrConfigEnv.Trim()
        $source = "SLIMEVR_CONFIG_DIR"
    }

    if ($null -ne $override) {
        if (Test-IsRootedAbsoluteWindowsPath -Path $override) {
            $normalized = ConvertTo-NormalizedWindowsPath -Path $override
            if (-not [string]::IsNullOrWhiteSpace($normalized)) {
                return [PSCustomObject]@{
                    Path             = $normalized
                    Source           = $source
                    IsCustomOverride = $true
                    RejectedOverride = $null
                }
            }
        }
        return [PSCustomObject]@{
            Path             = $defaultDir
            Source           = "default"
            IsCustomOverride = $false
            RejectedOverride = $override
        }
    }

    return [PSCustomObject]@{
        Path             = $defaultDir
        Source           = "default"
        IsCustomOverride = $false
        RejectedOverride = $null
    }
}

function Test-OfficialSlimeVrDriverPresent {
    param([string]$OpenVrPathsFile = "")
    $pathsFile = $OpenVrPathsFile
    if ([string]::IsNullOrWhiteSpace($pathsFile)) {
        $pathsFile = $env:VR_PATHREG_OVERRIDE
    }
    if ([string]::IsNullOrWhiteSpace($pathsFile) -and -not [string]::IsNullOrWhiteSpace($env:LOCALAPPDATA)) {
        $pathsFile = Join-Path $env:LOCALAPPDATA "openvr\openvrpaths.vrpath"
    }
    if ([string]::IsNullOrWhiteSpace($pathsFile) -or -not (Test-Path -LiteralPath $pathsFile -PathType Leaf)) {
        return $false
    }
    try {
        $raw = [IO.File]::ReadAllText($pathsFile, [Text.Encoding]::UTF8)
        if ([string]::IsNullOrWhiteSpace($raw) -or $raw -notmatch '^\s*\{') {
            return $false
        }
        $data = $raw | ConvertFrom-Json
        if ($null -ne $data.external_drivers) {
            foreach ($entry in @($data.external_drivers)) {
                if ($entry -isnot [string] -or [string]::IsNullOrWhiteSpace($entry)) { continue }
                $manifestPath = [IO.Path]::Combine($entry, "driver.vrdrivermanifest")
                if ([IO.File]::Exists($manifestPath)) {
                    try {
                        $manifest = [IO.File]::ReadAllText($manifestPath, [Text.Encoding]::UTF8) | ConvertFrom-Json
                        if ($null -ne $manifest -and
                            $manifest.PSObject.Properties["name"] -and
                            $manifest.name -is [string] -and
                            $manifest.name.Equals("slimevr", [System.StringComparison]::OrdinalIgnoreCase)) {
                            return $true
                        }
                    } catch { }
                }
            }
        }
        if ($null -ne $data.runtime) {
            foreach ($rt in @($data.runtime)) {
                if ($rt -isnot [string] -or [string]::IsNullOrWhiteSpace($rt)) { continue }
                $builtinManifest = [IO.Path]::Combine($rt, "drivers\slimevr\driver.vrdrivermanifest")
                if ([IO.File]::Exists($builtinManifest)) {
                    return $true
                }
            }
        }
    } catch {
        return $false
    }
    return $false
}

function Remove-MatchingAutostartEntries {
    param(
        [Parameter(Mandatory = $true)][string]$TargetExe,
        [string]$RunRegPath = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run",
        [string[]]$ValueNames = @("dev.dangovr.dangofbt", "io.slimevr-rust")
    )
    $removed = New-Object System.Collections.Generic.List[string]
    $preserved = New-Object System.Collections.Generic.List[string]
    $failed = New-Object System.Collections.Generic.List[string]
    $toDelete = New-Object System.Collections.Generic.List[string]

    $providerPath = ConvertTo-RegistryProviderPath -RegPath $RunRegPath
    if ([string]::IsNullOrWhiteSpace($providerPath) -or -not (Test-Path -LiteralPath $providerPath)) {
        return [PSCustomObject]@{
            Removed   = $removed.ToArray()
            Preserved = $preserved.ToArray()
            Failed    = $failed.ToArray()
        }
    }

    $regKey = $null
    try {
        $regKey = Get-Item -LiteralPath $providerPath -ErrorAction Stop
        foreach ($name in $ValueNames) {
            $rawVal = $regKey.GetValue($name, $null, [Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames)
            if ($null -eq $rawVal) { continue }
            $expandedVal = $regKey.GetValue($name, $null)
            $matches = $false
            if ($rawVal -is [string] -and (Test-RunCommandMatchesExecutable -Command $rawVal -TargetExe $TargetExe)) {
                $matches = $true
            } elseif ($expandedVal -is [string] -and (Test-RunCommandMatchesExecutable -Command $expandedVal -TargetExe $TargetExe)) {
                $matches = $true
            }
            if ($matches) {
                $toDelete.Add($name)
            } else {
                $preserved.Add($name)
            }
        }
    } catch {
        $msg = "Could not inspect startup registry key ($providerPath): $($_.Exception.Message)"
        Write-Warning $msg
        $failed.Add($msg)
    } finally {
        if ($null -ne $regKey) {
            $regKey.Dispose()
        }
    }

    foreach ($name in $toDelete) {
        try {
            Remove-ItemProperty -LiteralPath $providerPath -Name $name -ErrorAction Stop
            $removed.Add($name)
        } catch {
            $msg = "Could not remove startup registry entry '$name' in ${providerPath}: $($_.Exception.Message)"
            Write-Warning $msg
            $failed.Add($msg)
        }
    }

    return [PSCustomObject]@{
        Removed   = $removed.ToArray()
        Preserved = $preserved.ToArray()
        Failed    = $failed.ToArray()
    }
}

function Invoke-DriverAction {
    param([string]$Action, [switch]$RestoreOfficial)
    try {
        & $driverScript -Action $Action -RestoreOfficial:$RestoreOfficial
    } catch {
        Write-Warning $_.Exception.Message
    }
}

function Pause-Step {
    Write-Host ""
    if ($isZh) {
        Read-Host "按回车键继续" | Out-Null
    } else {
        Read-Host "Press Enter to continue" | Out-Null
    }
}

function Invoke-PortablePreUninstallCleanup {
    param(
        [switch]$NonInteractive,
        [switch]$RestoreOfficial,
        [switch]$RemoveFirewall,
        [string]$TargetExe = "",
        [string]$ConfigDir = "",
        [string]$RunRegPath = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Run",
        [string]$OpenVrPathsFile = "",
        [string]$SteamVrSettingsFile = "",
        [switch]$NoHttpApi,
        [string]$DriverScriptPath = $driverScript,
        [string]$FirewallScriptPath = $fwScript
    )

    $portableExe = Resolve-PortableExePath -ExplicitTargetExe $TargetExe -DefaultAppDir $appDir
    $portableRoot = if (-not [string]::IsNullOrWhiteSpace($portableExe)) {
        Split-Path -Parent $portableExe
    } else {
        $appDir
    }
    $configInfo = Resolve-EffectiveConfigDir -ExplicitConfigDir $ConfigDir
    $effectiveConfigDir = $configInfo.Path
    $failures = New-Object System.Collections.Generic.List[string]

    if ($isZh) {
        Write-Host "正在清理便携版 DangoFBT 的系统集成..." -ForegroundColor Cyan
        Write-Host "目标可执行文件：$portableExe"
    } else {
        Write-Host "Cleaning up system integrations for portable DangoFBT..." -ForegroundColor Cyan
        Write-Host "Target executable: $portableExe"
    }

    if (-not [string]::IsNullOrWhiteSpace($configInfo.RejectedOverride)) {
        if ($isZh) {
            Write-Warning "已忽略非绝对路径的配置目录覆盖 '$($configInfo.RejectedOverride)'，改用默认目录：$effectiveConfigDir"
        } else {
            Write-Warning "Ignoring non-absolute config directory override '$($configInfo.RejectedOverride)'; falling back to default: $effectiveConfigDir"
        }
    }

    # 1. SteamVR driver & auto-launch registrations
    $officialPresent = Test-OfficialSlimeVrDriverPresent -OpenVrPathsFile $OpenVrPathsFile
    $shouldRestoreOfficial = $RestoreOfficial.IsPresent
    if (-not $NonInteractive -and $officialPresent) {
        $restoreReply = Read-Host $(if ($isZh) {
            "检测到官方 SlimeVR SteamVR 驱动，是否在清理后重新启用？(Y/n)"
        } else {
            "Official SlimeVR SteamVR driver detected. Re-enable it after cleanup? (Y/n)"
        })
        $trimmedRestore = if ($null -ne $restoreReply) { $restoreReply.Trim() } else { "" }
        $shouldRestoreOfficial = ([string]::IsNullOrEmpty($trimmedRestore) -or ($trimmedRestore -imatch '^y(es)?$'))
    }

    if (-not [string]::IsNullOrWhiteSpace($DriverScriptPath) -and (Test-Path -LiteralPath $DriverScriptPath -PathType Leaf)) {
        $driverArgs = @{
            Action              = "uninstall"
            ScopeDriverToTarget = $true
        }
        if (-not [string]::IsNullOrWhiteSpace($portableExe)) {
            $driverArgs.TargetExe = $portableExe
        }
        if (-not [string]::IsNullOrWhiteSpace($effectiveConfigDir)) {
            $driverArgs.ConfigDir = $effectiveConfigDir
        }
        if ($shouldRestoreOfficial) {
            $driverArgs.RestoreOfficial = $true
        } else {
            $driverArgs.SkipRestoreOfficial = $true
        }
        if (-not [string]::IsNullOrWhiteSpace($OpenVrPathsFile)) {
            $driverArgs.OpenVrPathsFile = $OpenVrPathsFile
        }
        if (-not [string]::IsNullOrWhiteSpace($SteamVrSettingsFile)) {
            $driverArgs.SteamVrSettingsFile = $SteamVrSettingsFile
        }
        if ($NoHttpApi) {
            $driverArgs.NoHttpApi = $true
        }
        try {
            $global:LASTEXITCODE = 0
            $driverOutput = @(& $DriverScriptPath @driverArgs)
            $driverExit = $LASTEXITCODE
            foreach ($line in $driverOutput) {
                if ($null -ne $line) { Write-Host "$line" }
            }
            if ($driverExit -and $driverExit -ne 0) {
                $msg = "steamvr-driver.ps1 exited with code $driverExit."
                Write-Warning $msg
                $failures.Add("SteamVR cleanup: $msg")
            }
        } catch {
            $msg = "SteamVR cleanup failed: $($_.Exception.Message)"
            Write-Warning $msg
            $failures.Add($msg)
        }
    } else {
        $msg = "SteamVR driver script not found; skipping SteamVR cleanup: $DriverScriptPath"
        Write-Warning $msg
        $failures.Add($msg)
    }

    # 2. Startup autostart (HKCU\...\Run) entries matching this portable executable
    if (-not [string]::IsNullOrWhiteSpace($portableExe)) {
        $autostart = Remove-MatchingAutostartEntries -TargetExe $portableExe -RunRegPath $RunRegPath
        if ($autostart.Removed.Count -gt 0) {
            if ($isZh) {
                Write-Host "已移除开机自启项：$($autostart.Removed -join ', ')"
            } else {
                Write-Host "Removed startup autostart entry: $($autostart.Removed -join ', ')"
            }
        } else {
            if ($isZh) {
                Write-Host "未找到指向当前便携版的开机自启项。"
            } else {
                Write-Host "No startup autostart entries targeting this portable build were found."
            }
        }
        if ($autostart.Preserved.Count -gt 0) {
            if ($isZh) {
                Write-Host "已保留指向其他安装路径的开机自启项：$($autostart.Preserved -join ', ')"
            } else {
                Write-Host "Preserved startup autostart entry for another installation: $($autostart.Preserved -join ', ')"
            }
        }
        if ($autostart.Failed.Count -gt 0) {
            foreach ($err in $autostart.Failed) {
                $failures.Add("Autostart cleanup: $err")
            }
        }
    } else {
        $msg = "Could not resolve target executable path for autostart cleanup."
        Write-Warning $msg
        $failures.Add("Autostart cleanup: $msg")
    }

    # 3. Optional Windows Firewall rule removal (defaults to No to avoid unexpected UAC)
    $shouldRemoveFirewall = $RemoveFirewall.IsPresent
    if (-not $NonInteractive) {
        if ($isZh) {
            Write-Host "注意：移除防火墙例外会删除本机上所有 DangoFBT 及旧版 SlimeVR-Rust 防火墙规则（包括其他安装目录的 DangoFBT）。" -ForegroundColor Yellow
        } else {
            Write-Host "Note: Removing firewall rules deletes ALL DangoFBT and legacy SlimeVR-Rust firewall rules on this PC (including any other DangoFBT installation)." -ForegroundColor Yellow
        }
        $fwReply = Read-Host $(if ($isZh) {
            "是否同时移除本机所有 DangoFBT / 旧版 SlimeVR-Rust Windows 防火墙例外？[需要管理员权限] (y/N)"
        } else {
            "Also remove ALL DangoFBT / legacy SlimeVR-Rust Windows Firewall rules on this PC? [Requires Admin] (y/N)"
        })
        $trimmedFw = if ($null -ne $fwReply) { $fwReply.Trim() } else { "" }
        $shouldRemoveFirewall = ($trimmedFw -imatch '^y(es)?$')
    }

    if ($shouldRemoveFirewall) {
        if (-not [string]::IsNullOrWhiteSpace($FirewallScriptPath) -and (Test-Path -LiteralPath $FirewallScriptPath -PathType Leaf)) {
            try {
                $global:LASTEXITCODE = 0
                $fwOutput = @(& $FirewallScriptPath -Action remove -AppExe $portableExe)
                $fwExit = $LASTEXITCODE
                foreach ($line in $fwOutput) {
                    if ($null -ne $line) { Write-Host "$line" }
                }
                if ($fwExit -and $fwExit -ne 0) {
                    $msg = "windows-firewall.ps1 exited with code $fwExit."
                    Write-Warning $msg
                    $failures.Add("Firewall cleanup: $msg")
                }
            } catch {
                $msg = "Windows Firewall cleanup failed: $($_.Exception.Message)"
                Write-Warning $msg
                $failures.Add($msg)
            }
        } else {
            $msg = "Firewall script not found; skipping firewall cleanup: $FirewallScriptPath"
            Write-Warning $msg
            $failures.Add($msg)
        }
    } else {
        if ($isZh) {
            Write-Host "已跳过移除 Windows 防火墙例外。"
        } else {
            Write-Host "Skipped Windows Firewall rule removal."
        }
    }

    # 4. Print preserved user config and NSH data directories clearly, warning if any lie inside the portable folder
    $nshDataDir = if (-not [string]::IsNullOrWhiteSpace($env:APPDATA)) {
        ConvertTo-NormalizedWindowsPath -Path (Join-Path $env:APPDATA "dev.dangovr.dangofbt")
    } else {
        $null
    }
    $nshLocalDir = if (-not [string]::IsNullOrWhiteSpace($env:LOCALAPPDATA)) {
        ConvertTo-NormalizedWindowsPath -Path (Join-Path $env:LOCALAPPDATA "dev.dangovr.dangofbt")
    } else {
        $null
    }

    $insidePortableDirs = New-Object System.Collections.Generic.List[string]
    foreach ($candidateDir in @($effectiveConfigDir, $nshDataDir, $nshLocalDir)) {
        if ([string]::IsNullOrWhiteSpace($candidateDir)) { continue }
        if (Test-PathIsEqualOrInsideDir -Path $candidateDir -ContainerDir $portableRoot) {
            $alreadyListed = $false
            foreach ($existing in $insidePortableDirs) {
                if ($existing.Equals($candidateDir, [System.StringComparison]::OrdinalIgnoreCase)) {
                    $alreadyListed = $true
                    break
                }
            }
            if (-not $alreadyListed) {
                $insidePortableDirs.Add($candidateDir)
            }
        }
    }
    $hasDataInsidePortable = ($insidePortableDirs.Count -gt 0)
    $hasFailures = ($failures.Count -gt 0)

    Write-Host ""
    if ($hasFailures) {
        if ($isZh) {
            Write-Host "系统集成清理未完全完成（部分步骤失败）：" -ForegroundColor Yellow
            foreach ($failure in $failures) {
                Write-Host "  - $failure" -ForegroundColor Yellow
            }
            Write-Host "请先检查上述失败项并完成未清理内容，再处理便携版文件夹：" -ForegroundColor Yellow
            Write-Host "  $portableRoot"
        } else {
            Write-Host "System integration cleanup completed with errors (partial cleanup):" -ForegroundColor Yellow
            foreach ($failure in $failures) {
                Write-Host "  - $failure" -ForegroundColor Yellow
            }
            Write-Host "Review the failed steps above before removing this portable folder:" -ForegroundColor Yellow
            Write-Host "  $portableRoot"
        }
    } elseif ($hasDataInsidePortable) {
        if ($isZh) {
            Write-Host "系统集成清理完成，但检测到个人配置或数据目录位于当前便携版文件夹内：" -ForegroundColor Yellow
        } else {
            Write-Host "System integration cleanup complete, but user config or data directories are inside this portable folder:" -ForegroundColor Yellow
        }
    } else {
        if ($isZh) {
            Write-Host "系统集成清理完成。现在可以安全删除当前便携版文件夹：" -ForegroundColor Green
            Write-Host "  $portableRoot"
        } else {
            Write-Host "System integration cleanup complete. You can now safely delete this portable folder:" -ForegroundColor Green
            Write-Host "  $portableRoot"
        }
    }

    if ($hasDataInsidePortable) {
        foreach ($insideDir in $insidePortableDirs) {
            Write-Host "  - $insideDir" -ForegroundColor Yellow
        }
        if ($isZh) {
            Write-Warning "警告：直接删除便携版文件夹 ($portableRoot) 会同时删除上述配置与校准数据！请在删除便携版文件夹之前，先将其移走或备份。"
        } else {
            Write-Warning "WARNING: Deleting the portable folder ($portableRoot) will also delete the config/data above! Move or back up your config folder BEFORE deleting the portable folder."
        }
    }

    if ($isZh) {
        Write-Host "您的校准与个人配置已保留（未被删除）。"
        if ($configInfo.IsCustomOverride -and $effectiveConfigDir) {
            Write-Host "自定义配置目录（来自 $($configInfo.Source)）："
            Write-Host "  $effectiveConfigDir"
            Write-Host "如需清理其中的配置，请仅手动移除该目录内属于 DangoFBT 的文件，切勿直接删除整个自定义目录。"
            if ($nshDataDir -or $nshLocalDir) {
                Write-Host "如需彻底清空应用数据与缓存，可手动删除："
                if ($nshDataDir) { Write-Host "  NSH 数据目录：  $nshDataDir" }
                if ($nshLocalDir) { Write-Host "  本地缓存目录：  $nshLocalDir" }
            }
        } else {
            Write-Host "如需彻底清空数据，请手动删除："
            if ($effectiveConfigDir) { Write-Host "  配置与校准目录：$effectiveConfigDir" }
            if ($nshDataDir) { Write-Host "  NSH 数据目录：  $nshDataDir" }
            if ($nshLocalDir) { Write-Host "  本地缓存目录：  $nshLocalDir" }
        }
    } else {
        Write-Host "Your calibration and personal profiles were preserved (not deleted)."
        if ($configInfo.IsCustomOverride -and $effectiveConfigDir) {
            Write-Host "Custom config directory ($($configInfo.Source)):"
            Write-Host "  $effectiveConfigDir"
            Write-Host "To clean up settings there, delete only DangoFBT-specific files inside it rather than deleting the entire directory."
            if ($nshDataDir -or $nshLocalDir) {
                Write-Host "For a full wipe of app data and cache, manually delete:"
                if ($nshDataDir) { Write-Host "  NSH app data:      $nshDataDir" }
                if ($nshLocalDir) { Write-Host "  Local app cache:   $nshLocalDir" }
            }
        } else {
            Write-Host "For a full wipe, manually delete:"
            if ($effectiveConfigDir) { Write-Host "  Config & profiles: $effectiveConfigDir" }
            if ($nshDataDir) { Write-Host "  NSH app data:      $nshDataDir" }
            if ($nshLocalDir) { Write-Host "  Local app cache:   $nshLocalDir" }
        }
    }

    return [PSCustomObject]@{
        Succeeded             = (-not $hasFailures)
        ExitCode              = if ($hasFailures) { 1 } else { 0 }
        Failures              = $failures.ToArray()
        HasDataInsidePortable = $hasDataInsidePortable
        InsidePortableDirs    = $insidePortableDirs.ToArray()
    }
}

if ($MyInvocation.InvocationName -eq '.') {
    return
}

if ($Action -eq "cleanup") {
    $effectiveNonInteractive = $NonInteractive.IsPresent -or (Test-IsHostNonInteractive)
    $cleanupResult = Invoke-PortablePreUninstallCleanup `
        -NonInteractive:$effectiveNonInteractive `
        -RestoreOfficial:$RestoreOfficial `
        -RemoveFirewall:$RemoveFirewall `
        -TargetExe $TargetExe `
        -ConfigDir $ConfigDir `
        -RunRegPath $RunRegPath `
        -OpenVrPathsFile $OpenVrPathsFile `
        -SteamVrSettingsFile $SteamVrSettingsFile `
        -NoHttpApi:$NoHttpApi
    if ($null -ne $cleanupResult -and $cleanupResult.ExitCode -ne 0) {
        exit $cleanupResult.ExitCode
    }
    exit 0
}

while ($true) {
    Clear-Host
    if ($isZh) {
        Write-Host "============================================================" -ForegroundColor Cyan
        Write-Host "  DangoFBT 驱动与系统工具 (便携版 / 安装版通用)" -ForegroundColor Cyan
        Write-Host "============================================================" -ForegroundColor Cyan
    } else {
        Write-Host "============================================================" -ForegroundColor Cyan
        Write-Host "  DangoFBT Driver & System Tools (Portable / Installed)" -ForegroundColor Cyan
        Write-Host "============================================================" -ForegroundColor Cyan
    }
    Write-Host ""

    if (Test-Path -LiteralPath $driverScript -PathType Leaf) {
        Invoke-DriverAction status
    }
    if (Test-Path -LiteralPath $fwScript -PathType Leaf) {
        & $fwScript -Action status
    }

    Write-Host ""
    Write-Host "------------------------------------------------------------"
    if ($isZh) {
        Write-Host "  [1] 安装 / 注册并启用 DangoFBT SteamVR 驱动 (无需管理员)"
        Write-Host "  [2] 移除 / 注销 DangoFBT SteamVR 驱动 (无需管理员)"
        Write-Host "  [3] 启用 DangoFBT 驱动，禁用 SlimeVR 驱动"
        Write-Host "  [4] 启用 SlimeVR 驱动，禁用 DangoFBT 驱动"
        Write-Host "  [5] 添加 / 更新 Windows 防火墙例外 [按需请求管理员]"
        Write-Host "  [6] 移除 Windows 防火墙例外 [按需请求管理员]"
        Write-Host "  [7] 安装 ESP USB 串口驱动 (CH340 / CP210x / CH343) [按需请求管理员]"
        Write-Host "  [8] 刷新状态"
        Write-Host "  [9] 删除便携版前清理系统集成 (SteamVR / 自启 / 防火墙)"
        Write-Host "  [0] 退出"
    } else {
        Write-Host "  [1] Register & enable DangoFBT SteamVR driver (no admin)"
        Write-Host "  [2] Unregister / remove DangoFBT SteamVR driver (no admin)"
        Write-Host "  [3] Enable the DangoFBT driver and disable the SlimeVR driver"
        Write-Host "  [4] Enable the SlimeVR driver and disable the DangoFBT driver"
        Write-Host "  [5] Add / update Windows Firewall exceptions [Admin on demand]"
        Write-Host "  [6] Remove Windows Firewall exceptions [Admin on demand]"
        Write-Host "  [7] Install ESP USB-to-Serial drivers (CH340 / CP210x / CH343) [Admin on demand]"
        Write-Host "  [8] Refresh status"
        Write-Host "  [9] Clean up system integrations before deleting portable folder"
        Write-Host "  [0] Exit"
    }
    Write-Host "------------------------------------------------------------"

    $choice = Read-Host $(if ($isZh) { "请输入选项编号" } else { "Select an option" })
    Write-Host ""

    switch ($choice.Trim()) {
        "1" {
            Invoke-DriverAction register
            Pause-Step
        }
        "2" {
            $restore = Read-Host $(if ($isZh) { "是否同时在 SteamVR 中重新启用 SlimeVR 驱动？(y/N)" } else { "Also re-enable the SlimeVR driver in SteamVR? (y/N)" })
            Invoke-DriverAction unregister -RestoreOfficial:($restore -match "^y")
            Pause-Step
        }
        "3" {
            Invoke-DriverAction switch-dango
            Pause-Step
        }
        "4" {
            Invoke-DriverAction switch-official
            Pause-Step
        }
        "5" {
            & $fwScript -Action add
            Pause-Step
        }
        "6" {
            & $fwScript -Action remove
            Pause-Step
        }
        "7" {
            & $espScript -Action status
            Write-Host ""
            if ($isZh) {
                Write-Host "  [A] 全部安装 (CH340 + CP210x + CH343)"
                Write-Host "  [1] CH340 / CH341 (NodeMCU v3 / Wemos / SlimeVR)"
                Write-Host "  [2] CP210x (NodeMCU v2 / Silicon Labs)"
                Write-Host "  [3] CH343 / CH9102x (ESP32-C3/S3 等)"
                Write-Host "  [0] 返回"
            } else {
                Write-Host "  [A] Install all (CH340 + CP210x + CH343)"
                Write-Host "  [1] CH340 / CH341 (NodeMCU v3 / Wemos / SlimeVR)"
                Write-Host "  [2] CP210x (NodeMCU v2 / Silicon Labs)"
                Write-Host "  [3] CH343 / CH9102x (ESP32-C3/S3 / newer boards)"
                Write-Host "  [0] Back"
            }
            $espChoice = (Read-Host $(if ($isZh) { "选择要安装的驱动" } else { "Select driver" })).Trim().ToUpperInvariant()
            switch ($espChoice) {
                "A" { & $espScript -Action install -Drivers "all"; Pause-Step }
                "1" { & $espScript -Action install -Drivers "CH340"; Pause-Step }
                "2" { & $espScript -Action install -Drivers "CP210x"; Pause-Step }
                "3" { & $espScript -Action install -Drivers "CH343"; Pause-Step }
                default { }
            }
        }
        "8" { }
        "9" {
            $null = Invoke-PortablePreUninstallCleanup
            Pause-Step
        }
        "0" { exit 0 }
        default {
            Write-Warning $(if ($isZh) { "无效选项：$choice" } else { "Invalid option: $choice" })
            Start-Sleep -Seconds 1
        }
    }
}
