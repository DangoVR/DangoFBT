<#
.SYNOPSIS
Verifies U2 Windows Inno Setup installation, upgrade, SteamVR driver task
preservation, signing/updater helper logic, and /APPUPDATE=1 invariants in an
isolated sandbox.

.DESCRIPTION
Runs isolated tests against temporary OpenVR configuration files and staged
directories without touching the current user's SteamVR setup or installed
DangoFBT copy. Also loads and unit-tests the pure helper functions from
`scripts/package-windows.ps1` (signing command quoting with spaces, leaf
certificate publisher matching, build validation, updater config rules).
When -RunLiveSetup is specified (and ISCC.exe is available), compiles isolated
A and B test installers using a unique test AppId, AppName, and CLSID with
VR_PATHREG_OVERRIDE redirected to a temporary file so live install, Beta to Main
and back, marker preservation, rejection, and uninstall checks
never touch any real installation, Start Menu shortcut, registry key, or
SteamVR configuration.
#>
[CmdletBinding()]
param(
    [string]$AppDir = "$PSScriptRoot\..\.nsh\out\DangoFBT",
    [string]$IssTemplate = "$PSScriptRoot\..\packaging\windows\installer.iss",
    [string]$PackageWindowsScript = "$PSScriptRoot\package-windows.ps1",
    [switch]$RunLiveSetup
)

$ErrorActionPreference = "Stop"

function Assert-Condition {
    param(
        [Parameter(Mandatory = $true)][bool]$Condition,
        [Parameter(Mandatory = $true)][string]$Message
    )
    if (-not $Condition) {
        throw "Assertion failed: $Message"
    }
}

function Assert-Throws {
    param(
        [Parameter(Mandatory = $true)][scriptblock]$Action,
        [Parameter(Mandatory = $true)][string]$Message
    )
    $threw = $false
    try {
        & $Action | Out-Null
    } catch {
        $threw = $true
    }
    if (-not $threw) {
        throw "Expected exception: $Message"
    }
}

function Import-PureHelpersFromScript {
    param(
        [Parameter(Mandatory = $true)][string]$ScriptPath,
        [Parameter(Mandatory = $true)][string[]]$FunctionNames
    )
    $tokens = $null
    $errors = $null
    $ast = [System.Management.Automation.Language.Parser]::ParseFile($ScriptPath, [ref]$tokens, [ref]$errors)
    Assert-Condition (-not $errors -or $errors.Count -eq 0) "Syntax error in $ScriptPath"
    $defs = $ast.FindAll({ param($n) $n -is [System.Management.Automation.Language.FunctionDefinitionAst] }, $true)
    $chunks = [System.Collections.Generic.List[string]]::new()
    foreach ($name in $FunctionNames) {
        $match = $defs | Where-Object { $_.Name -eq $name } | Select-Object -First 1
        Assert-Condition ($null -ne $match) "Missing helper function '$name' in $ScriptPath"
        $chunks.Add($match.Extent.Text)
    }
    return ($chunks -join "`n")
}

function Write-FakeDriverBundle {
    param(
        [Parameter(Mandatory = $true)][string]$DriverDir,
        [Parameter(Mandatory = $true)][string]$PayloadTag
    )
    New-Item -ItemType Directory -Path (Join-Path $DriverDir "bin\win64") -Force | Out-Null
    New-Item -ItemType Directory -Path (Join-Path $DriverDir "resources") -Force | Out-Null
    [IO.File]::WriteAllText((Join-Path $DriverDir "driver.vrdrivermanifest"), '{"name":"dangofbt"}', [Text.UTF8Encoding]::new($false))
    [IO.File]::WriteAllText((Join-Path $DriverDir "resources\driver.vrresources"), "resources-$PayloadTag", [Text.UTF8Encoding]::new($false))
    [IO.File]::WriteAllText((Join-Path $DriverDir "bin\win64\driver_dangofbt.dll"), "dll-payload-$PayloadTag", [Text.UTF8Encoding]::new($false))
}

function New-IsolatedOpenVrState {
    param(
        [Parameter(Mandatory = $true)][string]$RootDir,
        [string[]]$ExternalDrivers = @(),
        [hashtable]$Settings = @{}
    )
    New-Item -ItemType Directory -Path $RootDir -Force | Out-Null
    $pathsFile = Join-Path $RootDir "openvrpaths.vrpath"
    $settingsFile = Join-Path $RootDir "steamvr.vrsettings"
    $registry = [ordered]@{
        runtime          = @($RootDir)
        config           = @($RootDir)
        external_drivers = @($ExternalDrivers)
    }
    [IO.File]::WriteAllText($pathsFile, ($registry | ConvertTo-Json -Depth 10), [Text.UTF8Encoding]::new($false))
    [IO.File]::WriteAllText($settingsFile, ($Settings | ConvertTo-Json -Depth 10), [Text.UTF8Encoding]::new($false))
    return [PSCustomObject]@{
        PathsFile    = $pathsFile
        SettingsFile = $settingsFile
    }
}

Write-Host "== 1. Verify installer.iss U2 / APPUPDATE / standalone-inventory invariants" -ForegroundColor Cyan
$issText = [IO.File]::ReadAllText((Resolve-Path -LiteralPath $IssTemplate).ProviderPath)
Assert-Condition ($issText.Contains('ShowLanguageDialog=auto')) "installer.iss must skip language prompt when OS or saved language matches"
Assert-Condition ($issText.Contains('UsePreviousLanguage=yes')) "installer.iss must persist and reuse the confirmed installer language"
Assert-Condition ($issText.Contains('Name: "steamvr_install"; Description: "{cm:TaskSteamVrInstall}"; GroupDescription: "{cm:TaskGroupSteamVr}"; Check: not IsSteamVrRunning; Flags: exclusive')) "installer.iss must default to steamvr_install when SteamVR is not running"
Assert-Condition ($issText.Contains('Name: "steamvr_keep"; Description: "{cm:TaskSteamVrKeep}"; GroupDescription: "{cm:TaskGroupSteamVr}"; Check: IsSteamVrRunning; Flags: exclusive')) "installer.iss must default to steamvr_keep when SteamVR is running"
Assert-Condition ($issText.Contains('Name: "firewall"; Description: "{cm:TaskFirewall}"; GroupDescription: "{cm:TaskGroupSystem}"; Check: not FirewallRulesConfigured')) "installer.iss must auto-select firewall when rules are absent"
Assert-Condition ($issText.Contains('Name: "firewall"; Description: "{cm:TaskFirewall}"; GroupDescription: "{cm:TaskGroupSystem}"; Check: FirewallRulesConfigured; Flags: unchecked')) "installer.iss must skip firewall by default when rules already exist"
Assert-Condition ($issText.Contains('DisableFinishedPage=yes')) "installer.iss must auto-exit on completion with DisableFinishedPage=yes"
Assert-Condition ($issText.Contains('Filename: "{app}\@AppName@.exe"; Check: ShouldLaunchApp; Flags: nowait runasoriginaluser')) "installer.iss must launch app via ShouldLaunchApp without a Finished page checkbox"
Assert-Condition (-not $issText.Contains('postinstall')) "installer.iss must not leave ignored postinstall [Run] entries when DisableFinishedPage=yes"
Assert-Condition ($issText.Contains('AppWasRunning := not IsAppUpdate and InstalledAppRunning;')) "installer.iss must guard AppWasRunning with not IsAppUpdate"
Assert-Condition ($issText.Contains('Excludes: "\drivers\@DriverId@,\nsh\assets\standalone-inventory.json"')) "installer.iss must use comma-separated anchored Excludes for driver and standalone-inventory.json"
Assert-Condition (-not $issText.Contains('Excludes: "drivers\@DriverId@\*;nsh\assets\standalone-inventory.json"')) "installer.iss must not use semicolon in Excludes"
Assert-Condition ($issText.Contains('Type: files; Name: "{app}\nsh\assets\standalone-inventory.json"')) "installer.iss must delete leftover standalone-inventory.json in [InstallDelete]"
Assert-Condition ($issText.Contains('CloseApplications=yes')) "installer.iss must enable CloseApplications=yes"
Assert-Condition ($issText.Contains('RestartApplications=no')) "installer.iss must keep RestartApplications=no"
Assert-Condition ($issText.Contains('if IsUpgrade and (not IsAppUpdate) and (not HasNoCloseApplicationsSwitch) then') -and $issText.Contains('CloseInstalledAppProcesses;')) "installer.iss must gracefully close installed app and overlay helpers on upgrade while respecting /APPUPDATE=1 and /NOCLOSEAPPLICATIONS"
Assert-Condition ($issText.Contains('if not HasNoCloseApplicationsSwitch then') -and $issText.Contains('CloseInstalledAppProcesses;')) "installer.iss must gracefully close installed app processes during uninstall while respecting /NOCLOSEAPPLICATIONS"
Assert-Condition (-not $issText.Contains('InitializeUninstall')) "installer.iss must not close processes or prompt options in InitializeUninstall before user confirmation"
Assert-Condition ($issText.Contains('@ConfigDirName@') -and (-not $issText.Contains('{userappdata}\dangofbt'))) "installer.iss must parameterize config directory via @ConfigDirName@"
Assert-Condition ($issText.Contains('function ResolveConfigDir: String;') -and $issText.Contains('procedure ResolveConfigDirDetails(') -and $issText.Contains('function IsRootedAbsoluteWindowsPath(') -and $issText.Contains("GetEnv('DANGOFBT_CONFIG_DIR')") -and $issText.Contains("GetEnv('SLIMEVR_CONFIG_DIR')") -and $issText.Contains("ExpandConstant('{userappdata}\@ConfigDirName@')")) "installer.iss must validate rooted absolute config directory env overrides"
Assert-Condition ($issText.Contains('procedure UnregisterSteamVrDriver;') -and $issText.Contains('-Action uninstall -TargetExe "') -and $issText.Contains('" -ConfigDir "') -and $issText.Contains('RunOnceId: "UnregisterDangoFbtDriver"')) "installer.iss must run SteamVR uninstall with runtime ResolveConfigDir and supersede legacy UnregisterDangoFbtDriver entries"
Assert-Condition ($issText.Contains('[UninstallDelete]') -and (-not $issText.Contains('Type: filesandordirs; Name: "{app}\drivers"')) -and $issText.Contains('Type: dirifempty; Name: "{app}\drivers"') -and $issText.Contains('Type: dirifempty; Name: "{app}"') -and $issText.Contains('procedure CleanupManagedDriverDir;') -and $issText.Contains('function IsReparsePoint(') -and $issText.Contains('GetFileAttributesW@kernel32.dll stdcall') -and $issText.Contains('function IsManagedDriverBuildDirName(')) "installer.iss must guard reparse points and unrecognized build dirs when cleaning managed driver entries"
Assert-Condition ($issText.Contains('CreateCustomForm(480, 260, False, True)') -and (-not $issText.Contains('CreateCustomForm(ScaleX('))) "installer.iss must pass unscaled base dimensions to CreateCustomForm on Inno Setup 6.6+"
Assert-Condition ($issText.Contains('function GetPurgeTargetSummary: String;') -and $issText.Contains("ExpandConstant('{localappdata}\@AppId@')")) "installer.iss must expose all 3 purge targets via shared GetPurgeTargetSummary"
Assert-Condition ($issText.Contains('function HasAnyFirewallRule: Boolean;') -and $issText.Contains('function IsExactFirewallRuleNameForGroup(') -and $issText.Contains('function MatchesFirewallDisplayNameForGroup(') -and $issText.Contains('RegGetValueNames(HKEY_LOCAL_MACHINE, FirewallRulesRegKey, Names)') -and $issText.Contains("'|app='") -and $issText.Contains("'|embedctxt=@AppName@|'") -and $issText.Contains("'|embedctxt=slimevr-rust|'") -and (-not $issText.Contains("'|name=@AppName@'")) -and (-not $issText.Contains("StartsWithText(Names[I], '@AppName@-')"))) "installer.iss must inspect exact firewall rules matching windows-firewall.ps1 criteria without loose prefix matches"
Assert-Condition ($issText.Contains('Firewall removal command finished, but matching firewall rules remain.')) "installer.iss must distinguish firewall command launch failure from residual firewall rules"
Assert-Condition ($issText.Contains('procedure CleanupUserData;') -and $issText.Contains('function IsSafePurgeDir(const Dir: String; const IsCustomOverride: Boolean): Boolean;') -and $issText.Contains('function HasDangoFbtConfigMarkers(') -and $issText.Contains('RefusedDirs') -and $issText.Contains('FailedDirs') -and $issText.Contains('Refused to purge unsafe or unverified directory:') -and $issText.Contains('Failed to completely remove user data directory during purge:')) "installer.iss must verify custom purge markers and separate refused unsafe paths from failed locked deletions"
Assert-Condition ($issText.Contains("HasCommandLineSwitch('/PURGEDATA=1')") -and $issText.Contains("HasCommandLineSwitch('/REMOVEFIREWALL=1')")) "installer.iss must parse /PURGEDATA=1 and /REMOVEFIREWALL=1 CLI switches"
Assert-Condition ($issText.Contains('SuppressibleMsgBox(') -and $issText.Contains('MB_YESNO or MB_DEFBUTTON2, IDNO')) "installer.iss must double-confirm user data purge defaulting to No"
Assert-Condition ($issText.Contains('-Action remove -AppExe "') -and $issText.Contains('-GroupName "@AppName@" -NoElevate') -and $issText.Contains("ShellExec('runas', PowerShellExe,")) "installer.iss must remove firewall rules via single elevated ShellExec with -NoElevate and tolerate UAC decline"
Assert-Condition ($issText.Contains("trying-*.nshpkg") -and $issText.Contains('OverlapsRoamingAppDir') -and $issText.Contains("NshUpdatesDir + '\staging'") -and $issText.Contains("NshUpdatesDir + '\last-update-error.log'") -and (-not $issText.Contains("TryDeleteFileLogged(ConfigDir + '\steamvr-app.vrmanifest')"))) "installer.iss Level 0 cleanup must handle overlapping ConfigDir == {userappdata}\@AppId@ selectively without blindly deleting steamvr-app.vrmanifest"
Assert-Condition ($issText.Contains('@SignDirectives@')) "installer.iss must expose @SignDirectives@"
Assert-Condition ($issText.Contains('@UpdaterHelperFile@')) "installer.iss must expose @UpdaterHelperFile@"
Assert-Condition ($issText.Contains('Tasks: steamvr_install; Check: not IsAppUpdate; Flags: runhidden waituntilterminated')) "steamvr-driver.ps1 must be skipped during /APPUPDATE=1"
Assert-Condition ($issText.Contains('Tasks: firewall or esp; Check: not IsAppUpdate; Flags: shellexec waituntilterminated')) "elevated setup must be skipped during /APPUPDATE=1"
Assert-Condition ($issText.Contains('DestName: "install.pending"; Tasks: steamvr_install; Check: not IsAppUpdate')) "install.pending must be skipped during /APPUPDATE=1"

$pkgWinText = [IO.File]::ReadAllText((Resolve-Path -LiteralPath $PackageWindowsScript).ProviderPath)
Assert-Condition ($pkgWinText.Contains(".Replace('@ConfigDirName@', 'dangofbt')")) "package-windows.ps1 must substitute @ConfigDirName@ with dangofbt"
foreach ($cmKey in @(
    'UninstallOptionsTitle',
    'UninstallOptionsDesc',
    'UninstallPurgeDataLabel',
    'UninstallPurgeDataHint',
    'UninstallRemoveFirewallLabel',
    'UninstallRemoveFirewallHint',
    'UninstallContinueButton',
    'UninstallPurgeConfirm'
)) {
    Assert-Condition ($pkgWinText.Contains("Cm = `"$cmKey`"")) "package-windows.ps1 must wire CustomMessage '$cmKey'"
}

Write-Host "== 2. Unit-test package-windows.ps1 signing, leaf publisher, and updater helpers" -ForegroundColor Cyan
$pkgWinPath = (Resolve-Path -LiteralPath $PackageWindowsScript).ProviderPath
$helperSource = Import-PureHelpersFromScript -ScriptPath $pkgWinPath -FunctionNames @(
    'Assert-ValidBuildNumber',
    'Assert-Base64Key32',
    'Assert-UpdaterUrl',
    'Assert-RootKeysBlock',
    'Assert-OptionalStrictBool',
    'Build-UpdaterConfigJson',
    'Split-SignToolTokens',
    'Format-InnoSignToolToken',
    'Resolve-SignToolSpec',
    'Parse-X509SubjectRdns',
    'Test-PublisherMatchesLeafCertificate'
)
. ([scriptblock]::Create($helperSource))

# 2a. Build number validation (1..65535).
Assert-Condition ((Assert-ValidBuildNumber 1) -eq 1) "build=1 should be accepted"
Assert-Condition ((Assert-ValidBuildNumber 65535) -eq 65535) "build=65535 should be accepted"
Assert-Throws { Assert-ValidBuildNumber $null } "null build must fail"
Assert-Throws { Assert-ValidBuildNumber 0 } "build=0 must fail"
Assert-Throws { Assert-ValidBuildNumber -1 } "build=-1 must fail"
Assert-Throws { Assert-ValidBuildNumber 65536 } "build=65536 must fail"
Assert-Throws { Assert-ValidBuildNumber "2" } "string build must fail"
Assert-Throws { Assert-ValidBuildNumber $true } "bool build must fail"

# 2b. SignTool quoting & paths with spaces.
$signCmdSpaces = '$qC:\Program Files (x86)\Windows Kits\10\bin\10.0.22621.0\x64\signtool.exe$q sign /f "C:\My Certs\release cert.pfx" /fd sha256 "$f"'
$spec = Resolve-SignToolSpec -CommandTemplate $signCmdSpaces -TimestampUrl "http://timestamp.digicert.com"
Assert-Condition ($spec.Executable -eq 'C:\Program Files (x86)\Windows Kits\10\bin\10.0.22621.0\x64\signtool.exe') "SignTool executable with spaces must parse intact"
Assert-Condition ($spec.ArgTokens -contains 'C:\My Certs\release cert.pfx') "Cert path with spaces must parse intact"
Assert-Condition ($spec.ArgTokens -contains '/tr') "Timestamp /tr flag must be inserted"
Assert-Condition ($spec.ArgTokens[-1] -eq '$f') "Final argument token must be bare `$f"
Assert-Condition ($spec.InnoTemplate.EndsWith(' /tr http://timestamp.digicert.com /td sha256 $f')) "Inno template must insert timestamp before bare `$f without wrapping `$f in quotes"
Assert-Condition (-not $spec.InnoTemplate.Contains('"$f"') -and -not $spec.InnoTemplate.Contains('$q$f$q')) "Inno template must keep `$f unquoted"

# 2c. Exact leaf certificate publisher matching (reject arbitrary substring matches).
Assert-Condition (Test-PublisherMatchesLeafCertificate -Subject 'CN=DangoVR, O=DangoVR, C=US' -SimpleName 'DangoVR' -ExpectedPublisher 'DangoVR') "Exact CN match must pass"
Assert-Condition (Test-PublisherMatchesLeafCertificate -Subject 'CN="DangoVR, Inc.", O="DangoVR, Inc.", C=US' -SimpleName 'DangoVR, Inc.' -ExpectedPublisher 'DangoVR, Inc.') "Quoted RDN with comma must pass"
Assert-Condition (-not (Test-PublisherMatchesLeafCertificate -Subject 'CN=DangoVR Evil Corp, O=Other, C=US' -SimpleName 'DangoVR Evil Corp' -ExpectedPublisher 'DangoVR')) "Partial CN substring must be rejected"
Assert-Condition (-not (Test-PublisherMatchesLeafCertificate -Subject 'CN=Unrelated, OU=DangoVR, C=US' -SimpleName 'Unrelated' -ExpectedPublisher 'DangoVR')) "OU match must not spoof CN/O publisher"

# 2d. Updater config allowHttp rule and manifest without updater block.
$validKey = [Convert]::ToBase64String([byte[]](0..31))
$noUpdaterManifest = [PSCustomObject]@{
    id      = "dev.dangovr.dangofbt"
    name    = "DangoFBT"
    version = "26.12.0-beta.2"
    build   = 2
}
$noUpdaterResult = Build-UpdaterConfigJson -Manifest $noUpdaterManifest -BuildNumber 2 -RequireAppUpdater $false
Assert-Condition ($null -eq $noUpdaterResult) "Manifest without updater block must succeed and return null when updater not required"

# 2d-i. Nightly channel URL default injection, manifest preservation, env override, blank fallback, and rejection.
$savedNightlyEnv = $env:DANGOFBT_UPDATER_NIGHTLY_URL
$savedBetaEnv = $env:DANGOFBT_UPDATER_BETA_URL
$savedStableEnv = $env:DANGOFBT_UPDATER_URL
$savedKeyEnv = $env:DANGOFBT_UPDATER_PUBLIC_KEY
try {
    Remove-Item Env:DANGOFBT_UPDATER_NIGHTLY_URL -ErrorAction SilentlyContinue
    Remove-Item Env:DANGOFBT_UPDATER_BETA_URL -ErrorAction SilentlyContinue
    Remove-Item Env:DANGOFBT_UPDATER_URL -ErrorAction SilentlyContinue
    Remove-Item Env:DANGOFBT_UPDATER_PUBLIC_KEY -ErrorAction SilentlyContinue

    $defaultChannelsManifest = [PSCustomObject]@{
        id      = "dev.dangovr.dangofbt"
        name    = "DangoFBT"
        version = "26.12.0-beta.2"
        build   = 2
        updater = [PSCustomObject]@{
            publicKey = $validKey
        }
    }
    $defaultCfg = (Build-UpdaterConfigJson -Manifest $defaultChannelsManifest -BuildNumber 2 -RequireAppUpdater $true) | ConvertFrom-Json
    Assert-Condition ($defaultCfg.channels.nightly -eq "https://updates.dangovr.dev/dangofbt/nightly/latest.json") "Default nightly URL must be injected"
    Assert-Condition ($defaultCfg.channels.beta -eq "https://updates.dangovr.dev/dangofbt/beta/latest.json") "Default beta URL must be injected"

    $customNightlyManifest = [PSCustomObject]@{
        id      = "dev.dangovr.dangofbt"
        name    = "DangoFBT"
        version = "26.12.0-beta.2"
        build   = 2
        updater = [PSCustomObject]@{
            url       = "https://custom.example/stable/latest.json"
            channels  = [PSCustomObject]@{
                beta    = "https://custom.example/beta/latest.json"
                nightly = "https://custom.example/nightly/latest.json"
            }
            publicKey = $validKey
        }
    }
    $env:DANGOFBT_UPDATER_NIGHTLY_URL = "   "
    $preservedCfg = (Build-UpdaterConfigJson -Manifest $customNightlyManifest -BuildNumber 2 -RequireAppUpdater $true) | ConvertFrom-Json
    Assert-Condition ($preservedCfg.channels.nightly -eq "https://custom.example/nightly/latest.json") "Blank env var must preserve custom manifest nightly URL"

    $env:DANGOFBT_UPDATER_NIGHTLY_URL = "https://override.example/nightly/latest.json"
    $overrideCfg = (Build-UpdaterConfigJson -Manifest $customNightlyManifest -BuildNumber 2 -RequireAppUpdater $true) | ConvertFrom-Json
    Assert-Condition ($overrideCfg.channels.nightly -eq "https://override.example/nightly/latest.json") "DANGOFBT_UPDATER_NIGHTLY_URL must override manifest nightly URL"

    $env:DANGOFBT_UPDATER_NIGHTLY_URL = "http://insecure.example/nightly/latest.json"
    Assert-Throws { Build-UpdaterConfigJson -Manifest $customNightlyManifest -BuildNumber 2 -RequireAppUpdater $true } "Insecure non-loopback nightly URL must fail"
} finally {
    if ($null -eq $savedNightlyEnv) { Remove-Item Env:DANGOFBT_UPDATER_NIGHTLY_URL -ErrorAction SilentlyContinue } else { $env:DANGOFBT_UPDATER_NIGHTLY_URL = $savedNightlyEnv }
    if ($null -eq $savedBetaEnv) { Remove-Item Env:DANGOFBT_UPDATER_BETA_URL -ErrorAction SilentlyContinue } else { $env:DANGOFBT_UPDATER_BETA_URL = $savedBetaEnv }
    if ($null -eq $savedStableEnv) { Remove-Item Env:DANGOFBT_UPDATER_URL -ErrorAction SilentlyContinue } else { $env:DANGOFBT_UPDATER_URL = $savedStableEnv }
    if ($null -eq $savedKeyEnv) { Remove-Item Env:DANGOFBT_UPDATER_PUBLIC_KEY -ErrorAction SilentlyContinue } else { $env:DANGOFBT_UPDATER_PUBLIC_KEY = $savedKeyEnv }
}
$badAllowHttpManifest = [PSCustomObject]@{
    id      = "dev.dangovr.dangofbt"
    name    = "DangoFBT"
    version = "26.12.0-beta.2"
    build   = 2
    updater = [PSCustomObject]@{
        publicKey = $validKey
        allowHttp = $true
    }
}
Assert-Throws { Build-UpdaterConfigJson -Manifest $badAllowHttpManifest -BuildNumber 2 -RequireAppUpdater $true } "allowHttp without source=runtime must fail"
foreach ($nonBool in @("false", "true", 1, 0, $null)) {
    $badBoolManifest = [PSCustomObject]@{
        id      = "dev.dangovr.dangofbt"
        name    = "DangoFBT"
        version = "26.12.0-beta.2"
        build   = 2
        updater = [PSCustomObject]@{
            publicKey = $validKey
            source    = "runtime"
            allowHttp = $nonBool
        }
    }
    Assert-Throws { Build-UpdaterConfigJson -Manifest $badBoolManifest -BuildNumber 2 -RequireAppUpdater $true } "Non-boolean updater.allowHttp ($nonBool) must fail"
    $badPkgBoolManifest = [PSCustomObject]@{
        id      = "dev.dangovr.dangofbt"
        name    = "DangoFBT"
        version = "26.12.0-beta.2"
        build   = 2
        updater = [PSCustomObject]@{
            publicKey = $validKey
            packages  = [PSCustomObject]@{
                roots     = @($validKey)
                source    = "runtime"
                allowHttp = $nonBool
            }
        }
    }
    Assert-Throws { Build-UpdaterConfigJson -Manifest $badPkgBoolManifest -BuildNumber 2 -RequireAppUpdater $true } "Non-boolean packages.allowHttp ($nonBool) must fail"
}

$driverScriptSrc = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot "steamvr-driver.ps1")).ProviderPath
$driverBuildScript = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot "windows-driver-build.ps1")).ProviderPath

$sandbox = Join-Path ([IO.Path]::GetTempPath()) ("dangofbt-installer-test-" + [Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Path $sandbox -Force | Out-Null

$isolatedEnvNames = @(
    "DANGOFBT_CONFIG_DIR",
    "SLIMEVR_CONFIG_DIR",
    "DANGOFBT_STEAMVR_CONFIG_DIR",
    "SLIMEVR_STEAMVR_CONFIG_DIR"
)
$savedEnvState = @{}
foreach ($envName in $isolatedEnvNames) {
    $envPath = "Env:$envName"
    $hadVar = Test-Path $envPath
    $savedEnvState[$envName] = [PSCustomObject]@{
        Present = $hadVar
        Value   = if ($hadVar) { (Get-Item -LiteralPath $envPath).Value } else { $null }
    }
    Remove-Item -LiteralPath $envPath -ErrorAction SilentlyContinue
}
$env:DANGOFBT_CONFIG_DIR = Join-Path $sandbox "isolated-config"

try {
    Write-Host "== 3. Exercise U2 SteamVR driver & upgrade task matrix" -ForegroundColor Cyan

    # Prepare two distinct driver payloads (A and B) plus an official SlimeVR stand-in.
    $srcA = Join-Path $sandbox "src-a\dangofbt"
    $srcB = Join-Path $sandbox "src-b\dangofbt"
    $officialDriver = Join-Path $sandbox "official\slimevr"
    Write-FakeDriverBundle -DriverDir $srcA -PayloadTag "v1"
    Write-FakeDriverBundle -DriverDir $srcB -PayloadTag "v2"
    New-Item -ItemType Directory -Path $officialDriver -Force | Out-Null
    [IO.File]::WriteAllText((Join-Path $officialDriver "driver.vrdrivermanifest"), '{"name":"slimevr"}', [Text.UTF8Encoding]::new($false))

    $buildA = & $driverBuildScript -DriverDir $srcA
    $buildB = & $driverBuildScript -DriverDir $srcB
    Assert-Condition ($buildA -ne $buildB) "Distinct driver payloads must produce distinct build IDs"

    # Scenario 1: Existing registration + locked old DLL during upgrade to build-B.
    $s1 = Join-Path $sandbox "s1-existing"
    $s1App = Join-Path $s1 "app"
    $s1DirA = Join-Path $s1App "drivers\$buildA\dangofbt"
    $s1DirB = Join-Path $s1App "drivers\$buildB\dangofbt"
    New-Item -ItemType Directory -Path (Split-Path $s1DirA) -Force | Out-Null
    Copy-Item -LiteralPath $srcA -Destination (Split-Path $s1DirA) -Recurse
    Copy-Item -LiteralPath $driverScriptSrc -Destination (Join-Path $s1App "steamvr-driver.ps1")
    [IO.File]::WriteAllText((Join-Path $s1App "drivers\current.txt"), $buildA, [Text.Encoding]::ASCII)
    $s1Ovr = New-IsolatedOpenVrState -RootDir $s1 -ExternalDrivers @($s1DirA) -Settings @{
        driver_dangofbt = @{ enable = $true }
    }
    $lockedOldDll = [IO.File]::OpenRead((Join-Path $s1DirA "bin\win64\driver_dangofbt.dll"))
    try {
        New-Item -ItemType Directory -Path (Split-Path $s1DirB) -Force | Out-Null
        Copy-Item -LiteralPath $srcB -Destination (Split-Path $s1DirB) -Recurse
        [IO.File]::WriteAllText((Join-Path $s1App "drivers\current.txt"), $buildB, [Text.Encoding]::ASCII)
        Assert-Condition (Test-Path -LiteralPath (Join-Path $s1DirA "bin\win64\driver_dangofbt.dll")) "Old mapped driver DLL must remain intact"
        & (Join-Path $s1App "steamvr-driver.ps1") -Action register -OpenVrPathsFile $s1Ovr.PathsFile -SteamVrSettingsFile $s1Ovr.SettingsFile -NoHttpApi
        Assert-Condition ($LASTEXITCODE -eq 0) "Startup driver refresh failed for existing registration"
        $updatedPaths = Get-Content -LiteralPath $s1Ovr.PathsFile -Raw | ConvertFrom-Json
        Assert-Condition ($updatedPaths.external_drivers.Count -eq 1 -and $updatedPaths.external_drivers[0] -eq $s1DirB) "Expected registration refreshed to build-B"
    } finally {
        $lockedOldDll.Dispose()
    }

    # Scenario 2: 'keep' marker preserves external registration on uninstall.
    $s2 = Join-Path $sandbox "s2-keep"
    $s2App = Join-Path $s2 "app"
    $s2DirA = Join-Path $s2App "drivers\$buildA\dangofbt"
    New-Item -ItemType Directory -Path (Split-Path $s2DirA) -Force | Out-Null
    Copy-Item -LiteralPath $srcA -Destination (Split-Path $s2DirA) -Recurse
    Copy-Item -LiteralPath $driverScriptSrc -Destination (Join-Path $s2App "steamvr-driver.ps1")
    [IO.File]::WriteAllText((Join-Path $s2App "drivers\current.txt"), $buildA, [Text.Encoding]::ASCII)
    [IO.File]::WriteAllText((Join-Path $s2App "drivers\keep"), $buildA, [Text.Encoding]::ASCII)
    $s2Ovr = New-IsolatedOpenVrState -RootDir $s2 -ExternalDrivers @($officialDriver) -Settings @{
        driver_slimevr = @{ enable = $true }
    }
    & (Join-Path $s2App "steamvr-driver.ps1") -Action uninstall -OpenVrPathsFile $s2Ovr.PathsFile -SteamVrSettingsFile $s2Ovr.SettingsFile -NoHttpApi
    Assert-Condition ($LASTEXITCODE -eq 0) "Uninstall with keep marker should succeed"
    $s2PathsAfter = Get-Content -LiteralPath $s2Ovr.PathsFile -Raw | ConvertFrom-Json
    Assert-Condition ($s2PathsAfter.external_drivers.Count -eq 1 -and $s2PathsAfter.external_drivers[0] -eq $officialDriver) "Keep marker must preserve external driver registration"

    # Scenario 3: Pending registration (install.pending) cleared on register.
    $s3 = Join-Path $sandbox "s3-pending"
    $s3App = Join-Path $s3 "app"
    $s3DirB = Join-Path $s3App "drivers\$buildB\dangofbt"
    New-Item -ItemType Directory -Path (Split-Path $s3DirB) -Force | Out-Null
    Copy-Item -LiteralPath $srcB -Destination (Split-Path $s3DirB) -Recurse
    Copy-Item -LiteralPath $driverScriptSrc -Destination (Join-Path $s3App "steamvr-driver.ps1")
    [IO.File]::WriteAllText((Join-Path $s3App "drivers\current.txt"), $buildB, [Text.Encoding]::ASCII)
    [IO.File]::WriteAllText((Join-Path $s3App "drivers\install.pending"), $buildB, [Text.Encoding]::ASCII)
    $s3Ovr = New-IsolatedOpenVrState -RootDir $s3 -ExternalDrivers @() -Settings @{}
    & (Join-Path $s3App "steamvr-driver.ps1") -Action register -OpenVrPathsFile $s3Ovr.PathsFile -SteamVrSettingsFile $s3Ovr.SettingsFile -NoHttpApi
    Assert-Condition ($LASTEXITCODE -eq 0) "Pending registration failed"
    Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $s3App "drivers\install.pending"))) "install.pending must be cleared after registration"

    # Scenario 4: Alternative driver (SlimeVR enabled, dangofbt disabled) preserved.
    $s4 = Join-Path $sandbox "s4-alt-driver"
    $s4App = Join-Path $s4 "app"
    $s4DirB = Join-Path $s4App "drivers\$buildB\dangofbt"
    New-Item -ItemType Directory -Path (Split-Path $s4DirB) -Force | Out-Null
    Copy-Item -LiteralPath $srcB -Destination (Split-Path $s4DirB) -Recurse
    Copy-Item -LiteralPath $driverScriptSrc -Destination (Join-Path $s4App "steamvr-driver.ps1")
    [IO.File]::WriteAllText((Join-Path $s4App "drivers\current.txt"), $buildB, [Text.Encoding]::ASCII)
    $s4Ovr = New-IsolatedOpenVrState -RootDir $s4 -ExternalDrivers @($officialDriver, $s4DirB) -Settings @{
        driver_slimevr  = @{ enable = $true }
        driver_dangofbt = @{ enable = $false }
    }
    & (Join-Path $s4App "steamvr-driver.ps1") -Action status -OpenVrPathsFile $s4Ovr.PathsFile -SteamVrSettingsFile $s4Ovr.SettingsFile -NoHttpApi | Out-Null
    $s4Settings = Get-Content -LiteralPath $s4Ovr.SettingsFile -Raw | ConvertFrom-Json
    Assert-Condition ($s4Settings.driver_slimevr.enable -eq $true -and $s4Settings.driver_dangofbt.enable -eq $false) "Alternative driver state must stay preserved"

    # Scenario 5: No prior registration.
    $s5 = Join-Path $sandbox "s5-none"
    $s5App = Join-Path $s5 "app"
    $s5DirA = Join-Path $s5App "drivers\$buildA\dangofbt"
    New-Item -ItemType Directory -Path (Split-Path $s5DirA) -Force | Out-Null
    Copy-Item -LiteralPath $srcA -Destination (Split-Path $s5DirA) -Recurse
    Copy-Item -LiteralPath $driverScriptSrc -Destination (Join-Path $s5App "steamvr-driver.ps1")
    [IO.File]::WriteAllText((Join-Path $s5App "drivers\current.txt"), $buildA, [Text.Encoding]::ASCII)
    $s5Ovr = New-IsolatedOpenVrState -RootDir $s5 -ExternalDrivers @() -Settings @{}
    & (Join-Path $s5App "steamvr-driver.ps1") -Action register -OpenVrPathsFile $s5Ovr.PathsFile -SteamVrSettingsFile $s5Ovr.SettingsFile -NoHttpApi
    Assert-Condition ($LASTEXITCODE -eq 0) "Fresh registration with no prior drivers failed"
    $s5PathsAfter = Get-Content -LiteralPath $s5Ovr.PathsFile -Raw | ConvertFrom-Json
    Assert-Condition ($s5PathsAfter.external_drivers.Count -eq 1 -and $s5PathsAfter.external_drivers[0] -eq $s5DirA) "Fresh registration must add dangofbt driver"

    # Scenario 6: Safe SteamVR auto-launch and zombie manifest cleanup on uninstall.
    $utf8NoBomTest = [Text.UTF8Encoding]::new($false)
    function Write-VrManifestFile {
        param(
            [Parameter(Mandatory = $true)][string]$Path,
            [Parameter(Mandatory = $true)][string]$AppKey,
            [string]$BinaryPathWindows = ""
        )
        $parent = Split-Path -Parent $Path
        if ($parent) { New-Item -ItemType Directory -Path $parent -Force | Out-Null }
        $appEntry = [ordered]@{
            app_key     = $AppKey
            launch_type = "binary"
        }
        if (-not [string]::IsNullOrWhiteSpace($BinaryPathWindows)) {
            $appEntry.binary_path_windows = $BinaryPathWindows
        }
        $payload = [ordered]@{
            source       = "builtin"
            applications = @([PSCustomObject]$appEntry)
        }
        [IO.File]::WriteAllText($Path, (ConvertTo-Json -InputObject $payload -Depth 10), $utf8NoBomTest)
    }

    # 6a. Multi-instance preservation: uninstalling instance 1 preserves OyasumiVR, official SlimeVR,
    #     a live portable DangoFBT manifest, and dev.dangovr.dangofbt.server.vrappconfig.
    $s6a = Join-Path $sandbox "s6a-multi-instance"
    $s6aApp1 = Join-Path $s6a "app1"
    $s6aDir1 = Join-Path $s6aApp1 "drivers\$buildA\dangofbt"
    $s6aExe1 = Join-Path $s6aApp1 "DangoFBT.exe"
    $s6aDashboard1 = Join-Path $s6aApp1 "dashboard.vrmanifest"
    $s6aConfig1 = Join-Path $s6a "config1"
    $s6aServer1 = Join-Path $s6aConfig1 "steamvr-app.vrmanifest"
    $s6aPortable = Join-Path $s6a "portable"
    $s6aPortableExe = Join-Path $s6aPortable "DangoFBT.exe"
    $s6aPortableManifest = Join-Path $s6a "portable-config\steamvr-app.vrmanifest"
    $s6aOyasumi = Join-Path $s6a "thirdparty\OyasumiVR\manifest.vrmanifest"
    $s6aSlimeVr = Join-Path $s6a "thirdparty\SlimeVR\slimevr.vrmanifest"

    New-Item -ItemType Directory -Path (Split-Path $s6aDir1) -Force | Out-Null
    New-Item -ItemType Directory -Path $s6aPortable -Force | Out-Null
    Copy-Item -LiteralPath $srcA -Destination (Split-Path $s6aDir1) -Recurse
    Copy-Item -LiteralPath $driverScriptSrc -Destination (Join-Path $s6aApp1 "steamvr-driver.ps1")
    [IO.File]::WriteAllText((Join-Path $s6aApp1 "drivers\current.txt"), $buildA, [Text.Encoding]::ASCII)
    [IO.File]::WriteAllText($s6aExe1, "dummy-app1", [Text.Encoding]::ASCII)
    [IO.File]::WriteAllText($s6aPortableExe, "dummy-portable", [Text.Encoding]::ASCII)
    Write-VrManifestFile -Path $s6aDashboard1 -AppKey "dev.dangovr.dangofbt.dashboard" -BinaryPathWindows "DangoFBT.exe"
    Write-VrManifestFile -Path $s6aServer1 -AppKey "dev.dangovr.dangofbt.server" -BinaryPathWindows $s6aExe1
    Write-VrManifestFile -Path $s6aPortableManifest -AppKey "dev.dangovr.dangofbt.server" -BinaryPathWindows $s6aPortableExe
    Write-VrManifestFile -Path $s6aOyasumi -AppKey "co.raphii.oyasumi" -BinaryPathWindows (Join-Path $s6a "thirdparty\OyasumiVR\OyasumiVR.exe")
    Write-VrManifestFile -Path $s6aSlimeVr -AppKey "dev.slimevr.SlimeVR" -BinaryPathWindows (Join-Path $s6a "thirdparty\SlimeVR\slimevr.exe")

    $s6aOvr = New-IsolatedOpenVrState -RootDir $s6a -ExternalDrivers @($s6aDir1, $officialDriver) -Settings @{
        driver_dangofbt = @{ enable = $true }
        driver_slimevr  = @{ enable = $false }
    }
    $s6aAppConfig = [ordered]@{
        jsonid         = "AppConfig"
        custom_setting = "keep-me"
        manifest_paths = @(
            $s6aOyasumi,
            $s6aSlimeVr,
            $s6aPortableManifest,
            $s6aServer1,
            $s6aDashboard1
        )
    }
    [IO.File]::WriteAllText((Join-Path $s6a "appconfig.json"), (ConvertTo-Json -InputObject $s6aAppConfig -Depth 10), $utf8NoBomTest)
    $s6aVrAppCfgDir = Join-Path $s6a "vrappconfig"
    New-Item -ItemType Directory -Path $s6aVrAppCfgDir -Force | Out-Null
    [IO.File]::WriteAllText((Join-Path $s6aVrAppCfgDir "dev.dangovr.dangofbt.server.vrappconfig"), '{"autolaunch":true,"last_launch_time":"42"}', $utf8NoBomTest)
    [IO.File]::WriteAllText((Join-Path $s6aVrAppCfgDir "dev.dangovr.dangofbt.dashboard.vrappconfig"), '{"autolaunch":false}', $utf8NoBomTest)
    [IO.File]::WriteAllText((Join-Path $s6aVrAppCfgDir "co.raphii.oyasumi.vrappconfig"), '{"autolaunch":true}', $utf8NoBomTest)
    [IO.File]::WriteAllText((Join-Path $s6aVrAppCfgDir "slimevr.vrappconfig"), '{"autolaunch":true}', $utf8NoBomTest)

    & (Join-Path $s6aApp1 "steamvr-driver.ps1") -Action uninstall -OpenVrPathsFile $s6aOvr.PathsFile -SteamVrSettingsFile $s6aOvr.SettingsFile -ConfigDir $s6aConfig1 -NoHttpApi
    Assert-Condition ($LASTEXITCODE -eq 0) "Scenario 6a uninstall must exit 0"
    Assert-Condition (-not (Test-Path -LiteralPath $s6aServer1)) "Scenario 6a must remove uninstalled instance's steamvr-app.vrmanifest"
    Assert-Condition (Test-Path -LiteralPath $s6aPortableManifest) "Scenario 6a must keep live portable DangoFBT manifest on disk"
    $s6aAppCfgAfter = Get-Content -LiteralPath (Join-Path $s6a "appconfig.json") -Raw -Encoding UTF8 | ConvertFrom-Json
    Assert-Condition ($s6aAppCfgAfter.jsonid -eq "AppConfig" -and $s6aAppCfgAfter.custom_setting -eq "keep-me") "Scenario 6a must preserve unrelated appconfig.json fields"
    Assert-Condition ($s6aAppCfgAfter.manifest_paths -is [array] -and $s6aAppCfgAfter.manifest_paths.Count -eq 3) "Scenario 6a must keep exactly 3 surviving manifests"
    Assert-Condition ($s6aAppCfgAfter.manifest_paths -contains $s6aOyasumi) "Scenario 6a must preserve OyasumiVR manifest"
    Assert-Condition ($s6aAppCfgAfter.manifest_paths -contains $s6aSlimeVr) "Scenario 6a must preserve official SlimeVR manifest"
    Assert-Condition ($s6aAppCfgAfter.manifest_paths -contains $s6aPortableManifest) "Scenario 6a must preserve live portable DangoFBT manifest"
    Assert-Condition ($s6aAppCfgAfter.manifest_paths -notcontains $s6aServer1 -and $s6aAppCfgAfter.manifest_paths -notcontains $s6aDashboard1) "Scenario 6a must remove uninstalled instance's manifests from appconfig.json"
    Assert-Condition (Test-Path -LiteralPath (Join-Path $s6aVrAppCfgDir "dev.dangovr.dangofbt.server.vrappconfig")) "Scenario 6a must preserve dev.dangovr.dangofbt.server.vrappconfig while portable instance survives"
    Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $s6aVrAppCfgDir "dev.dangovr.dangofbt.dashboard.vrappconfig"))) "Scenario 6a must remove dev.dangovr.dangofbt.dashboard.vrappconfig when no other dashboard survives"
    Assert-Condition (Test-Path -LiteralPath (Join-Path $s6aVrAppCfgDir "co.raphii.oyasumi.vrappconfig")) "Scenario 6a must preserve OyasumiVR vrappconfig"
    Assert-Condition (Test-Path -LiteralPath (Join-Path $s6aVrAppCfgDir "slimevr.vrappconfig")) "Scenario 6a must preserve official SlimeVR vrappconfig"

    # 6b. Final instance + drivers\keep: preserves OpenVR tracker driver registration yet removes
    #     the uninstalled manifests, appconfig.json entries, DangoFBT/legacy vrappconfigs, and
    #     preserves OyasumiVR and official SlimeVR (plus verifies single-element JSON array safety).
    $s6b = Join-Path $sandbox "s6b-final-keep"
    $s6bApp = Join-Path $s6b "app"
    $s6bDir = Join-Path $s6bApp "drivers\$buildA\dangofbt"
    $s6bExe = Join-Path $s6bApp "DangoFBT.exe"
    $s6bDashboard = Join-Path $s6bApp "dashboard.vrmanifest"
    $s6bConfig = Join-Path $s6b "config"
    $s6bServer = Join-Path $s6bConfig "steamvr-app.vrmanifest"
    $s6bBindings = Join-Path $s6bConfig "bindings-provider\manifest.vrmanifest"
    $s6bLegacyMissing = Join-Path $s6b "legacy\slimevr-rust\steamvr-app.vrmanifest"
    $s6bOyasumi = Join-Path $s6b "thirdparty\OyasumiVR\manifest.vrmanifest"
    $s6bSlimeVr = Join-Path $s6b "thirdparty\SlimeVR\slimevr.vrmanifest"
    $s6bCfg2 = Join-Path $s6b "config-single-array"

    New-Item -ItemType Directory -Path (Split-Path $s6bDir) -Force | Out-Null
    New-Item -ItemType Directory -Path $s6bCfg2 -Force | Out-Null
    Copy-Item -LiteralPath $srcA -Destination (Split-Path $s6bDir) -Recurse
    Copy-Item -LiteralPath $driverScriptSrc -Destination (Join-Path $s6bApp "steamvr-driver.ps1")
    [IO.File]::WriteAllText((Join-Path $s6bApp "drivers\current.txt"), $buildA, [Text.Encoding]::ASCII)
    [IO.File]::WriteAllText((Join-Path $s6bApp "drivers\keep"), $buildA, [Text.Encoding]::ASCII)
    [IO.File]::WriteAllText($s6bExe, "dummy-app", [Text.Encoding]::ASCII)
    Write-VrManifestFile -Path $s6bDashboard -AppKey "dev.dangovr.dangofbt.dashboard" -BinaryPathWindows "DangoFBT.exe"
    Write-VrManifestFile -Path $s6bServer -AppKey "dev.dangovr.dangofbt.server" -BinaryPathWindows $s6bExe
    Write-VrManifestFile -Path $s6bBindings -AppKey "dev.dangovr.dangofbt.bindings-provider" -BinaryPathWindows $s6bExe
    Write-VrManifestFile -Path $s6bOyasumi -AppKey "co.raphii.oyasumi" -BinaryPathWindows (Join-Path $s6b "thirdparty\OyasumiVR\OyasumiVR.exe")
    Write-VrManifestFile -Path $s6bSlimeVr -AppKey "dev.slimevr.SlimeVR" -BinaryPathWindows (Join-Path $s6b "thirdparty\SlimeVR\slimevr.exe")

    $s6bOvr = New-IsolatedOpenVrState -RootDir $s6b -ExternalDrivers @($s6bDir, $officialDriver) -Settings @{
        driver_dangofbt = @{ enable = $true }
        driver_slimevr  = @{ enable = $false }
    }
    $s6bPathsObj = Get-Content -LiteralPath $s6bOvr.PathsFile -Raw -Encoding UTF8 | ConvertFrom-Json
    $s6bPathsObj | Add-Member -NotePropertyName config -NotePropertyValue @($s6b, $s6bCfg2) -Force
    [IO.File]::WriteAllText($s6bOvr.PathsFile, (ConvertTo-Json -InputObject $s6bPathsObj -Depth 10), $utf8NoBomTest)

    $s6bAppConfig = [ordered]@{
        jsonid         = "AppConfig"
        manifest_paths = @(
            $s6bOyasumi,
            $s6bSlimeVr,
            $s6bServer,
            $s6bDashboard,
            $s6bBindings,
            $s6bLegacyMissing
        )
    }
    [IO.File]::WriteAllText((Join-Path $s6b "appconfig.json"), (ConvertTo-Json -InputObject $s6bAppConfig -Depth 10), $utf8NoBomTest)
    $s6bSingleAppConfig = [ordered]@{
        jsonid         = "AppConfig"
        manifest_paths = @(
            $s6bOyasumi,
            $s6bServer
        )
    }
    [IO.File]::WriteAllText((Join-Path $s6bCfg2 "appconfig.json"), (ConvertTo-Json -InputObject $s6bSingleAppConfig -Depth 10), $utf8NoBomTest)

    $s6bVrAppCfgDir = Join-Path $s6b "vrappconfig"
    New-Item -ItemType Directory -Path $s6bVrAppCfgDir -Force | Out-Null
    [IO.File]::WriteAllText((Join-Path $s6bVrAppCfgDir "dev.dangovr.dangofbt.server.vrappconfig"), '{"autolaunch":true}', $utf8NoBomTest)
    [IO.File]::WriteAllText((Join-Path $s6bVrAppCfgDir "dev.dangovr.dangofbt.dashboard.vrappconfig"), '{"autolaunch":false}', $utf8NoBomTest)
    [IO.File]::WriteAllText((Join-Path $s6bVrAppCfgDir "dev.dangovr.dangofbt.bindings-provider.vrappconfig"), '{"autolaunch":false}', $utf8NoBomTest)
    [IO.File]::WriteAllText((Join-Path $s6bVrAppCfgDir "io.slimevr-rust.server.vrappconfig"), '{"autolaunch":true}', $utf8NoBomTest)
    [IO.File]::WriteAllText((Join-Path $s6bVrAppCfgDir "co.raphii.oyasumi.vrappconfig"), '{"autolaunch":true}', $utf8NoBomTest)
    [IO.File]::WriteAllText((Join-Path $s6bVrAppCfgDir "slimevr.vrappconfig"), '{"autolaunch":true}', $utf8NoBomTest)

    $s6bCfg2VrAppCfgDir = Join-Path $s6bCfg2 "vrappconfig"
    New-Item -ItemType Directory -Path $s6bCfg2VrAppCfgDir -Force | Out-Null
    [IO.File]::WriteAllText((Join-Path $s6bCfg2VrAppCfgDir "dev.dangovr.dangofbt.server.vrappconfig"), '{"autolaunch":true}', $utf8NoBomTest)
    [IO.File]::WriteAllText((Join-Path $s6bCfg2VrAppCfgDir "co.raphii.oyasumi.vrappconfig"), '{"autolaunch":true}', $utf8NoBomTest)

    $s6bHadPrevOvr = Test-Path Env:VR_PATHREG_OVERRIDE
    $s6bPrevOvr = if ($s6bHadPrevOvr) { $env:VR_PATHREG_OVERRIDE } else { $null }
    $s6bPrevCfgEnv = $env:DANGOFBT_CONFIG_DIR
    try {
        $env:VR_PATHREG_OVERRIDE = $s6bOvr.PathsFile
        $env:DANGOFBT_CONFIG_DIR = $s6bConfig
        & (Join-Path $s6bApp "steamvr-driver.ps1") -Action uninstall -NoHttpApi
    } finally {
        if ($s6bHadPrevOvr) { $env:VR_PATHREG_OVERRIDE = $s6bPrevOvr } else { Remove-Item Env:VR_PATHREG_OVERRIDE -ErrorAction SilentlyContinue }
        $env:DANGOFBT_CONFIG_DIR = $s6bPrevCfgEnv
    }
    Assert-Condition ($LASTEXITCODE -eq 0) "Scenario 6b uninstall with drivers\keep must exit 0"
    $s6bPathsAfter = Get-Content -LiteralPath $s6bOvr.PathsFile -Raw -Encoding UTF8 | ConvertFrom-Json
    Assert-Condition ($s6bPathsAfter.external_drivers.Count -eq 2 -and ($s6bPathsAfter.external_drivers -contains $s6bDir) -and ($s6bPathsAfter.external_drivers -contains $officialDriver)) "Scenario 6b must preserve OpenVR tracker driver registration when drivers\keep exists"
    $s6bSettingsAfter = Get-Content -LiteralPath $s6bOvr.SettingsFile -Raw -Encoding UTF8 | ConvertFrom-Json
    Assert-Condition ($s6bSettingsAfter.driver_dangofbt.enable -eq $true -and $s6bSettingsAfter.driver_slimevr.enable -eq $false) "Scenario 6b must preserve steamvr.vrsettings when drivers\keep exists"
    Assert-Condition (-not (Test-Path -LiteralPath $s6bServer)) "Scenario 6b must remove uninstalled steamvr-app.vrmanifest"
    $s6bAppCfgAfter = Get-Content -LiteralPath (Join-Path $s6b "appconfig.json") -Raw -Encoding UTF8 | ConvertFrom-Json
    Assert-Condition ($s6bAppCfgAfter.manifest_paths -is [array] -and $s6bAppCfgAfter.manifest_paths.Count -eq 2) "Scenario 6b must remove all DangoFBT/legacy appconfig.json entries"
    Assert-Condition (($s6bAppCfgAfter.manifest_paths -contains $s6bOyasumi) -and ($s6bAppCfgAfter.manifest_paths -contains $s6bSlimeVr)) "Scenario 6b must preserve OyasumiVR and official SlimeVR in appconfig.json"
    Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $s6bVrAppCfgDir "dev.dangovr.dangofbt.server.vrappconfig"))) "Scenario 6b must remove dev.dangovr.dangofbt.server.vrappconfig"
    Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $s6bVrAppCfgDir "dev.dangovr.dangofbt.dashboard.vrappconfig"))) "Scenario 6b must remove dev.dangovr.dangofbt.dashboard.vrappconfig"
    Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $s6bVrAppCfgDir "dev.dangovr.dangofbt.bindings-provider.vrappconfig"))) "Scenario 6b must remove dev.dangovr.dangofbt.bindings-provider.vrappconfig"
    Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $s6bVrAppCfgDir "io.slimevr-rust.server.vrappconfig"))) "Scenario 6b must remove io.slimevr-rust.server.vrappconfig"
    Assert-Condition (Test-Path -LiteralPath (Join-Path $s6bVrAppCfgDir "co.raphii.oyasumi.vrappconfig")) "Scenario 6b must preserve OyasumiVR vrappconfig"
    Assert-Condition (Test-Path -LiteralPath (Join-Path $s6bVrAppCfgDir "slimevr.vrappconfig")) "Scenario 6b must preserve official SlimeVR vrappconfig"
    $s6bSingleRaw = [IO.File]::ReadAllText((Join-Path $s6bCfg2 "appconfig.json"), [Text.Encoding]::UTF8)
    Assert-Condition ($s6bSingleRaw -match '"manifest_paths"\s*:\s*\[') "Scenario 6b single remaining manifest_paths entry must stay a JSON array"
    $s6bSingleParsed = $s6bSingleRaw | ConvertFrom-Json
    Assert-Condition ($s6bSingleParsed.manifest_paths -is [array] -and $s6bSingleParsed.manifest_paths.Count -eq 1 -and $s6bSingleParsed.manifest_paths[0] -eq $s6bOyasumi) "Scenario 6b second config dir appconfig.json must keep only OyasumiVR as a 1-element array"
    $s6bSingleBytes = [IO.File]::ReadAllBytes((Join-Path $s6bCfg2 "appconfig.json"))
    Assert-Condition (-not ($s6bSingleBytes.Length -ge 3 -and $s6bSingleBytes[0] -eq 0xEF -and $s6bSingleBytes[1] -eq 0xBB -and $s6bSingleBytes[2] -eq 0xBF)) "Scenario 6b appconfig.json must be written UTF-8 without BOM"
    Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $s6bCfg2VrAppCfgDir "dev.dangovr.dangofbt.server.vrappconfig"))) "Scenario 6b must remove server vrappconfig in second config dir"
    Assert-Condition (Test-Path -LiteralPath (Join-Path $s6bCfg2VrAppCfgDir "co.raphii.oyasumi.vrappconfig")) "Scenario 6b must preserve OyasumiVR vrappconfig in second config dir"

    # 6c. Missing SteamVR (openvrpaths.vrpath absent): exits 0 and removes matching local steamvr-app.vrmanifest.
    $s6c = Join-Path $sandbox "s6c-missing-steamvr"
    $s6cApp = Join-Path $s6c "app"
    $s6cDir = Join-Path $s6cApp "drivers\$buildA\dangofbt"
    $s6cExe = Join-Path $s6cApp "DangoFBT.exe"
    $s6cConfig = Join-Path $s6c "config"
    $s6cServer = Join-Path $s6cConfig "steamvr-app.vrmanifest"
    $s6cMissingPaths = Join-Path $s6c "no-steamvr\openvrpaths.vrpath"
    $s6cOtherExe = Join-Path $s6c "other-live\DangoFBT.exe"

    New-Item -ItemType Directory -Path (Split-Path $s6cDir) -Force | Out-Null
    New-Item -ItemType Directory -Path (Split-Path $s6cOtherExe) -Force | Out-Null
    Copy-Item -LiteralPath $srcA -Destination (Split-Path $s6cDir) -Recurse
    Copy-Item -LiteralPath $driverScriptSrc -Destination (Join-Path $s6cApp "steamvr-driver.ps1")
    [IO.File]::WriteAllText((Join-Path $s6cApp "drivers\current.txt"), $buildA, [Text.Encoding]::ASCII)
    [IO.File]::WriteAllText($s6cExe, "dummy-app", [Text.Encoding]::ASCII)
    [IO.File]::WriteAllText($s6cOtherExe, "dummy-other-live", [Text.Encoding]::ASCII)
    Write-VrManifestFile -Path $s6cServer -AppKey "dev.dangovr.dangofbt.server" -BinaryPathWindows $s6cExe

    & (Join-Path $s6cApp "steamvr-driver.ps1") -Action uninstall -OpenVrPathsFile $s6cMissingPaths -ConfigDir $s6cConfig -NoHttpApi
    Assert-Condition ($LASTEXITCODE -eq 0) "Scenario 6c uninstall with missing openvrpaths.vrpath must exit 0"
    Assert-Condition (-not (Test-Path -LiteralPath $s6cServer)) "Scenario 6c must remove matching local steamvr-app.vrmanifest when SteamVR is absent"

    Write-VrManifestFile -Path $s6cServer -AppKey "dev.dangovr.dangofbt.server" -BinaryPathWindows $s6cOtherExe
    & (Join-Path $s6cApp "steamvr-driver.ps1") -Action uninstall -OpenVrPathsFile $s6cMissingPaths -ConfigDir $s6cConfig -NoHttpApi
    Assert-Condition ($LASTEXITCODE -eq 0) "Scenario 6c uninstall with non-matching live local manifest must exit 0"
    Assert-Condition (Test-Path -LiteralPath $s6cServer) "Scenario 6c must keep local steamvr-app.vrmanifest when it points to another live instance"

    # Also verify uninstall succeeds without error when openvrpaths.vrpath exists but steamvr.vrsettings is missing.
    $s6cNoSettingsDir = Join-Path $s6c "no-settings"
    New-Item -ItemType Directory -Path $s6cNoSettingsDir -Force | Out-Null
    $s6cNoSettingsPaths = Join-Path $s6cNoSettingsDir "openvrpaths.vrpath"
    $s6cNoSettingsReg = [ordered]@{
        runtime          = @($s6cNoSettingsDir)
        config           = @($s6cNoSettingsDir)
        external_drivers = @($s6cDir)
    }
    [IO.File]::WriteAllText($s6cNoSettingsPaths, (ConvertTo-Json -InputObject $s6cNoSettingsReg -Depth 10), $utf8NoBomTest)
    Write-VrManifestFile -Path $s6cServer -AppKey "dev.dangovr.dangofbt.server" -BinaryPathWindows $s6cExe
    & (Join-Path $s6cApp "steamvr-driver.ps1") -Action uninstall -OpenVrPathsFile $s6cNoSettingsPaths -ConfigDir $s6cConfig -NoHttpApi
    Assert-Condition ($LASTEXITCODE -eq 0) "Scenario 6c uninstall with missing steamvr.vrsettings must exit 0"
    Assert-Condition (-not (Test-Path -LiteralPath $s6cServer)) "Scenario 6c must remove matching local steamvr-app.vrmanifest when steamvr.vrsettings is absent"
    Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $s6cNoSettingsDir "steamvr.vrsettings"))) "Scenario 6c uninstall must not create a new steamvr.vrsettings when absent"
    $s6cNoSettingsAfter = Get-Content -LiteralPath $s6cNoSettingsPaths -Raw -Encoding UTF8 | ConvertFrom-Json
    Assert-Condition ($s6cNoSettingsAfter.external_drivers -is [array] -and $s6cNoSettingsAfter.external_drivers.Count -eq 0) "Scenario 6c uninstall must still unregister dangofbt driver from openvrpaths.vrpath when steamvr.vrsettings is absent"

    # 6d. Nested portable copy and nested third-party manifest inside {app}, plus unconditional
    #     live-instance veto from local steamvr-app.vrmanifest.
    $s6d = Join-Path $sandbox "s6d-nested-and-veto"
    $s6dApp = Join-Path $s6d "app"
    $s6dDir = Join-Path $s6dApp "drivers\$buildA\dangofbt"
    $s6dExe = Join-Path $s6dApp "DangoFBT.exe"
    $s6dDashboard = Join-Path $s6dApp "dashboard.vrmanifest"
    $s6dHelper = Join-Path $s6dApp "dangofbt-bindings-provider.exe"
    $s6dConfig = Join-Path $s6d "config"
    $s6dServer = Join-Path $s6dConfig "steamvr-app.vrmanifest"
    $s6dBindings = Join-Path $s6dConfig "bindings-provider\manifest.vrmanifest"
    $s6dNestedPortable = Join-Path $s6dApp "portable"
    $s6dNestedExe = Join-Path $s6dNestedPortable "DangoFBT.exe"
    $s6dNestedServer = Join-Path $s6dNestedPortable "steamvr-app.vrmanifest"
    $s6dNestedDashboard = Join-Path $s6dNestedPortable "dashboard.vrmanifest"
    $s6dNestedOyasumi = Join-Path $s6dApp "thirdparty\oyasumi.vrmanifest"
    $s6dNestedMissingThirdParty = Join-Path $s6dApp "thirdparty\missing-thirdparty.vrmanifest"

    New-Item -ItemType Directory -Path (Split-Path $s6dDir) -Force | Out-Null
    New-Item -ItemType Directory -Path $s6dNestedPortable -Force | Out-Null
    Copy-Item -LiteralPath $srcA -Destination (Split-Path $s6dDir) -Recurse
    Copy-Item -LiteralPath $driverScriptSrc -Destination (Join-Path $s6dApp "steamvr-driver.ps1")
    [IO.File]::WriteAllText((Join-Path $s6dApp "drivers\current.txt"), $buildA, [Text.Encoding]::ASCII)
    [IO.File]::WriteAllText($s6dExe, "dummy-app", [Text.Encoding]::ASCII)
    [IO.File]::WriteAllText($s6dHelper, "dummy-helper", [Text.Encoding]::ASCII)
    [IO.File]::WriteAllText($s6dNestedExe, "dummy-nested-portable", [Text.Encoding]::ASCII)
    Write-VrManifestFile -Path $s6dDashboard -AppKey "dev.dangovr.dangofbt.dashboard" -BinaryPathWindows "DangoFBT.exe"
    Write-VrManifestFile -Path $s6dServer -AppKey "dev.dangovr.dangofbt.server" -BinaryPathWindows $s6dExe
    Write-VrManifestFile -Path $s6dBindings -AppKey "dev.dangovr.dangofbt.bindings-provider" -BinaryPathWindows $s6dHelper
    Write-VrManifestFile -Path $s6dNestedServer -AppKey "dev.dangovr.dangofbt.server" -BinaryPathWindows $s6dNestedExe
    Write-VrManifestFile -Path $s6dNestedDashboard -AppKey "dev.dangovr.dangofbt.dashboard" -BinaryPathWindows "DangoFBT.exe"
    Write-VrManifestFile -Path $s6dNestedOyasumi -AppKey "co.raphii.oyasumi" -BinaryPathWindows (Join-Path $s6dApp "thirdparty\OyasumiVR.exe")

    $s6dOvr = New-IsolatedOpenVrState -RootDir $s6d -ExternalDrivers @($s6dDir) -Settings @{
        driver_dangofbt = @{ enable = $true }
    }
    $s6dAppConfig = [ordered]@{
        jsonid         = "AppConfig"
        manifest_paths = @(
            $s6dServer,
            $s6dDashboard,
            $s6dBindings,
            $s6dNestedServer,
            $s6dNestedDashboard,
            $s6dNestedOyasumi,
            $s6dNestedMissingThirdParty
        )
    }
    [IO.File]::WriteAllText((Join-Path $s6d "appconfig.json"), (ConvertTo-Json -InputObject $s6dAppConfig -Depth 10), $utf8NoBomTest)
    $s6dVrAppCfgDir = Join-Path $s6d "vrappconfig"
    New-Item -ItemType Directory -Path $s6dVrAppCfgDir -Force | Out-Null
    [IO.File]::WriteAllText((Join-Path $s6dVrAppCfgDir "dev.dangovr.dangofbt.server.vrappconfig"), '{"autolaunch":true}', $utf8NoBomTest)
    [IO.File]::WriteAllText((Join-Path $s6dVrAppCfgDir "dev.dangovr.dangofbt.dashboard.vrappconfig"), '{"autolaunch":false}', $utf8NoBomTest)
    [IO.File]::WriteAllText((Join-Path $s6dVrAppCfgDir "dev.dangovr.dangofbt.bindings-provider.vrappconfig"), '{"autolaunch":false}', $utf8NoBomTest)

    & (Join-Path $s6dApp "steamvr-driver.ps1") -Action uninstall -OpenVrPathsFile $s6dOvr.PathsFile -SteamVrSettingsFile $s6dOvr.SettingsFile -ConfigDir $s6dConfig -NoHttpApi
    Assert-Condition ($LASTEXITCODE -eq 0) "Scenario 6d uninstall must exit 0"
    Assert-Condition (-not (Test-Path -LiteralPath $s6dServer)) "Scenario 6d must remove uninstalled instance's local steamvr-app.vrmanifest"
    Assert-Condition (Test-Path -LiteralPath $s6dNestedServer) "Scenario 6d must keep nested portable steamvr-app.vrmanifest on disk"
    $s6dAppCfgAfter = Get-Content -LiteralPath (Join-Path $s6d "appconfig.json") -Raw -Encoding UTF8 | ConvertFrom-Json
    Assert-Condition ($s6dAppCfgAfter.manifest_paths -is [array] -and $s6dAppCfgAfter.manifest_paths.Count -eq 4) "Scenario 6d must keep nested portable and third-party manifests while removing uninstalled app's manifests"
    Assert-Condition ($s6dAppCfgAfter.manifest_paths -contains $s6dNestedServer) "Scenario 6d must preserve nested portable server manifest"
    Assert-Condition ($s6dAppCfgAfter.manifest_paths -contains $s6dNestedDashboard) "Scenario 6d must preserve nested portable dashboard manifest"
    Assert-Condition ($s6dAppCfgAfter.manifest_paths -contains $s6dNestedOyasumi) "Scenario 6d must preserve nested third-party OyasumiVR manifest inside {app}"
    Assert-Condition ($s6dAppCfgAfter.manifest_paths -contains $s6dNestedMissingThirdParty) "Scenario 6d must preserve missing third-party manifest inside {app}"
    Assert-Condition ($s6dAppCfgAfter.manifest_paths -notcontains $s6dServer -and $s6dAppCfgAfter.manifest_paths -notcontains $s6dDashboard -and $s6dAppCfgAfter.manifest_paths -notcontains $s6dBindings) "Scenario 6d must remove uninstalled app's server, dashboard, and bundled-helper bindings manifests"
    Assert-Condition (Test-Path -LiteralPath (Join-Path $s6dVrAppCfgDir "dev.dangovr.dangofbt.server.vrappconfig")) "Scenario 6d must preserve server vrappconfig when nested portable instance survives"
    Assert-Condition (Test-Path -LiteralPath (Join-Path $s6dVrAppCfgDir "dev.dangovr.dangofbt.dashboard.vrappconfig")) "Scenario 6d must preserve dashboard vrappconfig when nested portable dashboard survives"
    Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $s6dVrAppCfgDir "dev.dangovr.dangofbt.bindings-provider.vrappconfig"))) "Scenario 6d must remove bindings-provider vrappconfig when no other bindings-provider survives"

    # Also verify unconditional live-instance veto from local steamvr-app.vrmanifest when a stale
    # entry is removed from appconfig.json (resulting in an empty manifest_paths JSON array).
    $s6dStaleMissing = Join-Path $s6d "stale\dangofbt\steamvr-app.vrmanifest"
    Write-VrManifestFile -Path $s6dServer -AppKey "dev.dangovr.dangofbt.server" -BinaryPathWindows $s6dNestedExe
    [IO.File]::WriteAllText((Join-Path $s6d "appconfig.json"), (ConvertTo-Json -InputObject ([ordered]@{
        jsonid         = "AppConfig"
        manifest_paths = @($s6dStaleMissing)
    }) -Depth 10), $utf8NoBomTest)
    & (Join-Path $s6dApp "steamvr-driver.ps1") -Action uninstall -OpenVrPathsFile $s6dOvr.PathsFile -SteamVrSettingsFile $s6dOvr.SettingsFile -ConfigDir $s6dConfig -NoHttpApi
    Assert-Condition ($LASTEXITCODE -eq 0) "Scenario 6d local-veto uninstall must exit 0"
    Assert-Condition (Test-Path -LiteralPath $s6dServer) "Scenario 6d must keep local steamvr-app.vrmanifest pointing to nested portable exe"
    Assert-Condition (Test-Path -LiteralPath (Join-Path $s6dVrAppCfgDir "dev.dangovr.dangofbt.server.vrappconfig")) "Scenario 6d local live instance must unconditionally veto server vrappconfig deletion even when a stale appconfig entry is removed"
    $s6dEmptyAppCfg = Get-Content -LiteralPath (Join-Path $s6d "appconfig.json") -Raw -Encoding UTF8 | ConvertFrom-Json
    Assert-Condition ($s6dEmptyAppCfg.manifest_paths -is [array] -and $s6dEmptyAppCfg.manifest_paths.Count -eq 0) "Scenario 6d removing sole stale entry must leave manifest_paths as an empty JSON array"

    # 6e. Missing, empty, or malformed appconfig.json with no matching local manifest must NOT
    #     delete dev.dangovr.dangofbt.server.vrappconfig.
    $s6e = Join-Path $sandbox "s6e-empty-appconfig"
    $s6eApp = Join-Path $s6e "app"
    $s6eDir = Join-Path $s6eApp "drivers\$buildA\dangofbt"
    $s6eExe = Join-Path $s6eApp "DangoFBT.exe"
    $s6eConfig = Join-Path $s6e "config"
    $s6eVrAppCfgDir = Join-Path $s6e "vrappconfig"
    $s6eServerVrAppCfg = Join-Path $s6eVrAppCfgDir "dev.dangovr.dangofbt.server.vrappconfig"

    New-Item -ItemType Directory -Path (Split-Path $s6eDir) -Force | Out-Null
    New-Item -ItemType Directory -Path $s6eVrAppCfgDir -Force | Out-Null
    Copy-Item -LiteralPath $srcA -Destination (Split-Path $s6eDir) -Recurse
    Copy-Item -LiteralPath $driverScriptSrc -Destination (Join-Path $s6eApp "steamvr-driver.ps1")
    [IO.File]::WriteAllText((Join-Path $s6eApp "drivers\current.txt"), $buildA, [Text.Encoding]::ASCII)
    [IO.File]::WriteAllText($s6eExe, "dummy-app", [Text.Encoding]::ASCII)
    [IO.File]::WriteAllText($s6eServerVrAppCfg, '{"autolaunch":true}', $utf8NoBomTest)
    $s6eOvr = New-IsolatedOpenVrState -RootDir $s6e -ExternalDrivers @($s6eDir) -Settings @{}

    # Missing appconfig.json
    & (Join-Path $s6eApp "steamvr-driver.ps1") -Action uninstall -OpenVrPathsFile $s6eOvr.PathsFile -SteamVrSettingsFile $s6eOvr.SettingsFile -ConfigDir $s6eConfig -NoHttpApi
    Assert-Condition ($LASTEXITCODE -eq 0) "Scenario 6e uninstall with missing appconfig.json must exit 0"
    Assert-Condition (Test-Path -LiteralPath $s6eServerVrAppCfg) "Scenario 6e missing appconfig.json without matching local manifest must not delete server vrappconfig"

    # Empty appconfig.json
    [IO.File]::WriteAllText((Join-Path $s6e "appconfig.json"), "", $utf8NoBomTest)
    & (Join-Path $s6eApp "steamvr-driver.ps1") -Action uninstall -OpenVrPathsFile $s6eOvr.PathsFile -SteamVrSettingsFile $s6eOvr.SettingsFile -ConfigDir $s6eConfig -NoHttpApi
    Assert-Condition ($LASTEXITCODE -eq 0) "Scenario 6e uninstall with empty appconfig.json must exit 0"
    Assert-Condition (Test-Path -LiteralPath $s6eServerVrAppCfg) "Scenario 6e empty appconfig.json without matching local manifest must not delete server vrappconfig"

    # Object without manifest_paths
    [IO.File]::WriteAllText((Join-Path $s6e "appconfig.json"), '{"jsonid":"AppConfig"}', $utf8NoBomTest)
    & (Join-Path $s6eApp "steamvr-driver.ps1") -Action uninstall -OpenVrPathsFile $s6eOvr.PathsFile -SteamVrSettingsFile $s6eOvr.SettingsFile -ConfigDir $s6eConfig -NoHttpApi
    Assert-Condition ($LASTEXITCODE -eq 0) "Scenario 6e uninstall with appconfig.json missing manifest_paths must exit 0"
    Assert-Condition (Test-Path -LiteralPath $s6eServerVrAppCfg) "Scenario 6e appconfig.json missing manifest_paths without matching local manifest must not delete server vrappconfig"

    # Malformed appconfig.json even with a matching local manifest: preserve corrupt appconfig.json
    # and server vrappconfig, while still removing the matching local manifest.
    $s6eServer = Join-Path $s6eConfig "steamvr-app.vrmanifest"
    Write-VrManifestFile -Path $s6eServer -AppKey "dev.dangovr.dangofbt.server" -BinaryPathWindows $s6eExe
    $s6eMalformedPath = Join-Path $s6e "appconfig.json"
    [IO.File]::WriteAllText($s6eMalformedPath, "{malformed-appconfig", $utf8NoBomTest)
    $s6eMalformedBefore = [IO.File]::ReadAllBytes($s6eMalformedPath)
    & (Join-Path $s6eApp "steamvr-driver.ps1") -Action uninstall -OpenVrPathsFile $s6eOvr.PathsFile -SteamVrSettingsFile $s6eOvr.SettingsFile -ConfigDir $s6eConfig -NoHttpApi 3>$null
    Assert-Condition ($LASTEXITCODE -eq 0) "Scenario 6e uninstall with malformed appconfig.json must exit 0"
    Assert-Condition (-not (Test-Path -LiteralPath $s6eServer)) "Scenario 6e must still remove matching local steamvr-app.vrmanifest when appconfig.json is malformed"
    Assert-Condition (Test-Path -LiteralPath $s6eServerVrAppCfg) "Scenario 6e malformed appconfig.json must not delete server vrappconfig"
    $s6eMalformedAfter = [IO.File]::ReadAllBytes($s6eMalformedPath)
    Assert-Condition ($s6eMalformedAfter.Length -eq $s6eMalformedBefore.Length -and ([System.Linq.Enumerable]::SequenceEqual($s6eMalformedBefore, $s6eMalformedAfter))) "Scenario 6e must preserve malformed appconfig.json byte-for-byte"

    # 6f. Corrupt openvrpaths.vrpath (and corrupt current.txt) with drivers\keep must exit 0,
    #     preserve corrupt openvrpaths.vrpath byte-for-byte, and still clean matching local manifest.
    $s6f = Join-Path $sandbox "s6f-corrupt-openvr"
    $s6fApp = Join-Path $s6f "app"
    $s6fDir = Join-Path $s6fApp "drivers\$buildA\dangofbt"
    $s6fExe = Join-Path $s6fApp "DangoFBT.exe"
    $s6fConfig = Join-Path $s6f "config"
    $s6fServer = Join-Path $s6fConfig "steamvr-app.vrmanifest"
    $s6fCorruptPaths = Join-Path $s6f "openvrpaths.vrpath"
    $s6fCorruptContent = "{corrupt-openvrpaths-not-json!!!"

    New-Item -ItemType Directory -Path (Split-Path $s6fDir) -Force | Out-Null
    Copy-Item -LiteralPath $srcA -Destination (Split-Path $s6fDir) -Recurse
    Copy-Item -LiteralPath $driverScriptSrc -Destination (Join-Path $s6fApp "steamvr-driver.ps1")
    [IO.File]::WriteAllText((Join-Path $s6fApp "drivers\current.txt"), "../bad build!", [Text.Encoding]::ASCII)
    [IO.File]::WriteAllText((Join-Path $s6fApp "drivers\keep"), $buildA, [Text.Encoding]::ASCII)
    [IO.File]::WriteAllText($s6fExe, "dummy-app", [Text.Encoding]::ASCII)
    Write-VrManifestFile -Path $s6fServer -AppKey "dev.dangovr.dangofbt.server" -BinaryPathWindows $s6fExe
    [IO.File]::WriteAllText($s6fCorruptPaths, $s6fCorruptContent, $utf8NoBomTest)
    $s6fCorruptBytesBefore = [IO.File]::ReadAllBytes($s6fCorruptPaths)

    & (Join-Path $s6fApp "steamvr-driver.ps1") -Action uninstall -OpenVrPathsFile $s6fCorruptPaths -ConfigDir $s6fConfig -NoHttpApi 3>$null
    Assert-Condition ($LASTEXITCODE -eq 0) "Scenario 6f uninstall with corrupt openvrpaths.vrpath and drivers\keep must exit 0"
    Assert-Condition (-not (Test-Path -LiteralPath $s6fServer)) "Scenario 6f must still clean matching local steamvr-app.vrmanifest"
    $s6fCorruptBytesAfter = [IO.File]::ReadAllBytes($s6fCorruptPaths)
    Assert-Condition ($s6fCorruptBytesAfter.Length -eq $s6fCorruptBytesBefore.Length -and ([System.Linq.Enumerable]::SequenceEqual($s6fCorruptBytesBefore, $s6fCorruptBytesAfter))) "Scenario 6f must preserve corrupt openvrpaths.vrpath byte-for-byte"

    # Also verify corrupt steamvr.vrsettings without drivers\keep preserves corrupt settings and exits 0.
    Remove-Item -LiteralPath (Join-Path $s6fApp "drivers\keep") -Force
    $s6fCorruptSettingsDir = Join-Path $s6f "corrupt-settings"
    New-Item -ItemType Directory -Path $s6fCorruptSettingsDir -Force | Out-Null
    $s6fValidPaths = Join-Path $s6fCorruptSettingsDir "openvrpaths.vrpath"
    $s6fCorruptSettings = Join-Path $s6fCorruptSettingsDir "steamvr.vrsettings"
    $s6fCorruptSettingsContent = "{corrupt-settings-json"
    [IO.File]::WriteAllText($s6fValidPaths, (ConvertTo-Json -InputObject ([ordered]@{
        runtime          = @($s6fCorruptSettingsDir)
        config           = @($s6fCorruptSettingsDir)
        external_drivers = @($s6fDir)
    }) -Depth 10), $utf8NoBomTest)
    [IO.File]::WriteAllText($s6fCorruptSettings, $s6fCorruptSettingsContent, $utf8NoBomTest)
    $s6fCorruptSettingsBefore = [IO.File]::ReadAllBytes($s6fCorruptSettings)
    & (Join-Path $s6fApp "steamvr-driver.ps1") -Action uninstall -OpenVrPathsFile $s6fValidPaths -ConfigDir $s6fConfig -NoHttpApi 3>$null
    Assert-Condition ($LASTEXITCODE -eq 0) "Scenario 6f uninstall with corrupt steamvr.vrsettings must exit 0"
    $s6fCorruptSettingsAfter = [IO.File]::ReadAllBytes($s6fCorruptSettings)
    Assert-Condition ($s6fCorruptSettingsAfter.Length -eq $s6fCorruptSettingsBefore.Length -and ([System.Linq.Enumerable]::SequenceEqual($s6fCorruptSettingsBefore, $s6fCorruptSettingsAfter))) "Scenario 6f must preserve corrupt steamvr.vrsettings byte-for-byte"
    $s6fValidPathsAfter = Get-Content -LiteralPath $s6fValidPaths -Raw -Encoding UTF8 | ConvertFrom-Json
    Assert-Condition ($s6fValidPathsAfter.external_drivers -is [array] -and $s6fValidPathsAfter.external_drivers.Count -eq 0) "Scenario 6f must still unregister dangofbt driver when steamvr.vrsettings is corrupt"

    # 6g. Junction final-path matching: uninstall invoked through a directory junction must match
    #     manifests referencing the canonical target executable path.
    $s6g = Join-Path $sandbox "s6g-junction"
    $s6gRealApp = Join-Path $s6g "real-app"
    $s6gJunctionApp = Join-Path $s6g "junction-app"
    $s6gDir = Join-Path $s6gRealApp "drivers\$buildA\dangofbt"
    $s6gRealExe = Join-Path $s6gRealApp "DangoFBT.exe"
    $s6gConfig = Join-Path $s6g "config"
    $s6gServer = Join-Path $s6gConfig "steamvr-app.vrmanifest"

    New-Item -ItemType Directory -Path (Split-Path $s6gDir) -Force | Out-Null
    Copy-Item -LiteralPath $srcA -Destination (Split-Path $s6gDir) -Recurse
    Copy-Item -LiteralPath $driverScriptSrc -Destination (Join-Path $s6gRealApp "steamvr-driver.ps1")
    [IO.File]::WriteAllText((Join-Path $s6gRealApp "drivers\current.txt"), $buildA, [Text.Encoding]::ASCII)
    [IO.File]::WriteAllText($s6gRealExe, "dummy-real-app", [Text.Encoding]::ASCII)
    Write-VrManifestFile -Path $s6gServer -AppKey "dev.dangovr.dangofbt.server" -BinaryPathWindows $s6gRealExe
    $s6gOvr = New-IsolatedOpenVrState -RootDir $s6g -ExternalDrivers @($s6gDir) -Settings @{}
    [IO.File]::WriteAllText((Join-Path $s6g "appconfig.json"), (ConvertTo-Json -InputObject ([ordered]@{
        jsonid         = "AppConfig"
        manifest_paths = @($s6gServer)
    }) -Depth 10), $utf8NoBomTest)
    $s6gVrAppCfgDir = Join-Path $s6g "vrappconfig"
    New-Item -ItemType Directory -Path $s6gVrAppCfgDir -Force | Out-Null
    [IO.File]::WriteAllText((Join-Path $s6gVrAppCfgDir "dev.dangovr.dangofbt.server.vrappconfig"), '{"autolaunch":true}', $utf8NoBomTest)

    $mklinkOut = & cmd.exe /c "mklink /J `"$s6gJunctionApp`" `"$s6gRealApp`"" 2>&1
    Assert-Condition ($LASTEXITCODE -eq 0) "Scenario 6g failed to create test directory junction: $($mklinkOut -join ' ')"
    try {
        & (Join-Path $s6gJunctionApp "steamvr-driver.ps1") -Action uninstall -OpenVrPathsFile $s6gOvr.PathsFile -SteamVrSettingsFile $s6gOvr.SettingsFile -ConfigDir $s6gConfig -NoHttpApi
        Assert-Condition ($LASTEXITCODE -eq 0) "Scenario 6g junction uninstall must exit 0"
        Assert-Condition (-not (Test-Path -LiteralPath $s6gServer)) "Scenario 6g must match and remove local manifest via junction final-path resolution"
        Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $s6gVrAppCfgDir "dev.dangovr.dangofbt.server.vrappconfig"))) "Scenario 6g must remove server vrappconfig when matched via junction"
        $s6gAppCfgAfter = Get-Content -LiteralPath (Join-Path $s6g "appconfig.json") -Raw -Encoding UTF8 | ConvertFrom-Json
        Assert-Condition ($s6gAppCfgAfter.manifest_paths -is [array] -and $s6gAppCfgAfter.manifest_paths.Count -eq 0) "Scenario 6g must remove canonical server manifest from appconfig.json via junction"
    } finally {
        if ([IO.Directory]::Exists($s6gJunctionApp)) {
            [IO.Directory]::Delete($s6gJunctionApp, $false)
        }
    }

    # 6h. Multi-directory independent .vrappconfig ownership and write/delete error isolation.
    $s6h = Join-Path $sandbox "s6h-multidir-isolation"
    $s6hApp = Join-Path $s6h "app"
    $s6hDir = Join-Path $s6hApp "drivers\$buildA\dangofbt"
    $s6hExe = Join-Path $s6hApp "DangoFBT.exe"
    $s6hDashboard = Join-Path $s6hApp "dashboard.vrmanifest"
    $s6hConfig = Join-Path $s6h "config"
    $s6hServer = Join-Path $s6hConfig "steamvr-app.vrmanifest"
    $s6hPortable = Join-Path $s6h "portable"
    $s6hPortableExe = Join-Path $s6hPortable "DangoFBT.exe"
    $s6hPortableServer = Join-Path $s6h "portable-config\steamvr-app.vrmanifest"
    $s6hCfg1 = Join-Path $s6h "svr-cfg1"
    $s6hCfg2 = Join-Path $s6h "svr-cfg2"
    $s6hCfg3 = Join-Path $s6h "svr-cfg3"

    New-Item -ItemType Directory -Path (Split-Path $s6hDir) -Force | Out-Null
    New-Item -ItemType Directory -Path $s6hPortable -Force | Out-Null
    foreach ($d in @($s6hCfg1, $s6hCfg2, $s6hCfg3)) {
        New-Item -ItemType Directory -Path (Join-Path $d "vrappconfig") -Force | Out-Null
    }
    Copy-Item -LiteralPath $srcA -Destination (Split-Path $s6hDir) -Recurse
    Copy-Item -LiteralPath $driverScriptSrc -Destination (Join-Path $s6hApp "steamvr-driver.ps1")
    [IO.File]::WriteAllText((Join-Path $s6hApp "drivers\current.txt"), $buildA, [Text.Encoding]::ASCII)
    [IO.File]::WriteAllText($s6hExe, "dummy-app", [Text.Encoding]::ASCII)
    [IO.File]::WriteAllText($s6hPortableExe, "dummy-portable", [Text.Encoding]::ASCII)
    Write-VrManifestFile -Path $s6hDashboard -AppKey "dev.dangovr.dangofbt.dashboard" -BinaryPathWindows "DangoFBT.exe"
    Write-VrManifestFile -Path $s6hServer -AppKey "dev.dangovr.dangofbt.server" -BinaryPathWindows $s6hExe
    Write-VrManifestFile -Path $s6hPortableServer -AppKey "dev.dangovr.dangofbt.server" -BinaryPathWindows $s6hPortableExe

    $s6hOvr = New-IsolatedOpenVrState -RootDir $s6hCfg1 -ExternalDrivers @($s6hDir) -Settings @{
        driver_dangofbt = @{ enable = $true }
    }
    $s6hPathsObj = Get-Content -LiteralPath $s6hOvr.PathsFile -Raw -Encoding UTF8 | ConvertFrom-Json
    $s6hPathsObj | Add-Member -NotePropertyName config -NotePropertyValue @($s6hCfg1, $s6hCfg2, $s6hCfg3) -Force
    [IO.File]::WriteAllText($s6hOvr.PathsFile, (ConvertTo-Json -InputObject $s6hPathsObj -Depth 10), $utf8NoBomTest)

    # dir1: removable server + dashboard (dashboard vrappconfig will be locked to verify delete isolation)
    [IO.File]::WriteAllText((Join-Path $s6hCfg1 "appconfig.json"), (ConvertTo-Json -InputObject ([ordered]@{
        jsonid         = "AppConfig"
        manifest_paths = @($s6hServer, $s6hDashboard)
    }) -Depth 10), $utf8NoBomTest)
    [IO.File]::WriteAllText((Join-Path $s6hCfg1 "vrappconfig\dev.dangovr.dangofbt.server.vrappconfig"), '{"autolaunch":true}', $utf8NoBomTest)
    [IO.File]::WriteAllText((Join-Path $s6hCfg1 "vrappconfig\dev.dangovr.dangofbt.dashboard.vrappconfig"), '{"autolaunch":false}', $utf8NoBomTest)

    # dir2: live portable server survives alongside removable server + dashboard
    [IO.File]::WriteAllText((Join-Path $s6hCfg2 "appconfig.json"), (ConvertTo-Json -InputObject ([ordered]@{
        jsonid         = "AppConfig"
        manifest_paths = @($s6hServer, $s6hDashboard, $s6hPortableServer)
    }) -Depth 10), $utf8NoBomTest)
    [IO.File]::WriteAllText((Join-Path $s6hCfg2 "vrappconfig\dev.dangovr.dangofbt.server.vrappconfig"), '{"autolaunch":true}', $utf8NoBomTest)
    [IO.File]::WriteAllText((Join-Path $s6hCfg2 "vrappconfig\dev.dangovr.dangofbt.dashboard.vrappconfig"), '{"autolaunch":false}', $utf8NoBomTest)

    # dir3: appconfig.json write will fail (locked for write), so dir3's server vrappconfig must be kept
    $s6hCfg3AppConfig = Join-Path $s6hCfg3 "appconfig.json"
    [IO.File]::WriteAllText($s6hCfg3AppConfig, (ConvertTo-Json -InputObject ([ordered]@{
        jsonid         = "AppConfig"
        manifest_paths = @($s6hServer)
    }) -Depth 10), $utf8NoBomTest)
    [IO.File]::WriteAllText((Join-Path $s6hCfg3 "vrappconfig\dev.dangovr.dangofbt.server.vrappconfig"), '{"autolaunch":true}', $utf8NoBomTest)

    $s6hLockedDashVrCfg = [IO.File]::Open((Join-Path $s6hCfg1 "vrappconfig\dev.dangovr.dangofbt.dashboard.vrappconfig"), [IO.FileMode]::Open, [IO.FileAccess]::Read, [IO.FileShare]::Read)
    $s6hLockedCfg3AppCfg = [IO.File]::Open($s6hCfg3AppConfig, [IO.FileMode]::Open, [IO.FileAccess]::Read, [IO.FileShare]::Read)
    try {
        & (Join-Path $s6hApp "steamvr-driver.ps1") -Action uninstall -OpenVrPathsFile $s6hOvr.PathsFile -SteamVrSettingsFile $s6hOvr.SettingsFile -ConfigDir $s6hConfig -NoHttpApi 3>$null
        Assert-Condition ($LASTEXITCODE -eq 0) "Scenario 6h uninstall with locked appconfig.json and vrappconfig must exit 0"
    } finally {
        $s6hLockedCfg3AppCfg.Dispose()
        $s6hLockedDashVrCfg.Dispose()
    }

    Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $s6hCfg1 "vrappconfig\dev.dangovr.dangofbt.server.vrappconfig"))) "Scenario 6h dir1 must remove server vrappconfig independently of dir2 and dir3"
    Assert-Condition (Test-Path -LiteralPath (Join-Path $s6hCfg1 "vrappconfig\dev.dangovr.dangofbt.dashboard.vrappconfig")) "Scenario 6h dir1 locked dashboard vrappconfig stays on disk without aborting cleanup"
    $s6hCfg2After = Get-Content -LiteralPath (Join-Path $s6hCfg2 "appconfig.json") -Raw -Encoding UTF8 | ConvertFrom-Json
    Assert-Condition ($s6hCfg2After.manifest_paths -is [array] -and $s6hCfg2After.manifest_paths.Count -eq 1 -and $s6hCfg2After.manifest_paths[0] -eq $s6hPortableServer) "Scenario 6h dir2 must keep only live portable server manifest"
    Assert-Condition (Test-Path -LiteralPath (Join-Path $s6hCfg2 "vrappconfig\dev.dangovr.dangofbt.server.vrappconfig")) "Scenario 6h dir2 must keep server vrappconfig due to surviving portable manifest"
    Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $s6hCfg2 "vrappconfig\dev.dangovr.dangofbt.dashboard.vrappconfig"))) "Scenario 6h dir2 must still remove dashboard vrappconfig"
    Assert-Condition (Test-Path -LiteralPath (Join-Path $s6hCfg3 "vrappconfig\dev.dangovr.dangofbt.server.vrappconfig")) "Scenario 6h dir3 must skip deleting vrappconfig when appconfig.json write fails"
    Assert-Condition (-not (Test-Path -LiteralPath $s6hServer)) "Scenario 6h must still remove local steamvr-app.vrmanifest despite dir3 write failure"
    $s6hPathsAfter = Get-Content -LiteralPath $s6hOvr.PathsFile -Raw -Encoding UTF8 | ConvertFrom-Json
    Assert-Condition ($s6hPathsAfter.external_drivers -is [array] -and $s6hPathsAfter.external_drivers.Count -eq 0) "Scenario 6h must still unregister dangofbt driver despite dir3 write failure"

    # Also verify local steamvr-app.vrmanifest delete failure logs warning and continues cleanup.
    Write-VrManifestFile -Path $s6hServer -AppKey "dev.dangovr.dangofbt.server" -BinaryPathWindows $s6hExe
    [IO.File]::WriteAllText((Join-Path $s6hCfg1 "appconfig.json"), (ConvertTo-Json -InputObject ([ordered]@{
        jsonid         = "AppConfig"
        manifest_paths = @($s6hServer)
    }) -Depth 10), $utf8NoBomTest)
    [IO.File]::WriteAllText((Join-Path $s6hCfg1 "vrappconfig\dev.dangovr.dangofbt.server.vrappconfig"), '{"autolaunch":true}', $utf8NoBomTest)
    $s6hLockedLocal = [IO.File]::Open($s6hServer, [IO.FileMode]::Open, [IO.FileAccess]::Read, [IO.FileShare]::Read)
    try {
        & (Join-Path $s6hApp "steamvr-driver.ps1") -Action uninstall -OpenVrPathsFile $s6hOvr.PathsFile -SteamVrSettingsFile $s6hOvr.SettingsFile -ConfigDir $s6hConfig -NoHttpApi 3>$null
        Assert-Condition ($LASTEXITCODE -eq 0) "Scenario 6h uninstall with locked local manifest delete must exit 0"
    } finally {
        $s6hLockedLocal.Dispose()
    }
    Assert-Condition (Test-Path -LiteralPath $s6hServer) "Scenario 6h locked local manifest could not be deleted"
    Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $s6hCfg1 "vrappconfig\dev.dangovr.dangofbt.server.vrappconfig"))) "Scenario 6h locked local manifest delete failure must not block SteamVR cleanup"

    # 6i. Strict manifest schema validation, unreadable/locked surviving manifest veto, and env overrides.
    $s6i = Join-Path $sandbox "s6i-validation-veto-env"
    $s6iApp = Join-Path $s6i "app"
    $s6iDir = Join-Path $s6iApp "drivers\$buildA\dangofbt"
    $s6iExe = Join-Path $s6iApp "DangoFBT.exe"
    $s6iConfig = Join-Path $s6i "config"
    $s6iOwnServer = Join-Path $s6iConfig "steamvr-app.vrmanifest"
    $s6iOwnDashboard = Join-Path $s6iApp "dashboard.vrmanifest"
    $s6iOwnBindings = Join-Path $s6iConfig "bindings-provider\manifest.vrmanifest"

    New-Item -ItemType Directory -Path (Split-Path $s6iDir) -Force | Out-Null
    Copy-Item -LiteralPath $srcA -Destination (Split-Path $s6iDir) -Recurse
    Copy-Item -LiteralPath $driverScriptSrc -Destination (Join-Path $s6iApp "steamvr-driver.ps1")
    [IO.File]::WriteAllText((Join-Path $s6iApp "drivers\current.txt"), $buildA, [Text.Encoding]::ASCII)
    [IO.File]::WriteAllText($s6iExe, "dummy-app", [Text.Encoding]::ASCII)

    # Malformed manifests that must be rejected by Get-ManifestInfo, preserved, and veto shared vrappconfigs.
    $s6iBadBinNum = Join-Path $s6i "malformed\bad-bin-num\steamvr-app.vrmanifest"
    $s6iMissingBin = Join-Path $s6i "malformed\missing-bin\dashboard.vrmanifest"
    $s6iEmptyApps = Join-Path $s6i "malformed\empty-apps\bindings-provider\manifest.vrmanifest"
    $s6iMixedBadElem = Join-Path $s6i "malformed\mixed-bad-elem\steamvr-app.vrmanifest"
    foreach ($p in @($s6iBadBinNum, $s6iMissingBin, $s6iEmptyApps, $s6iMixedBadElem)) {
        New-Item -ItemType Directory -Path (Split-Path -Parent $p) -Force | Out-Null
    }
    [IO.File]::WriteAllText($s6iBadBinNum, '{"source":"builtin","applications":[{"app_key":"dev.dangovr.dangofbt.server","binary_path_windows":123}]}', $utf8NoBomTest)
    [IO.File]::WriteAllText($s6iMissingBin, '{"source":"builtin","applications":[{"app_key":"dev.dangovr.dangofbt.dashboard"}]}', $utf8NoBomTest)
    [IO.File]::WriteAllText($s6iEmptyApps, '{"source":"builtin","applications":[]}', $utf8NoBomTest)
    $s6iExeJson = ConvertTo-Json -InputObject $s6iExe
    [IO.File]::WriteAllText($s6iMixedBadElem, "{`"source`":`"builtin`",`"applications`":[{`"app_key`":`"dev.dangovr.dangofbt.server`",`"binary_path_windows`":$s6iExeJson},{`"app_key`":999}]}", $utf8NoBomTest)

    Write-VrManifestFile -Path $s6iOwnServer -AppKey "dev.dangovr.dangofbt.server" -BinaryPathWindows $s6iExe
    Write-VrManifestFile -Path $s6iOwnDashboard -AppKey "dev.dangovr.dangofbt.dashboard" -BinaryPathWindows "DangoFBT.exe"
    Write-VrManifestFile -Path $s6iOwnBindings -AppKey "dev.dangovr.dangofbt.bindings-provider" -BinaryPathWindows $s6iExe

    $s6iOvr = New-IsolatedOpenVrState -RootDir $s6i -ExternalDrivers @($s6iDir) -Settings @{}
    [IO.File]::WriteAllText((Join-Path $s6i "appconfig.json"), (ConvertTo-Json -InputObject ([ordered]@{
        jsonid         = "AppConfig"
        manifest_paths = @(
            $s6iOwnServer,
            $s6iOwnDashboard,
            $s6iOwnBindings,
            $s6iBadBinNum,
            $s6iMissingBin,
            $s6iEmptyApps,
            $s6iMixedBadElem
        )
    }) -Depth 10), $utf8NoBomTest)
    $s6iVrAppCfgDir = Join-Path $s6i "vrappconfig"
    New-Item -ItemType Directory -Path $s6iVrAppCfgDir -Force | Out-Null
    foreach ($k in @(
        "dev.dangovr.dangofbt.server",
        "io.slimevr-rust.server",
        "dev.dangovr.dangofbt.dashboard",
        "dev.dangovr.dangofbt.bindings-provider"
    )) {
        [IO.File]::WriteAllText((Join-Path $s6iVrAppCfgDir "$k.vrappconfig"), '{"autolaunch":true}', $utf8NoBomTest)
    }

    & (Join-Path $s6iApp "steamvr-driver.ps1") -Action uninstall -OpenVrPathsFile $s6iOvr.PathsFile -SteamVrSettingsFile $s6iOvr.SettingsFile -ConfigDir $s6iConfig -NoHttpApi
    Assert-Condition ($LASTEXITCODE -eq 0) "Scenario 6i malformed manifest uninstall must exit 0"
    $s6iAppCfgAfter = Get-Content -LiteralPath (Join-Path $s6i "appconfig.json") -Raw -Encoding UTF8 | ConvertFrom-Json
    Assert-Condition ($s6iAppCfgAfter.manifest_paths -is [array] -and $s6iAppCfgAfter.manifest_paths.Count -eq 4) "Scenario 6i must preserve all 4 malformed manifests while removing the 3 valid owned ones"
    Assert-Condition ($s6iAppCfgAfter.manifest_paths -contains $s6iBadBinNum) "Scenario 6i must preserve manifest with numeric binary_path_windows: 123"
    Assert-Condition ($s6iAppCfgAfter.manifest_paths -contains $s6iMissingBin) "Scenario 6i must preserve managed manifest missing binary_path_windows"
    Assert-Condition ($s6iAppCfgAfter.manifest_paths -contains $s6iEmptyApps) "Scenario 6i must preserve manifest with empty applications array"
    Assert-Condition ($s6iAppCfgAfter.manifest_paths -contains $s6iMixedBadElem) "Scenario 6i must preserve manifest containing any malformed applications element"
    foreach ($k in @(
        "dev.dangovr.dangofbt.server",
        "io.slimevr-rust.server",
        "dev.dangovr.dangofbt.dashboard",
        "dev.dangovr.dangofbt.bindings-provider"
    )) {
        Assert-Condition (Test-Path -LiteralPath (Join-Path $s6iVrAppCfgDir "$k.vrappconfig")) "Scenario 6i malformed surviving manifest must veto deletion of $k.vrappconfig"
    }

    # Unreadable/exclusively locked surviving manifest in appconfig.json vetoes both server and legacy vrappconfig.
    $s6iLockedEntry = Join-Path $s6i "locked-other\steamvr-app.vrmanifest"
    Write-VrManifestFile -Path $s6iLockedEntry -AppKey "dev.dangovr.dangofbt.server" -BinaryPathWindows $s6iExe
    Write-VrManifestFile -Path $s6iOwnServer -AppKey "dev.dangovr.dangofbt.server" -BinaryPathWindows $s6iExe
    $s6iLegacyMissing = Join-Path $s6i "legacy\slimevr-rust\steamvr-app.vrmanifest"
    [IO.File]::WriteAllText((Join-Path $s6i "appconfig.json"), (ConvertTo-Json -InputObject ([ordered]@{
        jsonid         = "AppConfig"
        manifest_paths = @($s6iOwnServer, $s6iLegacyMissing, $s6iLockedEntry)
    }) -Depth 10), $utf8NoBomTest)
    $s6iLockStream = [IO.File]::Open($s6iLockedEntry, [IO.FileMode]::Open, [IO.FileAccess]::ReadWrite, [IO.FileShare]::None)
    try {
        & (Join-Path $s6iApp "steamvr-driver.ps1") -Action uninstall -OpenVrPathsFile $s6iOvr.PathsFile -SteamVrSettingsFile $s6iOvr.SettingsFile -ConfigDir $s6iConfig -NoHttpApi
        Assert-Condition ($LASTEXITCODE -eq 0) "Scenario 6i locked surviving manifest uninstall must exit 0"
    } finally {
        $s6iLockStream.Dispose()
    }
    $s6iLockedAfter = Get-Content -LiteralPath (Join-Path $s6i "appconfig.json") -Raw -Encoding UTF8 | ConvertFrom-Json
    Assert-Condition ($s6iLockedAfter.manifest_paths -is [array] -and $s6iLockedAfter.manifest_paths.Count -eq 1 -and $s6iLockedAfter.manifest_paths[0] -eq $s6iLockedEntry) "Scenario 6i must keep unreadable/locked surviving manifest in appconfig.json"
    Assert-Condition (Test-Path -LiteralPath (Join-Path $s6iVrAppCfgDir "dev.dangovr.dangofbt.server.vrappconfig")) "Scenario 6i unreadable/locked surviving steamvr-app.vrmanifest must veto server vrappconfig deletion"
    Assert-Condition (Test-Path -LiteralPath (Join-Path $s6iVrAppCfgDir "io.slimevr-rust.server.vrappconfig")) "Scenario 6i unreadable/locked surviving steamvr-app.vrmanifest must veto legacy server vrappconfig deletion"

    # Unreadable/locked local $ConfigDir\steamvr-app.vrmanifest vetoes server/legacy vrappconfig deletion too.
    Write-VrManifestFile -Path $s6iOwnServer -AppKey "dev.dangovr.dangofbt.server" -BinaryPathWindows $s6iExe
    [IO.File]::WriteAllText((Join-Path $s6i "appconfig.json"), (ConvertTo-Json -InputObject ([ordered]@{
        jsonid         = "AppConfig"
        manifest_paths = @($s6iLegacyMissing)
    }) -Depth 10), $utf8NoBomTest)
    $s6iLocalLockStream = [IO.File]::Open($s6iOwnServer, [IO.FileMode]::Open, [IO.FileAccess]::ReadWrite, [IO.FileShare]::None)
    try {
        & (Join-Path $s6iApp "steamvr-driver.ps1") -Action uninstall -OpenVrPathsFile $s6iOvr.PathsFile -SteamVrSettingsFile $s6iOvr.SettingsFile -ConfigDir $s6iConfig -NoHttpApi
        Assert-Condition ($LASTEXITCODE -eq 0) "Scenario 6i locked local manifest uninstall must exit 0"
    } finally {
        $s6iLocalLockStream.Dispose()
    }
    Assert-Condition (Test-Path -LiteralPath $s6iOwnServer) "Scenario 6i must keep unreadable/locked local steamvr-app.vrmanifest on disk"
    Assert-Condition (Test-Path -LiteralPath (Join-Path $s6iVrAppCfgDir "dev.dangovr.dangofbt.server.vrappconfig")) "Scenario 6i unreadable/locked local manifest must veto server vrappconfig deletion"
    Assert-Condition (Test-Path -LiteralPath (Join-Path $s6iVrAppCfgDir "io.slimevr-rust.server.vrappconfig")) "Scenario 6i unreadable/locked local manifest must veto legacy server vrappconfig deletion"

    # Env override precedence: -ConfigDir > DANGOFBT_CONFIG_DIR > SLIMEVR_CONFIG_DIR
    # and DANGOFBT_STEAMVR_CONFIG_DIR > SLIMEVR_STEAMVR_CONFIG_DIR > openvrpaths.vrpath config.
    $s6iEnv = Join-Path $s6i "env-precedence"
    $s6iCfgExplicit = Join-Path $s6iEnv "cfg-explicit"
    $s6iCfgDango = Join-Path $s6iEnv "cfg-dango"
    $s6iCfgSlime = Join-Path $s6iEnv "cfg-slime"
    $s6iSvrDango = Join-Path $s6iEnv "svr-dango"
    $s6iSvrSlime = Join-Path $s6iEnv "svr-slime"
    $s6iSvrPaths = Join-Path $s6iEnv "svr-paths"
    foreach ($d in @($s6iSvrDango, $s6iSvrSlime, $s6iSvrPaths)) {
        New-Item -ItemType Directory -Path (Join-Path $d "vrappconfig") -Force | Out-Null
    }
    $s6iEnvOvr = New-IsolatedOpenVrState -RootDir $s6iSvrPaths -ExternalDrivers @() -Settings @{}
    Write-VrManifestFile -Path (Join-Path $s6iCfgExplicit "steamvr-app.vrmanifest") -AppKey "dev.dangovr.dangofbt.server" -BinaryPathWindows $s6iExe
    Write-VrManifestFile -Path (Join-Path $s6iCfgDango "steamvr-app.vrmanifest") -AppKey "dev.dangovr.dangofbt.server" -BinaryPathWindows $s6iExe
    Write-VrManifestFile -Path (Join-Path $s6iCfgSlime "steamvr-app.vrmanifest") -AppKey "dev.dangovr.dangofbt.server" -BinaryPathWindows $s6iExe

    $s6iDummyOwned = Join-Path $s6iEnv "owned-manifest\steamvr-app.vrmanifest"
    Write-VrManifestFile -Path $s6iDummyOwned -AppKey "dev.dangovr.dangofbt.server" -BinaryPathWindows $s6iExe
    foreach ($d in @($s6iSvrDango, $s6iSvrSlime, $s6iSvrPaths)) {
        [IO.File]::WriteAllText((Join-Path $d "appconfig.json"), (ConvertTo-Json -InputObject ([ordered]@{
            jsonid         = "AppConfig"
            manifest_paths = @($s6iDummyOwned)
        }) -Depth 10), $utf8NoBomTest)
        [IO.File]::WriteAllText((Join-Path $d "vrappconfig\dev.dangovr.dangofbt.server.vrappconfig"), '{"autolaunch":true}', $utf8NoBomTest)
    }

    $s6iPrevCfgDango = $env:DANGOFBT_CONFIG_DIR
    try {
        $env:DANGOFBT_CONFIG_DIR = $s6iCfgDango
        $env:SLIMEVR_CONFIG_DIR = $s6iCfgSlime
        $env:DANGOFBT_STEAMVR_CONFIG_DIR = $s6iSvrDango
        $env:SLIMEVR_STEAMVR_CONFIG_DIR = $s6iSvrSlime

        # Step 1: explicit -ConfigDir beats env vars; DANGOFBT_STEAMVR_CONFIG_DIR beats SLIMEVR_STEAMVR_CONFIG_DIR and openvrpaths.
        & (Join-Path $s6iApp "steamvr-driver.ps1") -Action uninstall -OpenVrPathsFile $s6iEnvOvr.PathsFile -SteamVrSettingsFile $s6iEnvOvr.SettingsFile -ConfigDir $s6iCfgExplicit -NoHttpApi
        Assert-Condition ($LASTEXITCODE -eq 0) "Scenario 6i env step 1 must exit 0"
        Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $s6iCfgExplicit "steamvr-app.vrmanifest"))) "Scenario 6i explicit -ConfigDir must take highest precedence"
        Assert-Condition (Test-Path -LiteralPath (Join-Path $s6iCfgDango "steamvr-app.vrmanifest")) "Scenario 6i explicit -ConfigDir must not touch DANGOFBT_CONFIG_DIR"
        Assert-Condition (Test-Path -LiteralPath (Join-Path $s6iCfgSlime "steamvr-app.vrmanifest")) "Scenario 6i explicit -ConfigDir must not touch SLIMEVR_CONFIG_DIR"
        Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $s6iSvrDango "vrappconfig\dev.dangovr.dangofbt.server.vrappconfig"))) "Scenario 6i DANGOFBT_STEAMVR_CONFIG_DIR must be cleaned first"
        Assert-Condition (Test-Path -LiteralPath (Join-Path $s6iSvrSlime "vrappconfig\dev.dangovr.dangofbt.server.vrappconfig")) "Scenario 6i DANGOFBT_STEAMVR_CONFIG_DIR must override SLIMEVR_STEAMVR_CONFIG_DIR"
        Assert-Condition (Test-Path -LiteralPath (Join-Path $s6iSvrPaths "vrappconfig\dev.dangovr.dangofbt.server.vrappconfig")) "Scenario 6i DANGOFBT_STEAMVR_CONFIG_DIR must override openvrpaths config"

        # Step 2: DANGOFBT_CONFIG_DIR beats SLIMEVR_CONFIG_DIR; SLIMEVR_STEAMVR_CONFIG_DIR beats openvrpaths when DANGOFBT_STEAMVR_CONFIG_DIR is unset.
        Remove-Item Env:DANGOFBT_STEAMVR_CONFIG_DIR -ErrorAction SilentlyContinue
        & (Join-Path $s6iApp "steamvr-driver.ps1") -Action uninstall -OpenVrPathsFile $s6iEnvOvr.PathsFile -SteamVrSettingsFile $s6iEnvOvr.SettingsFile -NoHttpApi
        Assert-Condition ($LASTEXITCODE -eq 0) "Scenario 6i env step 2 must exit 0"
        Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $s6iCfgDango "steamvr-app.vrmanifest"))) "Scenario 6i DANGOFBT_CONFIG_DIR must take precedence over SLIMEVR_CONFIG_DIR"
        Assert-Condition (Test-Path -LiteralPath (Join-Path $s6iCfgSlime "steamvr-app.vrmanifest")) "Scenario 6i DANGOFBT_CONFIG_DIR must not touch SLIMEVR_CONFIG_DIR"
        Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $s6iSvrSlime "vrappconfig\dev.dangovr.dangofbt.server.vrappconfig"))) "Scenario 6i SLIMEVR_STEAMVR_CONFIG_DIR fallback must be cleaned"
        Assert-Condition (Test-Path -LiteralPath (Join-Path $s6iSvrPaths "vrappconfig\dev.dangovr.dangofbt.server.vrappconfig")) "Scenario 6i SLIMEVR_STEAMVR_CONFIG_DIR must override openvrpaths config"

        # Step 3: SLIMEVR_CONFIG_DIR fallback when DANGOFBT_CONFIG_DIR is unset; openvrpaths config when both SteamVR overrides are unset.
        Remove-Item Env:DANGOFBT_CONFIG_DIR -ErrorAction SilentlyContinue
        Remove-Item Env:SLIMEVR_STEAMVR_CONFIG_DIR -ErrorAction SilentlyContinue
        & (Join-Path $s6iApp "steamvr-driver.ps1") -Action uninstall -OpenVrPathsFile $s6iEnvOvr.PathsFile -SteamVrSettingsFile $s6iEnvOvr.SettingsFile -NoHttpApi
        Assert-Condition ($LASTEXITCODE -eq 0) "Scenario 6i env step 3 must exit 0"
        Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $s6iCfgSlime "steamvr-app.vrmanifest"))) "Scenario 6i SLIMEVR_CONFIG_DIR fallback must be cleaned when DANGOFBT_CONFIG_DIR is unset"
        Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $s6iSvrPaths "vrappconfig\dev.dangovr.dangofbt.server.vrappconfig"))) "Scenario 6i openvrpaths config must be cleaned when SteamVR env overrides are unset"
    } finally {
        $env:DANGOFBT_CONFIG_DIR = $s6iPrevCfgDango
        Remove-Item Env:SLIMEVR_CONFIG_DIR -ErrorAction SilentlyContinue
        Remove-Item Env:DANGOFBT_STEAMVR_CONFIG_DIR -ErrorAction SilentlyContinue
        Remove-Item Env:SLIMEVR_STEAMVR_CONFIG_DIR -ErrorAction SilentlyContinue
    }

    Write-Host "SteamVR U2 driver/task matrix passed (6/6 scenarios)." -ForegroundColor Green

    if ($RunLiveSetup) {
        Write-Host "`n== 4. Run isolated live Inno Setup A->B /APPUPDATE=1 & rollback verification" -ForegroundColor Cyan
        $iscc = Get-Command ISCC.exe -ErrorAction SilentlyContinue | Select-Object -ExpandProperty Source -ErrorAction SilentlyContinue
        if (-not $iscc) {
            foreach ($cand in @(
                (Join-Path $env:LOCALAPPDATA "Programs\Inno Setup 6\ISCC.exe"),
                (Join-Path ${env:ProgramFiles(x86)} "Inno Setup 6\ISCC.exe"),
                (Join-Path $env:ProgramFiles "Inno Setup 6\ISCC.exe")
            )) {
                if ($cand -and (Test-Path -LiteralPath $cand -PathType Leaf)) { $iscc = $cand; break }
            }
        }
        if (-not $iscc) {
            throw "-RunLiveSetup requires ISCC.exe (Inno Setup 6) on PATH or in standard install directories."
        }

        $shortId = [Guid]::NewGuid().ToString("N").Substring(0, 10)
        $testAppId = "dev.dangovr.dangofbt.test.$shortId"
        $testAppName = "DangoFBTTest-$shortId"
        $testConfigDirName = "dangofbt-test-$shortId"
        $testClsid = [Guid]::NewGuid().ToString("B").ToUpperInvariant()

        $testConfigDir = Join-Path $env:APPDATA $testConfigDirName
        $testAppDataDir = Join-Path $env:APPDATA $testAppId
        $testLocalAppDataDir = Join-Path $env:LOCALAPPDATA $testAppId
        $firewallScriptSrc = (Resolve-Path -LiteralPath (Join-Path $PSScriptRoot "windows-firewall.ps1")).ProviderPath

        $liveRoot = Join-Path $sandbox "live"
        # Include a space in installDir to verify /DIR="..." quoting.
        $installDir = Join-Path $liveRoot "installed app"
        $liveOvr = New-IsolatedOpenVrState -RootDir (Join-Path $liveRoot "openvr") -ExternalDrivers @() -Settings @{}

        $iconSrc = if (Test-Path -LiteralPath (Join-Path $AppDir "nsh\icon.ico") -PathType Leaf) {
            Join-Path $AppDir "nsh\icon.ico"
        } else {
            $null
        }

        function New-IsolatedTestSetup {
            param(
                [string]$OutSubDir,
                [string]$Version,
                [int]$BuildNum,
                [string]$DriverSrc,
                [string]$DriverBuildId
            )
            $subRoot = Join-Path $liveRoot $OutSubDir
            $stageApp = Join-Path $subRoot $testAppName
            New-Item -ItemType Directory -Path (Join-Path $stageApp "nsh\assets") -Force | Out-Null
            New-Item -ItemType Directory -Path (Join-Path $stageApp "drivers") -Force | Out-Null
            New-Item -ItemType Directory -Path (Join-Path $stageApp "tools") -Force | Out-Null
            Copy-Item -LiteralPath $DriverSrc -Destination (Join-Path $stageApp "drivers") -Recurse -Force
            Assert-Condition (Test-Path -LiteralPath (Join-Path $stageApp "drivers\dangofbt\driver.vrdrivermanifest") -PathType Leaf) "Staged driver must not be nested under drivers\dangofbt\dangofbt"
            Copy-Item -LiteralPath $driverScriptSrc -Destination (Join-Path $stageApp "steamvr-driver.ps1")
            Copy-Item -LiteralPath $firewallScriptSrc -Destination (Join-Path $stageApp "tools\windows-firewall.ps1")
            [IO.File]::WriteAllText((Join-Path $stageApp "$testAppName.exe"), "stub-exe-$Version", [Text.Encoding]::ASCII)
            [IO.File]::WriteAllText((Join-Path $stageApp "nsh\app.json"), "{`"name`":`"$testAppName`",`"id`":`"$testAppId`",`"version`":`"$Version`",`"build`":$BuildNum}", [Text.UTF8Encoding]::new($false))
            [IO.File]::WriteAllText((Join-Path $stageApp "nsh\assets\standalone-inventory.json"), '{"schemaVersion":1,"distribution":"standalone"}', [Text.UTF8Encoding]::new($false))
            [IO.File]::WriteAllText((Join-Path $subRoot "current.txt"), $DriverBuildId, [Text.Encoding]::ASCII)
            if ($iconSrc) {
                Copy-Item -LiteralPath $iconSrc -Destination (Join-Path $stageApp "nsh\icon.ico")
            }

            $fileVer = ($Version -replace '-.*$', '') + ".$BuildNum"
            $testIss = $issText
            if (-not $iconSrc) {
                $testIss = $testIss -replace '(?m)^SetupIconFile=.*\r?\n', ''
            }
            $testIss = $testIss.Replace('-Action register ', '-Action register -NoHttpApi ')
            $testIss = $testIss.Replace('-Action uninstall ', '-Action uninstall -NoHttpApi ')
            Assert-Condition ($testIss.Contains('-Action register -NoHttpApi ')) "Isolated test .iss [Run] must pass -NoHttpApi"
            Assert-Condition ($testIss.Contains('-Action uninstall -NoHttpApi ')) "Isolated test .iss [UninstallRun] must pass -NoHttpApi"
            $testIss = $testIss.Replace('{E89FED85-DF22-40E5-A51F-08040DD5DDC7}', $testClsid)
            $testIss = $testIss.Replace('@AppId@', $testAppId)
            $testIss = $testIss.Replace('@AppName@', $testAppName)
            $testIss = $testIss.Replace('@Version@', $Version)
            $testIss = $testIss.Replace('@FileVersion@', $fileVer)
            $testIss = $testIss.Replace('@Publisher@', 'DangoVR')
            $testIss = $testIss.Replace('@DriverBuild@', $DriverBuildId)
            $testIss = $testIss.Replace('@DriverId@', 'dangofbt')
            $testIss = $testIss.Replace('@ConfigDirName@', $testConfigDirName)
            $testIss = $testIss.Replace('@Languages@', 'Name: "en"; MessagesFile: "compiler:Default.isl"')
            $testIss = $testIss.Replace('@CustomMessages@', @(
                'en.TaskGroupSteamVr=SteamVR',
                'en.TaskGroupSystem=System',
                'en.TaskSteamVrKeep=Keep',
                'en.TaskSteamVrInstall=Install',
                'en.TaskFirewall=Firewall',
                'en.TaskEsp=ESP',
                "en.UninstallOptionsTitle=Uninstall $testAppName",
                'en.UninstallOptionsDesc=Choose additional items to remove.',
                'en.UninstallPurgeDataLabel=Delete all personal settings and app data',
                'en.UninstallPurgeDataHint=Removes calibration profiles, proportions, VRM models, installed plugins, and local data in:',
                "en.UninstallRemoveFirewallLabel=Remove $testAppName Windows Firewall rules",
                'en.UninstallRemoveFirewallHint=Requires administrator confirmation.',
                'en.UninstallContinueButton=Uninstall',
                'en.UninstallPurgeConfirm=Permanently delete all settings and calibration profiles?'
            ) -join "`r`n")
            $testIss = $testIss.Replace('@SignDirectives@', '')
            $testIss = $testIss.Replace('@UpdaterHelperFile@', '')
            Assert-Condition (-not $testIss.Contains('@ConfigDirName@')) "Isolated test .iss must substitute @ConfigDirName@"
            Assert-Condition ($testIss.Contains("{userappdata}\$testConfigDirName")) "Isolated test .iss must target sandboxed config directory"

            $issOut = Join-Path $subRoot "test.iss"
            [IO.File]::WriteAllText($issOut, $testIss, [Text.UTF8Encoding]::new($true))
            $isccOutput = & $iscc "/O$subRoot" $issOut 2>&1
            if ($LASTEXITCODE -ne 0) {
                throw "ISCC failed to compile isolated test installer ($OutSubDir):`n$($isccOutput -join "`n")"
            }
            return (Join-Path $subRoot "$testAppName-setup.exe")
        }

        $setupA = New-IsolatedTestSetup -OutSubDir "setup-a" -Version "26.12.0-beta.2" -BuildNum 2 -DriverSrc $srcA -DriverBuildId $buildA
        $setupB = New-IsolatedTestSetup -OutSubDir "setup-b" -Version "26.12.0-main.3" -BuildNum 3 -DriverSrc $srcB -DriverBuildId $buildB

        $hadPrevOvr = Test-Path Env:VR_PATHREG_OVERRIDE
        $prevOvr = if ($hadPrevOvr) { $env:VR_PATHREG_OVERRIDE } else { $null }
        $prevLiveConfigEnv = $env:DANGOFBT_CONFIG_DIR
        $installedOnce = $false
        try {
            $env:VR_PATHREG_OVERRIDE = $liveOvr.PathsFile
            Remove-Item Env:DANGOFBT_CONFIG_DIR -ErrorAction SilentlyContinue
            Remove-Item Env:SLIMEVR_CONFIG_DIR -ErrorAction SilentlyContinue
            try {
                # 4a. /APPUPDATE=1 must reject an unregistered empty target directory.
                $badProc = Start-Process -FilePath $setupA -ArgumentList @(
                    '/APPUPDATE=1', '/SP-', '/SILENT', '/SUPPRESSMSGBOXES', '/NORESTART',
                    "/DIR=`"$installDir`""
                ) -Wait -PassThru
                Assert-Condition ($badProc.ExitCode -ne 0) "/APPUPDATE=1 must reject unregistered install directory"
                Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $installDir "$testAppName.exe"))) "Rejected /APPUPDATE=1 must not create installation files"

                # 4b. Fresh silent install A with steamvr_keep.
                $instProc = Start-Process -FilePath $setupA -ArgumentList @(
                    '/SP-', '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART',
                    "/DIR=`"$installDir`"", '/TASKS=steamvr_keep'
                ) -Wait -PassThru
                Assert-Condition ($instProc.ExitCode -eq 0) "Isolated fresh install A failed (exit $($instProc.ExitCode))"
                $installedOnce = $true
                Assert-Condition (Test-Path -LiteralPath (Join-Path $installDir "unins000.exe") -PathType Leaf) "Fresh install A must create unins000.exe"
                Assert-Condition (Test-Path -LiteralPath (Join-Path $installDir "$testAppName.exe")) "Missing installed $testAppName.exe"
                Assert-Condition ((Get-Content -LiteralPath (Join-Path $installDir "drivers\current.txt") -Raw).Trim() -eq $buildA) "Expected drivers\current.txt == $buildA"
                Assert-Condition (Test-Path -LiteralPath (Join-Path $installDir "drivers\$buildA\dangofbt\driver.vrdrivermanifest")) "Expected versioned driver $buildA installed"
                Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $installDir "drivers\dangofbt"))) "Inno Setup Excludes must exclude unversioned drivers\dangofbt"
                Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $installDir "nsh\assets\standalone-inventory.json"))) "Inno Setup Excludes must exclude standalone-inventory.json"
                Assert-Condition (Test-Path -LiteralPath (Join-Path $installDir "drivers\keep")) "Missing drivers\keep for steamvr_keep task"
                $uninstallRegKey = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\${testAppId}_is1"
                $savedLang = (Get-ItemProperty -LiteralPath $uninstallRegKey -Name "Inno Setup: Language" -ErrorAction Stop)."Inno Setup: Language"
                Assert-Condition ($savedLang -eq "en") "Expected persisted installer language 'en', got '$savedLang'"

                # 4c. Valid A -> B /APPUPDATE=1 preserves drivers\keep, keeps old driver, upgrades to B.
                $updProc = Start-Process -FilePath $setupB -ArgumentList @(
                    '/APPUPDATE=1', '/SP-', '/SILENT', '/SUPPRESSMSGBOXES', '/NORESTART',
                    '/NOCLOSEAPPLICATIONS', '/NORESTARTAPPLICATIONS', '/RESTARTEXITCODE=3010'
                ) -Wait -PassThru
                Assert-Condition ($updProc.ExitCode -eq 0) "Valid A->B /APPUPDATE=1 failed (exit $($updProc.ExitCode))"
                $installedAppJson = Get-Content -LiteralPath (Join-Path $installDir "nsh\app.json") -Raw | ConvertFrom-Json
                Assert-Condition ($installedAppJson.version -eq "26.12.0-main.3" -and $installedAppJson.build -eq 3) "A->B upgrade must update nsh\app.json to B"
                Assert-Condition ((Get-Content -LiteralPath (Join-Path $installDir "drivers\current.txt") -Raw).Trim() -eq $buildB) "A->B upgrade must update drivers\current.txt to $buildB"
                Assert-Condition (Test-Path -LiteralPath (Join-Path $installDir "drivers\$buildA\dangofbt\driver.vrdrivermanifest")) "A->B upgrade must leave old driver $buildA intact"
                Assert-Condition (Test-Path -LiteralPath (Join-Path $installDir "drivers\$buildB\dangofbt\driver.vrdrivermanifest")) "A->B upgrade must stage new driver $buildB"
                Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $installDir "drivers\dangofbt"))) "A->B upgrade must not unpack unversioned drivers\dangofbt"
                Assert-Condition (Test-Path -LiteralPath (Join-Path $installDir "drivers\keep")) "/APPUPDATE=1 must preserve drivers\keep"
                Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $installDir "drivers\install.pending"))) "/APPUPDATE=1 must not create drivers\install.pending"
                Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $installDir "nsh\assets\standalone-inventory.json"))) "/APPUPDATE=1 must not leave standalone-inventory.json"
                $savedLangAfter = (Get-ItemProperty -LiteralPath $uninstallRegKey -Name "Inno Setup: Language" -ErrorAction Stop)."Inno Setup: Language"
                Assert-Condition ($savedLangAfter -eq "en") "Expected installer language 'en' preserved across upgrade, got '$savedLangAfter'"

                # 4d. Pending registration marker (install.pending) is also preserved across /APPUPDATE=1.
                Remove-Item -LiteralPath (Join-Path $installDir "drivers\keep") -Force
                [IO.File]::WriteAllText((Join-Path $installDir "drivers\install.pending"), $buildB, [Text.Encoding]::ASCII)
                $updPendingProc = Start-Process -FilePath $setupB -ArgumentList @(
                    '/APPUPDATE=1', '/SP-', '/SILENT', '/SUPPRESSMSGBOXES', '/NORESTART',
                    '/NOCLOSEAPPLICATIONS', '/NORESTARTAPPLICATIONS', '/RESTARTEXITCODE=3010'
                ) -Wait -PassThru
                Assert-Condition ($updPendingProc.ExitCode -eq 0) "/APPUPDATE=1 with install.pending failed"
                Assert-Condition (Test-Path -LiteralPath (Join-Path $installDir "drivers\install.pending")) "/APPUPDATE=1 must preserve drivers\install.pending"
                Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $installDir "drivers\keep"))) "/APPUPDATE=1 must not create drivers\keep over install.pending"

                # 4e. Mismatched /DIR under /APPUPDATE=1 fails and leaves existing install usable.
                $wrongDir = Join-Path $liveRoot "wrong dir"
                $mismatchProc = Start-Process -FilePath $setupB -ArgumentList @(
                    '/APPUPDATE=1', '/SP-', '/SILENT', '/SUPPRESSMSGBOXES', '/NORESTART',
                    "/DIR=`"$wrongDir`""
                ) -Wait -PassThru
                Assert-Condition ($mismatchProc.ExitCode -ne 0) "/APPUPDATE=1 with mismatched /DIR must fail"
                Assert-Condition (Test-Path -LiteralPath (Join-Path $installDir "$testAppName.exe")) "Failed /APPUPDATE=1 must leave existing install intact"

                $backToBeta = Start-Process -FilePath $setupA -ArgumentList @(
                    '/APPUPDATE=1', '/SP-', '/SILENT', '/SUPPRESSMSGBOXES', '/NORESTART',
                    '/NOCLOSEAPPLICATIONS', '/NORESTARTAPPLICATIONS', '/RESTARTEXITCODE=3010'
                ) -Wait -PassThru
                Assert-Condition ($backToBeta.ExitCode -eq 0) "Main to Beta failed (exit $($backToBeta.ExitCode))"
                $beta = Get-Content -LiteralPath (Join-Path $installDir "nsh\app.json") -Raw | ConvertFrom-Json
                Assert-Condition ($beta.version -eq "26.12.0-beta.2" -and $beta.build -eq 2) "Setup must allow a lower target build"
                Assert-Condition ((Get-Content -LiteralPath (Join-Path $installDir "drivers\current.txt") -Raw).Trim() -eq $buildA) "Beta must select its own driver"
                Assert-Condition (Test-Path -LiteralPath (Join-Path $installDir "drivers\install.pending")) "Channel changes must preserve driver preferences"
                Write-Host "Isolated live Inno Setup Beta -> Main -> Beta passed." -ForegroundColor Green

                function Seed-SandboxedConfigDir {
                    param(
                        [Parameter(Mandatory = $true)][string]$ConfigDir,
                        [Parameter(Mandatory = $true)][string]$ManifestTargetExe
                    )
                    foreach ($dir in @(
                        (Join-Path $ConfigDir "settings"),
                        (Join-Path $ConfigDir "updates"),
                        (Join-Path $ConfigDir "bindings-provider")
                    )) {
                        New-Item -ItemType Directory -Path $dir -Force | Out-Null
                    }
                    # User data that must survive default uninstall.
                    [IO.File]::WriteAllText((Join-Path $ConfigDir "global.json"), '{"keep":true}', $utf8NoBomTest)
                    [IO.File]::WriteAllText((Join-Path $ConfigDir "settings\profile.json"), '{"profile":"main"}', $utf8NoBomTest)
                    Write-VrManifestFile -Path (Join-Path $ConfigDir "steamvr-app.vrmanifest") -AppKey "dev.dangovr.dangofbt.server" -BinaryPathWindows $ManifestTargetExe

                    # Level 0 transient artifacts that must be removed on every uninstall.
                    [IO.File]::WriteAllText((Join-Path $ConfigDir "updates\staged.bin"), "tmp-update", $utf8NoBomTest)
                    [IO.File]::WriteAllText((Join-Path $ConfigDir "bindings-provider\manifest.vrmanifest"), '{}', $utf8NoBomTest)
                    [IO.File]::WriteAllText((Join-Path $ConfigDir "session_handoff.json"), '{"handoff":true}', $utf8NoBomTest)
                    [IO.File]::WriteAllText((Join-Path $ConfigDir "announcements-cache.json"), '{"items":[]}', $utf8NoBomTest)
                }

                function Seed-SandboxedAppDirs {
                    foreach ($dir in @(
                        (Join-Path $testAppDataDir "updates\extensions\ext1"),
                        (Join-Path $testAppDataDir "updates\extensions-disabled\ext2"),
                        (Join-Path $testAppDataDir "updates\trust"),
                        (Join-Path $testAppDataDir "updates\packages\pkg1"),
                        (Join-Path $testLocalAppDataDir "cache")
                    )) {
                        New-Item -ItemType Directory -Path $dir -Force | Out-Null
                    }
                    [IO.File]::WriteAllText((Join-Path $testAppDataDir "storage.json"), '{"nsh":true}', $utf8NoBomTest)
                    [IO.File]::WriteAllText((Join-Path $testAppDataDir "updates\extensions\ext1\current.nshpkg"), "ext1-pkg", $utf8NoBomTest)
                    [IO.File]::WriteAllText((Join-Path $testAppDataDir "updates\extensions-disabled\ext2\current.nshpkg"), "ext2-pkg", $utf8NoBomTest)
                    [IO.File]::WriteAllText((Join-Path $testAppDataDir "updates\trust\nsh-trust.json"), '{"trusted":true}', $utf8NoBomTest)
                    [IO.File]::WriteAllText((Join-Path $testLocalAppDataDir "cache\webview.dat"), "local-cache", $utf8NoBomTest)

                    [IO.File]::WriteAllText((Join-Path $testAppDataDir "updates\packages\pkg1\payload.bin"), "pkg-payload", $utf8NoBomTest)
                    [IO.File]::WriteAllText((Join-Path $testAppDataDir "updates\current.nshpkg"), "cur", $utf8NoBomTest)
                    [IO.File]::WriteAllText((Join-Path $testAppDataDir "updates\next.nshpkg"), "next", $utf8NoBomTest)
                    [IO.File]::WriteAllText((Join-Path $testAppDataDir "updates\trying.nshpkg"), "trying", $utf8NoBomTest)
                    [IO.File]::WriteAllText((Join-Path $testAppDataDir "updates\trying-42.nshpkg"), "trying-42", $utf8NoBomTest)
                    [IO.File]::WriteAllText((Join-Path $testAppDataDir "updates\lock"), "1234", $utf8NoBomTest)
                }

                function Seed-SandboxedUserData {
                    param(
                        [string]$ManifestTargetExe,
                        [string]$ConfigDir = $testConfigDir
                    )
                    Seed-SandboxedConfigDir -ConfigDir $ConfigDir -ManifestTargetExe $ManifestTargetExe
                    Seed-SandboxedAppDirs
                }

                # 4f. Default /VERYSILENT uninstall: cleans managed drivers + matching SteamVR manifest + Level 0,
                #     strictly preserves unrelated user files under {app}\drivers and user data/NSH state.
                $dynamicDriverDir = Join-Path $installDir "drivers\999\dangofbt\bin\win64"
                New-Item -ItemType Directory -Path $dynamicDriverDir -Force | Out-Null
                [IO.File]::WriteAllText((Join-Path $dynamicDriverDir "driver_dangofbt.dll"), "dynamic-driver-999", [Text.Encoding]::ASCII)

                $mixedBuildDir = Join-Path $installDir "drivers\888"
                New-Item -ItemType Directory -Path (Join-Path $mixedBuildDir "dangofbt\bin\win64") -Force | Out-Null
                [IO.File]::WriteAllText((Join-Path $mixedBuildDir "dangofbt\bin\win64\driver_dangofbt.dll"), "dynamic-driver-888", [Text.Encoding]::ASCII)
                [IO.File]::WriteAllText((Join-Path $mixedBuildDir "user_note.txt"), "keep-this-note", [Text.Encoding]::ASCII)

                $legacyDirectDir = Join-Path $installDir "drivers\slimevr_rust"
                New-Item -ItemType Directory -Path $legacyDirectDir -Force | Out-Null
                [IO.File]::WriteAllText((Join-Path $legacyDirectDir "legacy.dll"), "legacy-driver", [Text.Encoding]::ASCII)

                $customOtherDriver = Join-Path $installDir "drivers\custom_other\driver.dll"
                New-Item -ItemType Directory -Path (Split-Path -Parent $customOtherDriver) -Force | Out-Null
                [IO.File]::WriteAllText($customOtherDriver, "unrelated-user-driver", [Text.Encoding]::ASCII)

                $installedExePath = Join-Path $installDir "$testAppName.exe"
                Seed-SandboxedUserData -ManifestTargetExe $installedExePath
                $liveOvrDir = Split-Path -Parent $liveOvr.PathsFile
                $liveVrAppCfgDir = Join-Path $liveOvrDir "vrappconfig"
                New-Item -ItemType Directory -Path $liveVrAppCfgDir -Force | Out-Null
                [IO.File]::WriteAllText((Join-Path $liveOvrDir "appconfig.json"), (ConvertTo-Json -InputObject ([ordered]@{
                    jsonid         = "AppConfig"
                    manifest_paths = @((Join-Path $testConfigDir "steamvr-app.vrmanifest"))
                }) -Depth 10), $utf8NoBomTest)
                [IO.File]::WriteAllText((Join-Path $liveVrAppCfgDir "dev.dangovr.dangofbt.server.vrappconfig"), '{"autolaunch":true}', $utf8NoBomTest)

                $unins = Join-Path $installDir "unins000.exe"
                Assert-Condition (Test-Path -LiteralPath $unins -PathType Leaf) "Expected isolated uninstaller not found: $unins"
                $uninsDefaultProc = Start-Process -FilePath $unins -ArgumentList @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART') -Wait -PassThru
                Assert-Condition ($uninsDefaultProc.ExitCode -eq 0) "Default /VERYSILENT uninstall failed (exit $($uninsDefaultProc.ExitCode))"
                $installedOnce = $false

                # Managed driver artifacts removed; unrelated user files strictly preserved.
                Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $installDir "drivers\999"))) "Default uninstall must remove managed {app}\drivers\999\dangofbt and empty build dir"
                Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $installDir "drivers\888\dangofbt"))) "Default uninstall must remove managed {app}\drivers\888\dangofbt"
                Assert-Condition (Test-Path -LiteralPath (Join-Path $installDir "drivers\888\user_note.txt") -PathType Leaf) "Default uninstall must preserve non-empty build dir with user files"
                Assert-Condition (-not (Test-Path -LiteralPath $legacyDirectDir)) "Default uninstall must remove legacy managed {app}\drivers\slimevr_rust"
                Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $installDir "drivers\current.txt"))) "Default uninstall must remove drivers\current.txt"
                Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $installDir "drivers\keep"))) "Default uninstall must remove drivers\keep"
                Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $installDir "drivers\install.pending"))) "Default uninstall must remove drivers\install.pending"
                Assert-Condition (Test-Path -LiteralPath $customOtherDriver -PathType Leaf) "Default uninstall must strictly preserve unrelated {app}\drivers\custom_other\driver.dll"
                Assert-Condition (-not (Test-Path -LiteralPath $installedExePath)) "Default uninstall must remove $testAppName.exe"

                # SteamVR uninstall executed and removed matching manifest + SteamVR auto-launch registration.
                Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $testConfigDir "steamvr-app.vrmanifest"))) "Default uninstall must remove matching steamvr-app.vrmanifest via SteamVR uninstall hook"
                Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $liveVrAppCfgDir "dev.dangovr.dangofbt.server.vrappconfig"))) "Default uninstall must remove matching SteamVR server vrappconfig"
                $liveAppCfgAfter = Get-Content -LiteralPath (Join-Path $liveOvrDir "appconfig.json") -Raw -Encoding UTF8 | ConvertFrom-Json
                Assert-Condition ($liveAppCfgAfter.manifest_paths -is [array] -and $liveAppCfgAfter.manifest_paths.Count -eq 0) "Default uninstall must remove matching manifest from SteamVR appconfig.json"

                # User config & NSH state strictly preserved.
                Assert-Condition (Test-Path -LiteralPath (Join-Path $testConfigDir "global.json") -PathType Leaf) "Default uninstall must preserve global.json"
                Assert-Condition (Test-Path -LiteralPath (Join-Path $testConfigDir "settings\profile.json") -PathType Leaf) "Default uninstall must preserve settings\profile.json"
                Assert-Condition (Test-Path -LiteralPath (Join-Path $testAppDataDir "storage.json") -PathType Leaf) "Default uninstall must preserve NSH storage.json"
                Assert-Condition (Test-Path -LiteralPath (Join-Path $testAppDataDir "updates\extensions\ext1\current.nshpkg") -PathType Leaf) "Default uninstall must preserve NSH updates\extensions"
                Assert-Condition (Test-Path -LiteralPath (Join-Path $testAppDataDir "updates\extensions-disabled\ext2\current.nshpkg") -PathType Leaf) "Default uninstall must preserve NSH updates\extensions-disabled"
                Assert-Condition (Test-Path -LiteralPath (Join-Path $testAppDataDir "updates\trust\nsh-trust.json") -PathType Leaf) "Default uninstall must preserve NSH updates\trust"
                Assert-Condition (Test-Path -LiteralPath (Join-Path $testLocalAppDataDir "cache\webview.dat") -PathType Leaf) "Default uninstall must preserve localappdata cache when /PURGEDATA=1 is not set"

                # All Level 0 transient artifacts removed.
                Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $testConfigDir "updates"))) "Level 0 must remove {userappdata}\@ConfigDirName@\updates"
                Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $testConfigDir "bindings-provider"))) "Level 0 must remove {userappdata}\@ConfigDirName@\bindings-provider"
                Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $testConfigDir "session_handoff.json"))) "Level 0 must remove session_handoff.json"
                Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $testConfigDir "announcements-cache.json"))) "Level 0 must remove announcements-cache.json"
                Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $testAppDataDir "updates\packages"))) "Level 0 must remove NSH updates\packages"
                Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $testAppDataDir "updates\current.nshpkg"))) "Level 0 must remove NSH current.nshpkg"
                Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $testAppDataDir "updates\next.nshpkg"))) "Level 0 must remove NSH next.nshpkg"
                Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $testAppDataDir "updates\trying.nshpkg"))) "Level 0 must remove NSH trying.nshpkg"
                Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $testAppDataDir "updates\trying-42.nshpkg"))) "Level 0 must remove NSH trying-42.nshpkg"
                Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $testAppDataDir "updates\lock"))) "Level 0 must remove NSH updates\lock"
                Write-Host "Isolated live default /VERYSILENT uninstall (managed driver cleanup + SteamVR hook + Level 0 + user data preservation) passed." -ForegroundColor Green

                # Clean up the preserved custom files so subsequent scenarios verify clean full {app} removal.
                if (Test-Path -LiteralPath $installDir) {
                    Remove-Item -LiteralPath $installDir -Recurse -Force
                }

                # 4g. Explicit /PURGEDATA=0 /VERYSILENT: removes {app} + dynamic managed drivers completely when no unrelated files exist,
                #     preserves another live instance's steamvr-app.vrmanifest and all user data, cleans Level 0.
                $reinstKeepProc = Start-Process -FilePath $setupA -ArgumentList @(
                    '/SP-', '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART',
                    "/DIR=`"$installDir`"", '/TASKS=steamvr_keep'
                ) -Wait -PassThru
                Assert-Condition ($reinstKeepProc.ExitCode -eq 0) "Isolated reinstall for /PURGEDATA=0 test failed (exit $($reinstKeepProc.ExitCode))"
                $installedOnce = $true

                $dynamicDriverDir2 = Join-Path $installDir "drivers\999\dangofbt\bin\win64"
                New-Item -ItemType Directory -Path $dynamicDriverDir2 -Force | Out-Null
                [IO.File]::WriteAllText((Join-Path $dynamicDriverDir2 "driver_dangofbt.dll"), "dynamic-driver-999", [Text.Encoding]::ASCII)

                $otherLiveExe = Join-Path $liveRoot "other-live\$testAppName.exe"
                New-Item -ItemType Directory -Path (Split-Path -Parent $otherLiveExe) -Force | Out-Null
                [IO.File]::WriteAllText($otherLiveExe, "other-live-instance", [Text.Encoding]::ASCII)
                Seed-SandboxedUserData -ManifestTargetExe $otherLiveExe

                $uninsPurgeZeroProc = Start-Process -FilePath $unins -ArgumentList @('/PURGEDATA=0', '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART') -Wait -PassThru
                Assert-Condition ($uninsPurgeZeroProc.ExitCode -eq 0) "/PURGEDATA=0 /VERYSILENT uninstall failed (exit $($uninsPurgeZeroProc.ExitCode))"
                $installedOnce = $false

                Assert-Condition (-not (Test-Path -LiteralPath $installDir)) "/PURGEDATA=0 uninstall must completely remove {app} when no unrelated files exist under drivers"
                Assert-Condition (Test-Path -LiteralPath (Join-Path $testConfigDir "global.json") -PathType Leaf) "/PURGEDATA=0 must preserve global.json"
                Assert-Condition (Test-Path -LiteralPath (Join-Path $testConfigDir "settings\profile.json") -PathType Leaf) "/PURGEDATA=0 must preserve settings\profile.json"
                Assert-Condition (Test-Path -LiteralPath (Join-Path $testConfigDir "steamvr-app.vrmanifest") -PathType Leaf) "Uninstall must preserve steamvr-app.vrmanifest pointing to another live instance"
                Assert-Condition (Test-Path -LiteralPath (Join-Path $testAppDataDir "storage.json") -PathType Leaf) "/PURGEDATA=0 must preserve NSH storage.json"
                Assert-Condition (Test-Path -LiteralPath (Join-Path $testLocalAppDataDir "cache\webview.dat") -PathType Leaf) "/PURGEDATA=0 must preserve localappdata cache"
                Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $testConfigDir "session_handoff.json"))) "/PURGEDATA=0 must still clean Level 0 session_handoff.json"
                Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $testAppDataDir "updates\trying-42.nshpkg"))) "/PURGEDATA=0 must still clean Level 0 trying-*.nshpkg"
                Write-Host "Isolated live /PURGEDATA=0 /VERYSILENT uninstall (clean {app} removal + other-instance manifest preservation) passed." -ForegroundColor Green

                # 4h. /PURGEDATA=1 /VERYSILENT uninstall: reinstall, re-seed all 3 sandbox dirs, verify full Level 1 purge.
                $reinstProc = Start-Process -FilePath $setupA -ArgumentList @(
                    '/SP-', '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART',
                    "/DIR=`"$installDir`"", '/TASKS=steamvr_keep'
                ) -Wait -PassThru
                Assert-Condition ($reinstProc.ExitCode -eq 0) "Isolated reinstall for /PURGEDATA=1 test failed (exit $($reinstProc.ExitCode))"
                $installedOnce = $true
                Seed-SandboxedUserData -ManifestTargetExe $installedExePath
                Assert-Condition (Test-Path -LiteralPath $testConfigDir -PathType Container) "Sandboxed config dir must exist before /PURGEDATA=1"
                Assert-Condition (Test-Path -LiteralPath $testAppDataDir -PathType Container) "Sandboxed AppId roaming dir must exist before /PURGEDATA=1"
                Assert-Condition (Test-Path -LiteralPath $testLocalAppDataDir -PathType Container) "Sandboxed AppId local dir must exist before /PURGEDATA=1"

                $uninsPurgeProc = Start-Process -FilePath $unins -ArgumentList @('/PURGEDATA=1', '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART') -Wait -PassThru
                Assert-Condition ($uninsPurgeProc.ExitCode -eq 0) "/PURGEDATA=1 /VERYSILENT uninstall failed (exit $($uninsPurgeProc.ExitCode))"
                $installedOnce = $false

                Assert-Condition (-not (Test-Path -LiteralPath $installDir)) "/PURGEDATA=1 uninstall must remove {app}"
                Assert-Condition (-not (Test-Path -LiteralPath $testConfigDir)) "/PURGEDATA=1 uninstall must delete sandboxed {userappdata}\@ConfigDirName@"
                Assert-Condition (-not (Test-Path -LiteralPath $testAppDataDir)) "/PURGEDATA=1 uninstall must delete sandboxed {userappdata}\@AppId@"
                Assert-Condition (-not (Test-Path -LiteralPath $testLocalAppDataDir)) "/PURGEDATA=1 uninstall must delete sandboxed {localappdata}\@AppId@"
                Write-Host "Isolated live /PURGEDATA=1 /VERYSILENT uninstall (Level 1 purge) passed." -ForegroundColor Green

                # 4i. DANGOFBT_CONFIG_DIR env override during default uninstall & purge:
                #     default {userappdata}\@ConfigDirName@ stays untouched while overridden dir is cleaned/purged.
                $overrideConfigDir = Join-Path $liveRoot "override-config"
                try {
                    $reinstEnv1 = Start-Process -FilePath $setupA -ArgumentList @(
                        '/SP-', '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART',
                        "/DIR=`"$installDir`"", '/TASKS=steamvr_keep'
                    ) -Wait -PassThru
                    Assert-Condition ($reinstEnv1.ExitCode -eq 0) "Isolated reinstall for DANGOFBT_CONFIG_DIR default uninstall test failed (exit $($reinstEnv1.ExitCode))"
                    $installedOnce = $true

                    Seed-SandboxedConfigDir -ConfigDir $testConfigDir -ManifestTargetExe $installedExePath
                    Seed-SandboxedUserData -ConfigDir $overrideConfigDir -ManifestTargetExe $installedExePath

                    $env:DANGOFBT_CONFIG_DIR = $overrideConfigDir
                    $uninsEnvDefault = Start-Process -FilePath $unins -ArgumentList @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART') -Wait -PassThru
                    Assert-Condition ($uninsEnvDefault.ExitCode -eq 0) "DANGOFBT_CONFIG_DIR default uninstall failed (exit $($uninsEnvDefault.ExitCode))"
                    $installedOnce = $false

                    # Default config dir must remain completely untouched (including transient artifacts & manifest).
                    Assert-Condition (Test-Path -LiteralPath (Join-Path $testConfigDir "global.json") -PathType Leaf) "DANGOFBT_CONFIG_DIR default uninstall must not touch default config dir global.json"
                    Assert-Condition (Test-Path -LiteralPath (Join-Path $testConfigDir "session_handoff.json") -PathType Leaf) "DANGOFBT_CONFIG_DIR default uninstall must not clean default config dir Level 0 artifacts"
                    Assert-Condition (Test-Path -LiteralPath (Join-Path $testConfigDir "steamvr-app.vrmanifest") -PathType Leaf) "DANGOFBT_CONFIG_DIR default uninstall must not remove default config dir steamvr-app.vrmanifest"

                    # Overridden config dir must have Level 0 & matching SteamVR manifest cleaned while preserving user data.
                    Assert-Condition (Test-Path -LiteralPath (Join-Path $overrideConfigDir "global.json") -PathType Leaf) "DANGOFBT_CONFIG_DIR default uninstall must preserve overridden global.json"
                    Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $overrideConfigDir "session_handoff.json"))) "DANGOFBT_CONFIG_DIR default uninstall must clean overridden Level 0 session_handoff.json"
                    Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $overrideConfigDir "updates"))) "DANGOFBT_CONFIG_DIR default uninstall must clean overridden Level 0 updates dir"
                    Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $overrideConfigDir "steamvr-app.vrmanifest"))) "DANGOFBT_CONFIG_DIR default uninstall must remove overridden matching steamvr-app.vrmanifest"

                    # Reinstall without DANGOFBT_CONFIG_DIR, then purge with DANGOFBT_CONFIG_DIR set at uninstall time.
                    Remove-Item Env:DANGOFBT_CONFIG_DIR -ErrorAction SilentlyContinue
                    $reinstEnv2 = Start-Process -FilePath $setupA -ArgumentList @(
                        '/SP-', '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART',
                        "/DIR=`"$installDir`"", '/TASKS=steamvr_keep'
                    ) -Wait -PassThru
                    Assert-Condition ($reinstEnv2.ExitCode -eq 0) "Isolated reinstall for DANGOFBT_CONFIG_DIR purge test failed (exit $($reinstEnv2.ExitCode))"
                    $installedOnce = $true
                    Seed-SandboxedUserData -ConfigDir $overrideConfigDir -ManifestTargetExe $installedExePath

                    $env:DANGOFBT_CONFIG_DIR = $overrideConfigDir
                    $uninsEnvPurge = Start-Process -FilePath $unins -ArgumentList @('/PURGEDATA=1', '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART') -Wait -PassThru
                    Assert-Condition ($uninsEnvPurge.ExitCode -eq 0) "DANGOFBT_CONFIG_DIR /PURGEDATA=1 uninstall failed (exit $($uninsEnvPurge.ExitCode))"
                    $installedOnce = $false

                    Assert-Condition (Test-Path -LiteralPath (Join-Path $testConfigDir "global.json") -PathType Leaf) "DANGOFBT_CONFIG_DIR /PURGEDATA=1 must leave default config dir untouched"
                    Assert-Condition (Test-Path -LiteralPath (Join-Path $testConfigDir "session_handoff.json") -PathType Leaf) "DANGOFBT_CONFIG_DIR /PURGEDATA=1 must leave default config dir files untouched"
                    Assert-Condition (-not (Test-Path -LiteralPath $overrideConfigDir)) "DANGOFBT_CONFIG_DIR /PURGEDATA=1 must delete overridden config dir"
                    Assert-Condition (-not (Test-Path -LiteralPath $testAppDataDir)) "DANGOFBT_CONFIG_DIR /PURGEDATA=1 must delete sandboxed {userappdata}\@AppId@"
                    Assert-Condition (-not (Test-Path -LiteralPath $testLocalAppDataDir)) "DANGOFBT_CONFIG_DIR /PURGEDATA=1 must delete sandboxed {localappdata}\@AppId@"
                    Write-Host "Isolated live DANGOFBT_CONFIG_DIR env override (default uninstall & /PURGEDATA=1) passed." -ForegroundColor Green
                } finally {
                    Remove-Item Env:DANGOFBT_CONFIG_DIR -ErrorAction SilentlyContinue
                    Remove-Item Env:SLIMEVR_CONFIG_DIR -ErrorAction SilentlyContinue
                }

                # 4j. Locked-file resilience during /PURGEDATA=1 /VERYSILENT:
                #     uninstall exits 0, removes unlocked targets, logs incomplete purge, and leaves only locked path.
                $reinstLockProc = Start-Process -FilePath $setupA -ArgumentList @(
                    '/SP-', '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART',
                    "/DIR=`"$installDir`"", '/TASKS=steamvr_keep'
                ) -Wait -PassThru
                Assert-Condition ($reinstLockProc.ExitCode -eq 0) "Isolated reinstall for locked-file purge test failed (exit $($reinstLockProc.ExitCode))"
                $installedOnce = $true

                Seed-SandboxedUserData -ManifestTargetExe $installedExePath
                $lockedDataFile = Join-Path $testConfigDir "locked-test.dat"
                [IO.File]::WriteAllText($lockedDataFile, "locked-content", $utf8NoBomTest)
                $purgeLogPath = Join-Path $liveRoot "purge-locked.log"
                $lockedStream = [IO.File]::Open($lockedDataFile, [IO.FileMode]::Open, [IO.FileAccess]::ReadWrite, [IO.FileShare]::None)
                try {
                    $uninsLockedProc = Start-Process -FilePath $unins -ArgumentList @(
                        '/PURGEDATA=1', '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART',
                        "/LOG=`"$purgeLogPath`""
                    ) -Wait -PassThru
                    Assert-Condition ($uninsLockedProc.ExitCode -eq 0) "Locked-file /PURGEDATA=1 uninstall must complete cleanly with exit 0 (got $($uninsLockedProc.ExitCode))"
                    $installedOnce = $false

                    Assert-Condition (-not (Test-Path -LiteralPath $installDir)) "Locked-file /PURGEDATA=1 uninstall must still remove {app}"
                    Assert-Condition (-not (Test-Path -LiteralPath $testAppDataDir)) "Locked-file /PURGEDATA=1 uninstall must still delete unlocked {userappdata}\@AppId@"
                    Assert-Condition (-not (Test-Path -LiteralPath $testLocalAppDataDir)) "Locked-file /PURGEDATA=1 uninstall must still delete unlocked {localappdata}\@AppId@"
                    Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $testConfigDir "global.json"))) "Locked-file /PURGEDATA=1 uninstall must still delete unlocked sibling files"
                    Assert-Condition (Test-Path -LiteralPath $lockedDataFile -PathType Leaf) "Exclusively locked file must remain until handle is closed"
                    Assert-Condition (Test-Path -LiteralPath $purgeLogPath -PathType Leaf) "Uninstall log must be created for locked-file purge test"
                    $purgeLogText = [IO.File]::ReadAllText($purgeLogPath)
                    Assert-Condition ($purgeLogText.Contains("Failed to completely remove user data directory during purge: $testConfigDir")) "Uninstall log must record incomplete purge path"
                } finally {
                    $lockedStream.Dispose()
                }
                Remove-Item -LiteralPath $testConfigDir -Recurse -Force
                Write-Host "Isolated live locked-file /PURGEDATA=1 resilience passed." -ForegroundColor Green

                # 4k. Overlapping DANGOFBT_CONFIG_DIR == {userappdata}\@AppId@ on default uninstall:
                #     preserves extensions, extensions-disabled, trust, and config while cleaning
                #     packages, current.nshpkg, staging, last-update-error.log, and session_handoff.json.
                try {
                    $reinstOverlapProc = Start-Process -FilePath $setupA -ArgumentList @(
                        '/SP-', '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART',
                        "/DIR=`"$installDir`"", '/TASKS=steamvr_keep'
                    ) -Wait -PassThru
                    Assert-Condition ($reinstOverlapProc.ExitCode -eq 0) "Isolated reinstall for overlapping ConfigDir test failed (exit $($reinstOverlapProc.ExitCode))"
                    $installedOnce = $true

                    Seed-SandboxedAppDirs
                    New-Item -ItemType Directory -Path (Join-Path $testAppDataDir "settings") -Force | Out-Null
                    New-Item -ItemType Directory -Path (Join-Path $testAppDataDir "updates\staging") -Force | Out-Null
                    New-Item -ItemType Directory -Path (Join-Path $testAppDataDir "bindings-provider") -Force | Out-Null
                    [IO.File]::WriteAllText((Join-Path $testAppDataDir "global.json"), '{"overlap":true}', $utf8NoBomTest)
                    [IO.File]::WriteAllText((Join-Path $testAppDataDir "settings\profile.json"), '{"profile":"overlap"}', $utf8NoBomTest)
                    Write-VrManifestFile -Path (Join-Path $testAppDataDir "steamvr-app.vrmanifest") -AppKey "dev.dangovr.dangofbt.server" -BinaryPathWindows $installedExePath
                    [IO.File]::WriteAllText((Join-Path $testAppDataDir "updates\staging\staged-setup.exe"), "staged-installer", $utf8NoBomTest)
                    [IO.File]::WriteAllText((Join-Path $testAppDataDir "updates\last-update-error.log"), "err", $utf8NoBomTest)
                    [IO.File]::WriteAllText((Join-Path $testAppDataDir "bindings-provider\manifest.vrmanifest"), '{}', $utf8NoBomTest)
                    [IO.File]::WriteAllText((Join-Path $testAppDataDir "session_handoff.json"), '{"handoff":true}', $utf8NoBomTest)
                    [IO.File]::WriteAllText((Join-Path $testAppDataDir "announcements-cache.json"), '{"items":[]}', $utf8NoBomTest)

                    $env:DANGOFBT_CONFIG_DIR = $testAppDataDir
                    $uninsOverlapProc = Start-Process -FilePath $unins -ArgumentList @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART') -Wait -PassThru
                    Assert-Condition ($uninsOverlapProc.ExitCode -eq 0) "Overlapping ConfigDir default uninstall failed (exit $($uninsOverlapProc.ExitCode))"
                    $installedOnce = $false

                    # Strictly preserved NSH & config state.
                    Assert-Condition (Test-Path -LiteralPath (Join-Path $testAppDataDir "global.json") -PathType Leaf) "Overlapping ConfigDir uninstall must preserve global.json"
                    Assert-Condition (Test-Path -LiteralPath (Join-Path $testAppDataDir "settings\profile.json") -PathType Leaf) "Overlapping ConfigDir uninstall must preserve settings\profile.json"
                    Assert-Condition (Test-Path -LiteralPath (Join-Path $testAppDataDir "storage.json") -PathType Leaf) "Overlapping ConfigDir uninstall must preserve NSH storage.json"
                    Assert-Condition (Test-Path -LiteralPath (Join-Path $testAppDataDir "updates\extensions\ext1\current.nshpkg") -PathType Leaf) "Overlapping ConfigDir uninstall must preserve updates\extensions"
                    Assert-Condition (Test-Path -LiteralPath (Join-Path $testAppDataDir "updates\extensions-disabled\ext2\current.nshpkg") -PathType Leaf) "Overlapping ConfigDir uninstall must preserve updates\extensions-disabled"
                    Assert-Condition (Test-Path -LiteralPath (Join-Path $testAppDataDir "updates\trust\nsh-trust.json") -PathType Leaf) "Overlapping ConfigDir uninstall must preserve updates\trust"

                    # Selectively cleaned transient artifacts.
                    Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $testAppDataDir "updates\staging"))) "Overlapping ConfigDir uninstall must remove updates\staging"
                    Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $testAppDataDir "updates\last-update-error.log"))) "Overlapping ConfigDir uninstall must remove updates\last-update-error.log"
                    Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $testAppDataDir "updates\packages"))) "Overlapping ConfigDir uninstall must remove updates\packages"
                    Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $testAppDataDir "updates\current.nshpkg"))) "Overlapping ConfigDir uninstall must remove updates\current.nshpkg"
                    Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $testAppDataDir "updates\next.nshpkg"))) "Overlapping ConfigDir uninstall must remove updates\next.nshpkg"
                    Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $testAppDataDir "updates\trying.nshpkg"))) "Overlapping ConfigDir uninstall must remove updates\trying.nshpkg"
                    Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $testAppDataDir "updates\trying-42.nshpkg"))) "Overlapping ConfigDir uninstall must remove updates\trying-*.nshpkg"
                    Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $testAppDataDir "updates\lock"))) "Overlapping ConfigDir uninstall must remove updates\lock"
                    Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $testAppDataDir "bindings-provider"))) "Overlapping ConfigDir uninstall must remove bindings-provider"
                    Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $testAppDataDir "session_handoff.json"))) "Overlapping ConfigDir uninstall must remove session_handoff.json"
                    Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $testAppDataDir "announcements-cache.json"))) "Overlapping ConfigDir uninstall must remove announcements-cache.json"
                    Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $testAppDataDir "steamvr-app.vrmanifest"))) "Overlapping ConfigDir uninstall must remove matching steamvr-app.vrmanifest"
                    Write-Host "Isolated live overlapping DANGOFBT_CONFIG_DIR == {userappdata}\@AppId@ default uninstall passed." -ForegroundColor Green
                } finally {
                    Remove-Item Env:DANGOFBT_CONFIG_DIR -ErrorAction SilentlyContinue
                    Remove-Item Env:SLIMEVR_CONFIG_DIR -ErrorAction SilentlyContinue
                    foreach ($d in @($testAppDataDir, $testLocalAppDataDir)) {
                        if (Test-Path -LiteralPath $d) { Remove-Item -LiteralPath $d -Recurse -Force }
                    }
                }

                # 4l. Unsafe/relative DANGOFBT_CONFIG_DIR ('.' and custom dir without DangoFBT markers):
                #     refused cleanly during /PURGEDATA=1 without deleting unrelated files.
                $cwdGuardDir = Join-Path $liveRoot "cwd-guard"
                $unverifiedCustomDir = Join-Path $liveRoot "unverified-custom-folder"
                try {
                    # 4l-1: relative '.' override must never expand to cwd or delete default config dir.
                    $reinstRelProc = Start-Process -FilePath $setupA -ArgumentList @(
                        '/SP-', '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART',
                        "/DIR=`"$installDir`"", '/TASKS=steamvr_keep'
                    ) -Wait -PassThru
                    Assert-Condition ($reinstRelProc.ExitCode -eq 0) "Isolated reinstall for relative DANGOFBT_CONFIG_DIR test failed (exit $($reinstRelProc.ExitCode))"
                    $installedOnce = $true

                    New-Item -ItemType Directory -Path $cwdGuardDir -Force | Out-Null
                    [IO.File]::WriteAllText((Join-Path $cwdGuardDir "precious.txt"), "keep-cwd-file", $utf8NoBomTest)
                    [IO.File]::WriteAllText((Join-Path $cwdGuardDir "global.json"), '{"keep":"even-with-marker"}', $utf8NoBomTest)
                    Seed-SandboxedUserData -ManifestTargetExe $installedExePath

                    $relLogPath = Join-Path $liveRoot "purge-relative.log"
                    $env:DANGOFBT_CONFIG_DIR = "."
                    $uninsRelProc = Start-Process -FilePath $unins -WorkingDirectory $cwdGuardDir -ArgumentList @(
                        '/PURGEDATA=1', '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART',
                        "/LOG=`"$relLogPath`""
                    ) -Wait -PassThru
                    Assert-Condition ($uninsRelProc.ExitCode -eq 0) "Relative DANGOFBT_CONFIG_DIR /PURGEDATA=1 uninstall must exit 0 (got $($uninsRelProc.ExitCode))"
                    $installedOnce = $false

                    Assert-Condition (Test-Path -LiteralPath (Join-Path $cwdGuardDir "precious.txt") -PathType Leaf) "Relative DANGOFBT_CONFIG_DIR='.' must never delete cwd files"
                    Assert-Condition (Test-Path -LiteralPath (Join-Path $cwdGuardDir "global.json") -PathType Leaf) "Relative DANGOFBT_CONFIG_DIR='.' must never expand to cwd even when cwd has markers"
                    Assert-Condition (Test-Path -LiteralPath (Join-Path $testConfigDir "global.json") -PathType Leaf) "Relative DANGOFBT_CONFIG_DIR='.' must not silently purge default config dir"
                    Assert-Condition (-not (Test-Path -LiteralPath $testAppDataDir)) "Safe AppId roaming dir must still be purged when config override is refused"
                    Assert-Condition (-not (Test-Path -LiteralPath $testLocalAppDataDir)) "Safe AppId local dir must still be purged when config override is refused"
                    $relLogText = [IO.File]::ReadAllText($relLogPath)
                    Assert-Condition ($relLogText.Contains("Refused to purge unsafe or unverified directory: .")) "Uninstall log must record refusal for relative DANGOFBT_CONFIG_DIR"
                    Assert-Condition (-not $relLogText.Contains("Failed to completely remove user data directory during purge: .")) "Refused relative DANGOFBT_CONFIG_DIR must not be recorded as a failed deletion"

                    # 4l-2: rooted custom directory without DangoFBT markers must be refused cleanly.
                    Remove-Item Env:DANGOFBT_CONFIG_DIR -ErrorAction SilentlyContinue
                    $reinstUnvProc = Start-Process -FilePath $setupA -ArgumentList @(
                        '/SP-', '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART',
                        "/DIR=`"$installDir`"", '/TASKS=steamvr_keep'
                    ) -Wait -PassThru
                    Assert-Condition ($reinstUnvProc.ExitCode -eq 0) "Isolated reinstall for unverified custom dir test failed (exit $($reinstUnvProc.ExitCode))"
                    $installedOnce = $true

                    New-Item -ItemType Directory -Path $unverifiedCustomDir -Force | Out-Null
                    [IO.File]::WriteAllText((Join-Path $unverifiedCustomDir "unrelated-notes.txt"), "do-not-delete", $utf8NoBomTest)
                    Seed-SandboxedAppDirs

                    $unvLogPath = Join-Path $liveRoot "purge-unverified.log"
                    $env:DANGOFBT_CONFIG_DIR = $unverifiedCustomDir
                    $uninsUnvProc = Start-Process -FilePath $unins -ArgumentList @(
                        '/PURGEDATA=1', '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART',
                        "/LOG=`"$unvLogPath`""
                    ) -Wait -PassThru
                    Assert-Condition ($uninsUnvProc.ExitCode -eq 0) "Unverified custom dir /PURGEDATA=1 uninstall must exit 0 (got $($uninsUnvProc.ExitCode))"
                    $installedOnce = $false

                    Assert-Condition (Test-Path -LiteralPath (Join-Path $unverifiedCustomDir "unrelated-notes.txt") -PathType Leaf) "Custom override without DangoFBT markers must not be deleted during /PURGEDATA=1"
                    Assert-Condition (-not (Test-Path -LiteralPath $testAppDataDir)) "Safe AppId roaming dir must still be purged when unverified custom dir is refused"
                    Assert-Condition (-not (Test-Path -LiteralPath $testLocalAppDataDir)) "Safe AppId local dir must still be purged when unverified custom dir is refused"
                    $unvLogText = [IO.File]::ReadAllText($unvLogPath)
                    Assert-Condition ($unvLogText.Contains("Refused to purge unsafe or unverified directory: $unverifiedCustomDir")) "Uninstall log must record refusal for unverified custom dir"
                    Assert-Condition (-not $unvLogText.Contains("Failed to completely remove user data directory during purge: $unverifiedCustomDir")) "Refused unverified custom dir must not be recorded as a failed deletion"
                    Write-Host "Isolated live unsafe/relative DANGOFBT_CONFIG_DIR refusal during /PURGEDATA=1 passed." -ForegroundColor Green
                } finally {
                    Remove-Item Env:DANGOFBT_CONFIG_DIR -ErrorAction SilentlyContinue
                    Remove-Item Env:SLIMEVR_CONFIG_DIR -ErrorAction SilentlyContinue
                    if (Test-Path -LiteralPath $testConfigDir) { Remove-Item -LiteralPath $testConfigDir -Recurse -Force }
                }

                # 4m. NTFS junctions and unrecognized build folders under {app}\drivers:
                #     external junction targets and unrecognized folders must survive uninstall intact.
                $juncTargetManaged = Join-Path $liveRoot "junc-target-managed"
                $juncTargetBuild = Join-Path $liveRoot "junc-target-build"
                $juncTargetNested = Join-Path $liveRoot "junc-target-nested"
                $juncManagedPath = Join-Path $installDir "drivers\999\dangofbt"
                $juncBuildPath = Join-Path $installDir "drivers\777"
                $juncNestedPath = Join-Path $installDir "drivers\666\dangofbt\nested"
                $backupDriverFile = Join-Path $installDir "drivers\backup\dangofbt\victim-backup.txt"
                try {
                    $reinstJuncProc = Start-Process -FilePath $setupA -ArgumentList @(
                        '/SP-', '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART',
                        "/DIR=`"$installDir`"", '/TASKS=steamvr_keep'
                    ) -Wait -PassThru
                    Assert-Condition ($reinstJuncProc.ExitCode -eq 0) "Isolated reinstall for junction safety test failed (exit $($reinstJuncProc.ExitCode))"
                    $installedOnce = $true

                    New-Item -ItemType Directory -Path $juncTargetManaged -Force | Out-Null
                    New-Item -ItemType Directory -Path (Join-Path $juncTargetBuild "dangofbt") -Force | Out-Null
                    New-Item -ItemType Directory -Path $juncTargetNested -Force | Out-Null
                    [IO.File]::WriteAllText((Join-Path $juncTargetManaged "victim-managed.txt"), "keep-managed-target", $utf8NoBomTest)
                    [IO.File]::WriteAllText((Join-Path $juncTargetBuild "dangofbt\victim-build.txt"), "keep-build-target", $utf8NoBomTest)
                    [IO.File]::WriteAllText((Join-Path $juncTargetNested "victim-nested.txt"), "keep-nested-target", $utf8NoBomTest)

                    New-Item -ItemType Directory -Path (Join-Path $installDir "drivers\999") -Force | Out-Null
                    New-Item -ItemType Directory -Path (Join-Path $installDir "drivers\666\dangofbt") -Force | Out-Null
                    New-Item -ItemType Directory -Path (Split-Path -Parent $backupDriverFile) -Force | Out-Null
                    [IO.File]::WriteAllText($backupDriverFile, "keep-unrecognized-backup", $utf8NoBomTest)

                    $mk1 = & cmd.exe /c "mklink /J `"$juncManagedPath`" `"$juncTargetManaged`"" 2>&1
                    Assert-Condition ($LASTEXITCODE -eq 0) "Failed to create managed driver junction: $($mk1 -join ' ')"
                    $mk2 = & cmd.exe /c "mklink /J `"$juncBuildPath`" `"$juncTargetBuild`"" 2>&1
                    Assert-Condition ($LASTEXITCODE -eq 0) "Failed to create build-dir junction: $($mk2 -join ' ')"
                    $mk3 = & cmd.exe /c "mklink /J `"$juncNestedPath`" `"$juncTargetNested`"" 2>&1
                    Assert-Condition ($LASTEXITCODE -eq 0) "Failed to create nested driver junction: $($mk3 -join ' ')"

                    $juncLogPath = Join-Path $liveRoot "uninstall-junctions.log"
                    $uninsJuncProc = Start-Process -FilePath $unins -ArgumentList @(
                        '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART',
                        "/LOG=`"$juncLogPath`""
                    ) -Wait -PassThru
                    Assert-Condition ($uninsJuncProc.ExitCode -eq 0) "Junction safety uninstall must exit 0 (got $($uninsJuncProc.ExitCode))"
                    $installedOnce = $false

                    Assert-Condition (Test-Path -LiteralPath (Join-Path $juncTargetManaged "victim-managed.txt") -PathType Leaf) "Uninstall must not follow junction at {app}\drivers\999\dangofbt into external target"
                    Assert-Condition (Test-Path -LiteralPath (Join-Path $juncTargetBuild "dangofbt\victim-build.txt") -PathType Leaf) "Uninstall must not traverse junction at {app}\drivers\777 into external target"
                    Assert-Condition (Test-Path -LiteralPath (Join-Path $juncTargetNested "victim-nested.txt") -PathType Leaf) "Uninstall must not follow nested junction inside {app}\drivers\666\dangofbt"
                    Assert-Condition (Test-Path -LiteralPath $backupDriverFile -PathType Leaf) "Uninstall must preserve unrecognized {app}\drivers\backup\dangofbt folder"
                    Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $installDir "drivers\$buildA"))) "Uninstall must still remove legitimate managed {app}\drivers\$buildA"
                    $juncLogText = [IO.File]::ReadAllText($juncLogPath)
                    Assert-Condition ($juncLogText.Contains("Refusing to delete reparse point driver directory: $juncManagedPath")) "Uninstall log must record managed driver junction refusal"
                    Assert-Condition ($juncLogText.Contains("Refusing to traverse reparse point under drivers directory: $juncBuildPath")) "Uninstall log must record build-dir junction refusal"
                    Assert-Condition ($juncLogText.Contains("Refusing to delete driver directory containing a reparse point:")) "Uninstall log must record nested junction refusal"
                    Assert-Condition ($juncLogText.Contains("Preserving unrecognized directory under drivers:")) "Uninstall log must record unrecognized driver folder preservation"
                    Write-Host "Isolated live NTFS junction & unrecognized driver build-dir safety passed." -ForegroundColor Green
                } finally {
                    foreach ($jp in @($juncNestedPath, $juncManagedPath, $juncBuildPath)) {
                        if ([IO.Directory]::Exists($jp)) {
                            [IO.Directory]::Delete($jp, $false)
                        }
                    }
                    if (Test-Path -LiteralPath $installDir) {
                        Remove-Item -LiteralPath $installDir -Recurse -Force
                    }
                }

                # 4n. Legacy [UninstallRun] RunOnceId: "UnregisterDangoFbtDriver" supersession:
                #     compile a legacy installer with an old [UninstallRun] marker command sharing
                #     RunOnceId: "UnregisterDangoFbtDriver", upgrade to setupA, uninstall, and
                #     verify the old legacy command did NOT run while UnregisterSteamVrDriver DID run.
                $legacySubRoot = Join-Path $liveRoot "setup-legacy"
                $legacyStageApp = Join-Path $legacySubRoot $testAppName
                $legacyMarkerFile = Join-Path $liveRoot "legacy-uninst-ran.txt"
                New-Item -ItemType Directory -Path $legacyStageApp -Force | Out-Null
                [IO.File]::WriteAllText((Join-Path $legacyStageApp "$testAppName.exe"), "legacy-stub-exe", [Text.Encoding]::ASCII)
                $legacyIssContent = @(
                    '[Setup]',
                    "AppId=$testAppId",
                    "AppName=$testAppName",
                    'AppVersion=26.11.0',
                    "DefaultDirName={autopf}\$testAppName",
                    'DisableProgramGroupPage=yes',
                    'PrivilegesRequired=lowest',
                    'ArchitecturesAllowed=x64compatible',
                    'ArchitecturesInstallIn64BitMode=x64compatible',
                    'DisableFinishedPage=yes',
                    "OutputBaseFilename=$testAppName-legacy-setup",
                    '',
                    '[Files]',
                    "Source: `"$testAppName\*`"; DestDir: `"{app}`"; Flags: ignoreversion recursesubdirs createallsubdirs",
                    '',
                    '[UninstallRun]',
                    "Filename: `"{cmd}`"; Parameters: `"/c echo legacy-ran > `"`"$legacyMarkerFile`"`"`"; RunOnceId: `"UnregisterDangoFbtDriver`"; Flags: runhidden waituntilterminated"
                ) -join "`r`n"
                $legacyIssPath = Join-Path $legacySubRoot "legacy.iss"
                [IO.File]::WriteAllText($legacyIssPath, $legacyIssContent, [Text.UTF8Encoding]::new($true))
                $legacyIsccOut = & $iscc "/O$legacySubRoot" $legacyIssPath 2>&1
                if ($LASTEXITCODE -ne 0) {
                    throw "ISCC failed to compile legacy RunOnceId test installer:`n$($legacyIsccOut -join "`n")"
                }
                $setupLegacy = Join-Path $legacySubRoot "$testAppName-legacy-setup.exe"

                $legacyInstProc = Start-Process -FilePath $setupLegacy -ArgumentList @(
                    '/SP-', '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART',
                    "/DIR=`"$installDir`""
                ) -Wait -PassThru
                Assert-Condition ($legacyInstProc.ExitCode -eq 0) "Legacy installer setup failed (exit $($legacyInstProc.ExitCode))"
                $installedOnce = $true

                $upgradeFromLegacyProc = Start-Process -FilePath $setupA -ArgumentList @(
                    '/SP-', '/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART',
                    "/DIR=`"$installDir`"", '/TASKS=steamvr_keep'
                ) -Wait -PassThru
                Assert-Condition ($upgradeFromLegacyProc.ExitCode -eq 0) "Upgrade from legacy installer to current setupA failed (exit $($upgradeFromLegacyProc.ExitCode))"
                Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $installDir "unins001.exe"))) "Upgrade from legacy installer must append to unins000.dat rather than creating unins001.exe"

                Seed-SandboxedUserData -ManifestTargetExe $installedExePath
                [IO.File]::WriteAllText((Join-Path $liveOvrDir "appconfig.json"), (ConvertTo-Json -InputObject ([ordered]@{
                    jsonid         = "AppConfig"
                    manifest_paths = @((Join-Path $testConfigDir "steamvr-app.vrmanifest"))
                }) -Depth 10), $utf8NoBomTest)
                [IO.File]::WriteAllText((Join-Path $liveVrAppCfgDir "dev.dangovr.dangofbt.server.vrappconfig"), '{"autolaunch":true}', $utf8NoBomTest)
                if (Test-Path -LiteralPath $legacyMarkerFile) { Remove-Item -LiteralPath $legacyMarkerFile -Force }

                $uninsSupersedeProc = Start-Process -FilePath $unins -ArgumentList @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART') -Wait -PassThru
                Assert-Condition ($uninsSupersedeProc.ExitCode -eq 0) "Uninstall after legacy upgrade failed (exit $($uninsSupersedeProc.ExitCode))"
                $installedOnce = $false

                Assert-Condition (-not (Test-Path -LiteralPath $legacyMarkerFile)) "Legacy [UninstallRun] RunOnceId: UnregisterDangoFbtDriver command must be superseded and NOT execute"
                Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $testConfigDir "steamvr-app.vrmanifest"))) "New UnregisterSteamVrDriver must execute after legacy upgrade and remove steamvr-app.vrmanifest"
                Assert-Condition (-not (Test-Path -LiteralPath (Join-Path $liveVrAppCfgDir "dev.dangovr.dangofbt.server.vrappconfig"))) "New UnregisterSteamVrDriver must execute after legacy upgrade and remove server vrappconfig"
                $legacyAppCfgAfter = Get-Content -LiteralPath (Join-Path $liveOvrDir "appconfig.json") -Raw -Encoding UTF8 | ConvertFrom-Json
                Assert-Condition ($legacyAppCfgAfter.manifest_paths -is [array] -and $legacyAppCfgAfter.manifest_paths.Count -eq 0) "New UnregisterSteamVrDriver must remove manifest entry from appconfig.json after legacy upgrade"
                Write-Host "Isolated live legacy [UninstallRun] RunOnceId supersession passed." -ForegroundColor Green
            } finally {
                $unins = Join-Path $installDir "unins000.exe"
                try {
                    if ($installedOnce -and (Test-Path -LiteralPath $unins -PathType Leaf)) {
                        $uninsProc = Start-Process -FilePath $unins -ArgumentList @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART') -Wait -PassThru
                        if ($uninsProc.ExitCode -ne 0) {
                            throw "Isolated test uninstall failed with exit code $($uninsProc.ExitCode)"
                        }
                    }
                } finally {
                    foreach ($regKey in @(
                        "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\${testAppId}_is1",
                        "HKCU:\Software\Classes\AppUserModelId\$testAppId",
                        "HKCU:\Software\Classes\CLSID\$testClsid"
                    )) {
                        if (Test-Path -LiteralPath $regKey) {
                            Remove-Item -LiteralPath $regKey -Recurse -Force -ErrorAction SilentlyContinue
                        }
                    }
                    foreach ($sandboxUserDir in @($testConfigDir, $testAppDataDir, $testLocalAppDataDir)) {
                        if (Test-Path -LiteralPath $sandboxUserDir) {
                            Remove-Item -LiteralPath $sandboxUserDir -Recurse -Force -ErrorAction SilentlyContinue
                        }
                    }
                }
            }
        } finally {
            if ($hadPrevOvr) {
                $env:VR_PATHREG_OVERRIDE = $prevOvr
            } else {
                Remove-Item Env:VR_PATHREG_OVERRIDE -ErrorAction SilentlyContinue
            }
            $env:DANGOFBT_CONFIG_DIR = $prevLiveConfigEnv
        }
    }
} finally {
    foreach ($envName in $isolatedEnvNames) {
        $envPath = "Env:$envName"
        if ($savedEnvState[$envName].Present) {
            Set-Item -LiteralPath $envPath -Value $savedEnvState[$envName].Value
        } else {
            Remove-Item -LiteralPath $envPath -ErrorAction SilentlyContinue
        }
    }
    if (Test-Path -LiteralPath $sandbox) {
        Remove-Item -LiteralPath $sandbox -Recurse -Force -ErrorAction SilentlyContinue
    }
}

Write-Host "`nAll Windows installer verification checks passed." -ForegroundColor Green
