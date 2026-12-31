[Setup]
; Stable Windows identity shared with installed copies. Never use it as the display version.
AppId=KimiTerminalNativeBeta
AppName=Kimi Terminal
AppVersion=2.0.0
#ifdef NumericVersion
VersionInfoVersion={#NumericVersion}
#endif
AppVerName=Kimi Terminal
UninstallDisplayName=Kimi Terminal
DefaultDirName={code:DefaultPath}
DisableDirPage=no
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
SetupIconFile=assets\kimi-terminal.ico
WizardStyle=modern
Compression=lzma2
OutputDir=target\wizard
OutputBaseFilename=Engine
UninstallDisplayIcon={app}\Kimi Terminal.exe

[Languages]
Name: "zhcn"; MessagesFile: "ChineseSimplified.isl"

[Files]
Source: "target\wizard\Farewell.exe"; DestDir: "{app}\maintenance"; Flags: ignoreversion
; The outer wizard extracts its two shared animation resources beside Engine.exe.
Source: "{src}\4.kma"; DestDir: "{app}\maintenance"; Flags: external ignoreversion
Source: "{src}\5.gif"; DestDir: "{app}\maintenance"; Flags: external ignoreversion
Source: "target\release\kimi-terminal.exe"; DestName: "Kimi Terminal.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; DestName: "Kimi-Terminal-LICENSE.txt"; Flags: ignoreversion
Source: "NOTICE.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "THIRD_PARTY_NOTICES.md"; DestDir: "{app}"; Flags: ignoreversion

[InstallDelete]
Type: files; Name: "{app}\kimi-native.exe"
Type: files; Name: "{userprograms}\Kimi Terminal Native Beta.lnk"

[Icons]
Name: "{userprograms}\Kimi Terminal"; Filename: "{app}\Kimi Terminal.exe"; WorkingDir: "{app}"; AppUserModelID: "KimiTerminal.Native.Beta"
Name: "{userdesktop}\Kimi Terminal"; Filename: "{app}\Kimi Terminal.exe"; WorkingDir: "{app}"; AppUserModelID: "KimiTerminal.Native.Beta"

[Code]
function GetDriveType(Root: String): Cardinal;
external 'GetDriveTypeW@kernel32.dll stdcall';

function DefaultPath(Param: String): String;
var
  I: Integer;
  Drive: String;
begin
  Result := ExpandConstant('{localappdata}\Programs\Kimi Terminal');
  for I := 68 to 90 do begin
    Drive := Chr(I) + ':\';
    if GetDriveType(Drive) = 3 then begin
      Result := Drive + 'Kimi Terminal';
      Exit;
    end;
  end;
end;

// Windows Apps and Features invokes the animated confirmation instead of the
// stock Inno confirmation. QuietUninstallString remains available for automation.
const
  UninstallKey = 'Software\Microsoft\Windows\CurrentVersion\Uninstall\KimiTerminalNativeBeta_is1';
var
  ShowFarewell: Boolean;
  FarewellExe: String;
  WizardProcess: THandle;
  CleanupFailed: Boolean;

// The install path is user-selected. Never delete a directory tree or follow
// junctions into downloads, RDP shares, external profiles or custom log paths.
function IsPlainDir(const Folder: String): Boolean;
var
  Entry: TFindRec;
begin
  Result := False;
  if FindFirst(Folder, Entry) then begin
    // FILE_ATTRIBUTE_DIRECTORY, without FILE_ATTRIBUTE_REPARSE_POINT
    Result := (Entry.Attributes and $410) = $10;
    FindClose(Entry);
  end;
end;

procedure RemoveMatches(const Folder, Mask: String);
var
  Entry: TFindRec;
  Path: String;
begin
  if not IsPlainDir(Folder) then Exit;
  if FindFirst(Folder + '\' + Mask, Entry) then begin
    try
      repeat
        if (Entry.Attributes and $410) = 0 then begin
          Path := Folder + '\' + Entry.Name;
          if not DeleteFile(Path) then begin
            Log('Cannot remove Kimi Terminal data: ' + Path);
            CleanupFailed := True;
          end;
        end;
      until not FindNext(Entry);
    finally
      FindClose(Entry);
    end;
  end;
end;

procedure CleanLeaf(const Folder, Mask: String);
begin
  if not IsPlainDir(Folder) then Exit;
  RemoveMatches(Folder, Mask);
  // RemoveDir succeeds only for empty folders, preserving unrelated files.
  RemoveDir(Folder);
end;

procedure CleanScratch(const Folder: String);
var
  Editors, Session: String;
  Entry: TFindRec;
begin
  if not IsPlainDir(Folder) then Exit;
  RemoveMatches(Folder, 'kimi-terminal-rdp-*.rdp');
  CleanLeaf(Folder + '\kimi-terminal-paste', 'paste-????????-??????-????*');
  // Zmodem may have placed real downloads in this parent. Only match
  // host-port-UUID editor folders and host_UUID_filename scratch copies.
  Editors := Folder + '\kimi-terminal';
  if IsPlainDir(Editors) then begin
    if FindFirst(Editors + '\*-*-????????-????-????-????-????????????', Entry) then begin
      try
        repeat
          if (Entry.Attributes and $410) = $10 then begin
            Session := Editors + '\' + Entry.Name;
            CleanLeaf(Session, '*_????????-????-????-????-????????????_*');
          end;
        until not FindNext(Entry);
      finally
        FindClose(Entry);
      end;
    end;
    RemoveDir(Editors);
  end;
  RemoveDir(Folder);
end;

procedure CleanLogs(const Folder: String);
begin
  if not IsPlainDir(Folder) then Exit;
  RemoveMatches(Folder, 'error.log');
  CleanLeaf(Folder + '\sessions', '*_????????-??????*.log');
  RemoveDir(Folder);
end;

procedure CleanProfile(const Root: String; Legacy: Boolean);
var
  Folder: String;
  Key: TFindRec;
  HasKey: Boolean;
begin
  if not IsPlainDir(Root) then Exit;
  Folder := Root + '\config';
  if not IsPlainDir(Folder) then Exit;
  HasKey := False;
  if FindFirst(Folder + '\secret.key', Key) then begin
    HasKey := ((Key.Attributes and $410) = 0) and (Key.SizeHigh = 0) and (Key.SizeLow = 32);
    FindClose(Key);
  end;
  // Old native builds mirrored this pair under the product-specific roaming
  // directory. Do not guess at other profiles or follow a data-dir.txt path.
  if Legacy then begin
    if not HasKey or not FileExists(Folder + '\sessions.json') then Exit;
  end else if not HasKey and not FileExists(Folder + '\sessions.json.lock') then Exit;
  RemoveMatches(Folder, 'sessions.json');
  RemoveMatches(Folder, 'sessions.json.tmp');
  RemoveMatches(Folder, 'sessions.json.bak');
  RemoveMatches(Folder, 'sessions.json.bak.tmp');
  RemoveMatches(Folder, 'sessions.json.corrupt');
  RemoveMatches(Folder, 'sessions.json.corrupt.tmp');
  RemoveMatches(Folder, 'sessions.json.lock');
  RemoveMatches(Folder, 'secret.key');
  RemoveMatches(Folder, 'known_hosts');
  RemoveMatches(Folder, 'ipc.port');
  RemoveMatches(Folder, 'mcp-audit.jsonl');
  RemoveMatches(Folder, 'error.log');
  CleanLeaf(Folder + '\terminal-schemes', '*.itermcolors');
  CleanScratch(Folder + '\temp');
  RemoveDir(Folder);
  if Legacy and IsPlainDir(Root + '\log') then
    CleanLogs(Root + '\log\log');
  CleanLogs(Root + '\log');
end;

procedure CleanProfiles;
var
  LegacyParent, LegacyRoot: String;
begin
  CleanProfile(ExpandConstant('{app}'), False);
  LegacyParent := ExpandConstant('{userappdata}\KimiTerminalNative');
  if IsPlainDir(LegacyParent) then begin
    LegacyRoot := LegacyParent + '\KimiTerminalNative';
    if IsPlainDir(LegacyRoot) then begin
      CleanProfile(LegacyRoot, True);
      RemoveDir(LegacyRoot);
    end;
    RemoveDir(LegacyParent);
  end;
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssPostInstall then begin
    if not RegWriteStringValue(HKCU, UninstallKey, 'UninstallString',
      '"' + ExpandConstant('{uninstallexe}') + '" /VERYSILENT /NORESTART /KIMIUI') then
      RaiseException('无法注册卸载向导。');
  end;
end;

// The engine runs in Inno's private task directory. Only the affirmative
// button in this invocation may create the confirmation file. Closing the
// window, cancelling or a startup failure must leave the install untouched.
function EnginePid: LongWord;
external 'GetCurrentProcessId@kernel32.dll stdcall';
function OpenWizardProcess(Access: LongWord; Inherit: Boolean; PID: LongWord): THandle;
external 'OpenProcess@kernel32.dll stdcall';
function WaitWizard(Handle: THandle; Milliseconds: LongWord): LongWord;
external 'WaitForSingleObject@kernel32.dll stdcall';
function ReleaseWizard(Handle: THandle): Boolean;
external 'CloseHandle@kernel32.dll stdcall';

procedure SignalStage(const Stage: String);
begin
  if ShowFarewell and (WizardProcess <> 0) then begin
    if not SaveStringToFile(ExpandConstant('{tmp}\') + Stage, '1', False) then
      Log('Cannot signal wizard stage: ' + Stage);
  end;
end;

function InitializeUninstall: Boolean;
var
  I, Code, PID: Integer;
  Ready: AnsiString;
  TempDir: String;
begin
  Result := True;
  ShowFarewell := not UninstallSilent;
  for I := 1 to ParamCount do
    if CompareText(ParamStr(I), '/KIMIUI') = 0 then ShowFarewell := True;
  if not ShowFarewell then Exit;

  Result := False;
  TempDir := ExpandConstant('{tmp}');
  FarewellExe := TempDir + '\Farewell.exe';
  if not CopyFile(ExpandConstant('{app}\maintenance\Farewell.exe'), FarewellExe, False)
    or not CopyFile(ExpandConstant('{app}\maintenance\4.kma'), TempDir + '\4.kma', False)
    or not CopyFile(ExpandConstant('{app}\maintenance\5.gif'), TempDir + '\5.gif', False) then begin
    MsgBox('无法加载卸载向导。请重新安装后再试。', mbError, MB_OK);
    Exit;
  end;
  if not Exec(FarewellExe, 'remove ' + IntToStr(EnginePid), TempDir, SW_SHOWNORMAL, ewNoWait, Code) then begin
    MsgBox('无法打开卸载向导。', mbError, MB_OK);
    Exit;
  end;
  // Acquire only SYNCHRONIZE rights. The actual PID is supplied by the
  // helper, not the result code of the asynchronous Exec call.
  for I := 1 to 600 do begin
    if LoadStringFromFile(TempDir + '\wizard.pid', Ready) then begin
      PID := StrToIntDef(String(Ready), 0);
      if PID > 0 then begin
        WizardProcess := OpenWizardProcess($00100000, False, PID);
        Break;
      end;
    end;
    Sleep(25);
  end;
  if WizardProcess = 0 then begin
    MsgBox('未收到向导响应，已取消卸载。', mbError, MB_OK);
    Exit;
  end;
  while WaitWizard(WizardProcess, 40) = 258 do begin
    if FileExists(TempDir + '\confirmed') then begin
      Result := True;
      Exit;
    end;
  end;
  ReleaseWizard(WizardProcess);
  WizardProcess := 0;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usUninstall then SignalStage('removing');
  if CurUninstallStep = usPostUninstall then begin
    if not FileExists(ExpandConstant('{app}\Kimi Terminal.exe')) then begin
      SignalStage('profiles');
      Log('Kimi Terminal: starting profile cleanup.');
      CleanProfiles;
      if CleanupFailed then Log('Kimi Terminal: some data files could not be deleted.')
      else Log('Kimi Terminal: profile cleanup complete.');
    end;
  end;
  if (CurUninstallStep = usDone) and ShowFarewell then begin
    if FileExists(ExpandConstant('{app}\Kimi Terminal.exe')) then SignalStage('in-use')
    else if CleanupFailed then SignalStage('incomplete')
    else SignalStage('finished');
    // Keep the task directory alive until the same window closes.
    if WizardProcess <> 0 then begin
      WaitWizard(WizardProcess, $FFFFFFFF);
      ReleaseWizard(WizardProcess);
      WizardProcess := 0;
    end;
  end;
end;

procedure DeinitializeUninstall;
begin
  if WizardProcess <> 0 then begin
    SignalStage('aborted');
    WaitWizard(WizardProcess, 5000);
    ReleaseWizard(WizardProcess);
    WizardProcess := 0;
  end;
end;
