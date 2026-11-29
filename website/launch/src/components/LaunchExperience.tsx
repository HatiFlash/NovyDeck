"use client";

import { useCallback, useEffect, useRef, useState } from "react";
import dynamic from "next/dynamic";
import { ArrowUpRight, ChevronLeft, ChevronRight, Download, Maximize2, Menu, X } from "lucide-react";
import { LOGO_SHOT, SHOTS, type Locale, type ShotId } from "./shots";

const DeckScene = dynamic(() => import("./DeckScene"), { ssr: false });

const INSTALLER_URL =
  "https://github.com/HatiFlash/NovyDeck/releases/download/v0.19.5/NovyDeck-0.19.5-Setup.exe";
const RELEASE_URL = "https://github.com/HatiFlash/NovyDeck/releases/tag/v0.19.5";
const LATEST_URL = "https://github.com/HatiFlash/NovyDeck/releases/latest";
const REPO_URL = "https://github.com/HatiFlash/NovyDeck";
const LICENSE_URL = "https://github.com/HatiFlash/NovyDeck/blob/main/LICENSE";

const VIEW_ORDER: ShotId[] = ["keys", "workshop", "plugins", "assistant"];

type StatusKind = "tested" | "untested" | "unsupported";

interface AppViewCopy {
  id: ShotId;
  label: string;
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
  heroTitle: string;
  heroIntro: string;
  heroCta: string;
  heroNotes: string;
  heroMeta: string;
  deckHint: string;
  appTitle: string;
  appLead: string;
  tablistLabel: string;
  prevView: string;
  nextView: string;
  stepNavLabel: string;
  provenance: string;
  enlarge: string;
  openImage: string;
  closeDialog: string;
  views: AppViewCopy[];
  compatTitle: string;
  compatLead: string;
  compatCols: [string, string, string];
  compatRows: CompatibilityRow[];
  faqTitle: string;
  faqLead: string;
  faq: FaqItem[];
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
    heroTitle: "Piloter un stream deck sur Windows, sans le logiciel officiel.",
    heroIntro:
      "Je suis Hatim. J’ai écrit NovyDeck pour mon FIFINE AmpliGame D6 : touches personnalisées, atelier de macros en blocs et plugins locaux. Ce logiciel libre (MIT) a aussi été testé sur Elgato Stream Deck.",
    heroCta: "Télécharger 0.19.5",
    heroNotes: "Notes de version v0.19.5",
    heroMeta: "Windows 10 & 11 (64 bits) · Licence MIT · Fonctionne hors ligne",
    deckHint: "Illustration 3D du FIFINE D6",
    appTitle: "L’application",
    appLead:
      "Quatre vues de l’interface Windows. Cliquez sur une capture pour l’afficher en grand.",
    tablistLabel: "Vues de l’application NovyDeck",
    prevView: "Précédent",
    nextView: "Suivant",
    stepNavLabel: "Navigation pas à pas des vues de l’application",
    provenance: "Captures de l’app réelle, rendu hors écran.",
    enlarge: "Agrandir",
    openImage: "Ouvrir l’image",
    closeDialog: "Fermer l’aperçu agrandi",
    views: [
      {
        id: "keys",
        label: "Touches et profils",
        title: "Touches, profils et aperçu du deck",
        body: "Attribuez une image, une icône, un GIF ou une courte vidéo à chaque touche, choisissez la couleur du deck dans l’aperçu (huit teintes ou couleur libre) et organisez vos profils, pages et dossiers.",
        points: [
          "Changement automatique de profil selon la fenêtre au premier plan",
          "Faces ON/OFF séparées en conservant vos icônes personnalisées",
          "Changement de sortie audio sans faire clignoter les autres touches (0.19.5)",
        ],
      },
      {
        id: "workshop",
        label: "Atelier de blocs",
        title: "Macros visuelles en blocs",
        body: "Assemblez des séquences par glisser-déposer sans écrire de script : raccourcis clavier, délais, conditions Si/Sinon, boucles, bloc ON/OFF et actions de plugin avec leurs propres réglages.",
        points: [
          "Cartes 1er appui et 2e appui affichant le titre de chaque action de plugin",
          "Sauvegarde automatique fiabilisée qui ne bloque plus sur des réglages identiques (0.19.5)",
          "Animations d’interface désactivables dans les Réglages ou via Windows",
        ],
      },
      {
        id: "plugins",
        label: "Plugins et sécurité",
        title: "Magasin signé et protection locale",
        body: "Le magasin se connecte à GitHub uniquement après votre accord. Les mises à jour et le catalogue sont vérifiés par signature Ed25519 ; les secrets (comme le mot de passe OBS) sont chiffrés via Windows DPAPI.",
        points: [
          "Authentification des plugins natifs par contrôle du processus Windows (Job)",
          "Plugin Home Assistant (1.1.1+) avec action État automatique (pas encore testé sur serveur réel), et plugin OLED Saver séparé",
          "Export de profil sans secrets par défaut ; plugins Elgato chiffrés non pris en charge",
        ],
      },
      {
        id: "assistant",
        label: "Assistant local et diagnostic",
        title: "Règles locales et journal persistant",
        body: "L’assistant propose des blocs à partir de règles locales sans modèle. Un modèle IA local facultatif, désactivé par défaut, peut aller au-delà : rien n’est appliqué sans votre validation.",
        points: [
          "Journal écrit dans logs/novydeck.log avec rotation et secrets masqués (0.19.5)",
          "Journaux d’erreurs bornés par plugin et bouton Ouvrir le dossier des journaux",
          "Aucune télémétrie ni compte en ligne requis",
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
        a: "Oui. Le code source est publié sur GitHub sous licence MIT, sans version payante ni abonnement.",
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
    heroTitle: "Control a stream deck on Windows, without the official software.",
    heroIntro:
      "I’m Hatim. I wrote NovyDeck for my FIFINE AmpliGame D6: custom keys, a block-based macro workshop and local plugins. This open-source (MIT) software has also been tested on Elgato Stream Deck.",
    heroCta: "Download 0.19.5",
    heroNotes: "v0.19.5 release notes",
    heroMeta: "Windows 10 & 11 (64-bit) · MIT License · Works offline",
    deckHint: "3D illustration of the FIFINE D6",
    appTitle: "The app",
    appLead:
      "Four views of the Windows interface. Click any screenshot to open a larger view.",
    tablistLabel: "NovyDeck application views",
    prevView: "Previous",
    nextView: "Next",
    stepNavLabel: "Step-by-step application views navigation",
    provenance: "Actual app screenshots, rendered off-screen.",
    enlarge: "Enlarge",
    openImage: "Open image",
    closeDialog: "Close enlarged screenshot",
    views: [
      {
        id: "keys",
        label: "Keys & profiles",
        title: "Keys, profiles and deck preview",
        body: "Assign an image, icon, GIF or short video to each key, pick the preview deck colour (eight shades or a custom colour) and organize profiles, pages and folders.",
        points: [
          "Automatic profile switching based on the foreground window",
          "Separate ON/OFF key faces while keeping your custom icons",
          "Audio output switching without flashing other keys (0.19.5)",
        ],
      },
      {
        id: "workshop",
        label: "Block workshop",
        title: "Visual block-based macros",
        body: "Build sequences by drag-and-drop without writing scripts: keyboard shortcuts, delays, If/Else conditions, loops, ON/OFF blocks and plugin actions with their own settings.",
        points: [
          "First-press and second-press cards showing each plugin action’s title",
          "Reliable autosave that no longer stalls on identical plugin settings (0.19.5)",
          "Interface animations can be turned off in Settings or via Windows",
        ],
      },
      {
        id: "plugins",
        label: "Plugins & security",
        title: "Signed store and local protection",
        body: "The store connects to GitHub only after your consent. App updates and the catalogue are verified with Ed25519 signatures; secrets (such as the OBS password) are encrypted with Windows DPAPI.",
        points: [
          "Native plugin authentication verified through Windows Job objects",
          "Home Assistant plugin (1.1.1+) with Automatic state action (not yet tested on a live server), plus separate OLED Saver plugin",
          "Profile export excludes secrets by default; encrypted Elgato plugins are not supported",
        ],
      },
      {
        id: "assistant",
        label: "Local assistant & diagnostics",
        title: "Local rules and persistent journal",
        body: "The assistant suggests blocks from local rules without any model. An optional local AI model, off by default, can help beyond those rules: nothing is applied without your approval.",
        points: [
          "Journal written to logs/novydeck.log with rotation and masked secrets (0.19.5)",
          "Bounded per-plugin error logs and an Open log folder button",
          "No telemetry and no online account required",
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
        a: "Yes. The source code is published on GitHub under the MIT license, with no paid tier or subscription.",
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

const STATIC_KEYS = Array.from(
  { length: 15 },
  (_, i) => `assets/key-${String(i).padStart(2, "0")}.webp`
);

function StaticDeck({ label }: { label: string }) {
  return (
    <div className="static-deck" role="img" aria-label={label}>
      <div className="static-keys">
        {STATIC_KEYS.map((src) => (
          <img key={src} src={src} alt="" loading="eager" />
        ))}
      </div>
    </div>
  );
}

export default function LaunchExperience() {
  const [lang, setLang] = useState<Locale>("fr");
  const [menuOpen, setMenuOpen] = useState(false);
  const [compact, setCompact] = useState(false);
  const [show3D, setShow3D] = useState(false);
  const [activeView, setActiveView] = useState<ShotId>("keys");
  const [exitingView, setExitingView] = useState<ShotId | null>(null);
  const [slideDirection, setSlideDirection] = useState<1 | -1>(1);
  const [transitionSeq, setTransitionSeq] = useState(0);
  const [lightboxShot, setLightboxShot] = useState<ShotId | null>(null);

  const tabRefs = useRef<Partial<Record<ShotId, HTMLButtonElement | null>>>({});
  const closeLightboxRef = useRef<HTMLButtonElement | null>(null);
  const lastTriggerRef = useRef<HTMLButtonElement | null>(null);
  const exitTimerRef = useRef<number | null>(null);
  const touchStartRef = useRef<{ x: number; y: number } | null>(null);

  const t = CONTENT[lang];
  const currentIndex = Math.max(0, VIEW_ORDER.indexOf(activeView));
  const currentView = t.views[currentIndex] ?? t.views[0];
  const currentShot = SHOTS[currentView.id];
  const exitingShot = exitingView ? SHOTS[exitingView] : null;

  useEffect(() => {
    document.documentElement.lang = lang;
  }, [lang]);

  useEffect(() => {
    const onScroll = () => setCompact(window.scrollY > 36);
    onScroll();
    window.addEventListener("scroll", onScroll, { passive: true });

    const desktopQuery = window.matchMedia("(min-width: 900px)");
    const sync3D = () => {
      if (!desktopQuery.matches) {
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

    return () => {
      window.removeEventListener("scroll", onScroll);
      desktopQuery.removeEventListener("change", sync3D);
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
        // The close button is the dialog's only focusable control.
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
      img.src = SHOTS[id].src[lang];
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
    if (target?.getAttribute("role") === "tab") return;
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
            <img
              src={LOGO_SHOT.src}
              width={28}
              height={28}
              alt=""
            />
            <span>NovyDeck</span>
          </a>

          <nav
            id="site-nav"
            className={menuOpen ? "nav-links open" : "nav-links"}
            aria-label={t.navLabel}
          >
            {t.nav.map((item) => (
              <a
                key={item.href}
                href={item.href}
                onClick={() => setMenuOpen(false)}
              >
                {item.label}
              </a>
            ))}
          </nav>

          <div className="header-actions">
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
          <div className="frame hero-grid">
            <div className="hero-copy">
              <h1 id="hero-title">{t.heroTitle}</h1>
              <p className="hero-intro">{t.heroIntro}</p>
              <div className="hero-actions">
                <a className="button-primary" href={INSTALLER_URL}>
                  <Download size={18} aria-hidden="true" />
                  <span>{t.heroCta}</span>
                </a>
                <a
                  className="text-link"
                  href={RELEASE_URL}
                  target="_blank"
                  rel="noopener noreferrer"
                >
                  <span>{t.heroNotes}</span>
                  <ArrowUpRight size={16} aria-hidden="true" />
                </a>
              </div>
              <p className="hero-meta">{t.heroMeta}</p>
            </div>

            <div className="hero-stage" onPointerMove={handleDeckPointer}>
              <div className="stage-deck">
                {show3D ? <DeckScene label={t.deckHint} /> : <StaticDeck label={t.deckHint} />}
              </div>
            </div>
          </div>
        </section>

        <section id="app" className="app-section" aria-labelledby="app-title">
          <div className="frame">
            <div className="section-header">
              <h2 id="app-title">{t.appTitle}</h2>
              <p className="section-lead">{t.appLead}</p>
            </div>

            <div className="app-showcase" onKeyDown={handleShowcaseKeyDown}>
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
                          src={exitingShot.src[lang]}
                          alt=""
                          width={exitingShot.width}
                          height={exitingShot.height}
                        />
                      </div>
                    )}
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
                        href={currentShot.src[lang]}
                        target="_blank"
                        rel="noopener noreferrer"
                      >
                        <span>{t.openImage}</span>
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
            <div className="section-header">
              <h2 id="compatibility-title">{t.compatTitle}</h2>
              <p className="section-lead">{t.compatLead}</p>
            </div>

            <div className="table-wrap" tabIndex={0} role="region" aria-labelledby="compatibility-title">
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
                      <th scope="row" data-label={t.compatCols[0]}>{row.item}</th>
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
          <div className="frame faq-grid">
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
          <div className="frame download-grid">
            <div>
              <h2 id="download-title">{t.downloadTitle}</h2>
              <p className="section-lead">{t.downloadLead}</p>
            </div>
            <div className="download-links">
              <a className="button-primary" href={INSTALLER_URL}>
                <Download size={18} aria-hidden="true" />
                <span>{t.installerCta}</span>
              </a>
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
            <img
              src={activeLightboxEntry.src[lang]}
              alt={activeLightboxEntry.alt[lang]}
              width={activeLightboxEntry.width}
              height={activeLightboxEntry.height}
            />
          </div>
        </div>
      )}
    </>
  );
}
