; Installateur Windows de NovyDeck (Inno Setup 6.x ou 7.x).
; Compilation : tools\Build-Installer.ps1 -Version 0.9.3   (ou ISCC /DAppVersion=0.9.3 /DSourceDir=...)
; Installation par utilisateur, sans droits administrateur, dans %LOCALAPPDATA%\Programs\NovyDeck.
; Les données de l'utilisateur (config.json, preferences.json, variables.json, assets\, plugins\)
; vivent à côté de l'exécutable : elles ne sont ni écrasées à la mise à jour ni supprimées à la
; désinstallation.

#ifndef AppVersion
  #define AppVersion "0.0.0"
#endif
#ifndef AppNumVersion
  #define AppNumVersion AppVersion
#endif
#ifndef SourceDir
  #define SourceDir "..\..\target\release"
#endif
#ifndef RepoDir
  #define RepoDir "..\.."
#endif
#ifndef OutputDir
  #define OutputDir "..\..\target\release-dist"
#endif

[Setup]
AppId={{7A2E4C1B-5D0F-4E7A-9C3B-DF0E8A61D6F8}
AppName=NovyDeck
AppVersion={#AppVersion}
AppVerName=NovyDeck {#AppVersion}
AppPublisher=HatiFlash
AppPublisherURL=https://github.com/HatiFlash/NovyDeck
AppSupportURL=https://github.com/HatiFlash/NovyDeck/issues
AppUpdatesURL=https://github.com/HatiFlash/NovyDeck/releases
AppCopyright=© 2026 HatiFlash - licence MIT
VersionInfoVersion={#AppNumVersion}
VersionInfoProductName=NovyDeck
VersionInfoDescription=Installateur de NovyDeck
DefaultDirName={code:InstallDirectory}
DefaultGroupName=NovyDeck
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
; Pas de question « pour moi / pour tous » à l'ouverture ; /ALLUSERS reste possible.
PrivilegesRequiredOverridesAllowed=commandline
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
; Même nom que le mutex d'instance unique de l'application, gardé pour détecter les versions précédentes.
AppMutex=DeckForgeD6
CloseApplications=yes
RestartApplications=no
SetupIconFile={#RepoDir}\res\novydeck.ico
UninstallDisplayIcon={app}\novydeck.exe
UninstallDisplayName=NovyDeck
; Habillage NovyDeck (demande Inno Setup 6.7 ou plus) ; images faites par make_art.js.
WizardStyle=modern dark polar hidebevels includetitlebar
WizardBackColor=#0b0f17
WizardImageFile={#SourcePath}\art\side-*.png
WizardImageBackColor=#0b0f17
WizardSmallImageFile={#SourcePath}\art\logo-*.png
WizardSmallImageBackColor=none
DisableWelcomePage=no
ShowLanguageDialog=no
DisableReadyPage=yes
Compression=lzma2/max
SolidCompression=yes
OutputDir={#OutputDir}
OutputBaseFilename=NovyDeck-{#AppVersion}-Setup

; Langue de Windows, sans la demander ; anglais quand elle n'est pas traduite.
[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "fr"; MessagesFile: "compiler:Languages\French.isl"

[Messages]
fr.WelcomeLabel1=Bienvenue dans NovyDeck
en.WelcomeLabel1=Welcome to NovyDeck
fr.WelcomeLabel2=Votre deck, vos touches, sans compte ni abonnement.%n%nL'installation prend moins d'une minute et ne demande pas les droits administrateur.
en.WelcomeLabel2=Your deck, your keys, no account and no subscription.%n%nSetup takes less than a minute and does not need administrator rights.
fr.FinishedHeadingLabel=NovyDeck est prêt
en.FinishedHeadingLabel=NovyDeck is ready
fr.FinishedLabel=Branchez votre deck, NovyDeck le reconnaît tout seul.
en.FinishedLabel=Plug in your deck: NovyDeck recognises it on its own.
fr.ClickNext=
en.ClickNext=
fr.ClickFinish=
en.ClickFinish=
fr.WizardSelectTasks=Raccourci
en.WizardSelectTasks=Shortcut
fr.SelectTasksDesc=Pour retrouver NovyDeck facilement.
en.SelectTasksDesc=To find NovyDeck easily.
fr.SelectTasksLabel2=NovyDeck sera dans le menu Démarrer. Voulez-vous aussi une icône sur le Bureau ?
en.SelectTasksLabel2=NovyDeck will be in the Start menu. Do you also want a desktop icon?

[CustomMessages]
fr.OpenNovyDeck=Ouvrir NovyDeck
en.OpenNovyDeck=Open NovyDeck
fr.CloseNovyDeck=NovyDeck est ouvert. Le fermer et continuer ?
en.CloseNovyDeck=NovyDeck is open. Close it and continue?
fr.StatsTitle=Combien êtes-vous à utiliser NovyDeck ?
en.StatsTitle=How many people use NovyDeck?
fr.StatsSubtitle=Une petite aide, anonyme et facultative.
en.StatsSubtitle=A small, anonymous and optional favour.
fr.StatsWhy=NovyDeck est gratuit et sans compte : nous ne savons donc pas combien de personnes l'utilisent, ni avec quels decks. Cette case nous aide à le savoir, et à améliorer d'abord les decks les plus utilisés.
en.StatsWhy=NovyDeck is free and has no accounts, so we cannot tell how many people use it, or with which decks. This box helps us find out, and improve the most used decks first.
fr.StatsBox=Compter mon installation et mon deck
en.StatsBox=Count my installation and my deck
fr.StatsWhat=Une fois par mois, NovyDeck envoie seulement :
en.StatsWhat=Once a month, NovyDeck only sends:
fr.StatsWhatList=•  « un utilisateur de plus »%n•  le modèle de votre deck, par exemple « Stream Deck MK.2 »
en.StatsWhatList=•  "one more user"%n•  your deck model, for example "Stream Deck MK.2"
fr.StatsNever=Rien d'autre : ni nom, ni adresse e-mail, ni touches, ni profils, ni fichiers.
en.StatsNever=Nothing else: no name, no e-mail address, no keys, no profiles, no files.
fr.StatsLater=Vous pouvez changer d'avis à tout moment dans Réglages > Général.
en.StatsLater=You can change your mind at any time in Settings > General.

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"

[Files]
Source: "{#SourceDir}\novydeck.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#SourceDir}\novydeck-mcp.exe"; DestDir: "{app}"; Flags: ignoreversion
; Older installs only: their MCP clients and shortcuts may still use these paths.
Source: "{#SourceDir}\novydeck.exe"; DestDir: "{app}"; DestName: "deckforge.exe"; Flags: ignoreversion onlyifdestfileexists
Source: "{#SourceDir}\novydeck-mcp.exe"; DestDir: "{app}"; DestName: "deckforge-mcp.exe"; Flags: ignoreversion onlyifdestfileexists
Source: "{#RepoDir}\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#RepoDir}\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#RepoDir}\THIRD-PARTY-NOTICES.txt"; DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist
Source: "{#RepoDir}\res\animated-icons\*"; DestDir: "{app}\res\animated-icons"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "{#RepoDir}\res\animated-icons-ios\*"; DestDir: "{app}\res\animated-icons-ios"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "{#RepoDir}\res\icon-packs\*"; DestDir: "{app}\res\icon-packs"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "{#RepoDir}\res\icons\base\*"; DestDir: "{app}\res\icons\base"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "{#RepoDir}\docs\*.md"; DestDir: "{app}\docs"; Flags: ignoreversion
Source: "{#RepoDir}\docs\*.png"; DestDir: "{app}\docs"; Flags: ignoreversion skipifsourcedoesntexist
Source: "{#RepoDir}\docs\images\*.png"; DestDir: "{app}\docs\images"; Flags: ignoreversion skipifsourcedoesntexist

Source: "{#RepoDir}\docs\media\*.png"; DestDir: "{app}\docs\media"; Flags: ignoreversion skipifsourcedoesntexist
Source: "{#RepoDir}\docs\media\*.mp4"; DestDir: "{app}\docs\media"; Flags: ignoreversion skipifsourcedoesntexist

[InstallDelete]
Type: files; Name: "{autoprograms}\DeckForge.lnk"
Type: files; Name: "{autoprograms}\Désinstaller DeckForge.lnk"
Type: files; Name: "{autodesktop}\DeckForge.lnk"

[Icons]
Name: "{autoprograms}\NovyDeck"; Filename: "{app}\novydeck.exe"; WorkingDir: "{app}"
Name: "{autoprograms}\Désinstaller NovyDeck"; Filename: "{uninstallexe}"
Name: "{autodesktop}\NovyDeck"; Filename: "{app}\novydeck.exe"; WorkingDir: "{app}"; Tasks: desktopicon

[Run]
Filename: "{app}\novydeck.exe"; Description: "{cm:OpenNovyDeck}"; WorkingDir: "{app}"; Flags: nowait postinstall skipifsilent
; Mise à jour lancée depuis NovyDeck (/relaunch=1) : relancer l'application même en mode silencieux.
Filename: "{app}\novydeck.exe"; WorkingDir: "{app}"; Flags: nowait; Check: RelaunchRequested

; Réponse à la question des statistiques, lue par NovyDeck à son premier lancement.
[Registry]
Root: HKCU; Subkey: "Software\NovyDeck"; ValueType: dword; ValueName: "Statistics"; ValueData: "{code:StatsAnswer}"; Flags: uninsdeletekey; Check: StatsAsked

[Code]
{ La fenêtre animée est NovyDeck lui-même (--setup), copié à part : elle pose les questions, puis
  relance cet installateur en silence. Si elle ne peut pas s'ouvrir, l'assistant ci-dessous
  s'affiche normalement ; /CLASSIC=1 le demande directement. }
var
  StatsPage: TWizardPage;
  StatsBox: TNewCheckBox;

function StatsText(Top: Integer; Text: String; Bold: Boolean): Integer;
var
  Line: TNewStaticText;
begin
  Line := TNewStaticText.Create(StatsPage);
  Line.Parent := StatsPage.Surface;
  Line.AutoSize := False;
  Line.WordWrap := True;
  Line.Top := Top;
  Line.Width := StatsPage.SurfaceWidth;
  if Bold then
    Line.Font.Style := [fsBold];
  Line.Caption := Text;
  Line.AdjustHeight;
  Result := Top + Line.Height;
end;

procedure InitializeWizard;
var
  Y: Integer;
begin
  { Titres plus lisibles et logo détaché du bord. }
  WizardForm.PageNameLabel.Font.Size := 13;
  WizardForm.PageNameLabel.AdjustHeight;
  WizardForm.PageDescriptionLabel.Left := WizardForm.PageNameLabel.Left;
  WizardForm.PageDescriptionLabel.Top := WizardForm.PageNameLabel.Top + WizardForm.PageNameLabel.Height + ScaleY(2);
  WizardForm.WizardSmallBitmapImage.Left := WizardForm.WizardSmallBitmapImage.Left - ScaleX(18);

  WizardForm.WelcomeLabel2.Top := WizardForm.WelcomeLabel2.Top + ScaleY(10);
  WizardForm.FinishedLabel.Top := WizardForm.FinishedLabel.Top + ScaleY(10);
  WizardForm.SelectDirBitmapImage.Visible := False;
  WizardForm.SelectDirLabel.Left := 0;

  StatsPage := CreateCustomPage(wpSelectTasks, CustomMessage('StatsTitle'), CustomMessage('StatsSubtitle'));
  Y := StatsText(0, CustomMessage('StatsWhy'), False) + ScaleY(14);
  StatsBox := TNewCheckBox.Create(StatsPage);
  StatsBox.Parent := StatsPage.Surface;
  StatsBox.Top := Y;
  StatsBox.Width := StatsPage.SurfaceWidth;
  StatsBox.Height := ScaleY(20);
  StatsBox.Font.Style := [fsBold];
  StatsBox.Caption := CustomMessage('StatsBox');
  StatsBox.Checked := True;
  Y := StatsBox.Top + StatsBox.Height + ScaleY(14);
  Y := StatsText(Y, CustomMessage('StatsWhat'), False) + ScaleY(4);
  Y := StatsText(Y, CustomMessage('StatsWhatList'), False) + ScaleY(10);
  Y := StatsText(Y, CustomMessage('StatsNever'), False) + ScaleY(10);
  StatsText(Y, CustomMessage('StatsLater'), False);
end;

function StatsAnswered: Boolean;
var
  Value: Cardinal;
begin
  Result := RegQueryDWordValue(HKCU, 'Software\NovyDeck', 'Statistics', Value);
end;

{ Une installation silencieuse sans réponse n'en invente pas : NovyDeck posera la question. }
function StatsAsked: Boolean;
begin
  Result := (ExpandConstant('{param:stats|}') <> '') or (not WizardSilent and not StatsAnswered);
end;

function StatsAnswer(Param: String): String;
begin
  Result := ExpandConstant('{param:stats|}');
  if Result = '' then
  begin
    if StatsBox.Checked then Result := '1' else Result := '0';
  end;
  if Result <> '1' then Result := '0';
end;

function ShouldSkipPage(PageID: Integer): Boolean;
begin
  Result := (PageID = StatsPage.ID) and StatsAnswered;
end;

function InstallDirectory(Param: String): String;
begin
  { Keep the installed location and profiles; only fresh installations choose a new folder. }
  if DirExists(ExpandConstant('{localappdata}\Programs\DeckForge')) then
    Result := ExpandConstant('{localappdata}\Programs\DeckForge')
  else
    Result := ExpandConstant('{localappdata}\Programs\NovyDeck');
end;

function InstalledFolder: String;
var
  Key: String;
begin
  Key := 'Software\Microsoft\Windows\CurrentVersion\Uninstall\{7A2E4C1B-5D0F-4E7A-9C3B-DF0E8A61D6F8}_is1';
  if not RegQueryStringValue(HKCU, Key, 'Inno Setup: App Path', Result) then
    Result := '';
end;

{ La croix de NovyDeck le range près de l'horloge : il resterait ouvert et bloquerait la copie. On lui
  envoie le signal de fin de session de Windows, qu'il connaît depuis longtemps : il enregistre, arrête
  ses plugins et quitte. S'il ne répond pas, Inno Setup le signale comme avant (AppMutex). }
procedure CloseNovyDeck;
var
  Tray: HWND;
  Tries: Integer;
begin
  if not CheckForMutexes('DeckForgeD6') then Exit;
  for Tries := 0 to 99 do
  begin
    if Tries mod 10 = 0 then
    begin
      Tray := FindWindowByClassName('DeckForgeTray04');
      if Tray <> 0 then PostMessage(Tray, $0016 { WM_ENDSESSION }, 1, 0);
    end;
    Sleep(200);
    if not CheckForMutexes('DeckForgeD6') then
    begin
      { Le temps que Windows libère les fichiers. }
      Sleep(800);
      Exit;
    end;
  end;
  Log('NovyDeck is still running.');
end;

{ Assistant classique : on demande avant de fermer. }
function OfferToClose: Boolean;
begin
  Result := True;
  if not CheckForMutexes('DeckForgeD6') then Exit;
  Result := MsgBox(CustomMessage('CloseNovyDeck'), mbConfirmation, MB_OKCANCEL) = IDOK;
  if Result then CloseNovyDeck;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usAppMutexCheck then CloseNovyDeck;
end;

function InitializeSetup: Boolean;
var
  Code: Integer;
  Folder: String;
  Order: String;
begin
  Result := True;
  if WizardSilent then
  begin
    CloseNovyDeck;
    Exit;
  end;
  if (ExpandConstant('{param:classic|0}') = '1') or IsAdminInstallMode then
  begin
    Result := OfferToClose;
    Exit;
  end;
  Folder := InstalledFolder;
  Order := '--setup "' + ExpandConstant('{srcexe}') + '"';
  if Folder <> '' then
    Order := Order + ' --update'
  else
    Folder := InstallDirectory('');
  Order := Order + ' --dir "' + Folder + '"';
  if StatsAnswered then
    Order := Order + ' --answered';
  try
    ExtractTemporaryFile('novydeck.exe');
    if Exec(ExpandConstant('{tmp}\novydeck.exe'), Order, ExpandConstant('{tmp}'), SW_SHOWNORMAL, ewWaitUntilTerminated, Code) then
      Result := Code <> 0;
  except
    Log('Animated window unavailable: ' + GetExceptionMessage);
  end;
  if Result then Result := OfferToClose;
end;

{ Avancement lu par la fenêtre animée. Une écriture manquée est rattrapée par la suivante. }
procedure CurInstallProgressChanged(CurProgress, MaxProgress: Integer);
var
  Target: String;
begin
  Target := ExpandConstant('{param:progress|}');
  if (Target <> '') and (MaxProgress > 0) then
    SaveStringToFile(Target, IntToStr(Round(100.0 * CurProgress / MaxProgress)), False);
end;

procedure CurPageChanged(CurPageID: Integer);
begin
  { Dernière question avant la copie des fichiers. }
  if CurPageID = StatsPage.ID then
    WizardForm.NextButton.Caption := SetupMessage(msgButtonInstall);
end;

function RelaunchRequested: Boolean;
begin
  Result := ExpandConstant('{param:relaunch|0}') = '1';
end;

procedure CurStepChanged(CurStep: TSetupStep);
var
  Value: String;
  RunKey: String;
  Command: String;
begin
  if CurStep <> ssPostInstall then Exit;
  RunKey := 'Software\Microsoft\Windows\CurrentVersion\Run';
  { Older versions registered autorun as DeckForge: rename the entry of this managed install. }
  if RegQueryStringValue(HKCU, RunKey, 'DeckForge', Value) then
    if (Pos(Lowercase(ExpandConstant('{app}\deckforge.exe')), Lowercase(Value)) > 0) or
       (Pos(Lowercase(ExpandConstant('{app}\novydeck.exe')), Lowercase(Value)) > 0) then
    begin
      Command := '"' + ExpandConstant('{app}\novydeck.exe') + '"';
      if Pos('--background', Value) > 0 then
        Command := Command + ' --background';
      if RegWriteStringValue(HKCU, RunKey, 'NovyDeck', Command) then
        RegDeleteValue(HKCU, RunKey, 'DeckForge');
    end;
end;
