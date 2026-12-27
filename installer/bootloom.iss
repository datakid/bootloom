[Setup]
AppId={{8C1F4E0A-6B1D-4E57-9C43-2A7D5B9E1F36}
AppName=Bootloom
AppVersion={#AppVersion}
AppPublisher=datakid
AppPublisherURL=https://github.com/datakid/bootloom
DefaultDirName={autopf}\Bootloom
DefaultGroupName=Bootloom
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
SetupIconFile=..\assets\brand\bootloom.ico
UninstallDisplayIcon={app}\bootloom.exe
OutputDir=..
OutputBaseFilename=bootloom-windows-x64-setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern

[Tasks]
Name: desktopicon; Description: "Create a desktop shortcut"; Flags: unchecked

[Files]
Source: "..\out\*"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\Bootloom"; Filename: "{app}\bootloom.exe"
Name: "{autodesktop}\Bootloom"; Filename: "{app}\bootloom.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\bootloom.exe"; Description: "Start Bootloom"; Flags: nowait postinstall skipifsilent
