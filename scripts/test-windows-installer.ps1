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
Assert-Condition ($issText.Contains('if (not IsAppUpdate) and (not HasNoCloseApplicationsSwitch) then') -and $issText.Contains('CloseInstalledAppProcesses;')) "installer.iss must gracefully close installed app and overlay helpers while respecting /APPUPDATE=1 and /NOCLOSEAPPLICATIONS"
Assert-Condition ($issText.Contains('@SignDirectives@')) "installer.iss must expose @SignDirectives@"
Assert-Condition ($issText.Contains('@UpdaterHelperFile@')) "installer.iss must expose @UpdaterHelperFile@"
Assert-Condition ($issText.Contains('Tasks: steamvr_install; Check: not IsAppUpdate; Flags: runhidden waituntilterminated')) "steamvr-driver.ps1 must be skipped during /APPUPDATE=1"
Assert-Condition ($issText.Contains('Tasks: firewall or esp; Check: not IsAppUpdate; Flags: shellexec waituntilterminated')) "elevated setup must be skipped during /APPUPDATE=1"
Assert-Condition ($issText.Contains('DestName: "install.pending"; Tasks: steamvr_install; Check: not IsAppUpdate')) "install.pending must be skipped during /APPUPDATE=1"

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
        $testClsid = [Guid]::NewGuid().ToString("B").ToUpperInvariant()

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
            Copy-Item -LiteralPath $DriverSrc -Destination (Join-Path $stageApp "drivers") -Recurse -Force
            Assert-Condition (Test-Path -LiteralPath (Join-Path $stageApp "drivers\dangofbt\driver.vrdrivermanifest") -PathType Leaf) "Staged driver must not be nested under drivers\dangofbt\dangofbt"
            Copy-Item -LiteralPath $driverScriptSrc -Destination (Join-Path $stageApp "steamvr-driver.ps1")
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
            $testIss = $testIss.Replace('-Action uninstall"', '-Action uninstall -NoHttpApi"')
            Assert-Condition ($testIss.Contains('-Action register -NoHttpApi ')) "Isolated test .iss [Run] must pass -NoHttpApi"
            Assert-Condition ($testIss.Contains('-Action uninstall -NoHttpApi"')) "Isolated test .iss [UninstallRun] must pass -NoHttpApi"
            $testIss = $testIss.Replace('{E89FED85-DF22-40E5-A51F-08040DD5DDC7}', $testClsid)
            $testIss = $testIss.Replace('@AppId@', $testAppId)
            $testIss = $testIss.Replace('@AppName@', $testAppName)
            $testIss = $testIss.Replace('@Version@', $Version)
            $testIss = $testIss.Replace('@FileVersion@', $fileVer)
            $testIss = $testIss.Replace('@Publisher@', 'DangoVR')
            $testIss = $testIss.Replace('@DriverBuild@', $DriverBuildId)
            $testIss = $testIss.Replace('@DriverId@', 'dangofbt')
            $testIss = $testIss.Replace('@Languages@', 'Name: "en"; MessagesFile: "compiler:Default.isl"')
            $testIss = $testIss.Replace('@CustomMessages@', @(
                'en.TaskGroupSteamVr=SteamVR',
                'en.TaskGroupSystem=System',
                'en.TaskSteamVrKeep=Keep',
                'en.TaskSteamVrInstall=Install',
                'en.TaskFirewall=Firewall',
                'en.TaskEsp=ESP'
            ) -join "`r`n")
            $testIss = $testIss.Replace('@SignDirectives@', '')
            $testIss = $testIss.Replace('@UpdaterHelperFile@', '')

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
        $installedOnce = $false
        try {
            $env:VR_PATHREG_OVERRIDE = $liveOvr.PathsFile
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
            } finally {
                $unins = Join-Path $installDir "unins000.exe"
                try {
                    if ($installedOnce) {
                        if (-not (Test-Path -LiteralPath $unins -PathType Leaf)) {
                            throw "Expected isolated uninstaller not found: $unins"
                        }
                        $uninsProc = Start-Process -FilePath $unins -ArgumentList @('/VERYSILENT', '/SUPPRESSMSGBOXES', '/NORESTART') -Wait -PassThru
                        if ($uninsProc.ExitCode -ne 0) {
                            throw "Isolated test uninstall failed with exit code $($uninsProc.ExitCode)"
                        }
                    }
                } finally {
                    $regKey = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\${testAppId}_is1"
                    if (Test-Path -LiteralPath $regKey) {
                        Remove-Item -LiteralPath $regKey -Recurse -Force -ErrorAction SilentlyContinue
                    }
                }
            }
        } finally {
            if ($hadPrevOvr) {
                $env:VR_PATHREG_OVERRIDE = $prevOvr
            } else {
                Remove-Item Env:VR_PATHREG_OVERRIDE -ErrorAction SilentlyContinue
            }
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
