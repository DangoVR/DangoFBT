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
Type: files; Name: "{app}\nsh\assets\bundled-extensions\*.nshpkg"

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
; Supersedes earlier UnregisterDangoFbtDriver entries; SteamVR uninstall runs in usUninstall so env config overrides resolve at uninstall time.
Filename: "{cmd}"; Parameters: "/c exit 0"; RunOnceId: "UnregisterDangoFbtDriver"; Flags: runhidden waituntilterminated

[UninstallDelete]
Type: dirifempty; Name: "{app}\nsh\assets\bundled-extensions"
Type: dirifempty; Name: "{app}\drivers"
Type: dirifempty; Name: "{app}"

[Code]
const
  FirewallRulesRegKey = 'SYSTEM\CurrentControlSet\Services\SharedAccess\Parameters\FirewallPolicy\FirewallRules';
  WM_QUERYENDSESSION = $0011;
  WM_ENDSESSION = $0016;
  ENDSESSION_CLOSEAPP = $00000001;
  SMTO_ABORTIFHUNG = $0002;
  GW_CHILD = 5;
  GW_HWNDNEXT = 2;
  INVALID_FILE_ATTRIBUTES = $FFFFFFFF;
  FILE_ATTR_REPARSE_POINT = $0400;

type
  TDwordArray = array of DWORD;
  THwndArray = array of HWND;
  TBoolArray = array of Boolean;

function GetDesktopWindow: HWND;
  external 'GetDesktopWindow@user32.dll stdcall';
function GetWindow(hWnd: HWND; uCmd: UINT): HWND;
  external 'GetWindow@user32.dll stdcall';
function GetWindowThreadProcessId(hWnd: HWND; var lpdwProcessId: DWORD): DWORD;
  external 'GetWindowThreadProcessId@user32.dll stdcall';
function SendMessageTimeoutW(hWnd: HWND; Msg: UINT; wParam: LongInt; lParam: LongInt; fuFlags, uTimeout: UINT; var lpdwResult: DWORD): DWORD;
  external 'SendMessageTimeoutW@user32.dll stdcall';
function GetFileAttributesW(lpFileName: String): DWORD;
  external 'GetFileAttributesW@kernel32.dll stdcall';

var
  AppWasRunning, SaveKeep, SteamVrChecked, SteamVrRunningCache, FirewallConfiguredCache: Boolean;
  FirewallCheckedExe: String;
  RemoveUserData, RemoveFirewallRules: Boolean;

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

function StartsWithText(const Value, Prefix: String): Boolean;
begin
  Result := (Length(Value) >= Length(Prefix)) and
    (CompareText(Copy(Value, 1, Length(Prefix)), Prefix) = 0);
end;

function IsExactFirewallRuleNameForGroup(const RuleName, GroupName: String): Boolean;
begin
  Result :=
    (CompareText(RuleName, GroupName + '-App-In') = 0) or
    (CompareText(RuleName, GroupName + '-App-Out') = 0) or
    (CompareText(RuleName, GroupName + '-UDP-6969-In') = 0) or
    (CompareText(RuleName, GroupName + '-UDP-6969-Out') = 0) or
    (CompareText(RuleName, GroupName + '-UDP-35903-In') = 0) or
    (CompareText(RuleName, GroupName + '-UDP-35903-Out') = 0) or
    (CompareText(RuleName, GroupName + '-TCP-21115-In') = 0) or
    (CompareText(RuleName, GroupName + '-TCP-21115-Out') = 0) or
    (CompareText(RuleName, GroupName + '-TCP-21110-In') = 0) or
    (CompareText(RuleName, GroupName + '-TCP-21110-Out') = 0) or
    (CompareText(RuleName, GroupName + '-UDP-8266-In') = 0) or
    (CompareText(RuleName, GroupName + '-UDP-8266-Out') = 0);
end;

function ExtractFirewallField(const LowerRule, FieldPrefix: String): String;
var
  StartPos, EndPos: Integer;
  Rest: String;
begin
  Result := '';
  StartPos := Pos(FieldPrefix, LowerRule);
  if StartPos = 0 then
    Exit;
  Rest := Copy(LowerRule, StartPos + Length(FieldPrefix), Length(LowerRule));
  EndPos := Pos('|', Rest);
  if EndPos > 0 then
    Result := Copy(Rest, 1, EndPos - 1)
  else
    Result := Rest;
end;

function MatchesFirewallDisplayNameForGroup(const DisplayName, GroupName: String): Boolean;
var
  LowerName, AppPrefix: String;
begin
  Result := False;
  if DisplayName = '' then
    Exit;
  LowerName := Lowercase(DisplayName);
  AppPrefix := Lowercase(GroupName + ' application (');
  if (Length(LowerName) >= Length(AppPrefix) + 1) and
     (Copy(LowerName, 1, Length(AppPrefix)) = AppPrefix) and
     (LowerName[Length(LowerName)] = ')') then
  begin
    Result := True;
    Exit;
  end;
  if StartsWithText(LowerName, GroupName + ' udp ') or
     StartsWithText(LowerName, GroupName + ' tcp ') then
    Result := True;
end;

function HasAnyFirewallRule: Boolean;
var
  Names: TArrayOfString;
  I: Integer;
  Raw, Lower, DisplayName, Exe, AppToken, EmbedAppToken: String;
begin
  Result := False;
  if not RegGetValueNames(HKEY_LOCAL_MACHINE, FirewallRulesRegKey, Names) then
    Exit;
  Exe := RemoveBackslashUnlessRoot(ExpandConstant('{app}')) + '\@AppName@.exe';
  AppToken := Lowercase('|app=' + Exe + '|');
  EmbedAppToken := Lowercase('|embedctxt=@AppName@|');
  for I := 0 to GetArrayLength(Names) - 1 do
  begin
    if IsExactFirewallRuleNameForGroup(Names[I], '@AppName@') or
       IsExactFirewallRuleNameForGroup(Names[I], 'SlimeVR-Rust') then
    begin
      Result := True;
      Exit;
    end;
    if RegQueryStringValue(HKEY_LOCAL_MACHINE, FirewallRulesRegKey, Names[I], Raw) then
    begin
      Lower := Lowercase('|' + Raw + '|');
      DisplayName := ExtractFirewallField(Lower, '|name=');
      if (Pos(AppToken, Lower) > 0) or
         (Pos(EmbedAppToken, Lower) > 0) or
         (Pos('|embedctxt=slimevr-rust|', Lower) > 0) or
         MatchesFirewallDisplayNameForGroup(DisplayName, '@AppName@') or
         MatchesFirewallDisplayNameForGroup(DisplayName, 'SlimeVR-Rust') then
      begin
        Result := True;
        Exit;
      end;
    end;
  end;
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

function HasCommandLineSwitch(const SwitchText: String): Boolean;
var
  I: Integer;
begin
  Result := False;
  for I := 1 to ParamCount do
  begin
    if CompareText(ParamStr(I), SwitchText) = 0 then
    begin
      Result := True;
      Exit;
    end;
  end;
end;

function HasNoCloseApplicationsSwitch: Boolean;
begin
  Result := HasCommandLineSwitch('/NOCLOSEAPPLICATIONS');
end;

function ShouldRemoveFirewallRules: Boolean;
begin
  Result := RemoveFirewallRules;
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
    begin
      GetWindowThreadProcessId(Wnds[I], Pid);
      Log('Sending WM_ENDSESSION to PID ' + IntToStr(Pid) + '.');
      SendMessageTimeoutW(Wnds[I], WM_ENDSESSION, 1, ENDSESSION_CLOSEAPP, SMTO_ABORTIFHUNG, 5000, Res);
    end;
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
        Log('Force terminating PID ' + String(Proc.ProcessId) + ': ' + FullPath);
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
  if IsUpgrade and (not IsAppUpdate) and (not HasNoCloseApplicationsSwitch) then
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

function IsAsciiLetter(const Ch: Char): Boolean;
begin
  Result := ((Ch >= 'A') and (Ch <= 'Z')) or ((Ch >= 'a') and (Ch <= 'z'));
end;

function IsAsciiDigit(const Ch: Char): Boolean;
begin
  Result := (Ch >= '0') and (Ch <= '9');
end;

function IsAsciiHexDigit(const Ch: Char): Boolean;
begin
  Result := IsAsciiDigit(Ch) or ((Ch >= 'A') and (Ch <= 'F')) or ((Ch >= 'a') and (Ch <= 'f'));
end;

function IsRootedAbsoluteWindowsPath(const Path: String): Boolean;
var
  Clean, Rest: String;
  SlashPos: Integer;
begin
  Result := False;
  Clean := Trim(Path);
  if Clean = '' then
    Exit;
  StringChangeEx(Clean, '/', '\', True);
  if (Length(Clean) >= 3) and IsAsciiLetter(Clean[1]) and (Copy(Clean, 2, 2) = ':\') then
  begin
    Result := True;
    Exit;
  end;
  if (Length(Clean) >= 5) and (Copy(Clean, 1, 2) = '\\') then
  begin
    Rest := Copy(Clean, 3, Length(Clean) - 2);
    if (Rest[1] = '\') or (Rest[1] = '.') or (Rest[1] = '?') then
      Exit;
    SlashPos := Pos('\', Rest);
    if (SlashPos > 1) and (SlashPos < Length(Rest)) and (Rest[SlashPos + 1] <> '\') then
      Result := True;
  end;
end;

function NormalizeAbsoluteDir(const Path: String): String;
var
  Clean: String;
begin
  Clean := Trim(Path);
  if not IsRootedAbsoluteWindowsPath(Clean) then
  begin
    Result := '';
    Exit;
  end;
  StringChangeEx(Clean, '/', '\', True);
  Result := RemoveBackslashUnlessRoot(ExpandFileName(Clean));
end;

procedure ResolveConfigDirDetails(var ConfigDir: String; var IsCustomOverride, IsValidOverride: Boolean);
var
  EnvDir: String;
begin
  EnvDir := Trim(GetEnv('DANGOFBT_CONFIG_DIR'));
  if EnvDir = '' then
    EnvDir := Trim(GetEnv('SLIMEVR_CONFIG_DIR'));
  if EnvDir <> '' then
  begin
    IsCustomOverride := True;
    StringChangeEx(EnvDir, '/', '\', True);
    if not IsRootedAbsoluteWindowsPath(EnvDir) then
    begin
      Log('Rejecting non-absolute config directory override (must be a rooted drive or UNC path): ' + EnvDir);
      ConfigDir := EnvDir;
      IsValidOverride := False;
      Exit;
    end;
    ConfigDir := RemoveBackslashUnlessRoot(ExpandFileName(EnvDir));
    IsValidOverride := True;
    Exit;
  end;
  IsCustomOverride := False;
  IsValidOverride := True;
  ConfigDir := RemoveBackslashUnlessRoot(ExpandConstant('{userappdata}\@ConfigDirName@'));
end;

function ResolveConfigDir: String;
var
  IsCustom, IsValid: Boolean;
begin
  ResolveConfigDirDetails(Result, IsCustom, IsValid);
  if not IsValid then
    Result := RemoveBackslashUnlessRoot(ExpandConstant('{userappdata}\@ConfigDirName@'));
end;

function MatchesProtectedDir(const CleanPath, Candidate: String): Boolean;
var
  NormCand: String;
begin
  Result := False;
  if Candidate = '' then
    Exit;
  NormCand := NormalizeAbsoluteDir(Candidate);
  if NormCand <> '' then
    Result := CompareText(CleanPath, NormCand) = 0;
end;

function MatchesProtectedConst(const CleanPath, ConstExpr: String): Boolean;
var
  Expanded: String;
begin
  Result := False;
  try
    Expanded := ExpandConstant(ConstExpr);
  except
    Exit;
  end;
  Result := MatchesProtectedDir(CleanPath, Expanded);
end;

function IsProtectedSystemOrUserDir(const Clean: String): Boolean;
begin
  Result :=
    MatchesProtectedDir(Clean, GetEnv('USERPROFILE')) or
    MatchesProtectedConst(Clean, '{userappdata}') or
    MatchesProtectedDir(Clean, GetEnv('APPDATA')) or
    MatchesProtectedConst(Clean, '{localappdata}') or
    MatchesProtectedDir(Clean, GetEnv('LOCALAPPDATA')) or
    MatchesProtectedConst(Clean, '{userdesktop}') or
    MatchesProtectedConst(Clean, '{commondesktop}') or
    MatchesProtectedConst(Clean, '{userdocs}') or
    MatchesProtectedConst(Clean, '{commondocs}') or
    MatchesProtectedConst(Clean, '{userfavorites}') or
    MatchesProtectedConst(Clean, '{userprograms}') or
    MatchesProtectedConst(Clean, '{commonprograms}') or
    MatchesProtectedConst(Clean, '{userstartmenu}') or
    MatchesProtectedConst(Clean, '{commonstartmenu}') or
    MatchesProtectedConst(Clean, '{win}') or
    MatchesProtectedDir(Clean, GetEnv('WINDIR')) or
    MatchesProtectedDir(Clean, GetEnv('SystemRoot')) or
    MatchesProtectedConst(Clean, '{sys}') or
    MatchesProtectedConst(Clean, '{syswow64}') or
    MatchesProtectedConst(Clean, '{commonpf}') or
    MatchesProtectedConst(Clean, '{commonpf32}') or
    MatchesProtectedConst(Clean, '{commonpf64}') or
    MatchesProtectedConst(Clean, '{autopf}') or
    MatchesProtectedConst(Clean, '{userpf}') or
    MatchesProtectedDir(Clean, GetEnv('ProgramFiles')) or
    MatchesProtectedDir(Clean, GetEnv('ProgramFiles(x86)')) or
    MatchesProtectedDir(Clean, GetEnv('ProgramW6432')) or
    MatchesProtectedConst(Clean, '{commonappdata}') or
    MatchesProtectedDir(Clean, GetEnv('ProgramData')) or
    MatchesProtectedConst(Clean, '{tmp}') or
    MatchesProtectedDir(Clean, GetEnv('TEMP')) or
    MatchesProtectedDir(Clean, GetEnv('TMP')) or
    MatchesProtectedConst(Clean, '{app}');
end;

function HasDangoFbtConfigMarkers(const Dir: String): Boolean;
var
  Base: String;
begin
  Base := RemoveBackslashUnlessRoot(Dir);
  Result :=
    FileExists(Base + '\global.json') or
    FileExists(Base + '\devices.json') or
    FileExists(Base + '\ui_preferences.json') or
    FileExists(Base + '\overlay.json') or
    FileExists(Base + '\vrconfig.yml') or
    FileExists(Base + '\recording_history.json') or
    FileExists(Base + '\steamvr-app.vrmanifest') or
    DirExists(Base + '\settings') or
    DirExists(Base + '\user') or
    DirExists(Base + '\vrm_models') or
    DirExists(Base + '\updates');
end;

function IsSafePurgeDir(const Dir: String; const IsCustomOverride: Boolean): Boolean;
var
  Clean, Rest: String;
  SlashPos: Integer;
begin
  Result := False;
  Clean := NormalizeAbsoluteDir(Dir);
  if Length(Clean) <= 3 then
    Exit;
  if Copy(Clean, 2, 2) = ':\' then
    Result := True
  else if Copy(Clean, 1, 2) = '\\' then
  begin
    Rest := Copy(Clean, 3, Length(Clean) - 2);
    SlashPos := Pos('\', Rest);
    if SlashPos > 1 then
    begin
      Rest := Copy(Rest, SlashPos + 1, Length(Rest) - SlashPos);
      SlashPos := Pos('\', Rest);
      if (SlashPos > 1) and (SlashPos < Length(Rest)) then
        Result := True;
    end;
  end;
  if not Result then
    Exit;
  if IsProtectedSystemOrUserDir(Clean) then
  begin
    Result := False;
    Exit;
  end;
  if IsCustomOverride and (not HasDangoFbtConfigMarkers(Clean)) then
    Result := False;
end;

procedure GetPurgeTargetDirs(var Dirs: TArrayOfString; var IsCustom: TBoolArray);
var
  ConfigDir, DefaultConfigDir, RoamingAppDir, LocalAppDir: String;
  ConfigIsCustom, ConfigIsValid, TreatAsCustom: Boolean;
  Count: Integer;
begin
  ResolveConfigDirDetails(ConfigDir, ConfigIsCustom, ConfigIsValid);
  DefaultConfigDir := RemoveBackslashUnlessRoot(ExpandConstant('{userappdata}\@ConfigDirName@'));
  RoamingAppDir := RemoveBackslashUnlessRoot(ExpandConstant('{userappdata}\@AppId@'));
  LocalAppDir := RemoveBackslashUnlessRoot(ExpandConstant('{localappdata}\@AppId@'));

  TreatAsCustom := ConfigIsCustom and
    ((not ConfigIsValid) or
     ((CompareText(ConfigDir, DefaultConfigDir) <> 0) and
      (CompareText(ConfigDir, RoamingAppDir) <> 0) and
      (CompareText(ConfigDir, LocalAppDir) <> 0)));

  SetArrayLength(Dirs, 1);
  SetArrayLength(IsCustom, 1);
  Dirs[0] := ConfigDir;
  IsCustom[0] := TreatAsCustom;
  Count := 1;
  if (not ConfigIsValid) or (CompareText(RoamingAppDir, ConfigDir) <> 0) then
  begin
    SetArrayLength(Dirs, Count + 1);
    SetArrayLength(IsCustom, Count + 1);
    Dirs[Count] := RoamingAppDir;
    IsCustom[Count] := False;
    Count := Count + 1;
  end;
  if ((not ConfigIsValid) or (CompareText(LocalAppDir, ConfigDir) <> 0)) and
     (CompareText(LocalAppDir, RoamingAppDir) <> 0) then
  begin
    SetArrayLength(Dirs, Count + 1);
    SetArrayLength(IsCustom, Count + 1);
    Dirs[Count] := LocalAppDir;
    IsCustom[Count] := False;
  end;
end;

function GetPurgeTargetSummary: String;
var
  Dirs: TArrayOfString;
  IsCustom: TBoolArray;
  I: Integer;
begin
  GetPurgeTargetDirs(Dirs, IsCustom);
  Result := '';
  for I := 0 to GetArrayLength(Dirs) - 1 do
  begin
    if not IsSafePurgeDir(Dirs[I], IsCustom[I]) then
      Continue;
    if Result <> '' then
      Result := Result + #13#10;
    Result := Result + Dirs[I];
  end;
end;

function ShowUninstallOptionsDialog: Boolean;
var
  Form: TSetupForm;
  IntroLabel, PurgeHintLabel, FirewallHintLabel: TNewStaticText;
  PurgeCheckBox, FirewallCheckBox: TNewCheckBox;
  ContinueButton, CancelButton: TNewButton;
  ShowFirewallOption: Boolean;
  Margin, ContentWidth, TopY, BtnWidth: Integer;
  PurgeSummary: String;
begin
  Result := False;
  ShowFirewallOption := HasAnyFirewallRule;
  PurgeSummary := GetPurgeTargetSummary;

#if VER >= 0x06060000
  Form := CreateCustomForm(480, 260, False, True);
#else
  Form := CreateCustomForm();
  Form.ClientWidth := ScaleX(480);
  Form.ClientHeight := ScaleY(260);
#endif
  try
    Form.Caption := CustomMessage('UninstallOptionsTitle');
    Form.BorderStyle := bsDialog;

    Margin := ScaleX(16);
    ContentWidth := Form.ClientWidth - (Margin * 2);
    TopY := ScaleY(16);

    IntroLabel := TNewStaticText.Create(Form);
    IntroLabel.AutoSize := False;
    IntroLabel.Left := Margin;
    IntroLabel.Top := TopY;
    IntroLabel.Width := ContentWidth;
    IntroLabel.WordWrap := True;
    IntroLabel.ShowAccelChar := False;
    IntroLabel.Caption := CustomMessage('UninstallOptionsDesc');
    IntroLabel.Parent := Form;
    IntroLabel.AdjustHeight;
    TopY := IntroLabel.Top + IntroLabel.Height + ScaleY(14);

    PurgeCheckBox := TNewCheckBox.Create(Form);
    PurgeCheckBox.Left := Margin;
    PurgeCheckBox.Top := TopY;
    PurgeCheckBox.Width := ContentWidth;
    PurgeCheckBox.Height := ScaleY(22);
    PurgeCheckBox.Caption := CustomMessage('UninstallPurgeDataLabel');
    PurgeCheckBox.Checked := RemoveUserData;
    PurgeCheckBox.Parent := Form;
    TopY := PurgeCheckBox.Top + PurgeCheckBox.Height + ScaleY(4);

    PurgeHintLabel := TNewStaticText.Create(Form);
    PurgeHintLabel.AutoSize := False;
    PurgeHintLabel.Left := Margin + ScaleX(20);
    PurgeHintLabel.Top := TopY;
    PurgeHintLabel.Width := ContentWidth - ScaleX(20);
    PurgeHintLabel.WordWrap := True;
    PurgeHintLabel.ShowAccelChar := False;
    PurgeHintLabel.Caption := CustomMessage('UninstallPurgeDataHint') + #13#10 + PurgeSummary;
    PurgeHintLabel.Parent := Form;
    PurgeHintLabel.AdjustHeight;
    TopY := PurgeHintLabel.Top + PurgeHintLabel.Height + ScaleY(12);

    if ShowFirewallOption then
    begin
      FirewallCheckBox := TNewCheckBox.Create(Form);
      FirewallCheckBox.Left := Margin;
      FirewallCheckBox.Top := TopY;
      FirewallCheckBox.Width := ContentWidth;
      FirewallCheckBox.Height := ScaleY(22);
      FirewallCheckBox.Caption := CustomMessage('UninstallRemoveFirewallLabel');
      FirewallCheckBox.Checked := RemoveFirewallRules;
      FirewallCheckBox.Parent := Form;
      TopY := FirewallCheckBox.Top + FirewallCheckBox.Height + ScaleY(4);

      FirewallHintLabel := TNewStaticText.Create(Form);
      FirewallHintLabel.AutoSize := False;
      FirewallHintLabel.Left := Margin + ScaleX(20);
      FirewallHintLabel.Top := TopY;
      FirewallHintLabel.Width := ContentWidth - ScaleX(20);
      FirewallHintLabel.WordWrap := True;
      FirewallHintLabel.ShowAccelChar := False;
      FirewallHintLabel.Caption := CustomMessage('UninstallRemoveFirewallHint');
      FirewallHintLabel.Parent := Form;
      FirewallHintLabel.AdjustHeight;
      TopY := FirewallHintLabel.Top + FirewallHintLabel.Height + ScaleY(12);
    end;

    ContinueButton := TNewButton.Create(Form);
    ContinueButton.Parent := Form;
    ContinueButton.Caption := CustomMessage('UninstallContinueButton');
    ContinueButton.Height := ScaleY(25);
    ContinueButton.ModalResult := mrOk;
    ContinueButton.Default := True;

    CancelButton := TNewButton.Create(Form);
    CancelButton.Parent := Form;
    CancelButton.Caption := SetupMessage(msgButtonCancel);
    CancelButton.Height := ScaleY(25);
    CancelButton.ModalResult := mrCancel;
    CancelButton.Cancel := True;

    BtnWidth := Form.CalculateButtonWidth([ContinueButton.Caption, CancelButton.Caption]);
    ContinueButton.Width := BtnWidth;
    CancelButton.Width := BtnWidth;
    CancelButton.Left := Form.ClientWidth - Margin - BtnWidth;
    ContinueButton.Left := CancelButton.Left - ScaleX(8) - BtnWidth;
    ContinueButton.Top := TopY + ScaleY(6);
    CancelButton.Top := ContinueButton.Top;

    Form.ClientHeight := CancelButton.Top + CancelButton.Height + ScaleY(16);
    Form.ActiveControl := ContinueButton;
#if VER >= 0x06060000
    Form.FlipAndCenterIfNeeded(True, UninstallProgressForm, False);
#else
    Form.FlipSizeAndCenterIfNeeded(True, UninstallProgressForm, False);
#endif

    while True do
    begin
      if Form.ShowModal() <> mrOk then
      begin
        Result := False;
        Exit;
      end;

      if PurgeCheckBox.Checked then
      begin
        if SuppressibleMsgBox(
          CustomMessage('UninstallPurgeConfirm') + #13#10#13#10 + PurgeSummary,
          mbConfirmation, MB_YESNO or MB_DEFBUTTON2, IDNO) <> IDYES then
        begin
          PurgeCheckBox.Checked := False;
          Continue;
        end;
      end;

      RemoveUserData := PurgeCheckBox.Checked;
      if ShowFirewallOption then
        RemoveFirewallRules := FirewallCheckBox.Checked;
      Result := True;
      Exit;
    end;
  finally
    Form.Free();
  end;
end;

procedure CleanupUninstallRegistry;
var
  Command, Exe: String;
begin
  RegDeleteKeyIncludingSubkeys(HKEY_CURRENT_USER, 'Software\Classes\AppUserModelId\@AppId@');
  RegDeleteKeyIncludingSubkeys(HKEY_CURRENT_USER, 'Software\Classes\CLSID\{E89FED85-DF22-40E5-A51F-08040DD5DDC7}');
  if RegQueryStringValue(HKEY_CURRENT_USER, 'Software\Microsoft\Windows\CurrentVersion\Run', '@AppId@', Command) then
  begin
    Exe := AddBackslash(ExpandConstant('{app}')) + '@AppName@.exe';
    if (CompareText(NshProgram(Command), Exe) = 0)
      or (CompareText(NshProgram(NshExpand(Command)), Exe) = 0) then
      RegDeleteValue(HKEY_CURRENT_USER, 'Software\Microsoft\Windows\CurrentVersion\Run', '@AppId@');
  end;
end;

procedure UnregisterSteamVrDriver;
var
  DriverScript, AppExe, ConfigDir, PowerShellExe, Params: String;
  ConfigIsCustom, ConfigIsValid: Boolean;
  ErrorCode: Integer;
begin
  DriverScript := AddBackslash(ExpandConstant('{app}')) + 'steamvr-driver.ps1';
  if not FileExists(DriverScript) then
  begin
    Log('SteamVR driver script not found; skipping SteamVR uninstall cleanup: ' + DriverScript);
    Exit;
  end;
  AppExe := RemoveBackslashUnlessRoot(ExpandConstant('{app}')) + '\@AppName@.exe';
  ResolveConfigDirDetails(ConfigDir, ConfigIsCustom, ConfigIsValid);
  if not ConfigIsValid then
  begin
    Log('Falling back to default config directory for SteamVR uninstall cleanup due to invalid override: ' + ConfigDir);
    ConfigDir := RemoveBackslashUnlessRoot(ExpandConstant('{userappdata}\@ConfigDirName@'));
  end;
  if (Length(ConfigDir) > 0) and (ConfigDir[Length(ConfigDir)] = '\') then
    ConfigDir := ConfigDir + '\';
  PowerShellExe := ExpandConstant('{sys}\WindowsPowerShell\v1.0\powershell.exe');
  if not FileExists(PowerShellExe) then
    PowerShellExe := 'powershell.exe';
  Params := '-NoLogo -NoProfile -NonInteractive -ExecutionPolicy Bypass -WindowStyle Hidden -File "' +
    DriverScript + '" -Action uninstall -TargetExe "' + AppExe + '" -ConfigDir "' + ConfigDir + '"';
  if not Exec(PowerShellExe, Params, '', SW_HIDE, ewWaitUntilTerminated, ErrorCode) then
    Log('Failed to launch SteamVR uninstall cleanup (ErrorCode=' + IntToStr(ErrorCode) + '): ' + SysErrorMessage(ErrorCode))
  else if ErrorCode <> 0 then
    Log('SteamVR uninstall cleanup exited with code ' + IntToStr(ErrorCode));
end;

procedure RemoveInstalledFirewallRules;
var
  FirewallScript, PowerShellExe, Params: String;
  ErrorCode: Integer;
begin
  if not HasAnyFirewallRule then
  begin
    Log('No matching firewall rules found; skipping elevated firewall removal.');
    Exit;
  end;
  FirewallScript := AddBackslash(ExpandConstant('{app}')) + 'tools\windows-firewall.ps1';
  if not FileExists(FirewallScript) then
  begin
    Log('Firewall script not found; skipping firewall rule removal: ' + FirewallScript);
    Exit;
  end;
  PowerShellExe := ExpandConstant('{sys}\WindowsPowerShell\v1.0\powershell.exe');
  if not FileExists(PowerShellExe) then
    PowerShellExe := 'powershell.exe';
  Params := '-NoLogo -NoProfile -NonInteractive -ExecutionPolicy Bypass -WindowStyle Hidden -File "' +
    FirewallScript + '" -Action remove -AppExe "' +
    RemoveBackslashUnlessRoot(ExpandConstant('{app}')) + '\@AppName@.exe" -GroupName "@AppName@" -NoElevate';
  if not ShellExec('runas', PowerShellExe, Params, '', SW_HIDE, ewWaitUntilTerminated, ErrorCode) then
  begin
    Log('Windows Firewall rule removal was cancelled or failed to launch (ErrorCode=' + IntToStr(ErrorCode) + '): ' + SysErrorMessage(ErrorCode));
    Exit;
  end;
  if HasAnyFirewallRule then
  begin
    Log('Firewall removal command finished, but matching firewall rules remain.');
    if not UninstallSilent then
      SuppressibleMsgBox(
        'Windows Firewall rule removal finished, but matching @AppName@ firewall rules remain. You can remove them manually in Windows Defender Firewall.',
        mbInformation, MB_OK, IDOK);
  end
  else
    Log('Windows Firewall rule removal completed; no matching rules remain.');
end;

procedure TryDeleteFileLogged(const Path: String);
begin
  if FileExists(Path) then
  begin
    if (not DeleteFile(Path)) or FileExists(Path) then
      Log('Failed to delete file during uninstall: ' + Path);
  end;
end;

procedure TryDelTreeLogged(const Dir: String);
begin
  if DirExists(Dir) then
  begin
    if (not DelTree(Dir, True, True, True)) or DirExists(Dir) then
      Log('Failed to remove directory during uninstall: ' + Dir);
  end;
end;

function IsReparsePoint(const Path: String): Boolean;
var
  Clean: String;
  Attr: DWORD;
begin
  Result := False;
  Clean := RemoveBackslashUnlessRoot(Trim(Path));
  if Clean = '' then
    Exit;
  Attr := GetFileAttributesW(Clean);
  Result := (Attr <> INVALID_FILE_ATTRIBUTES) and ((Attr and FILE_ATTR_REPARSE_POINT) <> 0);
end;

function ContainsReparsePoint(const Dir: String): Boolean;
var
  Clean, ChildPath: String;
  FindRec: TFindRec;
begin
  Clean := RemoveBackslashUnlessRoot(Trim(Dir));
  if IsReparsePoint(Clean) then
  begin
    Result := True;
    Exit;
  end;
  Result := False;
  if FindFirst(Clean + '\*', FindRec) then
  begin
    try
      repeat
        if (FindRec.Name <> '.') and (FindRec.Name <> '..') then
        begin
          ChildPath := Clean + '\' + FindRec.Name;
          if ((FindRec.Attributes and FILE_ATTR_REPARSE_POINT) <> 0) or IsReparsePoint(ChildPath) then
          begin
            Result := True;
            Break;
          end;
          if (FindRec.Attributes and FILE_ATTRIBUTE_DIRECTORY) <> 0 then
          begin
            if ContainsReparsePoint(ChildPath) then
            begin
              Result := True;
              Break;
            end;
          end;
        end;
      until not FindNext(FindRec);
    finally
      FindClose(FindRec);
    end;
  end;
end;

function IsBuildIdChar(const Ch: Char): Boolean;
begin
  Result := IsAsciiDigit(Ch) or IsAsciiLetter(Ch) or
    (Ch = '.') or (Ch = '_') or (Ch = '+') or (Ch = '-');
end;

function IsAllBuildIdChars(const Value: String): Boolean;
var
  I: Integer;
begin
  Result := Value <> '';
  for I := 1 to Length(Value) do
  begin
    if not IsBuildIdChar(Value[I]) then
    begin
      Result := False;
      Exit;
    end;
  end;
end;

function IsAllHexChars(const Value: String): Boolean;
var
  I: Integer;
begin
  Result := Value <> '';
  for I := 1 to Length(Value) do
  begin
    if not IsAsciiHexDigit(Value[I]) then
    begin
      Result := False;
      Exit;
    end;
  end;
end;

function IsValidCurrentBuildToken(const Value: String): Boolean;
begin
  Result := (Value <> '') and (Value <> '.') and (Value <> '..') and
    (IsAsciiLetter(Value[1]) or IsAsciiDigit(Value[1]) or (Value[1] = '_') or (Value[1] = '+') or (Value[1] = '-')) and
    IsAllBuildIdChars(Value);
end;

function IsManagedDriverBuildDirName(const Name, CurrentBuild: String): Boolean;
var
  Suffix: String;
begin
  Result := False;
  if (Name = '') or (Name = '.') or (Name = '..') then
    Exit;
  if (CurrentBuild <> '') and (CompareText(Name, CurrentBuild) = 0) then
  begin
    Result := True;
    Exit;
  end;
  if IsAsciiDigit(Name[1]) and IsAllBuildIdChars(Name) then
  begin
    Result := True;
    Exit;
  end;
  if StartsWithText(Name, 'build-') and (Length(Name) > 6) then
  begin
    Suffix := Copy(Name, 7, Length(Name) - 6);
    if IsAllHexChars(Suffix) or (IsAsciiDigit(Suffix[1]) and IsAllBuildIdChars(Suffix)) then
      Result := True;
  end;
end;

procedure TryDeleteManagedDriverSubdir(const DriverDir: String; var ManagedDeleted: Boolean);
var
  ManifestPath: String;
begin
  if not DirExists(DriverDir) then
    Exit;
  if IsReparsePoint(DriverDir) then
  begin
    Log('Refusing to delete reparse point driver directory: ' + DriverDir);
    Exit;
  end;
  ManifestPath := DriverDir + '\driver.vrdrivermanifest';
  if FileExists(ManifestPath) and IsReparsePoint(ManifestPath) then
  begin
    Log('Refusing to delete driver directory with reparse point manifest: ' + DriverDir);
    Exit;
  end;
  if ContainsReparsePoint(DriverDir) then
  begin
    Log('Refusing to delete driver directory containing a reparse point: ' + DriverDir);
    Exit;
  end;
  ManagedDeleted := True;
  TryDelTreeLogged(DriverDir);
end;

procedure CleanupManagedDriverDir;
var
  AppDir, DriversDir, BuildDir, CurrentBuild: String;
  CurrentBuildRaw: AnsiString;
  FindRec: TFindRec;
  BuildDirs: TArrayOfString;
  I, Count: Integer;
  HadManagedChild, DummyDeleted: Boolean;
begin
  AppDir := RemoveBackslashUnlessRoot(ExpandConstant('{app}'));
  DriversDir := AddBackslash(AppDir) + 'drivers';
  if DirExists(DriversDir) then
  begin
    if IsReparsePoint(DriversDir) then
    begin
      Log('Refusing to traverse or delete reparse point drivers directory: ' + DriversDir);
    end
    else
    begin
      CurrentBuild := '';
      if FileExists(DriversDir + '\current.txt') and (not IsReparsePoint(DriversDir + '\current.txt')) then
      begin
        if LoadStringFromFile(DriversDir + '\current.txt', CurrentBuildRaw) then
        begin
          CurrentBuild := Trim(String(CurrentBuildRaw));
          if not IsValidCurrentBuildToken(CurrentBuild) then
          begin
            Log('Ignoring invalid driver build token in current.txt: ' + CurrentBuild);
            CurrentBuild := '';
          end;
        end;
      end;

      if not IsReparsePoint(DriversDir + '\current.txt') then
        TryDeleteFileLogged(DriversDir + '\current.txt');
      if not IsReparsePoint(DriversDir + '\keep') then
        TryDeleteFileLogged(DriversDir + '\keep');
      if not IsReparsePoint(DriversDir + '\install.pending') then
        TryDeleteFileLogged(DriversDir + '\install.pending');

      DummyDeleted := False;
      TryDeleteManagedDriverSubdir(DriversDir + '\@DriverId@', DummyDeleted);
      if CompareText('@DriverId@', 'slimevr_rust') <> 0 then
        TryDeleteManagedDriverSubdir(DriversDir + '\slimevr_rust', DummyDeleted);

      SetArrayLength(BuildDirs, 0);
      Count := 0;
      if FindFirst(DriversDir + '\*', FindRec) then
      begin
        try
          repeat
            if (FindRec.Name <> '.') and (FindRec.Name <> '..') and
               ((FindRec.Attributes and FILE_ATTRIBUTE_DIRECTORY) <> 0) then
            begin
              BuildDir := DriversDir + '\' + FindRec.Name;
              if ((FindRec.Attributes and FILE_ATTR_REPARSE_POINT) <> 0) or IsReparsePoint(BuildDir) then
                Log('Refusing to traverse reparse point under drivers directory: ' + BuildDir)
              else if not IsManagedDriverBuildDirName(FindRec.Name, CurrentBuild) then
                Log('Preserving unrecognized directory under drivers: ' + BuildDir)
              else
              begin
                SetArrayLength(BuildDirs, Count + 1);
                BuildDirs[Count] := BuildDir;
                Count := Count + 1;
              end;
            end;
          until not FindNext(FindRec);
        finally
          FindClose(FindRec);
        end;
      end;

      for I := 0 to Count - 1 do
      begin
        BuildDir := BuildDirs[I];
        HadManagedChild := False;
        TryDeleteManagedDriverSubdir(BuildDir + '\@DriverId@', HadManagedChild);
        if CompareText('@DriverId@', 'slimevr_rust') <> 0 then
          TryDeleteManagedDriverSubdir(BuildDir + '\slimevr_rust', HadManagedChild);
        if HadManagedChild and DirExists(BuildDir) and (not IsReparsePoint(BuildDir)) then
        begin
          if not RemoveDir(BuildDir) then
            Log('Preserved non-empty driver build directory: ' + BuildDir);
        end;
      end;

      if DirExists(DriversDir) and (not IsReparsePoint(DriversDir)) and (not RemoveDir(DriversDir)) then
        Log('Preserved non-empty drivers directory: ' + DriversDir);
    end;
  end;

  if DirExists(AppDir) and (not IsReparsePoint(AppDir)) and (not RemoveDir(AppDir)) then
    Log('Preserved non-empty application directory: ' + AppDir);
end;

procedure TryDeleteMatchingFilesLogged(const Dir, Pattern: String);
var
  FindRec: TFindRec;
  MatchedFiles: TArrayOfString;
  I, Count: Integer;
begin
  SetArrayLength(MatchedFiles, 0);
  Count := 0;
  if FindFirst(Dir + '\' + Pattern, FindRec) then
  begin
    try
      repeat
        if ((FindRec.Attributes and FILE_ATTRIBUTE_DIRECTORY) = 0) and
           ((FindRec.Attributes and FILE_ATTR_REPARSE_POINT) = 0) then
        begin
          SetArrayLength(MatchedFiles, Count + 1);
          MatchedFiles[Count] := Dir + '\' + FindRec.Name;
          Count := Count + 1;
        end;
      until not FindNext(FindRec);
    finally
      FindClose(FindRec);
    end;
  end;
  for I := 0 to Count - 1 do
    TryDeleteFileLogged(MatchedFiles[I]);
end;

procedure CleanupNshUpdatesDir(const NshUpdatesDir: String; const IncludeAppUpdateArtifacts: Boolean);
begin
  if not DirExists(NshUpdatesDir) then
    Exit;
  if IsReparsePoint(NshUpdatesDir) then
  begin
    Log('Refusing to traverse reparse point NSH updates directory: ' + NshUpdatesDir);
    Exit;
  end;
  if IncludeAppUpdateArtifacts then
  begin
    TryDelTreeLogged(NshUpdatesDir + '\staging');
    TryDeleteFileLogged(NshUpdatesDir + '\last-update-error.log');
  end;
  if not IsReparsePoint(NshUpdatesDir + '\packages') then
    TryDelTreeLogged(NshUpdatesDir + '\packages');
  TryDeleteFileLogged(NshUpdatesDir + '\current.nshpkg');
  TryDeleteFileLogged(NshUpdatesDir + '\next.nshpkg');
  TryDeleteFileLogged(NshUpdatesDir + '\trying.nshpkg');
  TryDeleteFileLogged(NshUpdatesDir + '\next.nshpkg.part');
  TryDeleteFileLogged(NshUpdatesDir + '\lock');

  TryDeleteMatchingFilesLogged(NshUpdatesDir, 'trying-*.nshpkg');
  TryDeleteMatchingFilesLogged(NshUpdatesDir, 'trying-*.nshpkg.part');
  TryDeleteMatchingFilesLogged(NshUpdatesDir, 'current-*.nshpkg.part');
  TryDeleteMatchingFilesLogged(NshUpdatesDir, 'next-*.nshpkg.part*');
  TryDeleteMatchingFilesLogged(NshUpdatesDir, 'patch-*.nshpatch*');
end;

procedure CurStepChanged(CurStep: TSetupStep);
var
  RoamingAppDir: String;
begin
  if CurStep = ssPostInstall then
  begin
    RoamingAppDir := RemoveBackslashUnlessRoot(ExpandConstant('{userappdata}\@AppId@'));
    CleanupNshUpdatesDir(RoamingAppDir + '\updates', False);
  end;
end;

procedure CleanupTransientUninstallData;
var
  ConfigDir, DefaultConfigDir, RoamingAppDir, LocalAppDir, NshUpdatesDir: String;
  ConfigIsCustom, ConfigIsValid, TreatAsCustom, OverlapsRoamingAppDir: Boolean;
begin
  ResolveConfigDirDetails(ConfigDir, ConfigIsCustom, ConfigIsValid);
  DefaultConfigDir := RemoveBackslashUnlessRoot(ExpandConstant('{userappdata}\@ConfigDirName@'));
  RoamingAppDir := RemoveBackslashUnlessRoot(ExpandConstant('{userappdata}\@AppId@'));
  LocalAppDir := RemoveBackslashUnlessRoot(ExpandConstant('{localappdata}\@AppId@'));
  NshUpdatesDir := RoamingAppDir + '\updates';

  OverlapsRoamingAppDir := ConfigIsValid and (CompareText(ConfigDir, RoamingAppDir) = 0);
  TreatAsCustom := ConfigIsCustom and
    ((not ConfigIsValid) or
     ((CompareText(ConfigDir, DefaultConfigDir) <> 0) and
      (not OverlapsRoamingAppDir) and
      (CompareText(ConfigDir, LocalAppDir) <> 0)));

  if ConfigIsValid and IsSafePurgeDir(ConfigDir, TreatAsCustom) then
  begin
    if not OverlapsRoamingAppDir then
      TryDelTreeLogged(ConfigDir + '\updates');
    TryDelTreeLogged(ConfigDir + '\bindings-provider');
    TryDeleteFileLogged(ConfigDir + '\session_handoff.json');
    TryDeleteFileLogged(ConfigDir + '\announcements-cache.json');
  end
  else
    Log('Skipping transient config cleanup for unsafe or unverified config directory: ' + ConfigDir);

  CleanupNshUpdatesDir(NshUpdatesDir, OverlapsRoamingAppDir);
end;

procedure CleanupUserData;
var
  Targets: TArrayOfString;
  IsCustom: TBoolArray;
  I: Integer;
  TargetDir, RefusedDirs, FailedDirs: String;
begin
  GetPurgeTargetDirs(Targets, IsCustom);
  RefusedDirs := '';
  FailedDirs := '';
  for I := 0 to GetArrayLength(Targets) - 1 do
  begin
    TargetDir := Targets[I];
    if not IsSafePurgeDir(TargetDir, IsCustom[I]) then
    begin
      Log('Refused to purge unsafe or unverified directory: ' + TargetDir);
      if RefusedDirs <> '' then
        RefusedDirs := RefusedDirs + #13#10;
      RefusedDirs := RefusedDirs + TargetDir;
      Continue;
    end;
    if DirExists(TargetDir) then
    begin
      if (not DelTree(TargetDir, True, True, True)) or DirExists(TargetDir) then
      begin
        Log('Failed to completely remove user data directory during purge: ' + TargetDir);
        if FailedDirs <> '' then
          FailedDirs := FailedDirs + #13#10;
        FailedDirs := FailedDirs + TargetDir;
      end;
    end;
  end;

  if RefusedDirs <> '' then
    Log('Skipped unsafe or unverified directories during user data purge:' + #13#10 + RefusedDirs);

  if FailedDirs <> '' then
  begin
    Log('User data purge completed with remaining directories:' + #13#10 + FailedDirs);
    if not UninstallSilent then
      SuppressibleMsgBox(
        'Some @AppName@ user data directories could not be completely removed because files are in use or protected. You may remove them manually:' + #13#10#13#10 + FailedDirs,
        mbError, MB_OK, IDOK);
  end;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usUninstall then
  begin
    RemoveUserData := HasCommandLineSwitch('/PURGEDATA=1');
    RemoveFirewallRules := HasCommandLineSwitch('/REMOVEFIREWALL=1');
    if not UninstallSilent then
    begin
      if not ShowUninstallOptionsDialog then
        Abort;
    end;
    if not HasNoCloseApplicationsSwitch then
      CloseInstalledAppProcesses;
    CleanupUninstallRegistry;
    UnregisterSteamVrDriver;
    if ShouldRemoveFirewallRules then
      RemoveInstalledFirewallRules;
  end
  else if CurUninstallStep = usPostUninstall then
  begin
    CleanupManagedDriverDir;
    CleanupTransientUninstallData;
    if RemoveUserData then
      CleanupUserData;
  end;
end;
