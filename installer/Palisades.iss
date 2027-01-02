; Installeur Windows Palisades Rust (Inno Setup 6).
; Installation par utilisateur dans %LOCALAPPDATA%\Programs\Palisades.
; Si l'ancien Palisades .NET est installe, il est desinstalle silencieusement
; avant l'installation ; ses donnees (%LOCALAPPDATA%\Palisades) sont conservees
; et importees automatiquement au premier lancement Rust.

#define MyAppName "Palisades"
#define MyAppVersion "0.3.64"
#define MyAppPublisher "Walkoud"
#define MyAppURL "https://github.com/Walkoud/Palisades"
#define MyAppExeName "Palisades.exe"
#define LegacyUninstallKey "Software\Microsoft\Windows\CurrentVersion\Uninstall\{D1A39BA2-9D3E-4B07-BD71-EDF57F26E2A4}_is1"

[Setup]
AppId={{3A833044-9C6F-45B9-A0D4-69F6849F25DF}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppVerName={#MyAppName} Rust {#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}
AppUpdatesURL={#MyAppURL}
DefaultDirName={autopf}\{#MyAppName}
DisableProgramGroupPage=yes
SetupIconFile=..\assets\palisades.ico
UninstallDisplayIcon={app}\palisades.ico
OutputDir=..\dist
OutputBaseFilename=Palisades_setup
Compression=lzma
SolidCompression=yes
WizardStyle=modern
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
CloseApplications=yes
RestartApplications=no

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "french"; MessagesFile: "compiler:Languages\French.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "..\target\release\palisades.exe"; DestDir: "{app}"; DestName: "{#MyAppExeName}"; Flags: ignoreversion
Source: "..\assets\palisades.ico"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\palisades.ico"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\palisades.ico"; Tasks: desktopicon

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#StringChange(MyAppName, '&', '&&')}}"; Flags: nowait postinstall skipifsilent
; Mise a jour automatique (/VERYSILENT) : relance Palisades en mode bureau
; (overlay seul, dashboard ferme) des la fin de l'installation.
Filename: "{app}\{#MyAppExeName}"; Parameters: "--autostart --restart"; Flags: nowait; Check: WizardSilent

[UninstallRun]
Filename: "{sys}\taskkill.exe"; Parameters: "/F /IM palisades.exe /T"; Flags: runhidden; RunOnceId: "StopPalisades"

[Code]
var
  OldUninstaller: String;
  OldAutostart: Boolean;

function ExtractUninstaller(const Cmd: String): String;
var
  S: String;
  P: Integer;
begin
  S := Trim(Cmd);
  if (Length(S) > 0) and (S[1] = '"') then
  begin
    P := Pos('"', Copy(S, 2, Length(S) - 1));
    if P > 0 then
      Result := Copy(S, 2, P - 1)
    else
      Result := Copy(S, 2, Length(S));
  end
  else
  begin
    P := Pos(' ', S);
    if P > 0 then
      Result := Copy(S, 1, P - 1)
    else
      Result := S;
  end;
end;

function FindLegacyUninstaller(): String;
var
  Exe: String;
begin
  Result := '';
  if RegQueryStringValue(HKLM, '{#LegacyUninstallKey}', 'UninstallString', Exe) then
    Result := Exe
  else if RegQueryStringValue(HKLM64, '{#LegacyUninstallKey}', 'UninstallString', Exe) then
    Result := Exe
  else if RegQueryStringValue(HKCU, '{#LegacyUninstallKey}', 'UninstallString', Exe) then
    Result := Exe;
  if Result <> '' then
    Result := ExtractUninstaller(Result);
end;

procedure StopPalisades();
var
  ResultCode: Integer;
begin
  Exec(ExpandConstant('{sys}\taskkill.exe'), '/F /IM palisades.exe /T', '',
    SW_HIDE, ewWaitUntilTerminated, ResultCode);
end;

procedure RemoveLegacyInstall();
var
  Params: String;
  ResultCode: Integer;
  Uninst: String;
begin
  if OldUninstaller = '' then
    Exit;
  Uninst := OldUninstaller;
  Params := '/VERYSILENT /SUPPRESSMSGBOXES /NORESTART /SP-';
  if (not FileExists(Uninst)) then
    Exit;
  // Desinstalleur .NET asInvoker : tente directement, puis avec elevation
  // si l'ancienne installation etait machine-wide (cle HKLM / raccourci commun).
  if (not Exec(Uninst, Params, ExtractFileDir(Uninst), SW_HIDE, ewWaitUntilTerminated, ResultCode))
     or (ResultCode <> 0) then
    ShellExec('runas', Uninst, Params, ExtractFileDir(Uninst), SW_HIDE,
      ewWaitUntilTerminated, ResultCode);
end;

function InitializeSetup(): Boolean;
begin
  OldAutostart := RegValueExists(HKCU,
    'Software\Microsoft\Windows\CurrentVersion\Run', 'Palisades');
  Result := True;
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  Result := '';
  OldUninstaller := FindLegacyUninstaller();
  StopPalisades();
  RemoveLegacyInstall();
  // Restes eventuels de l'ancien raccourci machine-wide.
  DeleteFile(ExpandConstant('{commonprograms}\Palisades.lnk'));
  DeleteFile(ExpandConstant('{userprograms}\Palisades.lnk'));
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssPostInstall then
  begin
    // Preserve l'autostart existant en le pointant vers le nouvel exe Rust.
    if OldAutostart then
      RegWriteStringValue(HKCU, 'Software\Microsoft\Windows\CurrentVersion\Run',
        'Palisades', '"' + ExpandConstant('{app}\{#MyAppExeName}') + '" --autostart');
  end;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usUninstall then
    RegDeleteValue(HKCU, 'Software\Microsoft\Windows\CurrentVersion\Run', 'Palisades');
end;
