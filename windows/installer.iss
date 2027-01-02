; Maille's Windows installer (Inno Setup 6). Run scripts/package-windows.ps1 after building:
;
;   ISCC /DAppVersion=0.1.26 /DSourceDir=<folder with maille.exe and the WebView2 setup> windows\installer.iss
;
; It installs for the signed-in user only, in %LOCALAPPDATA%\Programs\Maille: no
; administrator password. Mail and settings live elsewhere (%APPDATA%\Maille)
; and stay when Maille is uninstalled.

#ifndef AppVersion
  #error Pass the version: /DAppVersion=x.y.z
#endif
#ifndef SourceDir
  #error Pass the folder with maille.exe: /DSourceDir=...
#endif

[Setup]
; Never change: Windows knows the installed Maille by it (updates, uninstall).
AppId={{08F15FCB-0B66-432C-A337-1ECFE64718D7}
AppName=Maille
AppVersion={#AppVersion}
AppVerName=Maille {#AppVersion}
AppPublisher=Maille
VersionInfoVersion={#AppVersion}
VersionInfoProductName=Maille
VersionInfoDescription=Maille Setup
; This user only: no UAC prompt, installed under %LOCALAPPDATA%\Programs.
PrivilegesRequired=lowest
DefaultDirName={autopf}\Maille
DisableDirPage=yes
DisableProgramGroupPage=yes
DisableReadyPage=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
WizardStyle=modern
SetupIconFile=..\assets\windows\maille.ico
UninstallDisplayIcon={app}\maille.exe
UninstallDisplayName=Maille
OutputDir=..\dist
OutputBaseFilename=Maille-Setup-{#AppVersion}
Compression=lzma2/max
SolidCompression=yes
; A running Maille is asked to quit before its files are replaced (it quits on close).
CloseApplications=yes
RestartApplications=no
; Tells Windows the mail app registration below changed, so Default apps lists Maille.
ChangesAssociations=yes

[Languages]
Name: "turkish"; MessagesFile: "compiler:Languages\Turkish.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[CustomMessages]
turkish.InstallingWebView=Microsoft Edge WebView2 kuruluyor...
english.InstallingWebView=Installing Microsoft Edge WebView2...

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#SourceDir}\maille.exe"; DestDir: "{app}"; Flags: ignoreversion
; MSVC links the loader statically. GNU builds use Microsoft's redistributable DLL.
#ifdef DynamicWebView
Source: "{#SourceDir}\WebView2Loader.dll"; DestDir: "{app}"; Flags: ignoreversion
#endif
Source: "..\LICENSE"; DestDir: "{app}"
Source: "..\NOTICE.md"; DestDir: "{app}"
Source: "..\APP_STORE_EXCEPTION.md"; DestDir: "{app}"
Source: "..\docs\license-history\*.txt"; DestDir: "{app}\docs\license-history"
Source: "{#SourceDir}\Maille-Arsiv.exe"; DestDir: "{app}"; Flags: ignoreversion
; The assistants' helper (src/bin/maille-mcp.rs), started by assistants from here.
Source: "{#SourceDir}\maille-mcp.exe"; DestDir: "{app}"; Flags: ignoreversion
; Microsoft's WebView2 installer, run only on a PC without WebView2 (a few Windows 10s).
Source: "{#SourceDir}\MicrosoftEdgeWebview2Setup.exe"; DestDir: "{tmp}"; Flags: deleteafterinstall; Check: NeedsWebView2

[Icons]
Name: "{autoprograms}\Maille Arşiv"; Filename: "{app}\Maille-Arsiv.exe"
; The id Windows knows Maille's toasts and taskbar button by (src/notify_windows.rs).
Name: "{autoprograms}\Maille"; Filename: "{app}\maille.exe"; AppUserModelID: "io.github.murathalacoglu_eng.maille"
Name: "{autodesktop}\Maille"; Filename: "{app}\maille.exe"; AppUserModelID: "io.github.murathalacoglu_eng.maille"; Tasks: desktopicon

[Registry]
; Default once per Windows user. A later opt-out in Maille survives upgrades.
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "Maille"; ValueData: """{app}\maille.exe"" --background"; Flags: createvalueifdoesntexist; Check: FirstLoginDefault
Root: HKCU; Subkey: "Software\Maille"; ValueType: dword; ValueName: "LoginDefaultApplied"; ValueData: "1"; Flags: uninsdeletevalue uninsdeletekeyifempty
; Maille writes these itself at start (its toasts' name and icon, and the maille: link a
; toast opens); listed here so uninstalling takes them away.
Root: HKCU; Subkey: "Software\Classes\maille"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\AppUserModelId\io.github.murathalacoglu_eng.maille"; Flags: uninsdeletekey
; The COM class Windows calls with a toast click (ACTIVATOR in src/notify_windows.rs).
Root: HKCU; Subkey: "Software\Classes\CLSID\{{5551A13C-4C46-48D9-8FC3-8D1C0F582768}"; Flags: uninsdeletekey
; Maille as a mail app for mailto: links (src/mail_app_windows.rs), for this user like the
; rest. Windows then offers it in Settings › Apps › Default apps; only the user can choose
; it there (Settings › General › Default mail app opens that page). It is never made the
; default here. The ProgID starts Maille with the link, which hands it to a running Maille
; (src/one_instance.rs).
Root: HKCU; Subkey: "Software\Classes\Maille.Url.mailto"; ValueType: string; ValueName: ""; ValueData: "URL:MailTo Protocol"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\Maille.Url.mailto"; ValueType: string; ValueName: "URL Protocol"; ValueData: ""
Root: HKCU; Subkey: "Software\Classes\Maille.Url.mailto"; ValueType: string; ValueName: "FriendlyTypeName"; ValueData: "Maille email link"
Root: HKCU; Subkey: "Software\Classes\Maille.Url.mailto\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\maille.exe"",0"
Root: HKCU; Subkey: "Software\Classes\Maille.Url.mailto\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\maille.exe"" ""%1"""
Root: HKCU; Subkey: "Software\Clients\Mail\Maille"; ValueType: string; ValueName: ""; ValueData: "Maille"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Clients\Mail\Maille\Capabilities"; ValueType: string; ValueName: "ApplicationName"; ValueData: "Maille"
Root: HKCU; Subkey: "Software\Clients\Mail\Maille\Capabilities"; ValueType: string; ValueName: "ApplicationDescription"; ValueData: "A calm, fast email client."
Root: HKCU; Subkey: "Software\Clients\Mail\Maille\Capabilities"; ValueType: string; ValueName: "ApplicationIcon"; ValueData: """{app}\maille.exe"",0"
Root: HKCU; Subkey: "Software\Clients\Mail\Maille\Capabilities\URLAssociations"; ValueType: string; ValueName: "mailto"; ValueData: "Maille.Url.mailto"
Root: HKCU; Subkey: "Software\Clients\Mail\Maille\Capabilities\FileAssociations"; ValueType: string; ValueName: ".eml"; ValueData: "Maille.eml"
Root: HKCU; Subkey: "Software\RegisteredApplications"; ValueType: string; ValueName: "Maille"; ValueData: "Software\Clients\Mail\Maille\Capabilities"; Flags: uninsdeletevalue
; Maille in Open with for .eml files (src/eml_files.rs), which open in a window of their own.
; Never made their default here: the app they open with stays the user's choice.
Root: HKCU; Subkey: "Software\Classes\Maille.eml"; ValueType: string; ValueName: ""; ValueData: "Email message"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\Maille.eml\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: """{app}\maille.exe"",0"
Root: HKCU; Subkey: "Software\Classes\Maille.eml\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\maille.exe"" ""%1"""
Root: HKCU; Subkey: "Software\Classes\.eml\OpenWithProgids"; ValueType: none; ValueName: "Maille.eml"; Flags: uninsdeletevalue

[Run]
Filename: "{tmp}\MicrosoftEdgeWebview2Setup.exe"; Parameters: "/silent /install"; StatusMsg: "{cm:InstallingWebView}"; Check: NeedsWebView2; Flags: waituntilterminated
Filename: "{app}\maille.exe"; Description: "{cm:LaunchProgram,Maille}"; Flags: nowait postinstall skipifsilent
; Allow an explicit /RELAUNCH=1 for a silent install.
Filename: "{app}\maille.exe"; Flags: nowait; Check: RelaunchAsked

[Code]
// Emails and the message editor are drawn by WebView2. Windows 11 has it; it is looked
// up where its installer records it, for the machine and for this user.
const
  WebView2Key = 'Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}';

function FirstLoginDefault: Boolean;
begin
  Result := not RegValueExists(HKCU, 'Software\Maille', 'LoginDefaultApplied');
end;

function HasWebView2(Root: Integer; Key: String): Boolean;
var
  Version: String;
begin
  Result := RegQueryStringValue(Root, Key, 'pv', Version) and (Version <> '') and (Version <> '0.0.0.0');
end;

function RelaunchAsked: Boolean;
begin
  Result := ExpandConstant('{param:RELAUNCH|0}') = '1';
end;

function NeedsWebView2: Boolean;
begin
  Result := not (HasWebView2(HKLM, 'SOFTWARE\WOW6432Node\' + WebView2Key)
    or HasWebView2(HKLM, 'SOFTWARE\' + WebView2Key)
    or HasWebView2(HKCU, 'Software\' + WebView2Key));
end;

// Open at login (Settings › General) is Maille's own value in the user's Run key
// (src/system.rs): uninstalling takes it away, so Windows doesn't try to start a Maille
// that is gone.
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usPostUninstall then
    RegDeleteValue(HKCU, 'Software\Microsoft\Windows\CurrentVersion\Run', 'Maille');
end;
