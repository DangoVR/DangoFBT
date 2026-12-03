<#
.SYNOPSIS
Packages SlimeVR for Windows and bundles `slimevr-bindings-provider.exe` alongside `SlimeVR.exe`.

.DESCRIPTION
Runs `nsh package . --target windows`, builds `slimevr-bindings-provider` in release mode,
stages it (plus optional `openvr_api.dll` from `$env:SLIMEVR_OPENVR_LIB` or
`third_party\openvr\win64\openvr_api.dll`) into `.nsh\out\SlimeVR`, rebuilds `.nsh\out\SlimeVR.zip`,
and compiles `.nsh\out\SlimeVR.iss` if Inno Setup (`ISCC.exe`) is installed.
#>
[CmdletBinding()]
param(
    [string]$OutDir = ".nsh\out",
    [string]$CargoExe = "cargo.exe",
    [string]$NshExe = "nsh.exe"
)

$ErrorActionPreference = "Stop"
Set-Location (Resolve-Path (Join-Path $PSScriptRoot ".."))

if ([string]::IsNullOrWhiteSpace($env:SLIMEVR_BUILD_TIME_UTC)) {
    $env:SLIMEVR_BUILD_TIME_UTC = [DateTime]::UtcNow.ToString("yyyy-MM-ddTHH:mm:ssZ")
}
if ([string]::IsNullOrWhiteSpace($env:SLIMEVR_BUILD_GIT_SHA)) {
    $resolvedSha = $null
    if ((Test-Path -LiteralPath ".git") -and (Get-Command git -ErrorAction SilentlyContinue)) {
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
        $env:SLIMEVR_BUILD_GIT_SHA = $resolvedSha
    }
}
$displaySha = if ([string]::IsNullOrWhiteSpace($env:SLIMEVR_BUILD_GIT_SHA)) { "unknown" } else { $env:SLIMEVR_BUILD_GIT_SHA }
Write-Host "build metadata: gitSha=$displaySha buildTime=$($env:SLIMEVR_BUILD_TIME_UTC)" -ForegroundColor DarkGray

Write-Host "`n== $NshExe package . --target windows --out $OutDir" -ForegroundColor Cyan
& $NshExe package . --target windows --out $OutDir
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

Write-Host "`n== $CargoExe build --release -p slimevr-bindings-provider -p slimevr-openvr-driver" -ForegroundColor Cyan
& $CargoExe build --release -p slimevr-bindings-provider -p slimevr-openvr-driver
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }

$metadata = (& $CargoExe metadata --format-version 1 --no-deps) | ConvertFrom-Json
if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
$helperBin = Join-Path $metadata.target_directory "release\slimevr-bindings-provider.exe"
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

$appDir = Join-Path $OutDir $appName
if (-not (Test-Path -LiteralPath $appDir -PathType Container)) {
    throw "Missing staged Windows app directory: $appDir"
}

Write-Host "`n== stage slimevr-bindings-provider.exe, tools, and slimevr_rust OpenVR driver into $appDir" -ForegroundColor Cyan
Copy-Item -LiteralPath $helperBin -Destination (Join-Path $appDir "slimevr-bindings-provider.exe") -Force
Copy-Item -LiteralPath "scripts\steamvr-driver.ps1" -Destination (Join-Path $appDir "steamvr-driver.ps1") -Force
Copy-Item -LiteralPath "scripts\SlimeVR-Rust-Tools.cmd" -Destination (Join-Path $appDir "$appName-Tools.cmd") -Force

$toolsStage = Join-Path $appDir "tools"
New-Item -ItemType Directory -Path $toolsStage -Force | Out-Null
foreach ($toolScript in @("windows-tools-menu.ps1", "windows-firewall.ps1", "esp-drivers.ps1", "windows-elevated-setup.ps1")) {
    Copy-Item -LiteralPath (Join-Path "scripts" $toolScript) -Destination (Join-Path $toolsStage $toolScript) -Force
}

$espSrc = $env:SLIMEVR_ESP_DRIVERS_DIR
if ([string]::IsNullOrWhiteSpace($espSrc) -and (Test-Path -LiteralPath "third_party\esp-drivers" -PathType Container)) {
    $espSrc = "third_party\esp-drivers"
}
if (-not [string]::IsNullOrWhiteSpace($espSrc) -and (Test-Path -LiteralPath $espSrc -PathType Container)) {
    $espStage = Join-Path $appDir "drivers\esp"
    if (Test-Path -LiteralPath $espStage) { Remove-Item -LiteralPath $espStage -Recurse -Force }
    Copy-Item -LiteralPath $espSrc -Destination $espStage -Recurse -Force
    Write-Host "staged offline ESP drivers: $espStage"
}

$driverStage = Join-Path $appDir "drivers\slimevr_rust"
if (Test-Path -LiteralPath $driverStage) {
    Remove-Item -LiteralPath $driverStage -Recurse -Force
}
New-Item -ItemType Directory -Path (Join-Path $driverStage "bin\win64") -Force | Out-Null
Copy-Item -LiteralPath "crates\slimevr-openvr-driver\resources\driver.vrdrivermanifest" -Destination (Join-Path $driverStage "driver.vrdrivermanifest") -Force
Copy-Item -LiteralPath "crates\slimevr-openvr-driver\resources\resources" -Destination (Join-Path $driverStage "resources") -Recurse -Force
Copy-Item -LiteralPath $driverDll -Destination (Join-Path $driverStage "bin\win64\driver_slimevr_rust.dll") -Force

if (Test-Path -LiteralPath "third_party\openvr\LICENSE" -PathType Leaf) {
    Copy-Item -LiteralPath "third_party\openvr\LICENSE" -Destination (Join-Path $appDir "LICENSE-OPENVR.txt") -Force
}

$openvrSrc = $env:SLIMEVR_OPENVR_LIB
if ([string]::IsNullOrWhiteSpace($openvrSrc) -and (Test-Path -LiteralPath "third_party\openvr\win64\openvr_api.dll" -PathType Leaf)) {
    $openvrSrc = "third_party\openvr\win64\openvr_api.dll"
}
if (-not [string]::IsNullOrWhiteSpace($openvrSrc)) {
    if (-not (Test-Path -LiteralPath $openvrSrc -PathType Leaf)) {
        throw "SLIMEVR_OPENVR_LIB not found: $openvrSrc"
    }
    Copy-Item -LiteralPath $openvrSrc -Destination (Join-Path $appDir "openvr_api.dll") -Force
    Write-Host "staged OpenVR runtime: $(Join-Path $appDir 'openvr_api.dll')"
} else {
    Write-Host "note: openvr_api.dll not staged (set SLIMEVR_OPENVR_LIB to bundle it alongside slimevr-bindings-provider.exe)"
}

$zipPath = Join-Path $OutDir "$appName.zip"
Write-Host "`n== rebuild $zipPath with bundled slimevr-bindings-provider.exe" -ForegroundColor Cyan
if (Test-Path -LiteralPath $zipPath) {
    Remove-Item -LiteralPath $zipPath -Force
}
Compress-Archive -Path $appDir -DestinationPath $zipPath -Force

$issPath = Join-Path $OutDir "$appName.iss"
if (Test-Path -LiteralPath $issPath -PathType Leaf) {
    $issContent = Get-Content -LiteralPath $issPath -Raw

    # Keep PrivilegesRequired=lowest; avoid re-running optional tasks on upgrade; never force-close SteamVR
    if ($issContent -notmatch '(?m)^UsePreviousTasks=') {
        $issContent = $issContent -replace '(?m)^(PrivilegesRequired=lowest\r?\n)', "`$1UsePreviousTasks=no`r`n"
    }
    if ($issContent -notmatch '(?m)^CloseApplicationsFilter=') {
        $issContent = $issContent -replace '(?m)^(CloseApplications=.*\r?\n)', "`$1CloseApplicationsFilter=$appName.exe,slimevr-bindings-provider.exe`r`n"
    }

    # Split [Files] so drivers\slimevr_rust\* is ONLY touched when steamvr_install is selected
    $escapedApp = [regex]::Escape($appName)
    if ($issContent -notmatch 'Excludes:\s*"drivers\\slimevr_rust\\\*"') {
        $issContent = $issContent -replace "(?m)^Source:\s*`"$escapedApp\\\*`";\s*DestDir:\s*`"\{app\}`";\s*Flags:\s*ignoreversion recursesubdirs createallsubdirs\r?$", (
            "Source: `"$appName\*`"; Excludes: `"drivers\slimevr_rust\*`"; DestDir: `"{app}`"; Flags: ignoreversion recursesubdirs createallsubdirs`r`n" +
            "Source: `"$appName\drivers\slimevr_rust\*`"; DestDir: `"{app}\drivers\slimevr_rust`"; Tasks: steamvr_install; Flags: ignoreversion recursesubdirs createallsubdirs"
        )
    }

    # Inject SteamVR driver radio options + optional on-demand admin tasks
    if ($issContent -notmatch 'Name:\s*"steamvr_keep"') {
        $tasksBlock = @(
            'Name: "steamvr_keep"; Description: "Keep existing SteamVR driver unchanged (safe while VR is running)"; GroupDescription: "SteamVR Integration:"; Flags: exclusive',
            'Name: "steamvr_install"; Description: "Install / update & enable slimevr_rust driver (disables official driver if present)"; GroupDescription: "SteamVR Integration:"; Flags: exclusive unchecked',
            'Name: "steamvr_remove"; Description: "Unregister / remove slimevr_rust driver from SteamVR"; GroupDescription: "SteamVR Integration:"; Flags: exclusive unchecked',
            'Name: "steamvr_official"; Description: "Switch back to SlimeVR driver (enable SlimeVR, disable slimevr_rust)"; GroupDescription: "SteamVR Integration:"; Flags: exclusive unchecked',
            'Name: "firewall"; Description: "Add / update Windows Firewall exceptions (UDP 6969/35903/8266, TCP 21110, app)"; GroupDescription: "System Integration (Optional - requests Administrator only if selected):"; Flags: unchecked',
            'Name: "esp_ch340"; Description: "Install ESP USB driver: CH340 / CH341 (NodeMCU v3 / Wemos / SlimeVR)"; GroupDescription: "System Integration (Optional - requests Administrator only if selected):"; Flags: unchecked',
            'Name: "esp_cp210x"; Description: "Install ESP USB driver: CP210x (NodeMCU v2 / Silicon Labs UART)"; GroupDescription: "System Integration (Optional - requests Administrator only if selected):"; Flags: unchecked',
            'Name: "esp_ch343"; Description: "Install ESP USB driver: CH343 / CH9102x (ESP32-C3/S3 / newer boards)"; GroupDescription: "System Integration (Optional - requests Administrator only if selected):"; Flags: unchecked'
        ) -join "`r`n"
        $issContent = $issContent -replace '(\[Tasks\]\r?\n)', "`$1$tasksBlock`r`n"
    }

    # Inject [Run] entries (non-admin driver actions + single on-demand elevated runner)
    if ($issContent -notmatch 'steamvr-driver\.ps1.*-Action register') {
        $runBlock = @(
            'Filename: "powershell.exe"; Parameters: "-NoProfile -ExecutionPolicy Bypass -File ""{app}\steamvr-driver.ps1"" -Action register -DriverDir ""{app}\drivers\slimevr_rust"""; Tasks: steamvr_install; Flags: runhidden waituntilterminated',
            'Filename: "powershell.exe"; Parameters: "-NoProfile -ExecutionPolicy Bypass -File ""{app}\steamvr-driver.ps1"" -Action unregister -DriverDir ""{app}\drivers\slimevr_rust"""; Tasks: steamvr_remove; Flags: runhidden waituntilterminated',
            'Filename: "powershell.exe"; Parameters: "-NoProfile -ExecutionPolicy Bypass -File ""{app}\steamvr-driver.ps1"" -Action switch-official -DriverDir ""{app}\drivers\slimevr_rust"""; Tasks: steamvr_official; Flags: runhidden waituntilterminated',
            'Filename: "powershell.exe"; Parameters: "{code:GetAdminSetupParams}"; Verb: "runas"; Check: NeedsAdminSetup; Flags: shellexec waituntilterminated'
        ) -join "`r`n"
        $issContent = $issContent -replace '(\[Run\]\r?\n)', "`$1$runBlock`r`n"
    }

    if ($issContent -notmatch '\[UninstallRun\]') {
        $issContent = $issContent -replace '(\[Code\]\r?\n)', "[UninstallRun]`r`nFilename: `"powershell.exe`"; Parameters: `"-NoProfile -ExecutionPolicy Bypass -File `"`"`{app}\steamvr-driver.ps1`"`" -Action unregister -DriverDir `"`"`{app}\drivers\slimevr_rust`"`"`"; RunOnceId: `"UnregisterSlimeVrRustDriver`"; Check: ShouldUnregisterDriver; Flags: runhidden waituntilterminated`r`n`r`n`$1"
    }

    if ($issContent -notmatch 'function NeedsAdminSetup') {
        $pascalHelpers = @"
var
  DefaultDriverTaskApplied: Boolean;

function ShouldUnregisterDriver: Boolean;
begin
  Result := DirExists(ExpandConstant('{app}\drivers\slimevr_rust'));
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
    if not FileExists(ExpandConstant('{app}\drivers\slimevr_rust\driver.vrdrivermanifest')) then
    begin
      for I := 0 to WizardForm.TasksList.Items.Count - 1 do
      begin
        if Pos('Install / update & enable slimevr_rust', WizardForm.TasksList.ItemCaption[I]) > 0 then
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

    Set-Content -LiteralPath $issPath -Value $issContent -NoNewline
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
if ($isccExe -and (Test-Path -LiteralPath $issPath -PathType Leaf)) {
    $resolvedOut = (Resolve-Path -LiteralPath $OutDir).Path
    Write-Host "`n== compile $issPath -> $resolvedOut" -ForegroundColor Cyan
    & $isccExe "/O$resolvedOut" $issPath
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
} elseif (Test-Path -LiteralPath $issPath -PathType Leaf) {
    Write-Warning "ISCC.exe not found; $OutDir\$appName-setup.exe was NOT rebuilt with staged SteamVR driver/bindings files."
}

Write-Host "`npackaged: $appDir and $zipPath" -ForegroundColor Green
