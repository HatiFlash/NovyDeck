export type Locale = "fr" | "en";
/** À changer à chaque release : le nom de l'installateur en dépend, un ancien numéro casse le téléchargement. */
export const VERSION = "0.23.4";
export const REPO = "https://github.com/HatiFlash/NovyDeck";
export const LATEST = `${REPO}/releases/latest`;
export const INSTALLER = `${LATEST}/download/NovyDeck-${VERSION}-Setup.exe`;
export const LICENSE = `${REPO}/blob/main/LICENSE`;

export type BrandId = "d6" | "xl" | "n3" | "akp153";
/** AJAZZ et Mirabox : compatibilité confirmée par Hatim, livrée avec la prochaine version. */
export const BRANDS: { id: BrandId; name: string }[] = [
  { id: "d6", name: "FIFINE" },
  { id: "xl", name: "Elgato" },
  { id: "n3", name: "Mirabox" },
  { id: "akp153", name: "AJAZZ" },
];
export type VerbId = "stream" | "play" | "mix" | "code" | "light";
export const VERBS: VerbId[] = ["stream", "play", "mix", "code", "light"];
export type BlockKind = "app" | "wait" | "obs" | "volume" | "notify" | "if" | "key";
interface Block { kind: BlockKind; title: string; sub: string; indent?: string }

const fr = {
  skip: "Aller au contenu",
  nav: [["#decks", "Decks"], ["#fonctions", "Fonctions"], ["#app", "L’application"], ["#questions", "Questions"]] as [string, string][],
  navLabel: "Navigation principale", menu: "Menu", close: "Fermer", langLabel: "Switch to English", lang: "EN", download: "Télécharger",
  stars: (n: number) => `${n} étoile${n > 1 ? "s" : ""}`,
  h1: "Le logiciel libre qui réveille ton stream deck.",
  intro: "Touches animées, macros en blocs, profils qui changent tout seuls. Gratuit, pour Windows, sans compte.",
  cta: "Télécharger pour Windows", ctaNote: `Version ${VERSION} · Windows 10 et 11, 64 bits`, source: "Voir le code",
  deckAlt: "FIFINE AmpliGame D6 en 3D, avec quinze touches allumées", deckHint: "Appuie sur une touche.", deckNote: "Démonstration : rien n’est lancé sur ton PC.", deckGroup: "Touches du deck de démonstration",
  keys: {
    mic: ["Micro activé", "Micro coupé"], play: ["Lecture", "Pause"], volume: (v: number) => `Volume : ${v} %`, volUp: "Volume plus", volDown: "Volume moins", light: ["Lumière éteinte", "Lumière allumée"],
    obs: "OBS : scène suivante", live: ["Tu es en direct", "Direct arrêté"], audio: ["Sortie audio : enceintes", "Sortie audio : casque"], shot: "Capture d’écran", discord: "Discord ouvert", timer: "Minuteur lancé", lock: "Session verrouillée", app: "Application lancée",
    style: ["Icônes : style iOS", "Icônes : Monochrome"], next: "Page 2", prev: "Page 1",
    page2: ["Éditeur de code ouvert", "Terminal ouvert", "Dossier ouvert", "Navigateur ouvert", "Presse-papiers collé", "Raccourci envoyé", "Macro lancée", "Processeur", "Carte graphique", "Spotify ouvert", "Steam ouvert", "Twitch ouvert", "Profil Jeu", "Webcam activée"],
    light2: "Lumière", styleName: "Style des icônes",
  },
  decksTitle: "Pensé pour toutes les marques.",
  decksLead: "Un seul logiciel, quel que soit le nom gravé sur ton deck.",
  brands: {
    d6: { models: "AmpliGame D6", text: "Le deck sur lequel NovyDeck est développé. Ferme FIFINE Control Deck avant de le brancher : il garde le port USB pour lui." },
    xl: { models: "Original, MK.2, Mini, XL, Neo, Plus, modules 6, 15 et 32", text: "Branche-le, NovyDeck le reconnaît. Sur le Plus, les touches sont gérées, pas les molettes." },
    n3: { models: "N3, N3 rév. 3, N3EN", text: "Six touches écran pour tes raccourcis, tes macros et tes profils." },
    akp153: { models: "AKP153, AKP03", text: "Quinze touches écran sur l’AKP153, six sur l’AKP03 : tes icônes et tes macros y vont telles quelles." },
  } as Record<BrandId, { models: string; text: string }>,
  brandAlt: (n: string, m: string) => `Deck ${n} ${m} en 3D`,
  verbsTitle: "Une touche, et c’est fait.",
  verbs: {
    stream: ["Stream.", "Change de scène, passe en direct, enregistre.", ["Commandes OBS Studio", "Commandes Discord", "Soundboard intégrée"]],
    play: ["Joue.", "Ton deck change dès que le jeu passe au premier plan.", ["Un profil par application", "Pages et dossiers", "Lancement par glisser-déposer"]],
    mix: ["Mixe.", "Baisse la musique sans toucher au reste.", ["Volume de chaque application", "Casque ou enceintes en un appui", "Micro coupé, état visible"]],
    code: ["Code.", "Dix gestes répétitifs deviennent un seul.", ["Raccourcis et macros en blocs", "15 conditions, avec Si et Sinon", "Fenêtres, dossiers, applications"]],
    light: ["Éclaire.", "La lampe, le volet et la prise, depuis le bureau.", ["Plugin Home Assistant", "Plugin SignalRGB", "Icônes qui suivent l’état"]],
  } as Record<VerbId, [string, string, string[]]>,
  appTitle: "La vraie application.",
  appTabs: [
    { id: "drop-app", title: "Glisse une app sur une touche", text: "Dépose un .exe ou un raccourci : l’action de lancement est créée et l’icône Windows récupérée." },
    { id: "icon-style", title: "Change toutes les icônes d’un coup", text: "Monochrome ou style iOS, dans les réglages. Tes propres images ne bougent pas." },
    { id: "workshop", title: "Assemble une macro dans l’Atelier", text: "Chaque étape est un bloc que tu ouvres, règles et déplaces." },
  ],
  clipLabel: "Extrait de NovyDeck 0.23.4 :", clipNote: "Enregistré dans NovyDeck 0.23.4, sans deck branché.", play: "Lire", pause: "Pause",
  workTitle: "Des macros en blocs. Zéro script.",
  workLead: "Choisis un exemple, puis lance la simulation. Dans NovyDeck aussi, tu peux tout essayer avant que ça n’agisse pour de vrai.",
  macros: [
    { name: "Lancer le stream", say: "", blocks: [
      { kind: "app", title: "Lancer une application", sub: "obs64.exe" }, { kind: "wait", title: "Attendre", sub: "2000 ms" }, { kind: "obs", title: "Scène OBS", sub: "Passer à la scène Gaming" }, { kind: "volume", title: "Volume", sub: "Régler à 40 %" }, { kind: "notify", title: "Notification", sub: "« Mode jeu prêt »" }] },
    { name: "Copier-coller", say: "", blocks: [
      { kind: "wait", title: "Attendre", sub: "300 ms" }, { kind: "key", title: "Raccourci", sub: "Ctrl + C" }, { kind: "wait", title: "Attendre", sub: "150 ms" }, { kind: "key", title: "Raccourci", sub: "Ctrl + V" }, { kind: "notify", title: "Notification", sub: "« Copier-coller terminé »" }] },
    { name: "Écrite par l’assistant", say: "ouvre Brave, et s’il est déjà ouvert, un nouvel onglet", blocks: [
      { kind: "if", title: "Si… sinon", sub: "Si brave.exe est ouvert" }, { kind: "key", title: "Raccourci", sub: "Ctrl + T", indent: "Alors" }, { kind: "app", title: "Lancer une application", sub: "brave.exe", indent: "Sinon" }] },
  ] as { name: string; say: string; blocks: Block[] }[],
  simulate: "Simuler", running: "Simulation…", done: "Simulation terminée. Rien n’a été exécuté.", idle: "Prêt à simuler.",
  sayNote: "Tu écris la phrase, l’assistant local propose les blocs. Tu relis, puis tu ajoutes.",
  iconsTitle: "127 icônes qui bougent quand tu appuies.",
  iconsLead: "Deux styles, et tes propres images, GIF ou courtes vidéos si tu préfères.",
  styleLabel: "Style des icônes", mono: "Monochrome", ios: "Style iOS",
  icons: { "audio-output": ["Sortie audio", "enceintes", "casque"], mic: ["Micro", "actif", "muet"], "play-pause": ["Lecture", "lecture", "pause"], "obs-rec": ["OBS", "arrêt", "enregistre"], plug: ["Prise", "éteinte", "allumée"], lock: ["Serrure", "fermée", "ouverte"], brightness: ["Luminosité", "basse", "haute"], theme: ["Thème", "sombre", "clair"] } as Record<string, string[]>,
  allTitle: "Et tout ça, déjà dedans.",
  all: [
    ["Touches ON/OFF", "Deux états, deux actions, deux icônes."], ["Profils automatiques", "Ils suivent la fenêtre au premier plan."], ["Pages et dossiers", "Autant de touches que tu veux."], ["Images, GIF, vidéos", "Recadrés sans modifier le fichier d’origine."],
    ["Volume par application", "Le jeu, la musique et le chat séparés."], ["Soundboard", "Intégrée, sans logiciel en plus."], ["Import Elgato", "Tes profils repris en une étape."], ["Magasin de plugins", "Catalogue signé, téléchargements vérifiés."],
    ["Plugins Stream Deck", "Ceux qui sont ouverts. Les archives chiffrées sont refusées."], ["Assistant local", "Des règles hors ligne. L’IA est facultative et coupée par défaut."], ["Serveur MCP", "Claude, Codex ou Cursor proposent, tu valides."], ["Simulation", "Tu testes avant que ça n’agisse."],
    ["Sauvegardes", "Les cinq dernières configurations gardées."], ["Mots de passe protégés", "Chiffrés par Windows, exclus des exports."], ["Hors ligne", "Internet sert au magasin et aux mises à jour."], ["Clair ou sombre", "Et huit couleurs pour l’aperçu du deck."],
  ] as [string, string][],
  filmTitle: "Le film.", filmPlay: "Lire le film, 52 secondes, avec le son", filmNote: "",
  faqTitle: "Questions",
  faq: [
    ["C’est vraiment gratuit ?", "Oui. Le code est public, sous licence MIT. Il n’y a ni compte ni version payante."],
    ["Mon deck va marcher ?", "Oui si c’est un FIFINE AmpliGame D6, un Elgato Stream Deck, un Mirabox N3 ou un AJAZZ AKP153 ou AKP03. La liste des modèles est plus haut."],
    ["Je peux essayer sans deck ?", "Oui. Le profil de démonstration et l’éditeur fonctionnent sans rien brancher."],
    ["Il faut Internet ?", "Non. NovyDeck contacte GitHub pour le magasin et les mises à jour, après ton accord. Certains plugins, comme Home Assistant, ont besoin de leur propre service."],
    ["Mes plugins Stream Deck fonctionneront ?", "Ça dépend du plugin. Ceux qui sont chiffrés par Elgato ne sont pas pris en charge."],
    ["Et sur Mac ou Linux ?", "Pas pour l’instant. NovyDeck s’appuie sur des fonctions propres à Windows."],
    ["Qui fait NovyDeck ?", "Hatim, au départ pour son propre FIFINE D6. Tu peux lire le code, signaler un problème ou proposer une amélioration sur GitHub."],
  ] as [string, string][],
  endTitle: "Gratuit. Open source. À toi.", endCta: `Télécharger NovyDeck ${VERSION}`, notes: "Notes de version", repo: "Code source", license: "Licence MIT",
  foot: "NovyDeck est un projet indépendant. FIFINE, Elgato, Stream Deck, Mirabox et AJAZZ appartiennent à leurs propriétaires. Les decks affichés sont des reconstitutions 3D.",
};
export type Copy = typeof fr;

const en: Copy = {
  skip: "Skip to content",
  nav: [["#decks", "Decks"], ["#fonctions", "Features"], ["#app", "The app"], ["#questions", "Questions"]],
  navLabel: "Primary navigation", menu: "Menu", close: "Close", langLabel: "Passer en français", lang: "FR", download: "Download",
  stars: (n) => `${n} star${n === 1 ? "" : "s"}`,
  h1: "The open-source app that wakes up your stream deck.",
  intro: "Animated keys, block macros, profiles that switch on their own. Free, for Windows, no account.",
  cta: "Download for Windows", ctaNote: `Version ${VERSION} · Windows 10 and 11, 64-bit`, source: "View the code",
  deckAlt: "FIFINE AmpliGame D6 in 3D with fifteen lit keys", deckHint: "Press a key.", deckNote: "Demo: nothing runs on your PC.", deckGroup: "Demo deck keys",
  keys: {
    mic: ["Microphone on", "Microphone muted"], play: ["Playing", "Paused"], volume: (v) => `Volume: ${v}%`, volUp: "Volume up", volDown: "Volume down", light: ["Lights off", "Lights on"],
    obs: "OBS: next scene", live: ["You are live", "Stream stopped"], audio: ["Audio output: speakers", "Audio output: headphones"], shot: "Screenshot taken", discord: "Discord opened", timer: "Timer started", lock: "Session locked", app: "App launched",
    style: ["Icons: iOS style", "Icons: Monochrome"], next: "Page 2", prev: "Page 1",
    page2: ["Code editor opened", "Terminal opened", "Folder opened", "Browser opened", "Clipboard pasted", "Shortcut sent", "Macro started", "Processor", "Graphics card", "Spotify opened", "Steam opened", "Twitch opened", "Game profile", "Webcam on"],
    light2: "Light", styleName: "Icon style",
  },
  decksTitle: "Built for every brand.",
  decksLead: "One app, whatever name is on your deck.",
  brands: {
    d6: { models: "AmpliGame D6", text: "The deck NovyDeck is developed on. Close FIFINE Control Deck before plugging it in: it keeps the USB port to itself." },
    xl: { models: "Original, MK.2, Mini, XL, Neo, Plus, 6, 15 and 32 key modules", text: "Plug it in and NovyDeck recognises it. On the Plus, keys work but dials do not." },
    n3: { models: "N3, N3 rev. 3, N3EN", text: "Six screen keys for your shortcuts, macros and profiles." },
    akp153: { models: "AKP153, AKP03", text: "Fifteen screen keys on the AKP153, six on the AKP03: your icons and macros work as they are." },
  },
  brandAlt: (n, m) => `${n} ${m} deck in 3D`,
  verbsTitle: "One key, and it’s done.",
  verbs: {
    stream: ["Stream.", "Switch scenes, go live, record.", ["OBS Studio controls", "Discord controls", "Built-in soundboard"]],
    play: ["Play.", "Your deck changes as soon as the game comes to the front.", ["One profile per app", "Pages and folders", "Drag and drop to launch"]],
    mix: ["Mix.", "Turn the music down and leave the rest alone.", ["Volume for each app", "Headphones or speakers in one press", "Muted mic, visible state"]],
    code: ["Code.", "Ten repeated gestures become one.", ["Shortcuts and block macros", "15 conditions, with If and Else", "Windows, folders, apps"]],
    light: ["Glow.", "The lamp, the blind and the plug, from your desk.", ["Home Assistant plugin", "SignalRGB plugin", "Icons that follow the state"]],
  },
  appTitle: "The real app.",
  appTabs: [
    { id: "drop-app", title: "Drop an app on a key", text: "Drop an .exe or a shortcut: the launch action is created and the Windows icon is picked up." },
    { id: "icon-style", title: "Change every icon at once", text: "Monochrome or iOS style, in the settings. Your own images stay as they are." },
    { id: "workshop", title: "Build a macro in the Workshop", text: "Each step is a block you open, set and move." },
  ],
  clipLabel: "NovyDeck 0.23.4 clip:", clipNote: "Recorded in NovyDeck 0.23.4, with no deck plugged in.", play: "Play", pause: "Pause",
  workTitle: "Macros in blocks. Zero scripting.",
  workLead: "Pick an example, then run the simulation. NovyDeck also lets you try everything before it acts for real.",
  macros: [
    { name: "Start the stream", say: "", blocks: [
      { kind: "app", title: "Launch an app", sub: "obs64.exe" }, { kind: "wait", title: "Wait", sub: "2000 ms" }, { kind: "obs", title: "OBS scene", sub: "Switch to the Gaming scene" }, { kind: "volume", title: "Volume", sub: "Set to 40%" }, { kind: "notify", title: "Notification", sub: "“Game mode ready”" }] },
    { name: "Copy and paste", say: "", blocks: [
      { kind: "wait", title: "Wait", sub: "300 ms" }, { kind: "key", title: "Shortcut", sub: "Ctrl + C" }, { kind: "wait", title: "Wait", sub: "150 ms" }, { kind: "key", title: "Shortcut", sub: "Ctrl + V" }, { kind: "notify", title: "Notification", sub: "“Copy and paste done”" }] },
    { name: "Written by the assistant", say: "open Brave, and if it’s already open, a new tab", blocks: [
      { kind: "if", title: "If… else", sub: "If brave.exe is running" }, { kind: "key", title: "Shortcut", sub: "Ctrl + T", indent: "Then" }, { kind: "app", title: "Launch an app", sub: "brave.exe", indent: "Else" }] },
  ],
  simulate: "Simulate", running: "Simulating…", done: "Simulation finished. Nothing was executed.", idle: "Ready to simulate.",
  sayNote: "You write the sentence, the local assistant suggests the blocks. You review, then add them.",
  iconsTitle: "127 icons that move when you press.",
  iconsLead: "Two styles, plus your own images, GIFs or short videos if you prefer.",
  styleLabel: "Icon style", mono: "Monochrome", ios: "iOS style",
  icons: { "audio-output": ["Audio output", "speakers", "headphones"], mic: ["Microphone", "on", "muted"], "play-pause": ["Playback", "play", "pause"], "obs-rec": ["OBS", "stopped", "recording"], plug: ["Smart plug", "off", "on"], lock: ["Lock", "locked", "unlocked"], brightness: ["Brightness", "low", "high"], theme: ["Theme", "dark", "light"] },
  allTitle: "All this, already inside.",
  all: [
    ["ON/OFF keys", "Two states, two actions, two icons."], ["Automatic profiles", "They follow the window in front."], ["Pages and folders", "As many keys as you want."], ["Images, GIFs, videos", "Cropped without changing the original file."],
    ["Per-app volume", "Game, music and chat kept apart."], ["Soundboard", "Built in, no extra software."], ["Elgato import", "Your profiles brought over in one step."], ["Plugin store", "Signed catalogue, verified downloads."],
    ["Stream Deck plugins", "The open ones. Encrypted archives are refused."], ["Local assistant", "Offline rules. AI is optional and off by default."], ["MCP server", "Claude, Codex or Cursor suggest, you approve."], ["Simulation", "Test before anything acts."],
    ["Backups", "The last five configurations are kept."], ["Protected passwords", "Encrypted by Windows, left out of exports."], ["Offline", "Internet is for the store and updates."], ["Light or dark", "And eight colours for the deck preview."],
  ],
  filmTitle: "The film.", filmPlay: "Play the film, 52 seconds, with sound", filmNote: "The film is in French.",
  faqTitle: "Questions",
  faq: [
    ["Is it really free?", "Yes. The code is public under the MIT licence. There is no account and no paid version."],
    ["Will my deck work?", "Yes if it is a FIFINE AmpliGame D6, an Elgato Stream Deck, a Mirabox N3, or an AJAZZ AKP153 or AKP03. The full model list is above."],
    ["Can I try it without a deck?", "Yes. The demo profile and the editor work with nothing plugged in."],
    ["Does it need the Internet?", "No. NovyDeck contacts GitHub for the store and updates, once you agree. Some plugins, such as Home Assistant, need their own service."],
    ["Will my Stream Deck plugins work?", "It depends on the plugin. Those encrypted by Elgato are not supported."],
    ["What about Mac or Linux?", "Not for now. NovyDeck relies on Windows-only features."],
    ["Who makes NovyDeck?", "Hatim, at first for a personal FIFINE D6. You can read the code, report a problem or suggest an improvement on GitHub."],
  ],
  endTitle: "Free. Open source. Yours.", endCta: `Download NovyDeck ${VERSION}`, notes: "Release notes", repo: "Source code", license: "MIT licence",
  foot: "NovyDeck is an independent project. FIFINE, Elgato, Stream Deck, Mirabox and AJAZZ belong to their owners. The decks shown are 3D reconstructions.",
};
export const COPY: Record<Locale, Copy> = { fr, en };
