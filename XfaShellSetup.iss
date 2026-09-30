; Inno Setup Script for XFA PDF Shell Extension & Viewer
; Supports Windows XP, Vista, 7, 8, 10, 11 (32-bit and 64-bit)

#define MyAppName "XFA PDF Shell Extension & Viewer"
#define MyAppVersion "1.0"
#define MyAppPublisher "XFA Tools"
#define MyAppExeName "XfaViewer.exe"

[Setup]
AppId={{E595240A-5C73-4E39-872F-535E71BD589F}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
DefaultDirName={autopf}\XfaShell
DefaultGroupName={#MyAppName}
DisableProgramGroupPage=yes
OutputBaseFilename=XfaShellSetup
OutputDir=c:\Users\Administrator\Downloads\Documents\XfaShell\installer
Compression=lzma2/max
SolidCompression=yes
ArchitecturesInstallIn64BitMode=x64compatible
PrivilegesRequired=admin
ChangesAssociations=yes

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "contextmenu"; Description: "Add 'View XFA PDF' to File Explorer context menu"; GroupDescription: "Explorer Integration:"; Flags: checkedonce
Name: "previewhandler"; Description: "Register Windows Preview Handler (Explorer Preview Pane)"; GroupDescription: "Explorer Integration:"; Flags: checkedonce
Name: "thumbnailprovider"; Description: "Register Windows Thumbnail Provider (XP/Vista/7/8/10/11)"; GroupDescription: "Explorer Integration:"; Flags: checkedonce

[Files]
; Standalone Viewer Files
Source: "c:\Users\Administrator\Downloads\Documents\XfaShell\dist\XfaViewer\*"; DestDir: "{app}\Viewer"; Flags: ignoreversion recursesubdirs createallsubdirs

; 64-bit Native Binaries (x64)
Source: "c:\Users\Administrator\Downloads\Documents\XfaShell\x64\XfaShellExtension.dll"; DestDir: "{app}\x64"; Check: Is64BitInstallMode; Flags: ignoreversion restartreplace regserver
Source: "c:\Users\Administrator\Downloads\Documents\XfaShell\x64\pdfium.dll"; DestDir: "{app}\x64"; Check: Is64BitInstallMode; Flags: ignoreversion restartreplace

; 32-bit Native Binaries (x86 / Windows XP)
Source: "c:\Users\Administrator\Downloads\Documents\XfaShell\x86\XfaShellExtension.dll"; DestDir: "{app}\x86"; Flags: ignoreversion restartreplace regserver 32bit
Source: "c:\Users\Administrator\Downloads\Documents\XfaShell\x86\pdfium.dll"; DestDir: "{app}\x86"; Flags: ignoreversion restartreplace 32bit

[Icons]
Name: "{group}\XFA PDF Viewer"; Filename: "{app}\Viewer\{#MyAppExeName}"
Name: "{group}\Uninstall {#MyAppName}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\XFA PDF Viewer"; Filename: "{app}\Viewer\{#MyAppExeName}"; Tasks: contextmenu

[Registry]
; Context Menu: "View XFA PDF"
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.pdf\shell\XfaView"; ValueType: string; ValueName: ""; ValueData: "View XFA PDF"; Tasks: contextmenu; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.pdf\shell\XfaView"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\Viewer\{#MyAppExeName}"",0"; Tasks: contextmenu
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.pdf\shell\XfaView\command"; ValueType: string; ValueName: ""; ValueData: """{app}\Viewer\{#MyAppExeName}"" ""%1"""; Tasks: contextmenu

; Also register under .pdf\shell for Windows XP
Root: HKA; Subkey: "Software\Classes\.pdf\shell\XfaView"; ValueType: string; ValueName: ""; ValueData: "View XFA PDF"; Tasks: contextmenu; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\.pdf\shell\XfaView\command"; ValueType: string; ValueName: ""; ValueData: """{app}\Viewer\{#MyAppExeName}"" ""%1"""; Tasks: contextmenu

; Shellex Associations (Vista+ Thumbnail: {e357fccd-a995-4576-b01f-234630154e96})
Root: HKA; Subkey: "Software\Classes\.pdf\shellex\{{e357fccd-a995-4576-b01f-234630154e96}"; ValueType: string; ValueName: ""; ValueData: "{#SetupSetting('AppId')}"; Tasks: thumbnailprovider; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.pdf\shellex\{{e357fccd-a995-4576-b01f-234630154e96}"; ValueType: string; ValueName: ""; ValueData: "{#SetupSetting('AppId')}"; Tasks: thumbnailprovider; Flags: uninsdeletekey

; Shellex Associations (Vista+ Preview Handler: {8895b1c6-b41f-4c1c-a562-0d564250836f})
Root: HKA; Subkey: "Software\Classes\.pdf\shellex\{{8895b1c6-b41f-4c1c-a562-0d564250836f}"; ValueType: string; ValueName: ""; ValueData: "{{0C8E9C0A-0D03-4722-804A-6389920C24BF}"; Tasks: previewhandler; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.pdf\shellex\{{8895b1c6-b41f-4c1c-a562-0d564250836f}"; ValueType: string; ValueName: ""; ValueData: "{{0C8E9C0A-0D03-4722-804A-6389920C24BF}"; Tasks: previewhandler; Flags: uninsdeletekey

; Windows XP IExtractImage Shellex: {BB2E617C-0920-11d1-9A0B-00C04FC2D6C1}
Root: HKA; Subkey: "Software\Classes\.pdf\shellex\{{BB2E617C-0920-11d1-9A0B-00C04FC2D6C1}"; ValueType: string; ValueName: ""; ValueData: "{#SetupSetting('AppId')}"; Tasks: thumbnailprovider; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\SystemFileAssociations\.pdf\shellex\{{BB2E617C-0920-11d1-9A0B-00C04FC2D6C1}"; ValueType: string; ValueName: ""; ValueData: "{#SetupSetting('AppId')}"; Tasks: thumbnailprovider; Flags: uninsdeletekey

; Preview Handlers system list (HKLM)
Root: HKLM; Subkey: "SOFTWARE\Microsoft\Windows\CurrentVersion\PreviewHandlers"; ValueType: string; ValueName: "{{0C8E9C0A-0D03-4722-804A-6389920C24BF}"; ValueData: "XFA PDF Preview Handler"; Tasks: previewhandler; Flags: uninsdeletevalue

[Run]
Filename: "{app}\Viewer\{#MyAppExeName}"; Description: "Launch XFA PDF Viewer"; Flags: postinstall nowait skipifsilent unchecked


