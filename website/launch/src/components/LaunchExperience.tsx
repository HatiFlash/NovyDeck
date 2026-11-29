"use client";

import { useCallback, useEffect, useRef, useState } from "react";
import {
  ArrowUpRight,
  Blocks,
  ChevronLeft,
  ChevronRight,
  Download,
  LayoutGrid,
  Maximize2,
  Menu,
  Palette,
  SlidersHorizontal,
  Sparkles,
  Store,
  ToggleRight,
  Workflow,
  X,
} from "lucide-react";
import ClipPlayer from "./ClipPlayer";
import type { StoryStepIndex } from "./DeckScene";
import GitHubStars, { useGitHubStars } from "./GitHubStars";
import StoryMedia from "./StoryMedia";
import { computeStoryLayers, computeStoryProgress } from "./storyTransition";
import { LOGO_SHOT, SHOTS, type Locale, type ShotId } from "./shots";

const INSTALLER_URL =
  "https://github.com/HatiFlash/NovyDeck/releases/download/v0.19.5/NovyDeck-0.19.5-Setup.exe";
const RELEASE_URL = "https://github.com/HatiFlash/NovyDeck/releases/tag/v0.19.5";
const LATEST_URL = "https://github.com/HatiFlash/NovyDeck/releases/latest";
const REPO_URL = "https://github.com/HatiFlash/NovyDeck";
const LICENSE_URL = "https://github.com/HatiFlash/NovyDeck/blob/main/LICENSE";

const VIEW_ORDER: ShotId[] = [
  "keys",
  "workshop",
  "onoff",
  "plugins",
  "plugin-macros",
  "assistant",
  "appearance",
  "media",
];

const VIEW_ICONS: Record<ShotId, typeof LayoutGrid> = {
  keys: LayoutGrid,
  workshop: Workflow,
  onoff: ToggleRight,
  plugins: Store,
  "plugin-macros": Blocks,
  assistant: Sparkles,
  appearance: Palette,
  media: SlidersHorizontal,
};

type StatusKind = "tested" | "untested" | "unsupported";

interface StoryStepCopy {
  id: string;
  title: string;
  body: string;
}

interface AppViewCopy {
  id: ShotId;
  label: string;
  cardDesc: string;
  title: string;
  body: string;
  points: string[];
}

interface CompatibilityRow {
  item: string;
  status: string;
  kind: StatusKind;
  notes: string;
}

interface FaqItem {
  q: string;
  a: string;
}

interface LocaleContent {
  skip: string;
  navLabel: string;
  footerNavLabel: string;
  languageLabel: string;
  languageCode: string;
  menuOpen: string;
  menuClose: string;
  nav: { href: string; label: string }[];
  headerCta: string;
  heroBadges: string[];
  heroTitleLine1: string;
  heroTitleLine2: string;
  heroIntro: string;
  heroCta: string;
  heroGithub: string;
  storyTitle: string;
  storyLead: string;
  storySteps: StoryStepCopy[];
  deckHint: string;
  featuresTitle: string;
  featuresLead: string;
  appTitle: string;
  appLead: string;
  tablistLabel: string;
  prevView: string;
  nextView: string;
  stepNavLabel: string;
  playClip: string;
  pauseClip: string;
  provenance: string;
  enlarge: string;
  openImage: string;
  openVideo: string;
  closeDialog: string;
  views: AppViewCopy[];
  compatTitle: string;
  compatLead: string;
  compatCols: [string, string, string];
  compatRows: CompatibilityRow[];
  faqTitle: string;
  faqLead: string;
  faq: FaqItem[];
  downloadBadge: string;
  downloadTitle: string;
  downloadLead: string;
  installerCta: string;
  portableLink: string;
  releaseLink: string;
  repoLink: string;
  licenseLink: string;
  footerNote: string;
  backToTop: string;
}

const CONTENT: Record<Locale, LocaleContent> = {
  fr: {
    skip: "Aller au contenu",
    navLabel: "Navigation principale",
    footerNavLabel: "Pied de page",
    languageLabel: "EN — Passer en anglais",
    languageCode: "EN",
    menuOpen: "Ouvrir le menu",
    menuClose: "Fermer le menu",
    nav: [
      { href: "#app", label: "L’application" },
      { href: "#compatibility", label: "Compatibilité" },
      { href: "#faq", label: "Questions" },
      { href: "#download", label: "Télécharger" },
    ],
    headerCta: "Télécharger 0.19.5",
    heroBadges: ["Open source · MIT", "Windows 10/11", "Écrit en Rust", "FIFINE D6"],
    heroTitleLine1: "Piloter un stream deck sur Windows,",
    heroTitleLine2: "sans le logiciel officiel.",
    heroIntro:
      "Je suis Hatim. J’ai écrit NovyDeck pour mon FIFINE AmpliGame D6 : touches personnalisées, atelier de macros en blocs et plugins locaux — testé aussi sur Elgato Stream Deck.",
    heroCta: "Télécharger 0.19.5",
    heroGithub: "Voir sur GitHub",
    storyTitle: "Votre deck réagit à chaque geste",
    storyLead:
      "Quatre choses que NovyDeck fait sur le FIFINE D6, directement depuis Windows et hors ligne.",
    storySteps: [
      {
        id: "macro",
        title: "Une touche, une macro en blocs",
        body: "Appuyez sur une touche pour enchaîner raccourcis, délais, conditions Si/Sinon et commandes OBS sans écrire de script.",
      },
      {
        id: "onoff",
        title: "Des touches ON/OFF à deux états",
        body: "Configurez un premier et un second appui côte à côte : l’icône bascule sur la seule touche pressée, sans flasher le reste du deck.",
      },
      {
        id: "profiles",
        title: "Profils et pages par usage",
        body: "Organisez vos touches par profil et par page, passez de l’un à l’autre en un clic ou laissez NovyDeck changer automatiquement de disposition selon la fenêtre active.",
      },
      {
        id: "theme",
        title: "Thème clair ou sombre, couleur du châssis",
        body: "Adaptez l’interface et la teinte de l’aperçu du deck parmi huit nuances ou une couleur libre, avec animations désactivables.",
      },
    ],
    deckHint: "Illustration 3D du FIFINE D6",
    featuresTitle: "Tout ce que couvre NovyDeck",
    featuresLead:
      "Huit briques concrètes. Cliquez sur une carte pour ouvrir la vue correspondante ci-dessous.",
    appTitle: "L’application en détail",
    appLead:
      "Huit vues de l’interface Windows, pas à pas. Utilisez Précédent / Suivant, les flèches du clavier ou cliquez sur une capture pour l’agrandir.",
    tablistLabel: "Vues de l’application NovyDeck",
    prevView: "Précédent",
    nextView: "Suivant",
    stepNavLabel: "Navigation pas à pas des vues de l’application",
    playClip: "Lire l’aperçu",
    pauseClip: "Mettre en pause",
    provenance: "Capture de l’app réelle, rendu hors écran.",
    enlarge: "Agrandir",
    openImage: "Ouvrir l’image",
    openVideo: "Ouvrir la vidéo",
    closeDialog: "Fermer l’aperçu agrandi",
    views: [
      {
        id: "keys",
        label: "Touches et profils",
        cardDesc: "15 touches LCD, dossiers, pages et changement automatique de profil selon la fenêtre active.",
        title: "Touches, profils et aperçu du deck",
        body: "Chaque touche du D6 affiche l’image, l’icône, le GIF ou la courte vidéo que vous choisissez. J’ai organisé le tout en profils, pages et dossiers qui basculent tout seuls selon la fenêtre au premier plan. Depuis la 0.19.5, changer de sortie audio ne redessine plus que la touche audio.",
        points: [
          "15 touches LCD avec réglage de la luminosité et mise en veille automatique",
          "Changement automatique de profil selon l’application au premier plan",
          "Bascule de sortie audio sans faire clignoter les autres touches de plugin (0.19.5)",
        ],
      },
      {
        id: "workshop",
        label: "Atelier de blocs",
        cardDesc: "Assemblez raccourcis, délais, conditions Si/Sinon, boucles et actions OBS par glisser-déposer.",
        title: "Macros visuelles en mode bloc",
        body: "J’ai voulu éviter d’écrire des scripts pour des automatisations simples. Dans l’Atelier, vous glissez des blocs pour enchaîner raccourcis, délais, conditions Si/Sinon, boucles et commandes OBS ou fenêtres. En 0.19.5, la sauvegarde automatique ignore les réglages identiques renvoyés par un plugin et ne reste plus bloquée.",
        points: [
          "14 conditions en temps réel (fenêtre active, audio en cours, micro muet, casque, variables)",
          "Recherche instantanée dans la bibliothèque de blocs et favoris épinglés",
          "Simulation de macro sans effet de bord système avant l’exécution réelle",
        ],
      },
      {
        id: "onoff",
        label: "Touches ON/OFF",
        cardDesc: "Cartes 1er appui et 2e appui côte à côte avec deux icônes distinctes et bloc Atelier dédié.",
        title: "Touches à deux états dans l’inspecteur",
        body: "Pour une bascule simple, inutile d’ouvrir l’Atelier : activez les actions ON/OFF dans l’inspecteur et remplissez les cartes 1er appui et 2e appui côte à côte. Vous pouvez associer deux visuels distincts en gardant vos icônes personnalisées. En 0.19.4, le bloc ON/OFF est aussi disponible dans l’Atelier et peut être piloté par l’action État automatique du plugin Home Assistant (non testé sur serveur réel).",
        points: [
          "Cartes 1er appui et 2e appui avec le titre lisible de chaque action de plugin",
          "Mise à jour de la seule touche pressée sur le D6, sans flash du logo par défaut",
          "Face Désactivé affichée quand l’état d’un plugin est encore inconnu",
        ],
      },
      {
        id: "plugins",
        label: "Plugins et magasin",
        cardDesc: "Catalogue signé Ed25519, contrôle SHA-256, secrets chiffrés DPAPI et plugins ouverts isolés.",
        title: "Magasin signé et plugins isolés",
        body: "NovyDeck reste hors ligne tant que vous n’ouvrez pas le magasin vers GitHub. Le catalogue et les mises à jour sont vérifiés par signature Ed25519, et chaque archive est contrôlée par SHA-256 avant import. Les plugins officiels incluent Horloge, Compteur, Moniteur système, Lecture en cours, Économiseur OLED, Home Assistant (1.1.1+, non testé sur serveur réel) et Commande Google Assistant.",
        points: [
          "Authentification des plugins natifs par contrôle du processus Windows (Job)",
          "Secrets (comme le mot de passe OBS) chiffrés via Windows DPAPI ; export sans secrets par défaut",
          "Plugins Stream Deck ouverts pris en charge ; archives Elgato chiffrées refusées",
        ],
      },
      {
        id: "plugin-macros",
        label: "Plugins en bloc",
        cardDesc: "Combinez les actions de plusieurs plugins installés dans une même séquence de l’Atelier.",
        title: "Enchaîner plusieurs plugins dans une macro",
        body: "La palette Plugins de l’Atelier regroupe les actions de tous vos plugins installés. Vous pouvez combiner des actions de plugins différents dans une même séquence, avec des attentes, des conditions ou des touches ON/OFF. Chaque bloc conserve ses propres réglages et démarre sa surveillance sur la page active (0.19.4).",
        points: [
          "Mélange libre entre actions de plugins, raccourcis, médias et logique",
          "Réglages HTML exécutés dans un sous-processus WebView2 isolé",
          "Chaque plugin est limité à 50 messages/s pour ne jamais figer l’interface",
        ],
      },
      {
        id: "assistant",
        label: "Assistant et journal",
        cardDesc: "Règles locales sans modèle, IA facultative désactivée par défaut et journal logs/novydeck.log.",
        title: "Règles locales, IA facultative et diagnostic",
        body: "L’assistant transforme une phrase en français ou en anglais en blocs prévisualisés grâce à des règles locales sans modèle. Un modèle IA local (llama.cpp ou Ollama) reste facultatif et désactivé par défaut, et rien n’est appliqué sans votre validation. Pour comprendre un souci, le journal est écrit dans logs/novydeck.log avec rotation et secrets masqués (0.19.5).",
        points: [
          "Journaux d’erreurs bornés par plugin et bouton Ouvrir le dossier des journaux",
          "Cinq sauvegardes rotatives de la configuration (backups/config-*.bak)",
          "Serveur MCP local (Claude, Codex, Cursor) avec aperçu et validation humaine",
        ],
      },
      {
        id: "appearance",
        label: "Thèmes et couleur",
        cardDesc: "Thème sombre ou clair rendu via wgpu, huit teintes de châssis ou couleur personnalisée.",
        title: "Thème clair ou sombre et couleur du deck",
        body: "L’interface propose un thème sombre et un thème clair, avec rendu matériel wgpu. Dans Réglages › Général, vous pouvez aussi choisir la couleur du châssis dans l’aperçu parmi huit teintes ou une couleur libre (0.17.0). Les animations d’interface sont discrètes et se coupent en un clic ou via le réglage de Windows.",
        points: [
          "Huit teintes prédéfinies (noir, graphite, blanc, argent, bleu nuit, rouge, vert, rose) ou couleur libre",
          "Panneau Activité récente repliable sur une ligne et option Démarrer réduit",
          "Interface disponible en français et en anglais, fichiers JSON faciles à traduire",
        ],
      },
      {
        id: "media",
        label: "Médias et audio",
        cardDesc: "Recadrage non destructif d’images, GIF et vidéos courtes, soundboard et volume par application.",
        title: "Recadrage non destructif, vidéos et audio",
        body: "Recadrez vos images PNG, JPEG, WebP ou SVG, vos GIF en boucle et vos courtes vidéos sans modifier le fichier d’origine, avec aperçu immédiat sur la touche. Sous Windows, Media Foundation décode les vidéos courtes sans avoir besoin de FFmpeg. Côté audio, réglez le volume d’une application précise ou basculez entre casque et enceintes.",
        points: [
          "Modes Remplir ou Ajuster, zoom 0,5×–3,0× et recentrage sur la touche",
          "Commandes multimédias, soundboard intégrée et contrôle du volume par application",
          "Import en une étape d’une sauvegarde de profils Elgato (.StreamDeckProfilesBackup)",
        ],
      },
    ],
    compatTitle: "Compatibilité et limites",
    compatLead:
      "Je teste NovyDeck sur Windows avec le matériel que j’ai sous la main. Ce tableau indique ce qui est vérifié, ce qui reste non testé et ce qui n’est pas pris en charge.",
    compatCols: ["Élément", "Statut", "Remarques"],
    compatRows: [
      {
        item: "FIFINE AmpliGame D6",
        status: "Testé",
        kind: "tested",
        notes: "15 touches LCD ; matériel principal de développement.",
      },
      {
        item: "Elgato Stream Deck",
        status: "Testé",
        kind: "tested",
        notes: "Pris en charge et testé sous Windows.",
      },
      {
        item: "Autres decks Mirabox",
        status: "Non testé",
        kind: "untested",
        notes: "Protocole proche : compatibilité attendue, non vérifiée sur matériel.",
      },
      {
        item: "Windows 10 & 11 (64 bits)",
        status: "Pris en charge",
        kind: "tested",
        notes: "Seul système pris en charge. Build 0.19.5 validé par tests Windows ciblés (pas encore testé sur deck physique).",
      },
      {
        item: "macOS et Linux",
        status: "Non pris en charge",
        kind: "unsupported",
        notes: "Dépendances Windows natives (HID, DPAPI, Job objects).",
      },
      {
        item: "Plugins Elgato chiffrés",
        status: "Non pris en charge",
        kind: "unsupported",
        notes: "Les plugins ouverts fonctionnent selon le plugin ; les archives chiffrées sont refusées.",
      },
    ],
    faqTitle: "Questions fréquentes",
    faqLead: "Réponses courtes sur la licence, le fonctionnement hors ligne et les limites.",
    faq: [
      {
        q: "Est-ce gratuit et open source ?",
        a: "Oui. Le code source est publié sur GitHub sous licence MIT.",
      },
      {
        q: "Faut-il une connexion Internet ?",
        a: "Non. NovyDeck fonctionne hors ligne. Le magasin de plugins et les mises à jour ne contactent GitHub qu’après votre accord ; certains plugins (comme Home Assistant) nécessitent leurs propres services.",
      },
      {
        q: "L’IA locale est-elle obligatoire ?",
        a: "Non. L’assistant utilise d’abord des règles locales sans modèle. L’IA locale est facultative, désactivée par défaut, et ne modifie rien sans votre accord.",
      },
      {
        q: "Tous les plugins Stream Deck fonctionnent-ils ?",
        a: "Non. La compatibilité dépend de chaque plugin. Les archives Elgato chiffrées ne sont pas prises en charge, et certains plugins tiers liés au logiciel officiel peuvent ne pas fonctionner.",
      },
      {
        q: "Pourquoi avoir écrit NovyDeck plutôt qu’utiliser le logiciel officiel ?",
        a: "Je voulais un outil léger sur Windows, sans compte, avec un atelier de macros en blocs, des journaux lisibles et un code que je peux inspecter et corriger.",
      },
    ],
    downloadBadge: "Version 0.19.5 · Windows 10 & 11 (64 bits)",
    downloadTitle: "Télécharger NovyDeck 0.19.5",
    downloadLead:
      "La version 0.19.5 corrige le blocage de sauvegarde automatique dans l’Atelier, supprime le clignotement des autres touches au changement de sortie audio et ajoute un journal persistant dans logs/novydeck.log.",
    installerCta: "Télécharger 0.19.5 (Installateur Windows)",
    portableLink: "ZIP portable et autres fichiers (releases/latest)",
    releaseLink: "Notes de version v0.19.5",
    repoLink: "Code source sur GitHub",
    licenseLink: "Licence MIT",
    footerNote: "NovyDeck — développé par Hatim pour Windows. Logiciel libre sous licence MIT.",
    backToTop: "Haut de page",
  },
  en: {
    skip: "Skip to content",
    navLabel: "Primary navigation",
    footerNavLabel: "Footer",
    languageLabel: "FR — Passer en français",
    languageCode: "FR",
    menuOpen: "Open menu",
    menuClose: "Close menu",
    nav: [
      { href: "#app", label: "The app" },
      { href: "#compatibility", label: "Compatibility" },
      { href: "#faq", label: "FAQ" },
      { href: "#download", label: "Download" },
    ],
    headerCta: "Download 0.19.5",
    heroBadges: ["Open source · MIT", "Windows 10/11", "Written in Rust", "FIFINE D6"],
    heroTitleLine1: "Control a stream deck on Windows,",
    heroTitleLine2: "without the official software.",
    heroIntro:
      "I’m Hatim. I wrote NovyDeck for my FIFINE AmpliGame D6: custom keys, a block-based macro workshop and local plugins — also tested on Elgato Stream Deck.",
    heroCta: "Download 0.19.5",
    heroGithub: "View on GitHub",
    storyTitle: "Your deck reacts to every press",
    storyLead:
      "Four things NovyDeck does on the FIFINE D6, running directly on Windows and offline.",
    storySteps: [
      {
        id: "macro",
        title: "One key, a block-based macro",
        body: "Press a single key to chain shortcuts, delays, If/Else conditions and OBS actions without writing scripts.",
      },
      {
        id: "onoff",
        title: "Two-state ON/OFF keys",
        body: "Set First press and Second press cards side by side: only the pressed key swaps icons, without flashing the rest of the deck.",
      },
      {
        id: "profiles",
        title: "Profiles & pages for each workflow",
        body: "Group your keys by profile and page, switch between them in a click, or let NovyDeck change layouts automatically based on the foreground window.",
      },
      {
        id: "theme",
        title: "Light or dark theme, custom deck colour",
        body: "Match the interface and preview deck chassis from eight shades or any custom colour, with toggleable animations.",
      },
    ],
    deckHint: "3D illustration of the FIFINE D6",
    featuresTitle: "Everything NovyDeck covers",
    featuresLead:
      "Eight focused capabilities. Click any card to jump to its detailed view below.",
    appTitle: "The app in detail",
    appLead:
      "Eight views of the Windows interface, step by step. Use Previous / Next, arrow keys or click any screenshot to open a larger view.",
    tablistLabel: "NovyDeck application views",
    prevView: "Previous",
    nextView: "Next",
    stepNavLabel: "Step-by-step application views navigation",
    playClip: "Play preview",
    pauseClip: "Pause",
    provenance: "Actual app screenshot, rendered off-screen.",
    enlarge: "Enlarge",
    openImage: "Open image",
    openVideo: "Open video",
    closeDialog: "Close enlarged preview",
    views: [
      {
        id: "keys",
        label: "Keys & profiles",
        cardDesc: "15 LCD keys, folders, pages and automatic profile switching for the active window.",
        title: "Keys, profiles and deck preview",
        body: "Each D6 key displays the image, icon, GIF or short video you choose. Everything is organized into profiles, pages and folders that switch automatically based on the foreground window. Since 0.19.5, switching audio output redraws only the audio key.",
        points: [
          "15 LCD keys with brightness control and automatic sleep",
          "Automatic profile switching based on the foreground application",
          "Audio output switching without flashing other plugin keys (0.19.5)",
        ],
      },
      {
        id: "workshop",
        label: "Block workshop",
        cardDesc: "Drag blocks to chain shortcuts, delays, If/Else conditions, loops and OBS commands.",
        title: "Visual macros in block mode",
        body: "I wanted to avoid writing scripts for everyday automations. In the Workshop, drag blocks to chain shortcuts, delays, If/Else conditions, loops and OBS or window controls. In 0.19.5, autosave ignores identical plugin settings and no longer stalls.",
        points: [
          "14 real-time conditions (active window, playing audio, muted mic, headset, variables)",
          "Instant search across the block library and pinned favorites",
          "Macro simulation with no unsolicited system side effects",
        ],
      },
      {
        id: "onoff",
        label: "ON/OFF keys",
        cardDesc: "Side-by-side First press and Second press cards with two custom faces and Workshop block.",
        title: "Two-state keys in the inspector",
        body: "For a simple toggle, you don’t need the Workshop: enable ON/OFF actions in the inspector and fill the side-by-side First press and Second press cards. You can assign two distinct faces while keeping custom icons. Since 0.19.4, the ON/OFF block is also in the Workshop and can be driven by the Home Assistant plugin’s Automatic state action (not tested on a live server).",
        points: [
          "First press and Second press cards showing readable plugin action titles",
          "Updates only the pressed key on the D6, without flashing the default logo",
          "Shows your Off face when a plugin’s state is not yet reported",
        ],
      },
      {
        id: "plugins",
        label: "Plugins & store",
        cardDesc: "Ed25519-signed catalogue, SHA-256 checks, DPAPI-encrypted secrets and isolated open plugins.",
        title: "Signed store and isolated plugins",
        body: "NovyDeck stays offline until you agree to connect the store to GitHub. Both the catalogue and app updates are verified with Ed25519 signatures, and every download is checked against SHA-256 before import. Official native plugins include Clock, Counter, System Monitor, Now Playing, OLED Saver, Home Assistant (1.1.1+, not tested on a live server) and Google Assistant Command.",
        points: [
          "Native plugin authentication verified through Windows Job objects",
          "Secrets (such as the OBS password) encrypted with Windows DPAPI; secret-free export by default",
          "Open Stream Deck plugins supported; encrypted Elgato archives are rejected",
        ],
      },
      {
        id: "plugin-macros",
        label: "Plugins in blocks",
        cardDesc: "Combine actions from multiple installed plugins inside one Workshop macro sequence.",
        title: "Chain multiple plugins in one macro",
        body: "The Workshop’s Plugins palette lists actions from every installed plugin. You can combine actions from different plugins inside the same sequence alongside delays, conditions or ON/OFF blocks. Each block keeps its own settings and starts monitoring on the active page (0.19.4).",
        points: [
          "Freely mix plugin actions with shortcuts, media controls and logic blocks",
          "HTML property inspectors run in an isolated WebView2 subprocess",
          "Each plugin is capped at 50 messages/s so it cannot freeze the interface",
        ],
      },
      {
        id: "assistant",
        label: "Assistant & journal",
        cardDesc: "Offline deterministic rules, optional local AI disabled by default and logs/novydeck.log.",
        title: "Local rules, optional AI and diagnostics",
        body: "The assistant turns an English or French sentence into previewed blocks using offline deterministic rules with no model. An optional local AI model (llama.cpp or Ollama) stays disabled by default, and nothing is applied without your confirmation. For troubleshooting, the journal writes to logs/novydeck.log with rotation and masked secrets (0.19.5).",
        points: [
          "Bounded per-plugin error logs and an Open log folder button",
          "Five rotating configuration backups (backups/config-*.bak)",
          "Built-in MCP server (Claude, Codex, Cursor) with preview and human approval",
        ],
      },
      {
        id: "appearance",
        label: "Themes & colour",
        cardDesc: "Dark and light themes rendered with wgpu, eight chassis shades or any custom colour.",
        title: "Light or dark theme and deck colour",
        body: "The interface offers both dark and light themes with wgpu hardware rendering. In Settings › General, you can also pick the preview deck chassis colour from eight shades or any custom colour (0.17.0). Interface animations stay subtle and can be turned off in one click or follow Windows.",
        points: [
          "Eight preset shades (black, graphite, white, silver, midnight blue, red, green, pink) or custom colour",
          "Collapsible Recent activity panel and Start minimized option with Windows",
          "French and English interface with simple JSON translation files",
        ],
      },
      {
        id: "media",
        label: "Media & audio",
        cardDesc: "Non-destructive image, GIF and short video cropping, built-in soundboard and per-app volume.",
        title: "Non-destructive cropping, video and audio",
        body: "Crop PNG, JPEG, WebP or SVG images, looping GIFs and short videos without altering the original file, with an instant key preview. On Windows, Media Foundation decodes short videos without requiring FFmpeg. On the audio side, control a specific app’s volume or switch between headset and speakers.",
        points: [
          "Fill or Fit modes, 0.5×–3.0× zoom and repositioning right on the key",
          "Media controls, built-in soundboard and per-application volume control",
          "One-step import of an Elgato profile backup (.StreamDeckProfilesBackup)",
        ],
      },
    ],
    compatTitle: "Compatibility & limits",
    compatLead:
      "I test NovyDeck on Windows with the hardware I have on hand. This table lists what is verified, what remains untested and what is not supported.",
    compatCols: ["Item", "Status", "Notes"],
    compatRows: [
      {
        item: "FIFINE AmpliGame D6",
        status: "Tested",
        kind: "tested",
        notes: "15 LCD keys; primary development hardware.",
      },
      {
        item: "Elgato Stream Deck",
        status: "Tested",
        kind: "tested",
        notes: "Supported and tested on Windows.",
      },
      {
        item: "Other Mirabox decks",
        status: "Untested",
        kind: "untested",
        notes: "Similar protocol: expected to work, not verified on hardware.",
      },
      {
        item: "Windows 10 & 11 (64-bit)",
        status: "Supported",
        kind: "tested",
        notes: "Only supported OS. Build 0.19.5 validated by targeted Windows tests (not yet tested on a physical deck).",
      },
      {
        item: "macOS & Linux",
        status: "Not supported",
        kind: "unsupported",
        notes: "Relies on native Windows APIs (HID, DPAPI, Job objects).",
      },
      {
        item: "Encrypted Elgato plugins",
        status: "Not supported",
        kind: "unsupported",
        notes: "Open plugins work depending on the plugin; encrypted archives are rejected.",
      },
    ],
    faqTitle: "Frequently asked questions",
    faqLead: "Short answers about the license, offline usage and limits.",
    faq: [
      {
        q: "Is it free and open source?",
        a: "Yes. The source code is published on GitHub under the MIT license.",
      },
      {
        q: "Do I need an Internet connection?",
        a: "No. NovyDeck works offline. The plugin store and update checks contact GitHub only with your consent; some plugins (such as Home Assistant) require their own services.",
      },
      {
        q: "Is local AI required?",
        a: "No. The assistant uses local rules without any model first. Local AI is optional, disabled by default, and never changes a key without your confirmation.",
      },
      {
        q: "Does every Stream Deck plugin work?",
        a: "No. Compatibility depends on the plugin. Encrypted Elgato archives are not supported, and third-party plugins tied to proprietary official features may not work.",
      },
      {
        q: "Why build NovyDeck instead of using the official software?",
        a: "I wanted a lightweight Windows tool with no account, a block-based macro workshop, readable local logs and code I can inspect and fix myself.",
      },
    ],
    downloadBadge: "Version 0.19.5 · Windows 10 & 11 (64-bit)",
    downloadTitle: "Download NovyDeck 0.19.5",
    downloadLead:
      "Version 0.19.5 fixes Workshop autosave stalls, stops other plugin keys from flashing when switching audio output, and writes a persistent journal to logs/novydeck.log.",
    installerCta: "Download 0.19.5 (Windows Installer)",
    portableLink: "Portable ZIP & other files (releases/latest)",
    releaseLink: "v0.19.5 release notes",
    repoLink: "Source code on GitHub",
    licenseLink: "MIT License",
    footerNote: "NovyDeck — built by Hatim for Windows. Open-source software under the MIT license.",
    backToTop: "Back to top",
  },
};

export default function LaunchExperience({ initialStars = null }: { initialStars?: number | null }) {
  const [lang, setLang] = useState<Locale>("fr");
  const githubStars = useGitHubStars(initialStars);
  const [menuOpen, setMenuOpen] = useState(false);
  const [compact, setCompact] = useState(false);
  const [isDesktop, setIsDesktop] = useState(true);
  const [reducedMotion, setReducedMotion] = useState(false);
  const [show3D, setShow3D] = useState(false);
  const [activeStoryStep, setActiveStoryStep] = useState<StoryStepIndex>(0);
  const [storyProgress, setStoryProgress] = useState(0);
  const [reducedExitingStep, setReducedExitingStep] = useState<StoryStepIndex | null>(null);
  const [storyReducedSeq, setStoryReducedSeq] = useState(0);
  const [activeView, setActiveView] = useState<ShotId>("keys");
  const [exitingView, setExitingView] = useState<ShotId | null>(null);
  const [slideDirection, setSlideDirection] = useState<1 | -1>(1);
  const [transitionSeq, setTransitionSeq] = useState(0);
  const [lightboxShot, setLightboxShot] = useState<ShotId | null>(null);

  const tabRefs = useRef<Partial<Record<ShotId, HTMLButtonElement | null>>>({});
  const storyStepRefs = useRef<(HTMLElement | null)[]>([]);
  const closeLightboxRef = useRef<HTMLButtonElement | null>(null);
  const lastTriggerRef = useRef<HTMLButtonElement | null>(null);
  const exitTimerRef = useRef<number | null>(null);
  const storyReducedTimerRef = useRef<number | null>(null);
  const touchStartRef = useRef<{ x: number; y: number } | null>(null);

  const t = CONTENT[lang];
  const currentIndex = Math.max(0, VIEW_ORDER.indexOf(activeView));
  const currentView = t.views[currentIndex] ?? t.views[0];
  const currentShot = SHOTS[currentView.id];
  const exitingShot = exitingView ? SHOTS[exitingView] : null;
  const heroShot = SHOTS.keys;

  useEffect(() => {
    document.documentElement.lang = lang;
  }, [lang]);

  useEffect(() => {
    const onScroll = () => setCompact(window.scrollY > 36);
    onScroll();
    window.addEventListener("scroll", onScroll, { passive: true });

    const desktopQuery = window.matchMedia("(min-width: 900px)");
    const sync3D = () => {
      const desktop = desktopQuery.matches;
      setIsDesktop(desktop);
      if (!desktop) {
        setShow3D(false);
        return;
      }
      try {
        const canvas = document.createElement("canvas");
        setShow3D(Boolean(canvas.getContext("webgl2") || canvas.getContext("webgl")));
      } catch {
        setShow3D(false);
      }
    };
    sync3D();
    desktopQuery.addEventListener("change", sync3D);

    const reducedQuery = window.matchMedia("(prefers-reduced-motion: reduce)");
    const syncReduced = () => setReducedMotion(reducedQuery.matches);
    syncReduced();
    reducedQuery.addEventListener("change", syncReduced);

    return () => {
      window.removeEventListener("scroll", onScroll);
      desktopQuery.removeEventListener("change", sync3D);
      reducedQuery.removeEventListener("change", syncReduced);
      if (storyReducedTimerRef.current !== null) {
        window.clearTimeout(storyReducedTimerRef.current);
      }
    };
  }, []);

  // Scroll-driven continuous story progress (0..3) for smooth desktop crossfades
  useEffect(() => {
    if (reducedMotion || !isDesktop) return;
    let rafId = 0;
    const updateStoryScroll = () => {
      rafId = 0;
      const nodes = storyStepRefs.current;
      if (!nodes.length) return;
      const focusY = 68 + (window.innerHeight - 68) * 0.5;
      const centers: number[] = [];
      for (let i = 0; i < nodes.length; i++) {
        const node = nodes[i];
        if (!node) return;
        const rect = node.getBoundingClientRect();
        centers.push(rect.top + rect.height * 0.5);
      }
      const nextProgress = computeStoryProgress(centers, focusY);
      setStoryProgress((prev) => (Math.abs(prev - nextProgress) > 0.0005 ? nextProgress : prev));
      const nextActive = Math.round(nextProgress) as StoryStepIndex;
      setActiveStoryStep((prev) => (prev !== nextActive ? nextActive : prev));
    };

    const scheduleUpdate = () => {
      if (rafId !== 0) return;
      rafId = window.requestAnimationFrame(updateStoryScroll);
    };

    updateStoryScroll();
    window.addEventListener("scroll", scheduleUpdate, { passive: true });
    window.addEventListener("resize", scheduleUpdate, { passive: true });
    return () => {
      if (rafId !== 0) window.cancelAnimationFrame(rafId);
      window.removeEventListener("scroll", scheduleUpdate);
      window.removeEventListener("resize", scheduleUpdate);
    };
  }, [reducedMotion, isDesktop]);

  const selectStoryStep = useCallback(
    (stepIdx: StoryStepIndex) => {
      if (isDesktop && !reducedMotion) {
        const node = storyStepRefs.current[stepIdx];
        if (node) {
          const rect = node.getBoundingClientRect();
          const focusY = 68 + (window.innerHeight - 68) * 0.5;
          const targetY = window.scrollY + rect.top + rect.height * 0.5 - focusY;
          window.scrollTo({ top: Math.max(0, targetY), behavior: "smooth" });
        }
        return;
      }
      setActiveStoryStep((prev) => {
        if (prev === stepIdx) return prev;
        if (reducedMotion && isDesktop) {
          setReducedExitingStep(prev);
          setStoryReducedSeq((seq) => seq + 1);
          if (storyReducedTimerRef.current !== null) {
            window.clearTimeout(storyReducedTimerRef.current);
          }
          storyReducedTimerRef.current = window.setTimeout(() => {
            setReducedExitingStep(null);
            storyReducedTimerRef.current = null;
          }, 200);
        }
        return stepIdx;
      });
    },
    [isDesktop, reducedMotion]
  );

  // Progressive scroll reveal: no content is ever hidden without JS or under reduced-motion
  useEffect(() => {
    const reducedMq = window.matchMedia("(prefers-reduced-motion: reduce)");
    if (reducedMq.matches || typeof IntersectionObserver === "undefined") {
      return;
    }
    const targets = Array.from(document.querySelectorAll<HTMLElement>("[data-reveal]"));
    if (!targets.length) return;

    document.documentElement.classList.add("js-reveal-ready");
    const viewportH = window.innerHeight;
    for (const el of targets) {
      if (el.getBoundingClientRect().top < viewportH * 0.96) {
        el.classList.add("is-revealed");
      }
    }

    const observer = new IntersectionObserver(
      (entries) => {
        for (const entry of entries) {
          if (entry.isIntersecting) {
            entry.target.classList.add("is-revealed");
            observer.unobserve(entry.target);
          }
        }
      },
      { rootMargin: "0px 0px -32px 0px", threshold: 0.05 }
    );
    for (const el of targets) {
      if (!el.classList.contains("is-revealed")) {
        observer.observe(el);
      }
    }

    return () => {
      observer.disconnect();
      document.documentElement.classList.remove("js-reveal-ready");
    };
  }, []);

  useEffect(() => {
    if (!lightboxShot) return;
    closeLightboxRef.current?.focus();
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "Escape") {
        event.preventDefault();
        setLightboxShot(null);
        lastTriggerRef.current?.focus();
      } else if (event.key === "Tab") {
        event.preventDefault();
        closeLightboxRef.current?.focus();
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [lightboxShot]);

  const handleDeckPointer = (event: React.PointerEvent<HTMLDivElement>) => {
    if (!show3D) return;
    const rect = event.currentTarget.getBoundingClientRect();
    window.dispatchEvent(
      new CustomEvent("novydeck:hero-pointer", {
        detail: {
          x: (event.clientX - rect.left) / rect.width - 0.5,
          y: (event.clientY - rect.top) / rect.height - 0.5,
        },
      })
    );
  };

  const handleDeckPointerLeave = () => {
    if (!show3D) return;
    window.dispatchEvent(new CustomEvent("novydeck:hero-pointer-leave"));
  };

  const goToView = useCallback(
    (nextId: ShotId, explicitDir?: 1 | -1) => {
      if (nextId === activeView) return;
      const prevIdx = VIEW_ORDER.indexOf(activeView);
      const nextIdx = VIEW_ORDER.indexOf(nextId);
      const dir: 1 | -1 = explicitDir ?? (nextIdx >= prevIdx ? 1 : -1);
      setExitingView(activeView);
      setSlideDirection(dir);
      setActiveView(nextId);
      setTransitionSeq((seq) => seq + 1);
      if (exitTimerRef.current !== null) {
        window.clearTimeout(exitTimerRef.current);
      }
      exitTimerRef.current = window.setTimeout(() => {
        setExitingView(null);
        exitTimerRef.current = null;
      }, 400);
    },
    [activeView]
  );

  const jumpToFeatureView = useCallback(
    (id: ShotId) => {
      goToView(id);
      const target = document.getElementById("app");
      if (target) {
        const reduced = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
        target.scrollIntoView({ behavior: reduced ? "auto" : "smooth", block: "start" });
      }
    },
    [goToView]
  );

  const goStep = useCallback(
    (delta: 1 | -1) => {
      const idx = VIEW_ORDER.indexOf(activeView);
      const nextIdx = (idx + delta + VIEW_ORDER.length) % VIEW_ORDER.length;
      goToView(VIEW_ORDER[nextIdx], delta);
    },
    [activeView, goToView]
  );

  useEffect(() => {
    return () => {
      if (exitTimerRef.current !== null) {
        window.clearTimeout(exitTimerRef.current);
      }
    };
  }, []);

  useEffect(() => {
    const idx = VIEW_ORDER.indexOf(activeView);
    const nextId = VIEW_ORDER[(idx + 1) % VIEW_ORDER.length];
    const prevId = VIEW_ORDER[(idx - 1 + VIEW_ORDER.length) % VIEW_ORDER.length];
    for (const id of [nextId, prevId]) {
      const img = new window.Image();
      img.src = SHOTS[id].clip ? SHOTS[id].clip.poster : SHOTS[id].src[lang];
    }
  }, [activeView, lang]);

  const handleTabKeyDown = (event: React.KeyboardEvent<HTMLButtonElement>, index: number) => {
    let nextIndex = index;
    let dir: 1 | -1 | undefined;
    if (event.key === "ArrowRight" || event.key === "ArrowDown") {
      nextIndex = (index + 1) % VIEW_ORDER.length;
      dir = 1;
    } else if (event.key === "ArrowLeft" || event.key === "ArrowUp") {
      nextIndex = (index - 1 + VIEW_ORDER.length) % VIEW_ORDER.length;
      dir = -1;
    } else if (event.key === "Home") {
      nextIndex = 0;
      dir = -1;
    } else if (event.key === "End") {
      nextIndex = VIEW_ORDER.length - 1;
      dir = 1;
    } else {
      return;
    }
    event.preventDefault();
    const nextId = VIEW_ORDER[nextIndex];
    goToView(nextId, dir);
    tabRefs.current[nextId]?.focus();
  };

  const handleShowcaseKeyDown = (event: React.KeyboardEvent<HTMLDivElement>) => {
    const target = event.target as HTMLElement | null;
    if (target?.closest("[role='tab'], .app-clip-wrap, a, input, textarea, select")) return;
    if (event.key === "ArrowRight") {
      event.preventDefault();
      goStep(1);
    } else if (event.key === "ArrowLeft") {
      event.preventDefault();
      goStep(-1);
    }
  };

  const handleTouchStart = (event: React.TouchEvent<HTMLDivElement>) => {
    if (event.touches.length !== 1) return;
    const touch = event.touches[0];
    touchStartRef.current = { x: touch.clientX, y: touch.clientY };
  };

  const handleTouchEnd = (event: React.TouchEvent<HTMLDivElement>) => {
    const start = touchStartRef.current;
    touchStartRef.current = null;
    if (!start || event.changedTouches.length !== 1) return;
    const touch = event.changedTouches[0];
    const dx = touch.clientX - start.x;
    const dy = touch.clientY - start.y;
    if (Math.abs(dx) >= 44 && Math.abs(dx) > Math.abs(dy) * 1.2) {
      goStep(dx < 0 ? 1 : -1);
    }
  };

  const openLightbox = (shotId: ShotId, trigger: HTMLButtonElement | null) => {
    lastTriggerRef.current = trigger;
    setLightboxShot(shotId);
  };

  const closeLightbox = () => {
    setLightboxShot(null);
    lastTriggerRef.current?.focus();
  };

  const activeLightboxEntry = lightboxShot ? SHOTS[lightboxShot] : null;
  const activeLightboxView = lightboxShot
    ? t.views.find((v) => v.id === lightboxShot) ?? null
    : null;

  return (
    <>
      <noscript>
        <style>{`@media (max-width: 899px) {
          .nav-links { display: flex !important; }
          .menu-button { display: none !important; }
        }`}</style>
      </noscript>
      <a className="skip-link" href="#main">
        {t.skip}
      </a>

      <header className={compact ? "site-header is-compact" : "site-header"}>
        <div className="frame header-content">
          <a className="brand" href="#top">
            <img src={LOGO_SHOT.src} width={28} height={28} alt="" />
            <span>NovyDeck</span>
          </a>

          <nav
            id="site-nav"
            className={menuOpen ? "nav-links open" : "nav-links"}
            aria-label={t.navLabel}
          >
            {t.nav.map((item) => (
              <a key={item.href} href={item.href} onClick={() => setMenuOpen(false)}>
                {item.label}
              </a>
            ))}
          </nav>

          <div className="header-actions">
            <GitHubStars stars={githubStars} locale={lang} variant="nav" />
            <button
              type="button"
              className="language"
              onClick={() => setLang((prev) => (prev === "fr" ? "en" : "fr"))}
              aria-label={t.languageLabel}
            >
              {t.languageCode}
            </button>
            <a className="header-cta" href={INSTALLER_URL}>
              <Download size={15} aria-hidden="true" />
              <span>{t.headerCta}</span>
            </a>
            <button
              type="button"
              className="menu-button"
              aria-expanded={menuOpen}
              aria-controls="site-nav"
              aria-label={menuOpen ? t.menuClose : t.menuOpen}
              onClick={() => setMenuOpen((prev) => !prev)}
            >
              {menuOpen ? <X size={19} aria-hidden="true" /> : <Menu size={19} aria-hidden="true" />}
            </button>
          </div>
        </div>
      </header>

      <main id="main">
        <section id="top" className="hero" aria-labelledby="hero-title">
          <div className="hero-grid-bg" aria-hidden="true" />
          <div className="frame hero-inner">
            <ul className="hero-badges" aria-label="NovyDeck">
              {t.heroBadges.map((badge) => (
                <li key={badge} className="hero-badge">
                  {badge}
                </li>
              ))}
            </ul>

            <h1 id="hero-title" className="hero-title">
              <span>{t.heroTitleLine1}</span>
              <span className="hero-title-accent">{t.heroTitleLine2}</span>
            </h1>

            <p className="hero-intro">{t.heroIntro}</p>

            <div className="hero-actions">
              <a className="button-primary" href={INSTALLER_URL}>
                <Download size={18} aria-hidden="true" />
                <span>{t.heroCta}</span>
              </a>
              <GitHubStars
                stars={githubStars}
                locale={lang}
                variant="hero"
                label={t.heroGithub}
              />
            </div>

            <div className="hero-window-wrap">
              <div className="hero-window-glow" aria-hidden="true" />
              <figure className="hero-window">
                <img
                  src={heroShot.src[lang]}
                  alt={heroShot.alt[lang]}
                  width={heroShot.width}
                  height={heroShot.height}
                  fetchPriority="high"
                />
              </figure>
            </div>
          </div>
        </section>

        <section
          id="story"
          className="story-section"
          aria-labelledby="story-title"
          data-story-step={activeStoryStep}
        >
          <div className="frame">
            <div className="section-header" data-reveal="">
              <h2 id="story-title">{t.storyTitle}</h2>
              <p className="section-lead">{t.storyLead}</p>
            </div>

            <div className="story-layout">
              {isDesktop && (
                <div
                  className="story-stage"
                  data-story-step={activeStoryStep}
                  data-story-progress={reducedMotion ? String(activeStoryStep) : storyProgress.toFixed(3)}
                >
                  <div className="story-stage-viewport">
                    {reducedMotion ? (
                      <>
                        {reducedExitingStep !== null && reducedExitingStep !== activeStoryStep && (
                          <div
                            key={`reduced-exit-${reducedExitingStep}`}
                            className="story-stage-layer is-exiting-reduced"
                            data-story-layer={reducedExitingStep}
                            style={{ zIndex: 1 }}
                          >
                            <StoryMedia
                              stepIndex={reducedExitingStep}
                              isActive={false}
                              isVisible
                              lang={lang}
                              show3D={show3D}
                              deckHint={t.deckHint}
                              playClipLabel={t.playClip}
                              pauseClipLabel={t.pauseClip}
                            />
                          </div>
                        )}
                        <div
                          key={`reduced-active-${activeStoryStep}`}
                          className={
                            storyReducedSeq > 0
                              ? "story-stage-layer is-entering-reduced"
                              : "story-stage-layer"
                          }
                          data-story-layer={activeStoryStep}
                          style={{ zIndex: 2 }}
                        >
                          <StoryMedia
                            stepIndex={activeStoryStep}
                            isActive
                            isVisible
                            lang={lang}
                            show3D={show3D}
                            deckHint={t.deckHint}
                            playClipLabel={t.playClip}
                            pauseClipLabel={t.pauseClip}
                            onDeckPointerMove={handleDeckPointer}
                            onDeckPointerLeave={handleDeckPointerLeave}
                          />
                        </div>
                      </>
                    ) : (
                      computeStoryLayers(storyProgress).map((layer) => (
                        <div
                          key={layer.stepIndex}
                          className="story-stage-layer"
                          data-story-layer={layer.stepIndex}
                          style={{
                            opacity: layer.opacity,
                            transform: `translate3d(0, ${layer.translateY.toFixed(2)}px, 0) scale(${layer.scale.toFixed(4)})`,
                            zIndex: layer.zIndex,
                            pointerEvents: layer.isPrimary ? "auto" : "none",
                          }}
                        >
                          <StoryMedia
                            stepIndex={layer.stepIndex}
                            isActive={layer.isPrimary}
                            isVisible={layer.opacity > 0}
                            lang={lang}
                            show3D={show3D}
                            deckHint={t.deckHint}
                            playClipLabel={t.playClip}
                            pauseClipLabel={t.pauseClip}
                            onDeckPointerMove={layer.isPrimary ? handleDeckPointer : undefined}
                            onDeckPointerLeave={layer.isPrimary ? handleDeckPointerLeave : undefined}
                          />
                        </div>
                      ))
                    )}
                  </div>
                </div>
              )}

              <div className="story-steps">
                {t.storySteps.map((step, idx) => {
                  const stepIdx = idx as StoryStepIndex;
                  const isActive = activeStoryStep === stepIdx;
                  return (
                    <article
                      key={step.id}
                      ref={(el) => {
                        storyStepRefs.current[idx] = el;
                      }}
                      data-step-index={idx}
                      className={isActive ? "story-step is-active" : "story-step"}
                      onClick={() => selectStoryStep(stepIdx)}
                    >
                      <h3>{step.title}</h3>
                      <p>{step.body}</p>
                      {!isDesktop && (
                        <div className="story-step-media">
                          <StoryMedia
                            stepIndex={stepIdx}
                            isActive={isActive}
                            lang={lang}
                            show3D={false}
                            deckHint={t.deckHint}
                            playClipLabel={t.playClip}
                            pauseClipLabel={t.pauseClip}
                          />
                        </div>
                      )}
                    </article>
                  );
                })}
              </div>
            </div>
          </div>
        </section>

        <section id="features" className="features-section" aria-labelledby="features-title">
          <div className="frame">
            <div className="section-header" data-reveal="">
              <h2 id="features-title">{t.featuresTitle}</h2>
              <p className="section-lead">{t.featuresLead}</p>
            </div>

            <div className="features-grid" data-reveal="">
              {t.views.map((view) => {
                const Icon = VIEW_ICONS[view.id];
                const isSelected = activeView === view.id;
                return (
                  <button
                    key={view.id}
                    type="button"
                    className={isSelected ? "feature-card is-selected" : "feature-card"}
                    data-feature-id={view.id}
                    onClick={() => jumpToFeatureView(view.id)}
                  >
                    <span className="feature-card-head">
                      <Icon size={18} className="feature-card-icon" aria-hidden="true" />
                      <span className="feature-card-title">{view.label}</span>
                    </span>
                    <span className="feature-card-desc">{view.cardDesc}</span>
                  </button>
                );
              })}
            </div>
          </div>
        </section>

        <section id="app" className="app-section" aria-labelledby="app-title">
          <div className="frame">
            <div className="section-header" data-reveal="">
              <h2 id="app-title">{t.appTitle}</h2>
              <p className="section-lead">{t.appLead}</p>
            </div>

            <div className="app-showcase" onKeyDown={handleShowcaseKeyDown} data-reveal="">
              <div className="app-tabs" role="tablist" aria-label={t.tablistLabel}>
                {t.views.map((view, index) => {
                  const selected = view.id === activeView;
                  return (
                    <button
                      key={view.id}
                      ref={(el) => {
                        tabRefs.current[view.id] = el;
                      }}
                      type="button"
                      role="tab"
                      id={`tab-${view.id}`}
                      aria-selected={selected}
                      aria-controls={`panel-${view.id}`}
                      tabIndex={selected ? 0 : -1}
                      className={selected ? "app-tab is-active" : "app-tab"}
                      onClick={() => goToView(view.id)}
                      onKeyDown={(event) => handleTabKeyDown(event, index)}
                    >
                      {view.label}
                    </button>
                  );
                })}
              </div>

              <div
                role="tabpanel"
                id={`panel-${currentView.id}`}
                aria-labelledby={`tab-${currentView.id}`}
                className="app-panel"
                style={{ "--slide-dir": slideDirection } as React.CSSProperties}
                onTouchStart={handleTouchStart}
                onTouchEnd={handleTouchEnd}
              >
                <div className="app-step-bar" role="group" aria-label={t.stepNavLabel}>
                  <button
                    type="button"
                    className="app-step-btn"
                    onClick={() => goStep(-1)}
                    aria-label={t.prevView}
                  >
                    <ChevronLeft size={16} aria-hidden="true" />
                    <span>{t.prevView}</span>
                  </button>

                  <div className="app-step-status">
                    <span className="app-step-counter" aria-live="polite">
                      {currentIndex + 1} / {t.views.length}
                    </span>
                    <div className="app-step-dots">
                      {t.views.map((view) => {
                        const selected = view.id === activeView;
                        return (
                          <button
                            key={view.id}
                            type="button"
                            className={selected ? "app-step-dot is-active" : "app-step-dot"}
                            onClick={() => goToView(view.id)}
                            aria-label={view.label}
                            aria-current={selected ? "step" : undefined}
                          />
                        );
                      })}
                    </div>
                  </div>

                  <button
                    type="button"
                    className="app-step-btn"
                    onClick={() => goStep(1)}
                    aria-label={t.nextView}
                  >
                    <span>{t.nextView}</span>
                    <ChevronRight size={16} aria-hidden="true" />
                  </button>
                </div>

                <div className="app-copy-sizer">
                  {t.views.map((view) => {
                    const isCurrent = view.id === currentView.id;
                    return (
                      <div
                        key={isCurrent ? `${view.id}-${transitionSeq}` : `sizer-${view.id}`}
                        className={
                          isCurrent
                            ? transitionSeq > 0
                              ? "app-panel-copy is-active is-entering"
                              : "app-panel-copy is-active"
                            : "app-panel-copy is-sizer"
                        }
                        aria-hidden={!isCurrent || undefined}
                      >
                        <div className="app-panel-summary">
                          <h3>{view.title}</h3>
                          <p>{view.body}</p>
                        </div>
                        <ul className="app-points">
                          {view.points.map((point) => (
                            <li key={point}>{point}</li>
                          ))}
                        </ul>
                      </div>
                    );
                  })}
                </div>

                <figure className="app-shot-figure">
                  <div className="app-media-stage">
                    {exitingShot && exitingView && (
                      <div
                        key={`exit-${exitingView}-${transitionSeq}`}
                        className="app-media-layer is-exiting"
                        aria-hidden="true"
                      >
                        <img
                          src={exitingShot.clip ? exitingShot.clip.poster : exitingShot.src[lang]}
                          alt=""
                          width={exitingShot.clip ? exitingShot.clip.width : exitingShot.width}
                          height={exitingShot.clip ? exitingShot.clip.height : exitingShot.height}
                        />
                      </div>
                    )}
                    {currentShot.clip ? (
                      <ClipPlayer
                        key={`enter-clip-${currentView.id}-${transitionSeq}`}
                        clip={currentShot.clip}
                        alt={currentShot.clip.ariaLabel[lang]}
                        isActive={currentView.id === activeView && lightboxShot === null}
                        playLabel={t.playClip}
                        pauseLabel={t.pauseClip}
                        className={
                          transitionSeq > 0
                            ? "app-media-layer is-entering"
                            : "app-media-layer"
                        }
                      />
                    ) : (
                      <button
                        key={`enter-${currentView.id}-${transitionSeq}`}
                        type="button"
                        className={
                          transitionSeq > 0
                            ? "app-shot-button app-media-layer is-entering"
                            : "app-shot-button app-media-layer"
                        }
                        onClick={(event) => openLightbox(currentView.id, event.currentTarget)}
                        aria-label={`${t.enlarge} : ${currentView.label}`}
                      >
                        <img
                          src={currentShot.src[lang]}
                          alt={currentShot.alt[lang]}
                          width={currentShot.width}
                          height={currentShot.height}
                        />
                      </button>
                    )}
                  </div>
                  <figcaption className="app-shot-bar">
                    <span className="app-provenance">{currentShot.caption?.[lang] ?? t.provenance}</span>
                    <span className="app-shot-actions">
                      <button
                        type="button"
                        className="inline-action"
                        onClick={(event) => openLightbox(currentView.id, event.currentTarget)}
                      >
                        <Maximize2 size={14} aria-hidden="true" />
                        <span>{t.enlarge}</span>
                      </button>
                      <a
                        className="inline-action"
                        href={
                          currentShot.clip
                            ? (currentShot.clip.mp4 ?? currentShot.clip.webm ?? currentShot.src[lang])
                            : currentShot.src[lang]
                        }
                        target="_blank"
                        rel="noopener noreferrer"
                      >
                        <span>{currentShot.clip ? t.openVideo : t.openImage}</span>
                        <ArrowUpRight size={14} aria-hidden="true" />
                      </a>
                    </span>
                  </figcaption>
                </figure>
              </div>
            </div>

            <noscript>
              <div className="noscript-views">
                {t.views.slice(1).map((view) => {
                  const entry = SHOTS[view.id];
                  return (
                    <article key={view.id} className="noscript-view">
                      <h3>{view.title}</h3>
                      <p>{view.body}</p>
                      <img
                        src={entry.src[lang]}
                        alt={entry.alt[lang]}
                        width={entry.width}
                        height={entry.height}
                      />
                    </article>
                  );
                })}
              </div>
            </noscript>
          </div>
        </section>

        <section
          id="compatibility"
          className="compatibility-section"
          aria-labelledby="compatibility-title"
        >
          <div className="frame">
            <div className="section-header" data-reveal="">
              <h2 id="compatibility-title">{t.compatTitle}</h2>
              <p className="section-lead">{t.compatLead}</p>
            </div>

            <div
              className="table-wrap"
              tabIndex={0}
              role="region"
              aria-labelledby="compatibility-title"
              data-reveal=""
            >
              <table className="compat-table">
                <thead>
                  <tr>
                    <th scope="col">{t.compatCols[0]}</th>
                    <th scope="col">{t.compatCols[1]}</th>
                    <th scope="col">{t.compatCols[2]}</th>
                  </tr>
                </thead>
                <tbody>
                  {t.compatRows.map((row) => (
                    <tr key={row.item}>
                      <th scope="row" data-label={t.compatCols[0]}>
                        {row.item}
                      </th>
                      <td data-label={t.compatCols[1]}>
                        <span className={`status-label status-${row.kind}`}>
                          <span className="status-dot" aria-hidden="true" />
                          {row.status}
                        </span>
                      </td>
                      <td data-label={t.compatCols[2]}>{row.notes}</td>
                    </tr>
                  ))}
                </tbody>
              </table>
            </div>
          </div>
        </section>

        <section id="faq" className="faq-section" aria-labelledby="faq-title">
          <div className="frame faq-grid" data-reveal="">
            <div className="section-header">
              <h2 id="faq-title">{t.faqTitle}</h2>
              <p className="section-lead">{t.faqLead}</p>
            </div>
            <div className="faq-list">
              {t.faq.map((item) => (
                <details key={item.q}>
                  <summary>
                    <span>{item.q}</span>
                    <span className="plus" aria-hidden="true">
                      +
                    </span>
                  </summary>
                  <p>{item.a}</p>
                </details>
              ))}
            </div>
          </div>
        </section>

        <section
          id="download"
          className="download-section"
          aria-labelledby="download-title"
        >
          <div className="frame download-centered" data-reveal="">
            <p className="download-badge">{t.downloadBadge}</p>
            <h2 id="download-title">{t.downloadTitle}</h2>
            <p className="section-lead">{t.downloadLead}</p>
            <div className="download-primary-wrap">
              <a className="button-primary" href={INSTALLER_URL}>
                <Download size={18} aria-hidden="true" />
                <span>{t.installerCta}</span>
              </a>
            </div>
            <div className="download-secondary-links">
              <a
                className="text-link"
                href={LATEST_URL}
                target="_blank"
                rel="noopener noreferrer"
              >
                <span>{t.portableLink}</span>
                <ArrowUpRight size={16} aria-hidden="true" />
              </a>
              <a
                className="text-link"
                href={RELEASE_URL}
                target="_blank"
                rel="noopener noreferrer"
              >
                <span>{t.releaseLink}</span>
                <ArrowUpRight size={16} aria-hidden="true" />
              </a>
              <a
                className="text-link"
                href={REPO_URL}
                target="_blank"
                rel="noopener noreferrer"
              >
                <span>{t.repoLink}</span>
                <ArrowUpRight size={16} aria-hidden="true" />
              </a>
            </div>
          </div>
        </section>
      </main>

      <footer className="site-footer">
        <div className="frame footer-grid">
          <div>
            <a href="#top" className="brand">
              <img src={LOGO_SHOT.src} width={28} height={28} alt="" />
              <span>NovyDeck</span>
            </a>
            <p>{t.footerNote}</p>
          </div>
          <nav aria-label={t.footerNavLabel}>
            <a href={REPO_URL} target="_blank" rel="noopener noreferrer">
              GitHub
            </a>
            <a href={RELEASE_URL} target="_blank" rel="noopener noreferrer">
              v0.19.5
            </a>
            <a href={LICENSE_URL} target="_blank" rel="noopener noreferrer">
              {t.licenseLink}
            </a>
            <a href="#top">{t.backToTop}</a>
          </nav>
        </div>
      </footer>

      {activeLightboxEntry && activeLightboxView && (
        <div
          className="lightbox"
          role="dialog"
          aria-modal="true"
          aria-label={activeLightboxView.label}
          onClick={(event) => {
            if (event.target === event.currentTarget) closeLightbox();
          }}
        >
          <div className="lightbox-content">
            <div className="lightbox-header">
              <p>{activeLightboxView.label}</p>
              <button
                ref={closeLightboxRef}
                type="button"
                className="lightbox-close"
                onClick={closeLightbox}
                aria-label={t.closeDialog}
              >
                <X size={20} aria-hidden="true" />
              </button>
            </div>
            {activeLightboxEntry.clip ? (
              <video
                controls
                muted
                loop
                playsInline
                preload="metadata"
                poster={activeLightboxEntry.clip.poster}
                width={activeLightboxEntry.clip.width}
                height={activeLightboxEntry.clip.height}
                aria-label={activeLightboxEntry.clip.ariaLabel[lang]}
              >
                {activeLightboxEntry.clip.webm && (
                  <source src={activeLightboxEntry.clip.webm} type="video/webm" />
                )}
                {activeLightboxEntry.clip.mp4 && (
                  <source src={activeLightboxEntry.clip.mp4} type="video/mp4" />
                )}
              </video>
            ) : (
              <img
                src={activeLightboxEntry.src[lang]}
                alt={activeLightboxEntry.alt[lang]}
                width={activeLightboxEntry.width}
                height={activeLightboxEntry.height}
              />
            )}
          </div>
        </div>
      )}
    </>
  );
}
