; Inno Setup script for Paon (Windows x86_64).
; Installs paon.exe + CEF runtime, creates shortcuts, and registers
; .html files and http/https URLs so Paon opens them.

#define MyAppName "Paon"
#define MyAppVersion "0.1.0"
#define MyAppPublisher "sahaza"
#define MyAppExeName "paon.exe"

[Setup]
AppId={{A7E0B3C1-5F2D-4E8A-9C6B-1D2E3F4A5B6C}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
DefaultDirName={autopf}\{#MyAppName}
DefaultGroupName={#MyAppName}
OutputBaseFilename=Paon-Windows-x86_64-Setup
OutputDir=..\dist-windows
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
UninstallDisplayName={#MyAppName}

[Files]
Source: "..\dist-windows\Paon\*"; DestDir: "{app}"; Flags: recursesubdirs createallsubdirs ignoreversion

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"
Name: "{group}\Uninstall {#MyAppName}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"

[Registry]
; --- .html / .htm file association ---
Root: HKCR; Subkey: ".html"; ValueType: string; ValueName: ""; ValueData: "PaonHTML"; Flags: uninsdeletevalue
Root: HKCR; Subkey: ".htm"; ValueType: string; ValueName: ""; ValueData: "PaonHTML"; Flags: uninsdeletevalue
Root: HKCR; Subkey: "PaonHTML"; ValueType: string; ValueName: ""; ValueData: "Paon HTML Document"; Flags: uninsdeletekey
Root: HKCR; Subkey: "PaonHTML\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\{#MyAppExeName},0"
Root: HKCR; Subkey: "PaonHTML\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""
; --- http/https protocol handlers (web pages) ---
Root: HKCR; Subkey: "http"; ValueType: string; ValueName: ""; ValueData: "PaonHTML"; Flags: uninsdeletevalue
Root: HKCR; Subkey: "https"; ValueType: string; ValueName: ""; ValueData: "PaonHTML"; Flags: uninsdeletevalue
Root: HKCR; Subkey: "http\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""
Root: HKCR; Subkey: "https\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\{#MyAppExeName}"" ""%1"""

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "Launch Paon"; Flags: nowait postinstall skipifsilent
