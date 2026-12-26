<#
.SYNOPSIS
Manages Windows Firewall rules for DangoFBT using native NetSecurity cmdlets
(zero netsh OEM/GBK garbling) and on-demand UAC elevation, cleaning up any legacy
SlimeVR-Rust firewall rules automatically.
#>
[CmdletBinding()]
param(
    [ValidateSet("add", "remove", "status")]
    [string]$Action = "status",
    [string]$AppExe = "",
    [string]$GroupName = "DangoFBT",
    [switch]$NoElevate
)

$ErrorActionPreference = "Stop"
$utf8NoBom = New-Object System.Text.UTF8Encoding $false
[Console]::OutputEncoding = $utf8NoBom
$OutputEncoding = $utf8NoBom

$LegacyGroupName = "SlimeVR-Rust"

function Test-IsAdmin {
    $id = [Security.Principal.WindowsIdentity]::GetCurrent()
    $principal = New-Object Security.Principal.WindowsPrincipal($id)
    return $principal.IsInRole([Security.Principal.WindowsBuiltInRole]::Administrator)
}

function Resolve-AppExe {
    if (-not [string]::IsNullOrWhiteSpace($AppExe)) {
        return $AppExe
    }
    $roots = @($PSScriptRoot, (Split-Path -Parent $PSScriptRoot))
    foreach ($root in $roots) {
        if ([string]::IsNullOrWhiteSpace($root)) { continue }
        $cand = Join-Path $root "DangoFBT.exe"
        if (Test-Path -LiteralPath $cand -PathType Leaf) {
            return (Resolve-Path -LiteralPath $cand).Path
        }
    }
    return ""
}

function Get-RuleNamesForGroup {
    param([string]$Group)
    return @(
        "$Group-App-In",
        "$Group-App-Out",
        "$Group-UDP-6969-In",
        "$Group-UDP-6969-Out",
        "$Group-UDP-35903-In",
        "$Group-UDP-35903-Out",
        "$Group-TCP-21115-In",
        "$Group-TCP-21115-Out",
        "$Group-TCP-21110-In",
        "$Group-TCP-21110-Out",
        "$Group-UDP-8266-In",
        "$Group-UDP-8266-Out"
    )
}

function Get-DisplayNamePatternsForGroup {
    param([string]$Group)
    return @(
        "$Group Application (*)",
        "$Group UDP *",
        "$Group TCP *"
    )
}

function Get-ExistingRulesForGroup {
    param([string]$Group)
    $found = @()
    try {
        $byGroup = Get-NetFirewallRule -Group $Group -ErrorAction SilentlyContinue
        if ($byGroup) { $found += $byGroup }
    } catch {}
    foreach ($name in (Get-RuleNamesForGroup -Group $Group)) {
        try {
            $r = Get-NetFirewallRule -Name $name -ErrorAction SilentlyContinue
            if ($r) { $found += $r }
        } catch {}
    }
    foreach ($pattern in (Get-DisplayNamePatternsForGroup -Group $Group)) {
        try {
            $byDisplay = Get-NetFirewallRule -DisplayName $pattern -ErrorAction SilentlyContinue
            if ($byDisplay) { $found += $byDisplay }
        } catch {}
    }
    return @($found | Sort-Object -Property Name -Unique)
}

function Get-DuplicateAppRules {
    param([string]$ExePath)
    if ([string]::IsNullOrWhiteSpace($ExePath)) { return @() }
    try {
        return @(Get-NetFirewallApplicationFilter -Program $ExePath -ErrorAction SilentlyContinue |
            Get-NetFirewallRule -ErrorAction SilentlyContinue)
    } catch {
        return @()
    }
}

if ($Action -eq "status") {
    $rules = Get-ExistingRulesForGroup -Group $GroupName
    if ($rules.Count -eq 0) {
        Write-Host "Firewall rules ($GroupName): Not configured"
    } else {
        Write-Host "Firewall rules ($GroupName): $($rules.Count) rule(s) active"
        foreach ($r in $rules) {
            Write-Host "  - $($r.Name) ($($r.Direction), $($r.Action))"
        }
    }
    if ($GroupName -ne $LegacyGroupName) {
        $legacyRules = Get-ExistingRulesForGroup -Group $LegacyGroupName
        if ($legacyRules.Count -gt 0) {
            Write-Host "Legacy firewall rules ($LegacyGroupName): $($legacyRules.Count) rule(s) still present (will be cleaned on add/remove)"
        }
    }
    exit 0
}

$resolvedExe = Resolve-AppExe

if (-not (Test-IsAdmin)) {
    if ($NoElevate) {
        Write-Error "Administrator privileges are required to $Action Windows Firewall rules."
        exit 1
    }
    $argList = @(
        "-NoLogo", "-NoProfile", "-ExecutionPolicy", "Bypass",
        "-File", "`"$PSCommandPath`"",
        "-Action", $Action,
        "-GroupName", "`"$GroupName`"",
        "-NoElevate"
    )
    if (-not [string]::IsNullOrWhiteSpace($resolvedExe)) {
        $argList += @("-AppExe", "`"$resolvedExe`"")
    }
    try {
        $proc = Start-Process -FilePath "powershell.exe" -ArgumentList $argList -Verb RunAs -Wait -PassThru
        exit $proc.ExitCode
    } catch {
        Write-Warning "UAC elevation was cancelled or failed: $($_.Exception.Message)"
        exit 1
    }
}

function Remove-ManagedRules {
    param([string]$ExePath = "")
    $toRemove = @()
    $groups = @($GroupName)
    if ($GroupName -ne $LegacyGroupName) {
        $groups += $LegacyGroupName
    }
    foreach ($grp in $groups) {
        $rules = Get-ExistingRulesForGroup -Group $grp
        if ($rules) { $toRemove += $rules }
    }
    if (-not [string]::IsNullOrWhiteSpace($ExePath)) {
        $dupAppRules = Get-DuplicateAppRules -ExePath $ExePath
        if ($dupAppRules) { $toRemove += $dupAppRules }
    }
    $unique = @($toRemove | Sort-Object -Property Name -Unique)
    $total = 0
    foreach ($r in $unique) {
        Remove-NetFirewallRule -Name $r.Name -ErrorAction SilentlyContinue
        $total++
    }
    return $total
}

if ($Action -eq "remove") {
    $removed = Remove-ManagedRules -ExePath $resolvedExe
    Write-Host "Removed $removed Windows Firewall rule(s) for $GroupName (including any legacy $LegacyGroupName rules)."
    exit 0
}

if ($Action -eq "add") {
    $null = Remove-ManagedRules -ExePath $resolvedExe

    if (-not [string]::IsNullOrWhiteSpace($resolvedExe) -and (Test-Path -LiteralPath $resolvedExe -PathType Leaf)) {
        New-NetFirewallRule -Name "$GroupName-App-In"  -DisplayName "$GroupName Application (Inbound)"  -Group $GroupName -Direction Inbound  -Action Allow -Program $resolvedExe -Profile Private,Domain | Out-Null
        New-NetFirewallRule -Name "$GroupName-App-Out" -DisplayName "$GroupName Application (Outbound)" -Group $GroupName -Direction Outbound -Action Allow -Program $resolvedExe -Profile Private,Domain | Out-Null
        Write-Host "Added program rules for: $resolvedExe"
    }

    $portSpecs = @(
        @{ Name = "$GroupName-UDP-6969";  Label = "$GroupName UDP 6969 (Wi-Fi Trackers)";     Protocol = "UDP"; Port = 6969 },
        @{ Name = "$GroupName-UDP-35903"; Label = "$GroupName UDP 35903 (Discovery)";         Protocol = "UDP"; Port = 35903 },
        @{ Name = "$GroupName-TCP-21115"; Label = "$GroupName TCP 21115 (SolarXR WS)";        Protocol = "TCP"; Port = 21115 },
        @{ Name = "$GroupName-TCP-21110"; Label = "$GroupName TCP 21110 (SlimeVR Compat WS)"; Protocol = "TCP"; Port = 21110 },
        @{ Name = "$GroupName-UDP-8266";  Label = "$GroupName UDP 8266 (ESP OTA)";            Protocol = "UDP"; Port = 8266 }
    )
    foreach ($spec in $portSpecs) {
        New-NetFirewallRule -Name "$($spec.Name)-In"  -DisplayName "$($spec.Label) Inbound"  -Group $GroupName -Direction Inbound  -Action Allow -Protocol $spec.Protocol -LocalPort $spec.Port -Profile Private,Domain | Out-Null
        New-NetFirewallRule -Name "$($spec.Name)-Out" -DisplayName "$($spec.Label) Outbound" -Group $GroupName -Direction Outbound -Action Allow -Protocol $spec.Protocol -LocalPort $spec.Port -Profile Private,Domain | Out-Null
    }
    Write-Host "Configured Windows Firewall exceptions for $GroupName (UDP 6969, 35903, 8266; TCP 21115, 21110)."
    exit 0
}
