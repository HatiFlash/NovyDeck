export type Locale = "fr" | "en";
/** À changer à chaque release : le nom de l'installateur en dépend, un ancien numéro casse le téléchargement. */
export const REPO = "https://github.com/HatiFlash/NovyDeck";
export const LATEST = `${REPO}/releases/latest`;
export const LICENSE = `${REPO}/blob/main/LICENSE`;

export type BrandId = "d6" | "xl" | "n3" | "akp153";
/** AJAZZ et Mirabox : compatibilité confirmée par Hatim, livrée avec la prochaine version. */
/** Code du compte GoatCounter (https://hatiflash.goatcounter.com). NEXT_PUBLIC_GOATCOUNTER="" au build : aucune statistique. */
export const STATS = process.env.NEXT_PUBLIC_GOATCOUNTER ?? "hatiflash";
export const BRANDS: { id: BrandId; name: string }[] = [
  { id: "d6", name: "FIFINE" },
  { id: "xl", name: "Elgato" },
  { id: "n3", name: "Mirabox" },
  { id: "akp153", name: "AJAZZ" },
];
export type VerbId = "stream" | "play" | "mix" | "code" | "light";
export const VERBS: VerbId[] = ["stream", "play", "mix", "code", "light"];
export type BlockKind = "app" | "wait" | "obs" | "volume" | "notify" | "if" | "key";
/** Libellé, valeur NovyDeck, valeur FIFINE, texte NovyDeck, texte FIFINE. Le plus petit nombre est le meilleur. */
/** Mesures [NovyDeck, FIFINE], pour les dessins du comparatif. */
export const VS_OPEN: [number, number] = [0.78, 2.8];
export const VS_DISK: [number, number] = [240, 931];
export const VS_CPU: [number, number] = [2.8, 2.1];
export const VS_RAM: [number, number] = [355, 273];
/** Échelles des dessins : processeur à 16 fils du PC de test, mémoire d’un PC de 16 Go. */
export const VS_CORES = 16, VS_RAM_FULL = 16384;
export type VsIcon = "branch" | "test" | "import" | "brands" | "ai" | "code" | "obs" | "auto" | "store" | "youtube" | "chip" | "mac" | "globe";
/** Côté gauche NovyDeck, côté droit FIFINE ; le 4e texte remplace celui de droite. */
export type VsRow = [icon: VsIcon, who: "novy" | "both" | "fifine", left: string, right?: string];
interface Block { kind: BlockKind; title: string; sub: string; indent?: string }

const fr = {
  skip: "Aller au contenu",
  nav: [["#decks", "Decks"], ["#fonctions", "Fonctions"], ["#app", "L’application"], ["#questions", "Questions"]] as [string, string][],
  navLabel: "Navigation principale", menu: "Menu", close: "Fermer", langLabel: "Switch to English", lang: "EN", download: "Télécharger",
  h1: "Le logiciel libre qui réveille ton stream deck.",
  intro: "Touches animées, macros en blocs, profils qui changent tout seuls. Gratuit, pour Windows, sans compte.",
  cta: "Télécharger pour Windows", send: "Envoyer le lien à mon PC", sent: "Lien copié. Colle-le dans un message à toi-même.", ctaNote: "Windows 10 et 11, 64 bits", source: "Voir le code",
  deckAlt: "FIFINE AmpliGame D6 en 3D, avec 15 touches allumées", deckHint: "Appuie sur une touche.", deckNote: "Démonstration : rien n’est lancé sur ton PC.", deckGroup: "Touches du deck de démonstration", deckPick: "Choisir le deck affiché",
  keys: {
    mic: ["Micro activé", "Micro coupé"], play: ["Lecture", "Pause"], volume: (v: number) => `Volume : ${v} %`, volUp: "Volume plus", volDown: "Volume moins", light: ["Lumière éteinte", "Lumière allumée"],
    obs: "OBS : scène suivante", live: ["Tu es en direct", "Direct arrêté"], audio: ["Sortie audio : enceintes", "Sortie audio : casque"], shot: "Capture d’écran", discord: "Discord ouvert", timer: "Minuteur lancé", lock: "Session verrouillée", app: "Application lancée",
    style: ["Icônes : style iOS", "Icônes : Monochrome"], next: "Page 2", prev: "Page 1",
    page2: ["Éditeur de code ouvert", "Terminal ouvert", "Dossier ouvert", "Navigateur ouvert", "Presse-papiers collé", "Raccourci envoyé", "Macro lancée", "Processeur", "Carte graphique", "Spotify ouvert", "Steam ouvert", "Twitch ouvert", "Profil Jeu", "Webcam activée", "Notification envoyée", "Mixeur ouvert", "Scène Maison lancée", "Météo"],
    light2: "Lumière", styleName: "Style des icônes",
  },
  decksTitle: "Pensé pour toutes les marques.",
  decksLead: "Près de 100 modèles reconnus, 1 seul logiciel. Chacun a sa maquette 3D, avec ses vraies touches.",
  brands: {
    d6: { models: "AmpliGame D6", text: "Le deck sur lequel NovyDeck est développé. Ferme FIFINE Control Deck avant de le brancher : il garde le port USB pour lui." },
    xl: { models: "Original, MK.2, Mini, XL, Neo, Plus, Studio, Pedal, modules 6, 15 et 32", text: "Branche-le, NovyDeck le reconnaît. Sur le Plus, les molettes et la bande tactile se règlent aussi." },
    n3: { models: "N1, N3, N4, M3, M18, XL, K1 Pro", text: "Sur le N3 : 6 touches écran, 3 boutons et 3 molettes, tous réglables." },
    akp153: { models: "AKP153, AKP03, AKP05, AKP815", text: "15 touches écran sur l’AKP153. Sur l’AKP03, 6 touches, 3 boutons et 3 molettes à régler." },
  } as Record<BrandId, { models: string; text: string }>,
  brandAlt: (n: string, m: string) => `Deck ${n} ${m} en 3D`,
  keysTitle: "1 touche, 2 fonctions.",
  keysLead: "Chaque changement est animé. Tu vois l’état sur la touche, sans regarder ton écran.",
  keysTry: "Appuie sur la touche.",
  twoState: { title: "2 états", text: "Le 1er appui lance une action, le 2e lance l’autre. L’icône s’anime et reste sur le bon état.", items: [["mic", "Micro", "Micro ouvert", "Micro coupé"], ["bulb", "Lumière", "Lumière éteinte", "Lumière allumée"], ["rec", "OBS", "Enregistrement arrêté", "Enregistrement en cours"]] as [string, string, string, string][] },
  oneKey: { title: "Plus et moins", text: "Un appui court inverse le sens. Un maintien ajuste, de plus en plus vite. Plus besoin de 2 touches.", up: "maintiens pour augmenter", down: "maintiens pour baisser", pct: (v: number) => `${v} %`, items: [["volume", "Volume"], ["sun", "Luminosité"], ["bulb", "Lampe"]] as [string, string][] },
  longKey: { title: "Court ou long", text: "2 actions sur la même touche. L’anneau se remplit pendant que tu maintiens, puis l’action longue part.", short: "Appui court", long: "Appui long", items: [["music", "Musique", "Lecture ou pause", "Piste suivante"], ["mic", "Discord", "Couper le micro", "Couper aussi le son"], ["obs", "OBS", "Scène suivante", "Passer en direct"]] as [string, string, string, string][] },
  verbsTitle: "1 touche, et c’est fait.",
  verbs: {
    stream: ["Stream.", "Change de scène, passe en direct, enregistre.", ["Commandes OBS Studio", "Commandes Discord", "Soundboard intégrée"]],
    play: ["Joue.", "Ton deck change dès que le jeu passe au premier plan.", ["1 profil par application", "Pages et dossiers", "Lancement par glisser-déposer"]],
    mix: ["Mixe.", "Baisse la musique sans toucher au reste.", ["Volume de chaque application", "Casque ou enceintes en 1 appui", "Micro coupé, état visible"]],
    code: ["Code.", "10 gestes répétitifs deviennent 1 seul.", ["Raccourcis et macros en blocs", "Conditions avec Si et Sinon", "Fenêtres, dossiers, applications"]],
    light: ["Éclaire.", "La lampe, le volet et la prise, depuis le bureau.", ["Plugin Home Assistant", "Plugin SignalRGB", "Icônes qui suivent l’état"]],
  } as Record<VerbId, [string, string, string[]]>,
  appTitle: "La vraie application.",
  appTabs: [
    { id: "add-action", title: "Glisse une action sur une touche", text: "84 modèles prêts à poser. Un .exe ou un raccourci déposé sur le deck marche aussi." },
    { id: "on-off", title: "Donne 2 actions à 1 touche", text: "Un clic sur Actions ON/OFF, puis tu choisis le 1er et le 2e appui." },
    { id: "one-key", title: "Plus et moins sur la même touche", text: "Avant, il fallait 2 touches. Coche l’option et tu libères une place : maintiens pour ajuster, appuie brièvement pour passer de + à −." },
    { id: "workshop", title: "Réordonne une macro", text: "Chaque étape est un bloc que tu déplaces. Tu simules avant de lancer." },
    { id: "icon-style", title: "Change toutes les icônes d’un coup", text: "Monochrome ou style iOS. Tes propres images ne bougent pas." },
  ],
  clipLabel: "Extrait de NovyDeck :", clipNote: "Filmé dans la vraie interface de NovyDeck, sans deck branché. Les bulles jaunes et le doigt sont ajoutés pour expliquer.", play: "Lire", pause: "Pause",
  workTitle: "Des macros en blocs. 0 script.",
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
  iconsTitle: "203 icônes qui bougent quand tu appuies.",
  iconsLead: "2 styles, une couleur de fond au choix avec le style iOS, et tes propres images, GIF ou courtes vidéos si tu préfères.",
  styleLabel: "Style des icônes", mono: "Monochrome", ios: "Style iOS",
  icons: { "audio-output": ["Sortie audio", "enceintes", "casque"], mic: ["Micro", "actif", "muet"], "play-pause": ["Lecture", "lecture", "pause"], "obs-rec": ["OBS", "arrêt", "enregistre"], plug: ["Prise", "éteinte", "allumée"], lock: ["Serrure", "fermée", "ouverte"], brightness: ["Luminosité", "basse", "haute"], theme: ["Thème", "sombre", "clair"] } as Record<string, string[]>,
  allTitle: "Et tout ça, déjà dedans.",
  all: [
    ["Touches ON/OFF", "2 états, 2 actions, 2 icônes.", "ON/OFF"], ["Profils automatiques", "Ils suivent la fenêtre au premier plan.", "Profils auto"], ["Pages et dossiers", "Autant de touches que tu veux.", "Pages"], ["Images, GIF, vidéos", "Recadrés sans modifier le fichier d’origine.", "GIF, vidéos"],
    ["Volume par application", "Le jeu, la musique et le chat séparés.", "Volumes"], ["Soundboard", "Intégrée, sans logiciel en plus.", "Soundboard"], ["Import de profils", "Depuis les logiciels Elgato, FIFINE et Stream Dock.", "Import"], ["Magasin de plugins", "Catalogue signé, téléchargements vérifiés.", "Magasin"],
    ["Plugins Stream Deck", "Ceux qui sont ouverts. Les archives chiffrées sont refusées.", "Plugins"], ["Assistant local", "Des règles hors ligne. L’IA est facultative et coupée par défaut.", "Assistant"], ["Serveur MCP", "Claude, Codex ou Cursor proposent, tu valides.", "MCP"], ["Simulation", "Tu testes avant que ça n’agisse.", "Simulation"],
    ["Sauvegardes", "Les 5 dernières configurations gardées.", "Sauvegardes"], ["Mots de passe protégés", "Chiffrés par Windows, exclus des exports.", "Mots de passe"], ["Hors ligne", "Internet sert au magasin et aux mises à jour.", "Hors ligne"], ["Clair ou sombre", "Et 8 couleurs pour l’aperçu du deck.", "Clair, sombre"],
    ["Molettes et écrans", "Appui, cran à gauche, cran à droite.", "Molettes"], ["Diagnostic guidé", "Il teste ton deck et corrige ce qu’il peut.", "Diagnostic"], ["Premier lancement guidé", "Ton deck, tes profils, puis une visite.", "Visite"], ["Préparer sans deck", "Choisis ton modèle, règle tout avant de le brancher.", "Sans deck"],
  ] as [title: string, text: string, key: string][],
  vsTitle: "Face au logiciel FIFINE.",
  vsOpen: { big: "3,6×", title: "plus rapide à s’ouvrir.", text: ["0,78 s", "2,8 s"], replay: "Relancer", clock: (s: number) => `${s.toFixed(1).replace(".", ",")} s` },
  vsDisk: { big: "3,9×", title: "plus léger sur le disque.", text: ["240 Mo", "931 Mo"] },
  vsIdle: { title: "Une fois caché, l’écart est minime.", lead: "FIFINE garde une courte avance : 82 Mo de mémoire et 0,7 % d’un cœur.", cpu: "Processeur", ram: "Mémoire", cpuText: ["2,8 % d’un cœur", "2,1 % d’un cœur"], ramText: ["355 Mo", "273 Mo"], cpuScale: "Barre entière : les 16 fils du processeur testé.", ramScale: "Barre entière : un PC de 16 Go." },
  vsYes: "Oui", vsNo: "Non",
  vsRows: [
    ["branch", "novy", "Macros avec Si et Sinon"], ["test", "novy", "Simuler sans rien lancer"], ["import", "novy", "Import des profils Elgato"], ["brands", "novy", "Près de 100 decks"], ["ai", "novy", "Touches proposées par IA"], ["code", "novy", "Code libre"],
    ["obs", "both", "OBS, sons et GIF"], ["auto", "both", "Profils automatiques"], ["store", "both", "Magasin de plugins"], ["youtube", "both", "YouTube, par un plugin"], ["globe", "both", "2 langues", "13 langues"],
    ["chip", "fifine", "Mise à jour du deck"], ["mac", "fifine", "Version Mac"],
  ] as VsRow[],
  vsHow: "Comment on a mesuré",
  vsNote: "Le 24 décembre 2026, même PC et même deck, 5 passages de chaque logiciel, valeurs médianes. Windows 11, Ryzen 7 9800X3D, FIFINE D6, NovyDeck 0.24.3 et FIFINE Control Deck 3.10. Sans les plugins, avec les programmes habituels du PC ouverts et des touches différentes de chaque côté. Processeur : part d’un seul cœur, sur 40 s. Fenêtre ouverte, NovyDeck anime le deck et monte à 14,6 %, contre 2,1 %. À l’ouverture, NovyDeck joue aussi une animation d’environ 1 s.",
  filmTitle: "Le film.", filmPlay: "Lire le film, 72 secondes, avec le son", filmNote: "",
  faqTitle: "Questions",
  faq: [
    ["C’est vraiment gratuit ?", "Oui. Le code est public, sous licence MIT. Il n’y a ni compte ni version payante."],
    ["Mon deck va marcher ?", "NovyDeck reconnaît près de 100 modèles : FIFINE, Elgato, AJAZZ, Mirabox, Corsair, Ulanzi, Loupedeck, Razer et d’autres. Il est développé et validé sur le FIFINE D6. Si le tien réagit mal, le diagnostic guidé teste ses écrans, ses touches et ses molettes, puis corrige ce qu’il peut."],
    ["Je peux essayer sans deck ?", "Oui. Le profil de démonstration et l’éditeur fonctionnent sans rien brancher."],
    ["Il faut Internet ?", "Non. NovyDeck contacte GitHub pour le magasin et les mises à jour, après ton accord. Certains plugins, comme Home Assistant, ont besoin de leur propre service."],
    ["Mes plugins Stream Deck fonctionneront ?", "Ça dépend du plugin. Ceux qui sont chiffrés par Elgato ne sont pas pris en charge."],
    ["Et sur Mac ou Linux ?", "Pas pour l’instant. NovyDeck s’appuie sur des fonctions propres à Windows."],
    ["Qui fait NovyDeck ?", "Hatim, au départ pour son propre FIFINE D6. Tu peux lire le code, signaler un problème ou proposer une amélioration sur GitHub."],
  ] as [string, string][],
  endTitle: "Gratuit. Open source. À toi.", endCta: "Télécharger NovyDeck", notes: "Notes de version", repo: "Code source", license: "Licence MIT",
  stats: "Visites et clics comptés sans cookies, avec GoatCounter.", foot: "NovyDeck est un projet indépendant. FIFINE, Elgato, Stream Deck, Mirabox et AJAZZ appartiennent à leurs propriétaires. Les decks affichés sont des reconstitutions 3D.",
};
export type Copy = typeof fr;

const en: Copy = {
  skip: "Skip to content",
  nav: [["#decks", "Decks"], ["#fonctions", "Features"], ["#app", "The app"], ["#questions", "Questions"]],
  navLabel: "Primary navigation", menu: "Menu", close: "Close", langLabel: "Passer en français", lang: "FR", download: "Download",
  h1: "The open-source app that wakes up your stream deck.",
  intro: "Animated keys, block macros, profiles that switch on their own. Free, for Windows, no account.",
  cta: "Download for Windows", send: "Send the link to my PC", sent: "Link copied. Paste it in a message to yourself.", ctaNote: "Windows 10 and 11, 64-bit", source: "View the code",
  deckAlt: "FIFINE AmpliGame D6 in 3D with 15 lit keys", deckHint: "Press a key.", deckNote: "Demo: nothing runs on your PC.", deckGroup: "Demo deck keys", deckPick: "Choose the deck shown",
  keys: {
    mic: ["Microphone on", "Microphone muted"], play: ["Playing", "Paused"], volume: (v) => `Volume: ${v}%`, volUp: "Volume up", volDown: "Volume down", light: ["Lights off", "Lights on"],
    obs: "OBS: next scene", live: ["You are live", "Stream stopped"], audio: ["Audio output: speakers", "Audio output: headphones"], shot: "Screenshot taken", discord: "Discord opened", timer: "Timer started", lock: "Session locked", app: "App launched",
    style: ["Icons: iOS style", "Icons: Monochrome"], next: "Page 2", prev: "Page 1",
    page2: ["Code editor opened", "Terminal opened", "Folder opened", "Browser opened", "Clipboard pasted", "Shortcut sent", "Macro started", "Processor", "Graphics card", "Spotify opened", "Steam opened", "Twitch opened", "Game profile", "Webcam on", "Notification sent", "Mixer opened", "Home scene started", "Weather"],
    light2: "Light", styleName: "Icon style",
  },
  decksTitle: "Built for every brand.",
  decksLead: "Nearly 100 models recognised, 1 app. Each has its own 3D mockup, with its real keys.",
  brands: {
    d6: { models: "AmpliGame D6", text: "The deck NovyDeck is developed on. Close FIFINE Control Deck before plugging it in: it keeps the USB port to itself." },
    xl: { models: "Original, MK.2, Mini, XL, Neo, Plus, Studio, Pedal, 6, 15 and 32 key modules", text: "Plug it in and NovyDeck recognises it. On the Plus, you can set the dials and the touch strip too." },
    n3: { models: "N1, N3, N4, M3, M18, XL, K1 Pro", text: "On the N3: 6 screen keys, 3 buttons and 3 knobs, all configurable." },
    akp153: { models: "AKP153, AKP03, AKP05, AKP815", text: "15 screen keys on the AKP153. On the AKP03, 6 keys, 3 buttons and 3 knobs to set up." },
  },
  brandAlt: (n, m) => `${n} ${m} deck in 3D`,
  keysTitle: "1 key, 2 functions.",
  keysLead: "Every change is animated. You see the state on the key, without looking at your screen.",
  keysTry: "Press the key.",
  twoState: { title: "2 states", text: "The 1st press runs one action, the 2nd runs the other. The icon animates and stays on the right state.", items: [["mic", "Microphone", "Mic open", "Mic muted"], ["bulb", "Light", "Light off", "Light on"], ["rec", "OBS", "Recording stopped", "Recording"]] },
  oneKey: { title: "Up and down", text: "A short press reverses the direction. Holding adjusts, faster and faster. No need for 2 keys.", up: "hold to increase", down: "hold to decrease", pct: (v) => `${v}%`, items: [["volume", "Volume"], ["sun", "Brightness"], ["bulb", "Lamp"]] },
  longKey: { title: "Short or long", text: "2 actions on the same key. The ring fills while you hold, then the long action runs.", short: "Short press", long: "Long press", items: [["music", "Music", "Play or pause", "Next track"], ["mic", "Discord", "Mute the mic", "Mute the sound too"], ["obs", "OBS", "Next scene", "Go live"]] },
  verbsTitle: "1 key, and it’s done.",
  verbs: {
    stream: ["Stream.", "Switch scenes, go live, record.", ["OBS Studio controls", "Discord controls", "Built-in soundboard"]],
    play: ["Play.", "Your deck changes as soon as the game comes to the front.", ["1 profile per app", "Pages and folders", "Drag and drop to launch"]],
    mix: ["Mix.", "Turn the music down and leave the rest alone.", ["Volume for each app", "Headphones or speakers in 1 press", "Muted mic, visible state"]],
    code: ["Code.", "10 repeated gestures become 1.", ["Shortcuts and block macros", "Conditions with If and Else", "Windows, folders, apps"]],
    light: ["Glow.", "The lamp, the blind and the plug, from your desk.", ["Home Assistant plugin", "SignalRGB plugin", "Icons that follow the state"]],
  },
  appTitle: "The real app.",
  appTabs: [
    { id: "add-action", title: "Drag an action onto a key", text: "84 ready-made templates. Dropping an .exe or a shortcut on the deck works too." },
    { id: "on-off", title: "Give 1 key 2 actions", text: "Click ON/OFF actions, then choose the 1st and the 2nd press." },
    { id: "one-key", title: "Up and down on the same key", text: "It used to take 2 keys. Tick the option and free up a slot: hold to adjust, press briefly to switch from + to −." },
    { id: "workshop", title: "Reorder a macro", text: "Each step is a block you move. Simulate before you run it." },
    { id: "icon-style", title: "Change every icon at once", text: "Monochrome or iOS style. Your own images stay as they are." },
  ],
  clipLabel: "NovyDeck clip:", clipNote: "Filmed in the real NovyDeck interface, with no deck plugged in. The yellow bubbles and the finger are added to explain.", play: "Play", pause: "Pause",
  workTitle: "Macros in blocks. 0 scripting.",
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
  iconsTitle: "203 icons that move when you press.",
  iconsLead: "2 styles, a background colour of your choice with the iOS style, plus your own images, GIFs or short videos if you prefer.",
  styleLabel: "Icon style", mono: "Monochrome", ios: "iOS style",
  icons: { "audio-output": ["Audio output", "speakers", "headphones"], mic: ["Microphone", "on", "muted"], "play-pause": ["Playback", "play", "pause"], "obs-rec": ["OBS", "stopped", "recording"], plug: ["Smart plug", "off", "on"], lock: ["Lock", "locked", "unlocked"], brightness: ["Brightness", "low", "high"], theme: ["Theme", "dark", "light"] },
  allTitle: "All this, already inside.",
  all: [
    ["ON/OFF keys", "2 states, 2 actions, 2 icons.", "ON/OFF"], ["Automatic profiles", "They follow the window in front.", "Auto profiles"], ["Pages and folders", "As many keys as you want.", "Pages"], ["Images, GIFs, videos", "Cropped without changing the original file.", "GIFs, videos"],
    ["Per-app volume", "Game, music and chat kept apart.", "Volumes"], ["Soundboard", "Built in, no extra software.", "Soundboard"], ["Profile import", "From the Elgato, FIFINE and Stream Dock apps.", "Import"], ["Plugin store", "Signed catalogue, verified downloads.", "Store"],
    ["Stream Deck plugins", "The open ones. Encrypted archives are refused.", "Plugins"], ["Local assistant", "Offline rules. AI is optional and off by default.", "Assistant"], ["MCP server", "Claude, Codex or Cursor suggest, you approve.", "MCP"], ["Simulation", "Test before anything acts.", "Simulation"],
    ["Backups", "The last 5 configurations are kept.", "Backups"], ["Protected passwords", "Encrypted by Windows, left out of exports.", "Passwords"], ["Offline", "Internet is for the store and updates.", "Offline"], ["Light or dark", "And 8 colours for the deck preview.", "Light, dark"],
    ["Knobs and screens", "Press, step left, step right.", "Dials"], ["Guided deck check", "It tests your deck and corrects what it can.", "Diagnostics"], ["Guided first launch", "Your deck, your profiles, then a tour.", "Tour"], ["Set up without a deck", "Pick your model and prepare everything first.", "No deck"],
  ],
  vsTitle: "Next to the FIFINE software.",
  vsOpen: { big: "3.6×", title: "faster to open.", text: ["0.78 s", "2.8 s"], replay: "Run it again", clock: (s) => `${s.toFixed(1)} s` },
  vsDisk: { big: "3.9×", title: "lighter on disk.", text: ["240 MB", "931 MB"] },
  vsIdle: { title: "Once hidden, the gap is tiny.", lead: "FIFINE stays slightly ahead: 82 MB of memory and 0.7% of a core.", cpu: "Processor", ram: "Memory", cpuText: ["2.8% of a core", "2.1% of a core"], ramText: ["355 MB", "273 MB"], cpuScale: "Full bar: all 16 threads of the tested processor.", ramScale: "Full bar: a 16 GB PC." },
  vsYes: "Yes", vsNo: "No",
  vsRows: [
    ["branch", "novy", "Macros with If and Else"], ["test", "novy", "Simulate, nothing runs"], ["import", "novy", "Elgato profile import"], ["brands", "novy", "Nearly 100 decks"], ["ai", "novy", "Keys suggested by AI"], ["code", "novy", "Open source"],
    ["obs", "both", "OBS, sounds and GIFs"], ["auto", "both", "Automatic profiles"], ["store", "both", "Plugin store"], ["youtube", "both", "YouTube, via a plugin"], ["globe", "both", "2 languages", "13 languages"],
    ["chip", "fifine", "Deck updates"], ["mac", "fifine", "Mac version"],
  ] as VsRow[],
  vsHow: "How we measured",
  vsNote: "On December 24, 2026, same PC and same deck, 5 runs of each, median values. Windows 11, Ryzen 7 9800X3D, FIFINE D6, NovyDeck 0.24.3 and FIFINE Control Deck 3.10. Without plugins, with the PC’s usual programs open and different keys on each side. Processor: share of a single core, over 40 s. With its window open, NovyDeck animates the deck and goes up to 14.6%, against 2.1%. On opening, NovyDeck also plays an animation of about 1 s.",
  filmTitle: "The film.", filmPlay: "Play the film, 72 seconds, with sound", filmNote: "The film is in French.",
  faqTitle: "Questions",
  faq: [
    ["Is it really free?", "Yes. The code is public under the MIT licence. There is no account and no paid version."],
    ["Will my deck work?", "NovyDeck recognises nearly 100 models: FIFINE, Elgato, AJAZZ, Mirabox, Corsair, Ulanzi, Loupedeck, Razer and others. It is developed and validated on the FIFINE D6. If yours misbehaves, the guided check tests its screens, keys and knobs, then corrects what it can."],
    ["Can I try it without a deck?", "Yes. The demo profile and the editor work with nothing plugged in."],
    ["Does it need the Internet?", "No. NovyDeck contacts GitHub for the store and updates, once you agree. Some plugins, such as Home Assistant, need their own service."],
    ["Will my Stream Deck plugins work?", "It depends on the plugin. Those encrypted by Elgato are not supported."],
    ["What about Mac or Linux?", "Not for now. NovyDeck relies on Windows-only features."],
    ["Who makes NovyDeck?", "Hatim, at first for a personal FIFINE D6. You can read the code, report a problem or suggest an improvement on GitHub."],
  ],
  endTitle: "Free. Open source. Yours.", endCta: "Download NovyDeck", notes: "Release notes", repo: "Source code", license: "MIT licence",
  stats: "Visits and clicks are counted without cookies, using GoatCounter.", foot: "NovyDeck is an independent project. FIFINE, Elgato, Stream Deck, Mirabox and AJAZZ belong to their owners. The decks shown are 3D reconstructions.",
};
export const COPY: Record<Locale, Copy> = { fr, en };
