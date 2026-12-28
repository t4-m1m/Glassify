#define AppName "Glassify"
#define AppVersion "0.1.0"
#define AppExe "Glassify.exe"

[Setup]
AppId={{9D2E29D7-35DA-4F4D-8B61-1E65B6B5A102}
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher=Glassify
DefaultDirName={localappdata}\Programs\Glassify
DefaultGroupName=Glassify
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64
ArchitecturesInstallIn64BitMode=x64
OutputDir=..\dist
OutputBaseFilename=Glassify-Windows-x64-Setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
UninstallDisplayIcon={app}\{#AppExe}
CloseApplications=force
RestartApplications=no

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; GroupDescription: "Additional shortcuts:"; Flags: unchecked
Name: "startup"; Description: "Start Glassify when I sign in to Windows"; GroupDescription: "Startup:"; Flags: unchecked

[Files]
Source: "..\dist\Glassify.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\Glassify"; Filename: "{app}\{#AppExe}"
Name: "{autodesktop}\Glassify"; Filename: "{app}\{#AppExe}"; Tasks: desktopicon
Name: "{userstartup}\Glassify"; Filename: "{app}\{#AppExe}"; Tasks: startup

[Run]
Filename: "{app}\{#AppExe}"; Description: "Launch Glassify"; Flags: nowait postinstall skipifsilent
