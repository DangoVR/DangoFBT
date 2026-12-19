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
UsePreviousTasks=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
OutputBaseFilename=@AppName@-setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
ShowLanguageDialog=yes
LanguageDetectionMethod=uilanguage
AppMutex=Local\nsh-app-@AppId@
CloseApplications=no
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
Name: "firewall"; Description: "{cm:TaskFirewall}"; GroupDescription: "{cm:TaskGroupSystem}"; Flags: unchecked checkedonce
Name: "esp"; Description: "{cm:TaskEsp}"; GroupDescription: "{cm:TaskGroupSystem}"; Flags: unchecked checkedonce
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:TaskGroupSystem}"; Flags: unchecked checkedonce

[InstallDelete]
Type: files; Name: "{app}\drivers\install.pending"; Check: not IsAppUpdate
Type: files; Name: "{app}\drivers\keep"; Check: not IsAppUpdate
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
Source: "@AppName@\drivers\@DriverId@\*"; DestDir: "{app}\drivers\@DriverBuild@\@DriverId@"; Flags: onlyifdoesntexist recursesubdirs createallsubdirs
Source: "current.txt"; DestDir: "{app}\drivers"; Flags: ignoreversion
Source: "current.txt"; DestDir: "{app}\drivers"; DestName: "install.pending"; Tasks: steamvr_install; Check: not IsAppUpdate; Flags: ignoreversion
Source: "current.txt"; DestDir: "{app}\drivers"; DestName: "keep"; Tasks: steamvr_keep; Check: not IsAppUpdate; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\@AppName@"; Filename: "{app}\@AppName@.exe"; AppUserModelID: "@AppId@"
Name: "{autodesktop}\@AppName@"; Filename: "{app}\@AppName@.exe"; AppUserModelID: "@AppId@"; Tasks: desktopicon; Check: not IsAppUpdate

[Run]
Filename: "powershell.exe"; Parameters: "-NoLogo -NoProfile -NonInteractive -ExecutionPolicy Bypass -File ""{app}\steamvr-driver.ps1"" -Action register -DriverDir ""{app}\drivers\@DriverBuild@\@DriverId@"""; Tasks: steamvr_install; Check: not IsAppUpdate; Flags: runhidden waituntilterminated
Filename: "powershell.exe"; Parameters: "{code:GetAdminSetupParams}"; Verb: "runas"; Tasks: firewall or esp; Check: not IsAppUpdate; Flags: shellexec waituntilterminated
Filename: "{app}\@AppName@.exe"; Description: "{cm:LaunchProgram,@AppName@}"; Flags: nowait postinstall skipifsilent

[UninstallRun]
Filename: "powershell.exe"; Parameters: "-NoLogo -NoProfile -NonInteractive -ExecutionPolicy Bypass -File ""{app}\steamvr-driver.ps1"" -Action unregister -RestoreOfficial"; RunOnceId: "UnregisterDangoFbtDriver"; Check: ShouldUnregisterDriver; Flags: runhidden waituntilterminated

[Code]
function ShouldUnregisterDriver: Boolean;
begin
  Result := not FileExists(ExpandConstant('{app}\drivers\keep'));
end;

function IsAppUpdate: Boolean;
begin
  Result := ExpandConstant('{param:APPUPDATE|0}') = '1';
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  PreviousDir: String;
begin
  Result := '';
  if not IsAppUpdate then
    Exit;
  if not WizardSilent or
    not RegQueryStringValue(HKCU, 'Software\Microsoft\Windows\CurrentVersion\Uninstall\@AppId@_is1',
      'Inno Setup: App Path', PreviousDir) or
    (CompareText(RemoveBackslashUnlessRoot(PreviousDir), WizardDirValue) <> 0) or
    not FileExists(ExpandConstant('{app}\@AppName@.exe')) or
    not FileExists(ExpandConstant('{app}\drivers\current.txt')) then
  begin
    Result := '/APPUPDATE=1 requires a silent update of an existing @AppName@ installation.';
    Exit;
  end;

  if FileExists(ExpandConstant('{app}\drivers\keep')) then
    WizardSelectTasks('steamvr_keep')
  else
    WizardSelectTasks('steamvr_install');
end;

function GetAdminSetupParams(Param: String): String;
begin
  Result := '-NoLogo -NoProfile -ExecutionPolicy Bypass -File "' + ExpandConstant('{app}\tools\windows-elevated-setup.ps1') + '"';
  Result := Result + ' -AppDir "' + ExpandConstant('{app}') + '"';
  Result := Result + ' -AppExe "' + ExpandConstant('{app}\@AppName@.exe') + '"';
  if WizardIsTaskSelected('firewall') then
    Result := Result + ' -Firewall';
  if WizardIsTaskSelected('esp') then
    Result := Result + ' -EspDrivers all';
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
