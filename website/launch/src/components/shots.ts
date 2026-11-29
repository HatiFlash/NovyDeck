export type Locale = "fr" | "en";

export type ShotId =
  | "keys"
  | "workshop"
  | "onoff"
  | "plugins"
  | "plugin-macros"
  | "assistant"
  | "appearance"
  | "media";

export interface ShotClip {
  mp4?: string;
  webm?: string;
  poster: string;
  width: number;
  height: number;
}

export interface ShotEntry {
  src: Record<Locale, string>;
  alt: Record<Locale, string>;
  caption?: Record<Locale, string>;
  clip?: ShotClip;
  width: number;
  height: number;
}

export const LOGO_SHOT = {
  src: "assets/novydeck-logo.webp",
  width: 220,
  height: 220,
} as const;

/**
 * Table unique des captures de l'application (rendu hors écran FR/EN).
 * Le champ optionnel `clip` reste vide tant que les clips vidéo ne sont pas livrés.
 */
export const SHOTS: Record<ShotId, ShotEntry> = {
  keys: {
    src: {
      fr: "assets/v0195-main-fr.webp",
      en: "assets/v0195-main-en.webp",
    },
    alt: {
      fr: "Fenêtre principale de NovyDeck 0.19.5 en français affichant les 15 touches du profil et l’aperçu du deck, rendu hors écran sans périphérique connecté.",
      en: "Main NovyDeck 0.19.5 window in English showing the 15 keys and deck preview, rendered off-screen with no device connected.",
    },
    width: 2560,
    height: 1600,
  },
  workshop: {
    src: {
      fr: "assets/v0195-workshop-fr.webp",
      en: "assets/v0195-workshop-en.webp",
    },
    alt: {
      fr: "Atelier de blocs NovyDeck 0.19.5 en français avec séquences, conditions et cartes d’actions, rendu hors écran.",
      en: "NovyDeck 0.19.5 Block Workshop in English showing sequences, conditions and action cards, rendered off-screen.",
    },
    width: 1920,
    height: 1080,
  },
  onoff: {
    src: {
      fr: "assets/v0195-onoff-fr.webp",
      en: "assets/v0195-onoff-en.webp",
    },
    alt: {
      fr: "Éditeur de touche ON/OFF NovyDeck 0.19.5 en français avec cartes 1er appui et 2e appui, rendu hors écran.",
      en: "NovyDeck 0.19.5 ON/OFF key editor in English showing First press and Second press cards, rendered off-screen.",
    },
    width: 1920,
    height: 1080,
  },
  plugins: {
    src: {
      fr: "assets/v0195-store-fr.webp",
      en: "assets/v0195-store-en.webp",
    },
    alt: {
      fr: "Magasin de plugins NovyDeck 0.19.5 en français (catalogue de démonstration), rendu hors écran.",
      en: "NovyDeck 0.19.5 Plugin Store in English (demo catalogue), rendered off-screen.",
    },
    caption: {
      fr: "Capture de l’app réelle, rendu hors écran (catalogue de démonstration).",
      en: "Actual app screenshot, rendered off-screen (demo catalogue).",
    },
    width: 1920,
    height: 1080,
  },
  "plugin-macros": {
    src: {
      fr: "assets/workshop-plugins-fr.webp",
      en: "assets/workshop-plugins-en.webp",
    },
    alt: {
      fr: "Macro dans l’Atelier de blocs combinant NovyDeck Clock et Commande Google Assistant, capture d’une version antérieure rendue hors écran.",
      en: "Block Workshop macro combining NovyDeck Clock and Google Assistant Command, earlier release off-screen capture.",
    },
    caption: {
      fr: "Capture d’une version antérieure de l’app, rendu hors écran.",
      en: "Earlier app version screenshot, rendered off-screen.",
    },
    width: 1600,
    height: 1000,
  },
  assistant: {
    src: {
      fr: "assets/v0195-assistant-fr.webp",
      en: "assets/v0195-assistant-en.webp",
    },
    alt: {
      fr: "Assistant local NovyDeck 0.19.5 en français avec proposition de blocs hors ligne, rendu hors écran.",
      en: "NovyDeck 0.19.5 local assistant in English with an offline block proposal, rendered off-screen.",
    },
    width: 1920,
    height: 1080,
  },
  appearance: {
    src: {
      fr: "assets/v0195-main-light-fr.webp",
      en: "assets/v0195-main-light-en.webp",
    },
    alt: {
      fr: "Fenêtre principale de NovyDeck 0.19.5 en thème clair (français), rendu hors écran sans périphérique connecté.",
      en: "Main NovyDeck 0.19.5 window in light theme (English), rendered off-screen with no device connected.",
    },
    width: 2560,
    height: 1600,
  },
  media: {
    src: {
      fr: "assets/novydeck-media-crop.webp",
      en: "assets/novydeck-media-crop.webp",
    },
    alt: {
      fr: "Aperçu du recadrage d’un média pour une touche du D6 sans modifier le fichier d’origine, rendu hors écran.",
      en: "Non-destructive media crop preview for a D6 key without altering the source file, rendered off-screen.",
    },
    caption: {
      fr: "Capture d’une version antérieure de l’app, rendu hors écran.",
      en: "Earlier app version screenshot, rendered off-screen.",
    },
    width: 2560,
    height: 1600,
  },
};
