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

    Write-Host "SteamVR U2 driver/task matrix passed (5/5 scenarios)." -ForegroundColor Green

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
    if (Test-Path -LiteralPath $sandbox) {
        Remove-Item -LiteralPath $sandbox -Recurse -Force -ErrorAction SilentlyContinue
    }
}

Write-Host "`nAll Windows installer verification checks passed." -ForegroundColor Green
