[Setup]
AppId=@AppId@
AppName=@AppName@
AppVersion=@Version@
AppVerName=@AppName@ @Version@
AppPublisher=@Publisher@
VersionInfoVersion=@FileVersion@
VersionInfoCompany=@Publisher@
DefaultDirName={autopf}\@AppName@
DefaultGroupName=@AppName@
DisableProgramGroupPage=yes
DisableDirPage=auto
PrivilegesRequired=lowest
UsePreviousTasks=no
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
OutputBaseFilename=@AppName@-setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
ShowLanguageDialog=yes
LanguageDetectionMethod=uilanguage
CloseApplications=force
CloseApplicationsFilter=@AppName@.exe,dangofbt-overlay.exe
UninstallDisplayIcon={app}\@AppName@.exe
UninstallDisplayName=@AppName@
SetupIconFile=@AppName@\nsh\icon.ico

[Languages]
@Languages@

[CustomMessages]
@CustomMessages@

[Tasks]
Name: "steamvr_install"; Description: "{cm:TaskSteamVrInstall}"; GroupDescription: "{cm:TaskGroupSteamVr}"; Flags: exclusive
Name: "steamvr_keep"; Description: "{cm:TaskSteamVrKeep}"; GroupDescription: "{cm:TaskGroupSteamVr}"; Flags: exclusive unchecked
Name: "steamvr_remove"; Description: "{cm:TaskSteamVrRemove}"; GroupDescription: "{cm:TaskGroupSteamVr}"; Flags: exclusive unchecked
Name: "steamvr_official"; Description: "{cm:TaskSteamVrOfficial}"; GroupDescription: "{cm:TaskGroupSteamVr}"; Flags: exclusive unchecked
Name: "firewall"; Description: "{cm:TaskFirewall}"; GroupDescription: "{cm:TaskGroupSystem}"; Flags: unchecked
Name: "esp_ch340"; Description: "{cm:TaskEspCh340}"; GroupDescription: "{cm:TaskGroupSystem}"; Flags: unchecked
Name: "esp_cp210x"; Description: "{cm:TaskEspCp210x}"; GroupDescription: "{cm:TaskGroupSystem}"; Flags: unchecked
Name: "esp_ch343"; Description: "{cm:TaskEspCh343}"; GroupDescription: "{cm:TaskGroupSystem}"; Flags: unchecked
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[InstallDelete]
Type: files; Name: "{app}\drivers\install.pending"
Type: files; Name: "{app}\drivers\keep"
Type: files; Name: "{app}\SlimeVR-Rust-Tools.cmd"
Type: files; Name: "{app}\dxcompiler.dll"
Type: files; Name: "{app}\dxcompiler.LICENSE-LLVM.txt"
Type: files; Name: "{app}\dxcompiler.LICENSE-MIT.txt"
Type: files; Name: "{app}\dxcompiler.LICENSE-MS.txt"
Type: files; Name: "{app}\dangofbt-overlay.exe"
Type: files; Name: "{app}\dangofbt-bindings-provider.exe"
Type: files; Name: "{app}\slimevr-bindings-provider.exe"
Type: filesandordirs; Name: "{app}\nsh"

[Files]
Source: "@AppName@\*"; Excludes: "drivers\@DriverId@\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "@AppName@\drivers\@DriverId@\*"; DestDir: "{app}\drivers\@DriverBuild@\@DriverId@"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "current.txt"; DestDir: "{app}\drivers"; Flags: ignoreversion
Source: "current.txt"; DestDir: "{app}\drivers"; DestName: "install.pending"; Tasks: steamvr_install; Flags: ignoreversion
Source: "current.txt"; DestDir: "{app}\drivers"; DestName: "keep"; Tasks: steamvr_keep; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\@AppName@"; Filename: "{app}\@AppName@.exe"; AppUserModelID: "@AppId@"
Name: "{autodesktop}\@AppName@"; Filename: "{app}\@AppName@.exe"; AppUserModelID: "@AppId@"; Tasks: desktopicon

[Run]
Filename: "powershell.exe"; Parameters: "-NoLogo -NoProfile -NonInteractive -ExecutionPolicy Bypass -File ""{app}\steamvr-driver.ps1"" -Action register -DriverDir ""{app}\drivers\@DriverBuild@\@DriverId@"""; Tasks: steamvr_install; Flags: runhidden waituntilterminated
Filename: "powershell.exe"; Parameters: "-NoLogo -NoProfile -NonInteractive -ExecutionPolicy Bypass -File ""{app}\steamvr-driver.ps1"" -Action unregister"; Tasks: steamvr_remove; Flags: runhidden waituntilterminated
Filename: "powershell.exe"; Parameters: "-NoLogo -NoProfile -NonInteractive -ExecutionPolicy Bypass -File ""{app}\steamvr-driver.ps1"" -Action switch-official"; Tasks: steamvr_official; Flags: runhidden waituntilterminated
Filename: "powershell.exe"; Parameters: "{code:GetAdminSetupParams}"; Verb: "runas"; Check: NeedsAdminSetup; Flags: shellexec waituntilterminated
Filename: "{app}\@AppName@.exe"; Description: "{cm:LaunchProgram,@AppName@}"; Flags: nowait postinstall skipifsilent

[UninstallRun]
Filename: "powershell.exe"; Parameters: "-NoLogo -NoProfile -NonInteractive -ExecutionPolicy Bypass -File ""{app}\steamvr-driver.ps1"" -Action unregister -RestoreOfficial"; RunOnceId: "UnregisterDangoFbtDriver"; Check: ShouldUnregisterDriver; Flags: runhidden waituntilterminated

[Code]
function ShouldUnregisterDriver: Boolean;
begin
  Result := not FileExists(ExpandConstant('{app}\drivers\keep'));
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
  Result := Result + ' -AppExe "' + ExpandConstant('{app}\@AppName@.exe') + '"';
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

function NshExpandEnvironmentStrings(Source: String; Target: String; Size: DWORD): DWORD;
  external 'ExpandEnvironmentStringsW@kernel32.dll stdcall';

function NshExpand(const Value: String): String;
var
  Buffer: String;
  Size: DWORD;
begin
  Result := Value;
  Size := NshExpandEnvironmentStrings(Value, #0, 0);
  if Size = 0 then
    Exit;
  SetLength(Buffer, Size);
  if NshExpandEnvironmentStrings(Value, Buffer, Size) > 0 then
    Result := Copy(Buffer, 1, Size - 1);
end;

function NshProgram(Command: String): String;
var
  Quote: Integer;
begin
  StringChangeEx(Command, #9, ' ', True);
  Result := TrimLeft(Command);
  if Copy(Result, 1, 1) = '"' then
  begin
    Delete(Result, 1, 1);
    Quote := Pos('"', Result);
    if Quote > 0 then
      Result := Copy(Result, 1, Quote - 1);
  end
  else if Pos(' ', Result) > 0 then
    Result := Copy(Result, 1, Pos(' ', Result) - 1);
  StringChangeEx(Result, '/', '\', True);
  if CompareText(Copy(Result, 1, 8), '\\?\UNC\') = 0 then
    Result := '\' + Copy(Result, 8, Length(Result))
  else if Copy(Result, 1, 4) = '\\?\' then
    Delete(Result, 1, 4);
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  Command, Exe: String;
begin
  if CurUninstallStep <> usUninstall then
    Exit;
  RegDeleteKeyIncludingSubkeys(HKEY_CURRENT_USER, 'Software\Classes\AppUserModelId\@AppId@');
  RegDeleteKeyIncludingSubkeys(HKEY_CURRENT_USER, 'Software\Classes\CLSID\{E89FED85-DF22-40E5-A51F-08040DD5DDC7}');
  if not RegQueryStringValue(HKEY_CURRENT_USER, 'Software\Microsoft\Windows\CurrentVersion\Run', '@AppId@', Command) then
    Exit;
  Exe := ExpandConstant('{app}') + '\@AppName@.exe';
  if (CompareText(NshProgram(Command), Exe) = 0)
    or (CompareText(NshProgram(NshExpand(Command)), Exe) = 0) then
    RegDeleteValue(HKEY_CURRENT_USER, 'Software\Microsoft\Windows\CurrentVersion\Run', '@AppId@');
end;
