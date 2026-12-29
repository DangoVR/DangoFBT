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
DisableFinishedPage=yes
PrivilegesRequired=lowest
UsePreviousTasks=no
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
OutputBaseFilename=@AppName@-setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
ShowLanguageDialog=auto
UsePreviousLanguage=yes
LanguageDetectionMethod=uilanguage
CloseApplications=yes
CloseApplicationsFilter=@AppName@.exe,dangofbt-overlay.exe
RestartApplications=no
UninstallDisplayIcon={app}\@AppName@.exe
UninstallDisplayName=@AppName@
SetupIconFile=@AppName@\nsh\icon.ico
@SignDirectives@

[Languages]
@Languages@

[CustomMessages]
@CustomMessages@

[Tasks]
Name: "steamvr_install"; Description: "{cm:TaskSteamVrInstall}"; GroupDescription: "{cm:TaskGroupSteamVr}"; Check: not IsSteamVrRunning; Flags: exclusive
Name: "steamvr_keep"; Description: "{cm:TaskSteamVrKeep}"; GroupDescription: "{cm:TaskGroupSteamVr}"; Check: not IsSteamVrRunning; Flags: exclusive unchecked
Name: "steamvr_keep"; Description: "{cm:TaskSteamVrKeep}"; GroupDescription: "{cm:TaskGroupSteamVr}"; Check: IsSteamVrRunning; Flags: exclusive
Name: "steamvr_install"; Description: "{cm:TaskSteamVrInstall}"; GroupDescription: "{cm:TaskGroupSteamVr}"; Check: IsSteamVrRunning; Flags: exclusive unchecked
Name: "firewall"; Description: "{cm:TaskFirewall}"; GroupDescription: "{cm:TaskGroupSystem}"; Check: not FirewallRulesConfigured
Name: "firewall"; Description: "{cm:TaskFirewall}"; GroupDescription: "{cm:TaskGroupSystem}"; Check: FirewallRulesConfigured; Flags: unchecked
Name: "esp"; Description: "{cm:TaskEsp}"; GroupDescription: "{cm:TaskGroupSystem}"; Flags: unchecked
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:TaskGroupSystem}"; Flags: unchecked

[InstallDelete]
Type: files; Name: "{app}\drivers\install.pending"; Tasks: steamvr_keep; Check: WriteKeepMarker
Type: files; Name: "{app}\drivers\keep"; Tasks: steamvr_install; Check: not IsAppUpdate
Type: files; Name: "{app}\SlimeVR-Rust-Tools.cmd"
Type: files; Name: "{app}\dxcompiler.dll"
Type: files; Name: "{app}\dxcompiler.LICENSE-LLVM.txt"
Type: files; Name: "{app}\dxcompiler.LICENSE-MIT.txt"
Type: files; Name: "{app}\dxcompiler.LICENSE-MS.txt"
Type: files; Name: "{app}\dangofbt-overlay.exe"
Type: files; Name: "{app}\dangofbt-bindings-provider.exe"
Type: files; Name: "{app}\slimevr-bindings-provider.exe"
Type: files; Name: "{app}\nsh\assets\assets\icon.png"
Type: files; Name: "{app}\nsh\assets\assets\fonts\NotoSansSC-UI[wght].woff2"
Type: files; Name: "{app}\nsh\assets\standalone-inventory.json"

[Files]
Source: "@AppName@\*"; Excludes: "\drivers\@DriverId@,\nsh\assets\standalone-inventory.json"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "@AppName@\drivers\@DriverId@\*"; DestDir: "{app}\drivers\@DriverBuild@\@DriverId@"; Flags: onlyifdoesntexist recursesubdirs createallsubdirs
Source: "current.txt"; DestDir: "{app}\drivers"; Flags: ignoreversion
Source: "current.txt"; DestDir: "{app}\drivers"; DestName: "install.pending"; Tasks: steamvr_install; Check: not IsAppUpdate; Flags: ignoreversion
Source: "current.txt"; DestDir: "{app}\drivers"; DestName: "keep"; Tasks: steamvr_keep; Check: WriteKeepMarker; Flags: ignoreversion
@UpdaterHelperFile@

[Icons]
Name: "{autoprograms}\@AppName@"; Filename: "{app}\@AppName@.exe"; AppUserModelID: "@AppId@"
Name: "{autodesktop}\@AppName@"; Filename: "{app}\@AppName@.exe"; AppUserModelID: "@AppId@"; Tasks: desktopicon; Check: not IsAppUpdate

[Run]
Filename: "powershell.exe"; Parameters: "-NoLogo -NoProfile -NonInteractive -ExecutionPolicy Bypass -File ""{app}\steamvr-driver.ps1"" -Action register -DriverDir ""{app}\drivers\@DriverBuild@\@DriverId@"""; Tasks: steamvr_install; Check: not IsAppUpdate; Flags: runhidden waituntilterminated
Filename: "powershell.exe"; Parameters: "{code:GetAdminSetupParams}"; Verb: "runas"; Tasks: firewall or esp; Check: not IsAppUpdate; Flags: shellexec waituntilterminated
Filename: "{app}\@AppName@.exe"; Check: ShouldLaunchApp; Flags: nowait runasoriginaluser

[UninstallRun]
Filename: "powershell.exe"; Parameters: "-NoLogo -NoProfile -NonInteractive -ExecutionPolicy Bypass -File ""{app}\steamvr-driver.ps1"" -Action uninstall"; RunOnceId: "UnregisterDangoFbtDriver"; Flags: runhidden waituntilterminated

[Code]
const
  FirewallRulesRegKey = 'SYSTEM\CurrentControlSet\Services\SharedAccess\Parameters\FirewallPolicy\FirewallRules';
  WM_QUERYENDSESSION = $0011;
  WM_ENDSESSION = $0016;
  ENDSESSION_CLOSEAPP = $00000001;
  SMTO_ABORTIFHUNG = $0002;
  GW_CHILD = 5;
  GW_HWNDNEXT = 2;

type
  TDwordArray = array of DWORD;
  THwndArray = array of HWND;

function GetDesktopWindow: HWND;
  external 'GetDesktopWindow@user32.dll stdcall';
function GetWindow(hWnd: HWND; uCmd: UINT): HWND;
  external 'GetWindow@user32.dll stdcall';
function GetWindowThreadProcessId(hWnd: HWND; var lpdwProcessId: DWORD): DWORD;
  external 'GetWindowThreadProcessId@user32.dll stdcall';
function SendMessageTimeoutW(hWnd: HWND; Msg: UINT; wParam: LongInt; lParam: LongInt; fuFlags, uTimeout: UINT; var lpdwResult: DWORD): DWORD;
  external 'SendMessageTimeoutW@user32.dll stdcall';

var
  AppWasRunning, SaveKeep, SteamVrChecked, SteamVrRunningCache, FirewallConfiguredCache: Boolean;
  FirewallCheckedExe: String;

function IsUpgrade: Boolean;
begin
  Result := FileExists(ExpandConstant('{app}\@AppName@.exe'));
end;

function IsSteamVrRunning: Boolean;
var
  Locator, Services, Processes: Variant;
begin
  if SteamVrChecked then
  begin
    Result := SteamVrRunningCache;
    Exit;
  end;
  Result := False;
  try
    Locator := CreateOleObject('WbemScripting.SWbemLocator');
    Services := Locator.ConnectServer('', 'root\CIMV2');
    Processes := Services.ExecQuery('SELECT ProcessId FROM Win32_Process WHERE Name="vrserver.exe"');
    Result := Processes.Count > 0;
  except
    Log('Cannot determine whether SteamVR is running: ' + GetExceptionMessage);
  end;
  SteamVrRunningCache := Result;
  SteamVrChecked := True;
end;

function FirewallRuleMatches(const Name, RequiredToken: String): Boolean;
var
  Raw, Lower: String;
begin
  Result := False;
  if not RegQueryStringValue(HKEY_LOCAL_MACHINE, FirewallRulesRegKey, Name, Raw) then
    Exit;
  Lower := Lowercase('|' + Raw + '|');
  if (Pos('|action=allow|', Lower) = 0) or (Pos('|active=true|', Lower) = 0) then
    Exit;
  if (RequiredToken <> '') and (Pos(Lowercase(RequiredToken), Lower) = 0) then
    Exit;
  Result := True;
end;

function FirewallRulesConfigured: Boolean;
var
  Exe, AppToken: String;
begin
  Exe := RemoveBackslashUnlessRoot(ExpandConstant('{app}')) + '\@AppName@.exe';
  if (FirewallCheckedExe <> '') and (CompareText(FirewallCheckedExe, Exe) = 0) then
  begin
    Result := FirewallConfiguredCache;
    Exit;
  end;
  AppToken := '|app=' + Exe + '|';
  Result :=
    FirewallRuleMatches('@AppName@-App-In', AppToken) and
    FirewallRuleMatches('@AppName@-App-Out', AppToken) and
    FirewallRuleMatches('@AppName@-UDP-6969-In', '|lport=6969|') and
    FirewallRuleMatches('@AppName@-UDP-6969-Out', '|lport=6969|') and
    FirewallRuleMatches('@AppName@-UDP-35903-In', '|lport=35903|') and
    FirewallRuleMatches('@AppName@-UDP-35903-Out', '|lport=35903|') and
    FirewallRuleMatches('@AppName@-TCP-21115-In', '|lport=21115|') and
    FirewallRuleMatches('@AppName@-TCP-21115-Out', '|lport=21115|') and
    FirewallRuleMatches('@AppName@-TCP-21110-In', '|lport=21110|') and
    FirewallRuleMatches('@AppName@-TCP-21110-Out', '|lport=21110|') and
    FirewallRuleMatches('@AppName@-UDP-8266-In', '|lport=8266|') and
    FirewallRuleMatches('@AppName@-UDP-8266-Out', '|lport=8266|') and
    (not RegValueExists(HKEY_LOCAL_MACHINE, FirewallRulesRegKey, 'SlimeVR-Rust-App-In')) and
    (not RegValueExists(HKEY_LOCAL_MACHINE, FirewallRulesRegKey, 'SlimeVR-Rust-UDP-6969-In'));
  FirewallCheckedExe := Exe;
  FirewallConfiguredCache := Result;
end;

function RestartApp: Boolean;
begin
  Result := AppWasRunning;
end;

function WriteKeepMarker: Boolean;
begin
  Result := SaveKeep;
end;

function QueryProcessIdsForExe(const Name, FullPath: String; ExcludeOverlay: Boolean; var Pids: TDwordArray): Integer;
var
  Locator, Services, Processes, Proc: Variant;
  EscapedPath, CmdLine: String;
  I, Count: Integer;
begin
  Result := 0;
  SetArrayLength(Pids, 0);
  EscapedPath := FullPath;
  StringChangeEx(EscapedPath, '\', '\\', True);
  try
    Locator := CreateOleObject('WbemScripting.SWbemLocator');
    Services := Locator.ConnectServer('', 'root\CIMV2');
    Processes := Services.ExecQuery('SELECT ProcessId, CommandLine FROM Win32_Process WHERE Name="' + Name + '" AND ExecutablePath="' + EscapedPath + '"');
    Count := Processes.Count;
    for I := 0 to Count - 1 do
    begin
      Proc := Processes.ItemIndex(I);
      if ExcludeOverlay then
      begin
        CmdLine := '';
        if (not VarIsNull(Proc.CommandLine)) and (not VarIsEmpty(Proc.CommandLine)) then
          CmdLine := Lowercase(String(Proc.CommandLine));
        if Pos('--overlay', CmdLine) > 0 then
          Continue;
      end;
      if (not VarIsNull(Proc.ProcessId)) and (not VarIsEmpty(Proc.ProcessId)) then
      begin
        SetArrayLength(Pids, Result + 1);
        Pids[Result] := StrToIntDef(String(Proc.ProcessId), 0);
        if Pids[Result] <> 0 then
          Result := Result + 1
        else
          SetArrayLength(Pids, Result);
      end;
    end;
  except
    Log('Cannot query running processes for ' + FullPath + ': ' + GetExceptionMessage);
  end;
end;

function InstalledAppRunning: Boolean;
var
  Pids: TDwordArray;
begin
  Result := False;
  if not IsUpgrade then
    Exit;
  Result := QueryProcessIdsForExe('@AppName@.exe', ExpandConstant('{app}\@AppName@.exe'), True, Pids) > 0;
end;

function HasNoCloseApplicationsSwitch: Boolean;
var
  I: Integer;
begin
  Result := False;
  for I := 1 to ParamCount do
  begin
    if CompareText(ParamStr(I), '/NOCLOSEAPPLICATIONS') = 0 then
    begin
      Result := True;
      Exit;
    end;
  end;
end;

function PidInArray(const Pid: DWORD; const Pids: TDwordArray): Boolean;
var
  I: Integer;
begin
  Result := False;
  for I := 0 to GetArrayLength(Pids) - 1 do
  begin
    if Pids[I] = Pid then
    begin
      Result := True;
      Exit;
    end;
  end;
end;

procedure RequestGracefulCloseForPids(const Pids: TDwordArray);
var
  Wnd: HWND;
  Wnds: THwndArray;
  Pid, Res: DWORD;
  I, Count: Integer;
begin
  if GetArrayLength(Pids) = 0 then
    Exit;
  // Snapshot every top-level window of each target PID first so destroying a window
  // during `WM_ENDSESSION` cannot truncate `GW_HWNDNEXT` traversal, and helper windows
  // such as Default IME cannot shadow the real application window.
  SetArrayLength(Wnds, 0);
  Count := 0;
  Wnd := GetWindow(GetDesktopWindow, GW_CHILD);
  while Wnd <> 0 do
  begin
    Pid := 0;
    GetWindowThreadProcessId(Wnd, Pid);
    if (Pid <> 0) and PidInArray(Pid, Pids) then
    begin
      SetArrayLength(Wnds, Count + 1);
      Wnds[Count] := Wnd;
      Count := Count + 1;
    end;
    Wnd := GetWindow(Wnd, GW_HWNDNEXT);
  end;
  for I := 0 to Count - 1 do
  begin
    Res := 0;
    if (SendMessageTimeoutW(Wnds[I], WM_QUERYENDSESSION, 0, ENDSESSION_CLOSEAPP, SMTO_ABORTIFHUNG, 3000, Res) <> 0) and (Res <> 0) then
      SendMessageTimeoutW(Wnds[I], WM_ENDSESSION, 1, ENDSESSION_CLOSEAPP, SMTO_ABORTIFHUNG, 5000, Res);
  end;
end;

procedure TerminateProcessesForExe(const Name, FullPath: String);
var
  Locator, Services, Processes, Proc: Variant;
  EscapedPath: String;
  I, Count: Integer;
begin
  EscapedPath := FullPath;
  StringChangeEx(EscapedPath, '\', '\\', True);
  try
    Locator := CreateOleObject('WbemScripting.SWbemLocator');
    Services := Locator.ConnectServer('', 'root\CIMV2');
    Processes := Services.ExecQuery('SELECT ProcessId FROM Win32_Process WHERE Name="' + Name + '" AND ExecutablePath="' + EscapedPath + '"');
    Count := Processes.Count;
    for I := 0 to Count - 1 do
    begin
      Proc := Processes.ItemIndex(I);
      try
        Proc.Terminate();
      except
        Log('Failed to terminate process ' + FullPath + ': ' + GetExceptionMessage);
      end;
    end;
  except
    Log('Cannot terminate remaining processes for ' + FullPath + ': ' + GetExceptionMessage);
  end;
end;

procedure CloseInstalledAppProcesses;
var
  AppExe, OverlayExe: String;
  MainPids, AppPids, OverlayPids: TDwordArray;
  Attempt, OverlayOnlyChecks: Integer;
begin
  if not IsUpgrade then
    Exit;
  AppExe := ExpandConstant('{app}\@AppName@.exe');
  OverlayExe := ExpandConstant('{app}\dangofbt-overlay.exe');
  if (QueryProcessIdsForExe('@AppName@.exe', AppExe, False, AppPids) = 0) and
     (QueryProcessIdsForExe('dangofbt-overlay.exe', OverlayExe, False, OverlayPids) = 0) then
    Exit;

  // Ask the installed GUI app (and any Restart-Manager-aware overlay helper) to exit cleanly
  // before falling back to terminating lingering helpers from older installs.
  RequestGracefulCloseForPids(AppPids);
  RequestGracefulCloseForPids(OverlayPids);

  OverlayOnlyChecks := 0;
  for Attempt := 1 to 16 do
  begin
    Sleep(250);
    if (QueryProcessIdsForExe('@AppName@.exe', AppExe, False, AppPids) = 0) and
       (QueryProcessIdsForExe('dangofbt-overlay.exe', OverlayExe, False, OverlayPids) = 0) then
      Exit;
    // Once the main desktop app has exited cleanly, give lingering overlay helpers at most
    // ~1 s to finish OpenVR teardown before terminating them so upgrades stay snappy.
    if QueryProcessIdsForExe('@AppName@.exe', AppExe, True, MainPids) = 0 then
    begin
      OverlayOnlyChecks := OverlayOnlyChecks + 1;
      if OverlayOnlyChecks >= 4 then
        Break;
    end;
  end;

  TerminateProcessesForExe('@AppName@.exe', AppExe);
  TerminateProcessesForExe('dangofbt-overlay.exe', OverlayExe);
  for Attempt := 1 to 12 do
  begin
    Sleep(150);
    if (QueryProcessIdsForExe('@AppName@.exe', AppExe, False, AppPids) = 0) and
       (QueryProcessIdsForExe('dangofbt-overlay.exe', OverlayExe, False, OverlayPids) = 0) then
      Exit;
  end;
end;

function IsAppUpdate: Boolean;
begin
  Result := ExpandConstant('{param:APPUPDATE|0}') = '1';
end;

function ShouldLaunchApp: Boolean;
begin
  Result := RestartApp or (not IsAppUpdate and not WizardSilent);
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  PreviousDir: String;
begin
  Result := '';
  if IsAppUpdate and (not WizardSilent or
    not RegQueryStringValue(HKCU, 'Software\Microsoft\Windows\CurrentVersion\Uninstall\@AppId@_is1',
      'Inno Setup: App Path', PreviousDir) or
    (CompareText(RemoveBackslashUnlessRoot(PreviousDir), WizardDirValue) <> 0) or
    not FileExists(ExpandConstant('{app}\@AppName@.exe')) or
    not FileExists(ExpandConstant('{app}\drivers\current.txt'))) then
  begin
    Result := '/APPUPDATE=1 requires a silent update of an existing @AppName@ installation.';
    Exit;
  end;

  AppWasRunning := not IsAppUpdate and InstalledAppRunning;
  SaveKeep := not IsAppUpdate and (not IsUpgrade or not IsSteamVrRunning or
    (Pos('steamvr_keep', Lowercase(ExpandConstant('{param:TASKS|},{param:MERGETASKS|}'))) > 0));
  if (not IsAppUpdate) and (not HasNoCloseApplicationsSwitch) then
    CloseInstalledAppProcesses;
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
