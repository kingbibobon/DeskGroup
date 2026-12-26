[Setup]
AppName=Desk Groups
AppVersion=0.9.0
SetupIconFile=assets\app.ico
DefaultDirName={localappdata}\Programs\DeskGroups
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
OutputDir=dist
OutputBaseFilename=DeskGroups-Setup
UninstallDisplayIcon={app}\desk-groups.exe

[Files]
Source: "target\release\desk-groups.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{userprograms}\Desk Groups"; Filename: "{app}\desk-groups.exe"

[Run]
Filename: "{app}\desk-groups.exe"; Description: "Launch Desk Groups"; Flags: nowait postinstall skipifsilent

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: none; ValueName: "DeskGroups"; Flags: dontcreatekey uninsdeletevalue

[UninstallRun]
Filename: "{sys}\taskkill.exe"; Parameters: "/f /im desk-groups.exe"; Flags: runhidden; RunOnceId: "stop"

[Code]
function PrepareToInstall(var NeedsRestart: Boolean): String;
var R: Integer;
begin
  Exec(ExpandConstant('{sys}\taskkill.exe'), '/f /im desk-groups.exe', '', SW_HIDE, ewWaitUntilTerminated, R);
  Result := '';
end;
