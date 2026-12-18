<#
.SYNOPSIS
Packages DangoFBT for Windows with the guided calibration overlay and OpenVR driver.

.DESCRIPTION
Builds the NSH bundle, desktop runtime, overlay UI and release OpenVR
driver, stages them (plus optional `openvr_api.dll` from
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
if ([string]::IsNullOrWhiteSpace($env:DANGOFBT_BUILD_GIT_SHA)) {
    $resolvedSha = $null
    if (-not [string]::IsNullOrWhiteSpace($env:SLIMEVR_BUILD_GIT_SHA)) {
        $resolvedSha = $env:SLIMEVR_BUILD_GIT_SHA.Trim()
    } elseif ((Test-Path -LiteralPath ".git") -and (Get-Command git -ErrorAction SilentlyContinue)) {
        $gitOut = (& git rev-parse --short HEAD 2>$null)
        if ($LASTEXITCODE -eq 0 -and -not [string]::IsNullOrWhiteSpace($gitOut)) {
            $resolvedSha = $gitOut.Trim()
        }
    } elseif (Test-Path -LiteralPath ".dangofbt-git-sha" -PathType Leaf) {
        $fileSha = Get-Content -LiteralPath ".dangofbt-git-sha" -Raw
        if (-not [string]::IsNullOrWhiteSpace($fileSha)) {
            $resolvedSha = $fileSha.Trim()
        }
    }
    if (-not [string]::IsNullOrWhiteSpace($resolvedSha)) {
        $env:DANGOFBT_BUILD_GIT_SHA = $resolvedSha
    }
}
$displaySha = if ([string]::IsNullOrWhiteSpace($env:DANGOFBT_BUILD_GIT_SHA)) { "unknown" } else { $env:DANGOFBT_BUILD_GIT_SHA }
Write-Host "build metadata: gitSha=$displaySha buildTime=$($env:DANGOFBT_BUILD_TIME_UTC)" -ForegroundColor DarkGray

$manifest = Get-Content -LiteralPath "nsh.json" -Raw | ConvertFrom-Json
$appName = $manifest.name
if ([string]::IsNullOrWhiteSpace($appName)) {
    throw "Missing 'name' in nsh.json"
}
if ($manifest.version -notmatch '^(\d+)\.(\d+)\.(\d+)(?:-[0-9A-Za-z.-]+)?(?:\+[0-9A-Za-z.-]+)?$') {
    throw "Invalid semver version in nsh.json: '$($manifest.version)'"
}
$buildNumber = if ($null -ne $manifest.build) { [int]$manifest.build } else { 0 }
$fileVersion = "$($Matches[1]).$($Matches[2]).$($Matches[3]).$buildNumber"
$appPublisher = "DangoVR"
$brandRs = Join-Path $PWD "crates\dangofbt-host\src\brand.rs"
if (Test-Path -LiteralPath $brandRs -PathType Leaf) {
    $brandText = Get-Content -LiteralPath $brandRs -Raw
    if ($brandText -match 'pub const ORG_NAME:\s*&str\s*=\s*"([^"]+)"') {
        $appPublisher = $Matches[1]
    }
}
$appDir = Join-Path $OutDir $appName
$nativeManifest = "ext\dangofbt-native\Cargo.toml"
$native = (& $CargoExe metadata --manifest-path $nativeManifest --format-version 1 --no-deps) | ConvertFrom-Json
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
$stagedFont = Join-Path $native.target_directory 'NotoSansSC-UI[wght].ttf'
$runtime = Join-Path $native.target_directory 'release\dangofbt_native.dll'

Write-Host "`n== build Windows desktop runtime" -ForegroundColor Cyan
& "$PSScriptRoot\prepare-nsh-gpu.ps1" -CargoExe $CargoExe
try {
    $env:DANGOFBT_PACKAGE_TTF = $stagedFont
    & $CargoExe rustc --locked --release --manifest-path $nativeManifest --lib --crate-type cdylib --features windows-desktop
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
} finally {
    Remove-Item Env:DANGOFBT_PACKAGE_TTF -ErrorAction SilentlyContinue
    if (Test-Path -LiteralPath "target\nsh-gpu.toml") {
        Remove-Item -LiteralPath "target\nsh-gpu.toml" -Force
    }
}

Write-Host "`n== build desktop bundle and executable" -ForegroundColor Cyan
$bundleDir = Join-Path $appDir 'nsh'
$bundleOut = Join-Path $PWD 'target\windows-bundle'
& $NshExe build . --release --out $bundleOut
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

# Keep the executable small: on a fresh install Windows can fault in its first 16 MiB.
$res = Join-Path $PWD 'target\DangoFBT.res'
New-Item -ItemType Directory -Path $bundleDir -Force | Out-Null
& "$PSScriptRoot\windows-resources.ps1" -Icon $manifest.icon -AppDir $appDir -ResourceFile $res -CompanyName $appPublisher
$exe = Join-Path $PWD "target\$appName.exe"
& rustc.exe --edition 2024 -C opt-level=s -C strip=symbols -C "link-arg=$res" packaging\windows\main.rs -o $exe
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
Copy-Item -LiteralPath $exe, $runtime -Destination $appDir -Force
Copy-Item -LiteralPath (Join-Path $bundleOut 'bundle.nshc') -Destination $bundleDir -Force
$info = $manifest | Select-Object name, id, version, appearance, window, singleInstance | ConvertTo-Json -Compress -Depth 10
[IO.File]::WriteAllText((Join-Path (Resolve-Path $bundleDir).Path 'app.json'), $info)
$assets = Join-Path $bundleDir 'assets'
if (Test-Path -LiteralPath $assets) { Remove-Item -LiteralPath $assets -Recurse -Force }
Copy-Item -LiteralPath (Join-Path $bundleOut 'assets') -Destination $assets -Recurse
$fonts = Join-Path $assets 'assets\fonts'
Copy-Item -LiteralPath $stagedFont -Destination $fonts -Force
Remove-Item -LiteralPath (Join-Path $fonts 'NotoSansSC-UI[wght].woff2') -Force

Write-Host "`n== build SteamVR driver" -ForegroundColor Cyan
& $CargoExe build --release -p dangofbt-openvr-driver
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$metadata = (& $CargoExe metadata --format-version 1 --no-deps) | ConvertFrom-Json
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
$driverDll = Join-Path $metadata.target_directory "release\dangofbt_openvr_driver.dll"
if (-not (Test-Path -LiteralPath $driverDll -PathType Leaf)) {
    throw "Missing built OpenVR driver: $driverDll"
}

$repoRoot = (Get-Location).Path
$bundledDriverId = "dangofbt"
$steamvrStatusRs = Join-Path $repoRoot "crates\dangofbt-host\src\steamvr_status.rs"
if (Test-Path -LiteralPath $steamvrStatusRs -PathType Leaf) {
    $statusText = Get-Content -LiteralPath $steamvrStatusRs -Raw
    if ($statusText -match 'pub const BUNDLED_DRIVER_ID:\s*&str\s*=\s*"([^"]+)"') {
        $bundledDriverId = $Matches[1]
    }
}

Write-Host "`n== build SteamVR overlay UI" -ForegroundColor Cyan
$overlayOut = Join-Path $env:TEMP ("dangofbt-overlay-" + [Guid]::NewGuid().ToString("N"))
try {
    & $NshExe build crates\dangofbt-overlay\ui --out $overlayOut
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    $bundle = Get-Item -LiteralPath (Join-Path $overlayOut "bundle.js")
    if (-not $bundle.Length) { throw "Empty SteamVR overlay bundle: $bundle" }
    Copy-Item -LiteralPath $bundle.FullName -Destination (Join-Path $appDir "overlay.js") -Force
} finally {
    if (Test-Path -LiteralPath $overlayOut) { Remove-Item -LiteralPath $overlayOut -Recurse -Force }
}

Write-Host "`n== stage SteamVR resources, tools, and $bundledDriverId OpenVR driver into $appDir" -ForegroundColor Cyan
Copy-Item -LiteralPath "crates\dangofbt-overlay\resources\dashboard.vrmanifest" -Destination $appDir -Force
Copy-Item -LiteralPath "assets\icon.png" -Destination (Join-Path $appDir "dango-dashboard.png") -Force
$inputDir = Join-Path $appDir "input"
New-Item -ItemType Directory -Path $inputDir -Force | Out-Null
Copy-Item -Path "crates\dangofbt-overlay\resources\input\*.json" -Destination $inputDir -Force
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
Copy-Item -LiteralPath "crates\dangofbt-openvr-driver\resources\driver.vrdrivermanifest" -Destination (Join-Path $driverStage "driver.vrdrivermanifest") -Force
Copy-Item -LiteralPath "crates\dangofbt-openvr-driver\resources\resources" -Destination (Join-Path $driverStage "resources") -Recurse -Force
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
    Write-Host "note: openvr_api.dll not staged (set DANGOFBT_OPENVR_LIB to bundle it alongside $appName.exe)"
}

# Remove obsolete files from previously staged packages.
foreach ($file in 'dxcompiler.dll', 'dxcompiler.LICENSE-LLVM.txt', 'dxcompiler.LICENSE-MIT.txt', 'dxcompiler.LICENSE-MS.txt',
                  'dangofbt-overlay.exe', 'dangofbt-bindings-provider.exe', 'slimevr-bindings-provider.exe') {
    $path = Join-Path $appDir $file
    if (Test-Path -LiteralPath $path) { Remove-Item -LiteralPath $path }
}

$zipPath = Join-Path $OutDir "$appName.zip"
Write-Host "`n== rebuild $zipPath with SteamVR overlay and driver" -ForegroundColor Cyan
if (Test-Path -LiteralPath $zipPath) {
    Remove-Item -LiteralPath $zipPath -Force
}
Compress-Archive -Path $appDir -DestinationPath $zipPath -Force

function Read-InstallerFtlMessages {
    param(
        [Parameter(Mandatory = $true)][string]$Locale,
        [Parameter(Mandatory = $true)][string]$RepoRoot,
        [Parameter(Mandatory = $true)][string]$AppName,
        [Parameter(Mandatory = $true)][string]$BundledDriverId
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

$enMessages = Read-InstallerFtlMessages -Locale "en" -RepoRoot $repoRoot -AppName $appName -BundledDriverId $bundledDriverId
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
        Read-InstallerFtlMessages -Locale $entry.Ftl -RepoRoot $repoRoot -AppName $appName -BundledDriverId $bundledDriverId
    }
    foreach ($mapEntry in $taskMessageMap) {
        $text = if ($locMessages.ContainsKey($mapEntry.Ftl)) { $locMessages[$mapEntry.Ftl] } else { $enMessages[$mapEntry.Ftl] }
        if ([string]::IsNullOrWhiteSpace($text)) {
            throw "Missing installer translation key '$($mapEntry.Ftl)' for locale '$($entry.Ftl)'"
        }
        $cmLines.Add("$($entry.Inno).$($mapEntry.Cm)=$text")
    }
}

# A running vrserver can keep the previous DLL mapped until the session ends.
$driverBuild = 'build-' + ($env:DANGOFBT_BUILD_TIME_UTC -replace '[^0-9]', '') + '-' + ($displaySha -replace '[^a-zA-Z0-9]', '')
$resolvedOut = (Resolve-Path -LiteralPath $OutDir).Path
[IO.File]::WriteAllText((Join-Path $resolvedOut 'current.txt'), $driverBuild, [Text.Encoding]::ASCII)

$issPath = Join-Path $resolvedOut "$appName.iss"
$issContent = [IO.File]::ReadAllText((Join-Path $repoRoot 'packaging\windows\installer.iss'))
$issContent = $issContent.Replace('@AppId@', $manifest.id)
$issContent = $issContent.Replace('@AppName@', $appName)
$issContent = $issContent.Replace('@Version@', $manifest.version)
$issContent = $issContent.Replace('@FileVersion@', $fileVersion)
$issContent = $issContent.Replace('@Publisher@', $appPublisher)
$issContent = $issContent.Replace('@DriverBuild@', $driverBuild)
$issContent = $issContent.Replace('@DriverId@', $bundledDriverId)
$issContent = $issContent.Replace('@Languages@', ($langLines -join "`r`n"))
$issContent = $issContent.Replace('@CustomMessages@', ($cmLines -join "`r`n"))
[IO.File]::WriteAllText($issPath, $issContent, [Text.UTF8Encoding]::new($true))

if ($isccExe) {
    Write-Host "`n== compile $issPath -> $resolvedOut" -ForegroundColor Cyan
    & $isccExe "/O$resolvedOut" $issPath
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
} else {
    Write-Warning "ISCC.exe not found; $OutDir\$appName-setup.exe was NOT rebuilt with the SteamVR overlay and driver."
}

Write-Host "`npackaged: $appDir and $zipPath" -ForegroundColor Green
