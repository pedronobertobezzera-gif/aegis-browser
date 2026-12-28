; Script Inno Setup 6 para gerar um instalador unico AegisBrowser-Setup.exe
; Compile com: iscc installer\aegis-setup.iss

#define MyAppName "Aegis Browser"
#define MyAppVersion "1.4.0"
#define MyAppPublisher "Aegis Browser"
#define MyAppExeName "aegis-browser.exe"

[Setup]
AppId={{8F9B3A2C-4E1D-4D72-B6E9-AE615B001100}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
DefaultDirName={localappdata}\Programs\AegisBrowser
DefaultGroupName={#MyAppName}
PrivilegesRequired=lowest
OutputDir=..\dist
OutputBaseFilename=AegisBrowser-{#MyAppVersion}-Setup
SetupIconFile=..\assets\aegis.ico
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
ArchitecturesInstallIn64BitMode=x64compatible

[Languages]
Name: "brazilianportuguese"; MessagesFile: "compiler:Languages\BrazilianPortuguese.isl"

[Tasks]
Name: "desktopicon"; Description: "Criar atalho na Area de Trabalho"; GroupDescription: "Atalhos:"

[Files]
Source: "..\target\release\aegis-browser.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\assets\aegis.ico"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\aegis.ico"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; IconFilename: "{app}\aegis.ico"; Tasks: desktopicon

[Registry]
Root: HKCU; Subkey: "Software\Classes\AegisBrowserHTML"; ValueType: string; ValueData: "Aegis Browser Document"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\AegisBrowserHTML\DefaultIcon"; ValueType: string; ValueData: """{app}\{#MyAppExeName}"",0"
Root: HKCU; Subkey: "Software\Classes\AegisBrowserHTML\shell\open\command"; ValueType: string; ValueData: """{app}\{#MyAppExeName}"" ""%1"""
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\AegisBrowser\Capabilities"; ValueType: string; ValueName: "ApplicationName"; ValueData: "{#MyAppName}"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\AegisBrowser\Capabilities"; ValueType: string; ValueName: "ApplicationDescription"; ValueData: "Navegador leve em Rust com AdBlock embutido"
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\AegisBrowser\Capabilities\URLAssociations"; ValueType: string; ValueName: "http"; ValueData: "AegisBrowserHTML"
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\AegisBrowser\Capabilities\URLAssociations"; ValueType: string; ValueName: "https"; ValueData: "AegisBrowserHTML"
Root: HKCU; Subkey: "Software\RegisteredApplications"; ValueType: string; ValueName: "AegisBrowser"; ValueData: "Software\Clients\StartMenuInternet\AegisBrowser\Capabilities"; Flags: uninsdeletevalue

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "Abrir {#MyAppName}"; Flags: nowait postinstall skipifsilent
