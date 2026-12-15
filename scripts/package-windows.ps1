<#
.SYNOPSIS
Packages DangoFBT for Windows with the SteamVR input and Guided calibration helpers.

.DESCRIPTION
Runs `nsh package . --target windows`, builds both helpers and the OpenVR driver in release
mode, stages them (plus optional `openvr_api.dll` from
`$env:DANGOFBT_OPENVR_LIB` / `$env:SLIMEVR_OPENVR_LIB` or `third_party\openvr\win64\openvr_api.dll`)
into `.nsh\out\DangoFBT`, rebuilds `.nsh\out\DangoFBT.zip`, and compiles `.nsh\out\DangoFBT.iss`
if Inno Setup (`ISCC.exe`) is installed.
#>
[CmdletBinding()]
param(
    [string]$OutDir = ".nsh\out",
    [string]$CargoExe = "cargo.exe",
    [string]$NshExe = "nsh.exe"
)

$ErrorActionPreference = "Stop"
Set-Location (Resolve-Path (Join-Path $PSScriptRoot ".."))

if ([string]::IsNullOrWhiteSpace($env:DANGOFBT_BUILD_TIME_UTC)) {
    if (-not [string]::IsNullOrWhiteSpace($env:SLIMEVR_BUILD_TIME_UTC)) {
        $env:DANGOFBT_BUILD_TIME_UTC = $env:SLIMEVR_BUILD_TIME_UTC
    } else {
        $env:DANGOFBT_BUILD_TIME_UTC = [DateTime]::UtcNow.ToString("yyyy-MM-ddTHH:mm:ssZ")
    }
}
if ([string]::IsNullOrWhiteSpace($env:SLIMEVR_BUILD_TIME_UTC)) {
    $env:SLIMEVR_BUILD_TIME_UTC = $env:DANGOFBT_BUILD_TIME_UTC
}
if ([string]::IsNullOrWhiteSpace($env:DANGOFBT_BUILD_GIT_SHA)) {
    $resolvedSha = $null
    if (-not [string]::IsNullOrWhiteSpace($env:SLIMEVR_BUILD_GIT_SHA)) {
        $resolvedSha = $env:SLIMEVR_BUILD_GIT_SHA.Trim()
    } elseif ((Test-Path -LiteralPath ".git") -and (Get-Command git -ErrorAction SilentlyContinue)) {
        $gitOut = (& git rev-parse --short HEAD 2>$null)
        if ($LASTEXITCODE -eq 0 -and -not [string]::IsNullOrWhiteSpace($gitOut)) {
            $resolvedSha = $gitOut.Trim()
        }
    } elseif (Test-Path -LiteralPath ".slimevr-git-sha" -PathType Leaf) {
        $fileSha = Get-Content -LiteralPath ".slimevr-git-sha" -Raw
        if (-not [string]::IsNullOrWhiteSpace($fileSha)) {
            $resolvedSha = $fileSha.Trim()
        }
    }
    if (-not [string]::IsNullOrWhiteSpace($resolvedSha)) {
        $env:DANGOFBT_BUILD_GIT_SHA = $resolvedSha
        $env:SLIMEVR_BUILD_GIT_SHA = $resolvedSha
    }
}
$displaySha = if ([string]::IsNullOrWhiteSpace($env:DANGOFBT_BUILD_GIT_SHA)) { "unknown" } else { $env:DANGOFBT_BUILD_GIT_SHA }
Write-Host "build metadata: gitSha=$displaySha buildTime=$($env:DANGOFBT_BUILD_TIME_UTC)" -ForegroundColor DarkGray

& "$PSScriptRoot\prepare-nsh-gpu.ps1" -CargoExe $CargoExe
Write-Host "`n== $NshExe package . --target windows --out $OutDir" -ForegroundColor Cyan
try {
    & $NshExe package . --target windows --out $OutDir
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
} finally {
    if (Test-Path -LiteralPath "target\nsh-gpu.toml") {
        Remove-Item -LiteralPath "target\nsh-gpu.toml" -Force
    }
}

Write-Host "`n== build SteamVR helpers and driver" -ForegroundColor Cyan
& $CargoExe build --release -p slimevr-bindings-provider -p slimevr-overlay -p slimevr-openvr-driver
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$metadata = (& $CargoExe metadata --format-version 1 --no-deps) | ConvertFrom-Json
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
$helperBin = Join-Path $metadata.target_directory "release\dangofbt-bindings-provider.exe"
$overlayBin = Join-Path $metadata.target_directory "release\dangofbt-overlay.exe"
$driverDll = Join-Path $metadata.target_directory "release\slimevr_openvr_driver.dll"
if (-not (Test-Path -LiteralPath $helperBin -PathType Leaf)) {
    throw "Missing built binary: $helperBin"
}
if (-not (Test-Path -LiteralPath $driverDll -PathType Leaf)) {
    throw "Missing built OpenVR driver: $driverDll"
}

$manifest = Get-Content -LiteralPath "nsh.json" -Raw | ConvertFrom-Json
$appName = $manifest.name
if ([string]::IsNullOrWhiteSpace($appName)) {
    throw "Missing 'name' in nsh.json"
}

$repoRoot = (Get-Location).Path
$bundledDriverId = "dangofbt"
$steamvrStatusRs = Join-Path $repoRoot "crates\slimevr-host\src\steamvr_status.rs"
if (Test-Path -LiteralPath $steamvrStatusRs -PathType Leaf) {
    $statusText = Get-Content -LiteralPath $steamvrStatusRs -Raw
    if ($statusText -match 'pub const BUNDLED_DRIVER_ID:\s*&str\s*=\s*"([^"]+)"') {
        $bundledDriverId = $Matches[1]
    }
}
$bindingsProviderName = "dangofbt-bindings-provider"
$brandRs = Join-Path $repoRoot "crates\slimevr-host\src\brand.rs"
if (Test-Path -LiteralPath $brandRs -PathType Leaf) {
    $brandText = Get-Content -LiteralPath $brandRs -Raw
    if ($brandText -match 'pub const BINDINGS_PROVIDER_NAME:\s*&str\s*=\s*"([^"]+)"') {
        $bindingsProviderName = $Matches[1]
    }
}

$appDir = Join-Path $OutDir $appName
if (-not (Test-Path -LiteralPath $appDir -PathType Container)) {
    throw "Missing staged Windows app directory: $appDir"
}

Write-Host "`n== stage SteamVR helpers, tools, and $bundledDriverId OpenVR driver into $appDir" -ForegroundColor Cyan
Copy-Item -LiteralPath $helperBin -Destination (Join-Path $appDir "$bindingsProviderName.exe") -Force
Copy-Item -LiteralPath $overlayBin -Destination $appDir -Force
$inputDir = Join-Path $appDir "input"
New-Item -ItemType Directory -Path $inputDir -Force | Out-Null
Copy-Item -Path "crates\slimevr-overlay\resources\input\*.json" -Destination $inputDir -Force
Copy-Item -LiteralPath "scripts\steamvr-driver.ps1" -Destination (Join-Path $appDir "steamvr-driver.ps1") -Force
Copy-Item -LiteralPath "scripts\DangoFBT-Tools.cmd" -Destination (Join-Path $appDir "$appName-Tools.cmd") -Force

$toolsStage = Join-Path $appDir "tools"
New-Item -ItemType Directory -Path $toolsStage -Force | Out-Null
foreach ($toolScript in @("windows-tools-menu.ps1", "windows-firewall.ps1", "esp-drivers.ps1", "windows-elevated-setup.ps1")) {
    Copy-Item -LiteralPath (Join-Path "scripts" $toolScript) -Destination (Join-Path $toolsStage $toolScript) -Force
}

$espSrc = if (-not [string]::IsNullOrWhiteSpace($env:DANGOFBT_ESP_DRIVERS_DIR)) { $env:DANGOFBT_ESP_DRIVERS_DIR } else { $env:SLIMEVR_ESP_DRIVERS_DIR }
if ([string]::IsNullOrWhiteSpace($espSrc) -and (Test-Path -LiteralPath "third_party\esp-drivers" -PathType Container)) {
    $espSrc = "third_party\esp-drivers"
}
if (-not [string]::IsNullOrWhiteSpace($espSrc) -and (Test-Path -LiteralPath $espSrc -PathType Container)) {
    $espStage = Join-Path $appDir "drivers\esp"
    if (Test-Path -LiteralPath $espStage) { Remove-Item -LiteralPath $espStage -Recurse -Force }
    Copy-Item -LiteralPath $espSrc -Destination $espStage -Recurse -Force
    Write-Host "staged offline ESP drivers: $espStage"
}

$driverStage = Join-Path $appDir "drivers\$bundledDriverId"
if (Test-Path -LiteralPath $driverStage) {
    Remove-Item -LiteralPath $driverStage -Recurse -Force
}
New-Item -ItemType Directory -Path (Join-Path $driverStage "bin\win64") -Force | Out-Null
Copy-Item -LiteralPath "crates\slimevr-openvr-driver\resources\driver.vrdrivermanifest" -Destination (Join-Path $driverStage "driver.vrdrivermanifest") -Force
Copy-Item -LiteralPath "crates\slimevr-openvr-driver\resources\resources" -Destination (Join-Path $driverStage "resources") -Recurse -Force
foreach ($model in "virtual_tracker", "wifi_tracker", "hid_tracker") {
    foreach ($ext in "obj", "mtl", "png") {
        $resource = Join-Path $driverStage "resources\rendermodels\$model\$model.$ext"
        if (!(Test-Path -LiteralPath $resource -PathType Leaf) -or !(Get-Item -LiteralPath $resource).Length) {
            throw "Missing OpenVR render model resource: $resource"
        }
    }
}
Copy-Item -LiteralPath $driverDll -Destination (Join-Path $driverStage "bin\win64\driver_$bundledDriverId.dll") -Force

if (Test-Path -LiteralPath "third_party\openvr\LICENSE" -PathType Leaf) {
    Copy-Item -LiteralPath "third_party\openvr\LICENSE" -Destination (Join-Path $appDir "LICENSE-OPENVR.txt") -Force
}

$openvrSrc = if (-not [string]::IsNullOrWhiteSpace($env:DANGOFBT_OPENVR_LIB)) { $env:DANGOFBT_OPENVR_LIB } else { $env:SLIMEVR_OPENVR_LIB }
if ([string]::IsNullOrWhiteSpace($openvrSrc) -and (Test-Path -LiteralPath "third_party\openvr\win64\openvr_api.dll" -PathType Leaf)) {
    $openvrSrc = "third_party\openvr\win64\openvr_api.dll"
}
if (-not [string]::IsNullOrWhiteSpace($openvrSrc)) {
    if (-not (Test-Path -LiteralPath $openvrSrc -PathType Leaf)) {
        throw "OpenVR runtime not found: $openvrSrc"
    }
    Copy-Item -LiteralPath $openvrSrc -Destination (Join-Path $appDir "openvr_api.dll") -Force
    Write-Host "staged OpenVR runtime: $(Join-Path $appDir 'openvr_api.dll')"
} else {
    Write-Host "note: openvr_api.dll not staged (set DANGOFBT_OPENVR_LIB to bundle it alongside $bindingsProviderName.exe)"
}

# GpuView uses Windows' FXC. NSH stages DXC for any app with the shader feature.
$dxcFiles = @('dxcompiler.dll', 'dxcompiler.LICENSE-LLVM.txt', 'dxcompiler.LICENSE-MIT.txt', 'dxcompiler.LICENSE-MS.txt')
foreach ($file in $dxcFiles) {
    $path = Join-Path $appDir $file
    if (Test-Path -LiteralPath $path) { Remove-Item -LiteralPath $path }
}

$zipPath = Join-Path $OutDir "$appName.zip"
Write-Host "`n== rebuild $zipPath with bundled SteamVR helpers" -ForegroundColor Cyan
if (Test-Path -LiteralPath $zipPath) {
    Remove-Item -LiteralPath $zipPath -Force
}
Compress-Archive -Path $appDir -DestinationPath $zipPath -Force

function Read-InstallerFtlMessages {
    param(
        [Parameter(Mandatory = $true)][string]$Locale,
        [Parameter(Mandatory = $true)][string]$RepoRoot,
        [Parameter(Mandatory = $true)][string]$AppName,
        [Parameter(Mandatory = $true)][string]$BundledDriverId,
        [Parameter(Mandatory = $true)][string]$BindingsProviderName
    )
    $ftlPath = Join-Path $RepoRoot "assets\i18n\$Locale\translation.ftl"
    $values = @{}
    if (-not (Test-Path -LiteralPath $ftlPath -PathType Leaf)) {
        return $values
    }
    $currentKey = $null
    $currentParts = [System.Collections.Generic.List[string]]::new()
    foreach ($rawLine in [System.IO.File]::ReadAllLines($ftlPath, [System.Text.UTF8Encoding]::new($false))) {
        $line = $rawLine.TrimStart([char]0xFEFF)
        $trimmed = $line.Trim()
        if ([string]::IsNullOrEmpty($trimmed)) { continue }
        $indented = $line.StartsWith(" ") -or $line.StartsWith("`t")
        if ($trimmed.StartsWith("#")) {
            if ($currentKey -and $currentParts.Count -gt 0) {
                $values[$currentKey] = ($currentParts -join " ").Trim()
            }
            $currentKey = $null
            $currentParts.Clear()
        } elseif ($indented -and $currentKey) {
            $currentParts.Add($trimmed)
        } else {
            if ($currentKey -and $currentParts.Count -gt 0) {
                $values[$currentKey] = ($currentParts -join " ").Trim()
            }
            $currentKey = $null
            $currentParts.Clear()
            if ($line -match '^([A-Za-z][A-Za-z0-9_-]*)\s*=\s*(.*)$') {
                $k = $Matches[1]
                if ($k.StartsWith("installer-")) {
                    $currentKey = $k
                    $v = $Matches[2].Trim()
                    if ($v) { $currentParts.Add($v) }
                }
            }
        }
    }
    if ($currentKey -and $currentParts.Count -gt 0) {
        $values[$currentKey] = ($currentParts -join " ").Trim()
    }
    $resolved = @{}
    foreach ($entry in $values.GetEnumerator()) {
        $text = $entry.Value
        $text = $text.Replace("{ -app-name }", $AppName)
        $text = $text.Replace("{ -bundled-driver-name }", $BundledDriverId)
        $text = $text.Replace("{ -bindings-provider-name }", $BindingsProviderName)
        $text = $text.Replace("%", "%%")
        $resolved[$entry.Key] = $text
    }
    return $resolved
}

$isccExe = $null
$isccCmd = Get-Command ISCC.exe -ErrorAction SilentlyContinue
if ($isccCmd) {
    $isccExe = $isccCmd.Source
} else {
    foreach ($candidate in @(
        (Join-Path $env:LOCALAPPDATA "Programs\Inno Setup 6\ISCC.exe"),
        (Join-Path $env:USERPROFILE "AppData\Local\Programs\Inno Setup 6\ISCC.exe"),
        (Join-Path ${env:ProgramFiles(x86)} "Inno Setup 6\ISCC.exe"),
        (Join-Path $env:ProgramFiles "Inno Setup 6\ISCC.exe")
    )) {
        if ($candidate -and (Test-Path -LiteralPath $candidate -PathType Leaf)) {
            $isccExe = $candidate
            break
        }
    }
}
$innoRoot = if ($isccExe) { Split-Path -Parent $isccExe } else { $null }

$issPath = Join-Path $OutDir "$appName.iss"
if (Test-Path -LiteralPath $issPath -PathType Leaf) {
    $issContent = Get-Content -LiteralPath $issPath -Raw

    # Keep PrivilegesRequired=lowest; avoid re-running optional tasks on upgrade; never force-close SteamVR
    if ($issContent -notmatch '(?m)^UsePreviousTasks=') {
        $issContent = $issContent -replace '(?m)^(PrivilegesRequired=lowest\r?\n)', "`$1UsePreviousTasks=no`r`n"
    }
    if ($issContent -notmatch '(?m)^ShowLanguageDialog=') {
        $issContent = $issContent -replace '(?m)^(WizardStyle=.*\r?\n)', "`$1ShowLanguageDialog=yes`r`nLanguageDetectionMethod=uilanguage`r`n"
    }
    if ($issContent -notmatch '(?m)^CloseApplicationsFilter=') {
        $issContent = $issContent -replace '(?m)^(CloseApplications=.*\r?\n)', "`$1CloseApplicationsFilter=$appName.exe,$bindingsProviderName.exe,dangofbt-overlay.exe`r`n"
    }

    # Split [Files] so drivers\$bundledDriverId\* is ONLY touched when steamvr_install is selected
    $escapedApp = [regex]::Escape($appName)
    $escapedDriverId = [regex]::Escape($bundledDriverId)
    if ($issContent -notmatch "Excludes:\s*`"drivers\\$escapedDriverId\\\*`"") {
        $issContent = $issContent -replace "(?m)^Source:\s*`"$escapedApp\\\*`";\s*DestDir:\s*`"\{app\}`";\s*Flags:\s*ignoreversion recursesubdirs createallsubdirs\r?$", (
            "Source: `"$appName\*`"; Excludes: `"drivers\$bundledDriverId\*`"; DestDir: `"{app}`"; Flags: ignoreversion recursesubdirs createallsubdirs`r`n" +
            "Source: `"$appName\drivers\$bundledDriverId\*`"; DestDir: `"{app}\drivers\$bundledDriverId`"; Tasks: steamvr_install; Flags: ignoreversion recursesubdirs createallsubdirs"
        )
    }

    # Inject multilingual [Languages] and [CustomMessages] backed by .isl + assets/i18n/*/translation.ftl
    if ($issContent -notmatch '(?m)^\[Languages\]') {
        $installerLanguages = @(
            @{ Inno = "en";    Ftl = "en";      CompilerIsl = "Default.isl";                 RepoIsl = $null },
            @{ Inno = "zh_CN"; Ftl = "zh-Hans"; CompilerIsl = $null;                         RepoIsl = "packaging\windows\languages\ChineseSimplified.isl" },
            @{ Inno = "zh_TW"; Ftl = "zh-Hant"; CompilerIsl = $null;                         RepoIsl = "packaging\windows\languages\ChineseTraditional.isl" },
            @{ Inno = "ja";    Ftl = "ja";      CompilerIsl = "Languages\Japanese.isl";      RepoIsl = $null },
            @{ Inno = "ko";    Ftl = "ko";      CompilerIsl = "Languages\Korean.isl";        RepoIsl = $null },
            @{ Inno = "de";    Ftl = "de";      CompilerIsl = "Languages\German.isl";        RepoIsl = $null },
            @{ Inno = "fr";    Ftl = "fr";      CompilerIsl = "Languages\French.isl";        RepoIsl = $null },
            @{ Inno = "es";    Ftl = "es-ES";   CompilerIsl = "Languages\Spanish.isl";       RepoIsl = $null },
            @{ Inno = "pt_BR"; Ftl = "pt-BR";   CompilerIsl = "Languages\BrazilianPortuguese.isl"; RepoIsl = $null },
            @{ Inno = "ru";    Ftl = "ru";      CompilerIsl = "Languages\Russian.isl";       RepoIsl = $null },
            @{ Inno = "it";    Ftl = "it";      CompilerIsl = "Languages\Italian.isl";       RepoIsl = $null },
            @{ Inno = "nl";    Ftl = "nl";      CompilerIsl = "Languages\Dutch.isl";         RepoIsl = $null },
            @{ Inno = "pl";    Ftl = "pl";      CompilerIsl = "Languages\Polish.isl";        RepoIsl = $null },
            @{ Inno = "cs";    Ftl = "cs";      CompilerIsl = "Languages\Czech.isl";         RepoIsl = $null },
            @{ Inno = "uk";    Ftl = "uk";      CompilerIsl = "Languages\Ukrainian.isl";     RepoIsl = $null },
            @{ Inno = "tr";    Ftl = "tr";      CompilerIsl = "Languages\Turkish.isl";       RepoIsl = $null },
            @{ Inno = "vi";    Ftl = "vi";      CompilerIsl = $null;                         RepoIsl = "packaging\windows\languages\Vietnamese.isl" },
            @{ Inno = "th";    Ftl = "th";      CompilerIsl = "Languages\Thai.isl";          RepoIsl = $null },
            @{ Inno = "ar";    Ftl = "ar";      CompilerIsl = "Languages\Arabic.isl";        RepoIsl = $null },
            @{ Inno = "he";    Ftl = "he";      CompilerIsl = "Languages\Hebrew.isl";        RepoIsl = $null },
            @{ Inno = "sv";    Ftl = "sv-SE";   CompilerIsl = "Languages\Swedish.isl";       RepoIsl = $null },
            @{ Inno = "nb";    Ftl = "nb-NO";   CompilerIsl = "Languages\Norwegian.isl";     RepoIsl = $null },
            @{ Inno = "da";    Ftl = "da";      CompilerIsl = "Languages\Danish.isl";        RepoIsl = $null },
            @{ Inno = "fi";    Ftl = "fi";      CompilerIsl = "Languages\Finnish.isl";       RepoIsl = $null },
            @{ Inno = "et";    Ftl = "et";      CompilerIsl = $null;                         RepoIsl = "packaging\windows\languages\Estonian.isl" },
            @{ Inno = "lt";    Ftl = "lt";      CompilerIsl = $null;                         RepoIsl = "packaging\windows\languages\Lithuanian.isl" },
            @{ Inno = "el";    Ftl = "el";      CompilerIsl = $null;                         RepoIsl = "packaging\windows\languages\Greek.isl" },
            @{ Inno = "hr";    Ftl = "hr-HR";   CompilerIsl = $null;                         RepoIsl = "packaging\windows\languages\Croatian.isl" }
        )
        $taskMessageMap = @(
            @{ Cm = "TaskGroupSteamVr";      Ftl = "installer-group-steamvr" },
            @{ Cm = "TaskGroupSystem";       Ftl = "installer-group-system" },
            @{ Cm = "TaskSteamVrKeep";       Ftl = "installer-task-steamvr_keep" },
            @{ Cm = "TaskSteamVrInstall";    Ftl = "installer-task-steamvr_install" },
            @{ Cm = "TaskSteamVrRemove";     Ftl = "installer-task-steamvr_remove" },
            @{ Cm = "TaskSteamVrOfficial";   Ftl = "installer-task-steamvr_official" },
            @{ Cm = "TaskFirewall";          Ftl = "installer-task-firewall" },
            @{ Cm = "TaskEspCh340";          Ftl = "installer-task-esp_ch340" },
            @{ Cm = "TaskEspCp210x";         Ftl = "installer-task-esp_cp210x" },
            @{ Cm = "TaskEspCh343";          Ftl = "installer-task-esp_ch343" }
        )

        $enMessages = Read-InstallerFtlMessages -Locale "en" -RepoRoot $repoRoot -AppName $appName -BundledDriverId $bundledDriverId -BindingsProviderName $bindingsProviderName
        $langLines = [System.Collections.Generic.List[string]]::new()
        $cmLines = [System.Collections.Generic.List[string]]::new()

        foreach ($entry in $installerLanguages) {
            $msgFile = $null
            if ($entry.RepoIsl) {
                $fullRepoIsl = Join-Path $repoRoot $entry.RepoIsl
                if (-not (Test-Path -LiteralPath $fullRepoIsl -PathType Leaf)) {
                    throw "Missing bundled Inno Setup language file: $fullRepoIsl"
                }
                $msgFile = (Resolve-Path -LiteralPath $fullRepoIsl).Path
            } elseif ($entry.CompilerIsl) {
                if ($innoRoot -and -not (Test-Path -LiteralPath (Join-Path $innoRoot $entry.CompilerIsl) -PathType Leaf)) {
                    if ($entry.Inno -eq "en") {
                        throw "Missing Inno Setup Default.isl under $innoRoot"
                    }
                    Write-Warning "Skipping optional Inno Setup language $($entry.Inno): missing $($entry.CompilerIsl)"
                    continue
                }
                $msgFile = "compiler:$($entry.CompilerIsl)"
            }

            $langLines.Add("Name: `"$($entry.Inno)`"; MessagesFile: `"$msgFile`"")
            $locMessages = if ($entry.Ftl -eq "en") {
                $enMessages
            } else {
                Read-InstallerFtlMessages -Locale $entry.Ftl -RepoRoot $repoRoot -AppName $appName -BundledDriverId $bundledDriverId -BindingsProviderName $bindingsProviderName
            }
            foreach ($mapEntry in $taskMessageMap) {
                $text = if ($locMessages.ContainsKey($mapEntry.Ftl)) { $locMessages[$mapEntry.Ftl] } else { $enMessages[$mapEntry.Ftl] }
                if ([string]::IsNullOrWhiteSpace($text)) {
                    throw "Missing installer translation key '$($mapEntry.Ftl)' for locale '$($entry.Ftl)'"
                }
                $cmLines.Add("$($entry.Inno).$($mapEntry.Cm)=$text")
            }
        }

        $i18nSections = "[Languages]`r`n" + ($langLines -join "`r`n") + "`r`n`r`n[CustomMessages]`r`n" + ($cmLines -join "`r`n") + "`r`n`r`n"
        $issContent = $issContent -replace '(\[Tasks\]\r?\n)', "$i18nSections`$1"
    }

    # Inject SteamVR driver radio options + optional on-demand admin tasks
    if ($issContent -notmatch 'Name:\s*"steamvr_keep"') {
        $tasksBlock = @(
            'Name: "steamvr_keep"; Description: "{cm:TaskSteamVrKeep}"; GroupDescription: "{cm:TaskGroupSteamVr}"; Flags: exclusive',
            'Name: "steamvr_install"; Description: "{cm:TaskSteamVrInstall}"; GroupDescription: "{cm:TaskGroupSteamVr}"; Flags: exclusive unchecked',
            'Name: "steamvr_remove"; Description: "{cm:TaskSteamVrRemove}"; GroupDescription: "{cm:TaskGroupSteamVr}"; Flags: exclusive unchecked',
            'Name: "steamvr_official"; Description: "{cm:TaskSteamVrOfficial}"; GroupDescription: "{cm:TaskGroupSteamVr}"; Flags: exclusive unchecked',
            'Name: "firewall"; Description: "{cm:TaskFirewall}"; GroupDescription: "{cm:TaskGroupSystem}"; Flags: unchecked',
            'Name: "esp_ch340"; Description: "{cm:TaskEspCh340}"; GroupDescription: "{cm:TaskGroupSystem}"; Flags: unchecked',
            'Name: "esp_cp210x"; Description: "{cm:TaskEspCp210x}"; GroupDescription: "{cm:TaskGroupSystem}"; Flags: unchecked',
            'Name: "esp_ch343"; Description: "{cm:TaskEspCh343}"; GroupDescription: "{cm:TaskGroupSystem}"; Flags: unchecked'
        ) -join "`r`n"
        $issContent = $issContent -replace '(\[Tasks\]\r?\n)', "`$1$tasksBlock`r`n"
    }

    # Inject [Run] entries (non-admin driver actions + single on-demand elevated runner)
    if ($issContent -notmatch 'steamvr-driver\.ps1.*-Action register') {
        $runBlock = @(
            "Filename: `"powershell.exe`"; Parameters: `"-NoProfile -ExecutionPolicy Bypass -File `"`"{app}\steamvr-driver.ps1`"`" -Action register -DriverDir `"`"{app}\drivers\$bundledDriverId`"`"`"; Tasks: steamvr_install; Flags: runhidden waituntilterminated",
            "Filename: `"powershell.exe`"; Parameters: `"-NoProfile -ExecutionPolicy Bypass -File `"`"{app}\steamvr-driver.ps1`"`" -Action unregister -DriverDir `"`"{app}\drivers\$bundledDriverId`"`"`"; Tasks: steamvr_remove; Flags: runhidden waituntilterminated",
            "Filename: `"powershell.exe`"; Parameters: `"-NoProfile -ExecutionPolicy Bypass -File `"`"{app}\steamvr-driver.ps1`"`" -Action switch-official -DriverDir `"`"{app}\drivers\$bundledDriverId`"`"`"; Tasks: steamvr_official; Flags: runhidden waituntilterminated",
            'Filename: "powershell.exe"; Parameters: "{code:GetAdminSetupParams}"; Verb: "runas"; Check: NeedsAdminSetup; Flags: shellexec waituntilterminated'
        ) -join "`r`n"
        $issContent = $issContent -replace '(\[Run\]\r?\n)', "`$1$runBlock`r`n"
    }

    $installDeleteEntries = @(
        "Type: files; Name: `"{app}\drivers\$bundledDriverId\resources\icons\*.png`"",
        "Type: filesandordirs; Name: `"{app}\drivers\slimevr_rust`"; Tasks: steamvr_install or steamvr_remove",
        "Type: files; Name: `"{app}\slimevr-bindings-provider.exe`"",
        "Type: files; Name: `"{app}\SlimeVR-Rust-Tools.cmd`""
    )
    $deleteDxc = $dxcFiles | ForEach-Object { "Type: files; Name: `"{app}\$_`"" }
    if ($issContent -notmatch '\[InstallDelete\]') {
        $issContent = $issContent -replace '(\[Code\]\r?\n)', "[InstallDelete]`r`n`r`n`$1"
    }
    if ($issContent -notmatch 'drivers\\slimevr_rust') {
        $allDeletes = ($installDeleteEntries + $deleteDxc) -join "`r`n"
        $issContent = $issContent -replace '\[InstallDelete\]', "[InstallDelete]`r`n$allDeletes"
    }

    if ($issContent -notmatch '\[UninstallRun\]') {
        $issContent = $issContent -replace '(\[Code\]\r?\n)', "[UninstallRun]`r`nFilename: `"powershell.exe`"; Parameters: `"-NoProfile -ExecutionPolicy Bypass -File `"`"`{app}\steamvr-driver.ps1`"`" -Action unregister -RestoreOfficial -DriverDir `"`"`{app}\drivers\$bundledDriverId`"`"`"; RunOnceId: `"UnregisterDangoFbtDriver`"; Check: ShouldUnregisterDriver; Flags: runhidden waituntilterminated`r`n`r`n`$1"
    }

    if ($issContent -notmatch 'function NeedsAdminSetup') {
        $pascalHelpers = @"
var
  DefaultDriverTaskApplied: Boolean;

function ShouldUnregisterDriver: Boolean;
begin
  Result := DirExists(ExpandConstant('{app}\drivers\$bundledDriverId'))
    or DirExists(ExpandConstant('{app}\drivers\slimevr_rust'));
end;

function NeedsAdminSetup: Boolean;
begin
  Result := WizardIsTaskSelected('firewall')
    or WizardIsTaskSelected('esp_ch340')
    or WizardIsTaskSelected('esp_cp210x')
    or WizardIsTaskSelected('esp_ch343');
end;

function GetAdminSetupParams(Param: String): String;
var
  EspList: String;
begin
  Result := '-NoLogo -NoProfile -ExecutionPolicy Bypass -File "' + ExpandConstant('{app}\tools\windows-elevated-setup.ps1') + '"';
  Result := Result + ' -AppDir "' + ExpandConstant('{app}') + '"';
  Result := Result + ' -AppExe "' + ExpandConstant('{app}\$appName.exe') + '"';
  if WizardIsTaskSelected('firewall') then
    Result := Result + ' -Firewall';
  EspList := '';
  if WizardIsTaskSelected('esp_ch340') then
    EspList := 'CH340';
  if WizardIsTaskSelected('esp_cp210x') then
  begin
    if EspList <> '' then EspList := EspList + ',';
    EspList := EspList + 'CP210x';
  end;
  if WizardIsTaskSelected('esp_ch343') then
  begin
    if EspList <> '' then EspList := EspList + ',';
    EspList := EspList + 'CH343';
  end;
  if EspList <> '' then
    Result := Result + ' -EspDrivers "' + EspList + '"';
end;

procedure CurPageChanged(CurPageID: Integer);
var
  I: Integer;
begin
  if (CurPageID = wpSelectTasks) and (not DefaultDriverTaskApplied) then
  begin
    DefaultDriverTaskApplied := True;
    if not FileExists(ExpandConstant('{app}\drivers\$bundledDriverId\driver.vrdrivermanifest'))
      or DirExists(ExpandConstant('{app}\drivers\slimevr_rust')) then
    begin
      for I := 0 to WizardForm.TasksList.Items.Count - 1 do
      begin
        if WizardForm.TasksList.ItemCaption[I] = CustomMessage('TaskSteamVrInstall') then
        begin
          WizardForm.TasksList.CheckItem(I, coCheckWithChildren);
          Break;
        end;
      end;
    end;
  end;
end;

"@
        $issContent = $issContent -replace '(\[Code\]\r?\n)', "`$1$pascalHelpers"
    }

    [System.IO.File]::WriteAllText((Resolve-Path -LiteralPath $issPath).Path, $issContent, [System.Text.UTF8Encoding]::new($true))
}
if ($isccExe -and (Test-Path -LiteralPath $issPath -PathType Leaf)) {
    $resolvedOut = (Resolve-Path -LiteralPath $OutDir).Path
    Write-Host "`n== compile $issPath -> $resolvedOut" -ForegroundColor Cyan
    & $isccExe "/O$resolvedOut" $issPath
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
} elseif (Test-Path -LiteralPath $issPath -PathType Leaf) {
    Write-Warning "ISCC.exe not found; $OutDir\$appName-setup.exe was NOT rebuilt with staged SteamVR driver/bindings files."
}

Write-Host "`npackaged: $appDir and $zipPath" -ForegroundColor Green
