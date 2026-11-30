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
  ariaLabel: Record<Locale, string>;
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

export interface HeroMotionAsset {
  mp4: string;
  webm: string;
  poster: string;
  alt: string;
  ariaLabel: string;
  width: number;
  height: number;
}

export const PROFILES_CLIP: ShotClip = {
  webm: "assets/clips/v0195-profiles-fr.webm",
  mp4: "assets/clips/v0195-profiles-fr.mp4",
  poster: "assets/clips/v0195-profiles-fr.webp",
  ariaLabel: {
    fr: "Aperçu vidéo de NovyDeck 0.19.5 : changement de page et de profil (Stream, Montage vidéo, Musique).",
    en: "Video preview of NovyDeck 0.19.5: switching pages and profiles (Stream, Video editing, Music; interface shown in French).",
  },
  width: 1600,
  height: 1000,
};

/**
 * Table unique des captures et extraits vidéo de l'application (rendu hors écran FR/EN).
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
    caption: {
      fr: "Extrait vidéo de l’app réelle, rendu hors écran.",
      en: "Actual app clip, off-screen. Interface shown in French.",
    },
    clip: {
      webm: "assets/clips/v0195-workshop-fr.webm",
      mp4: "assets/clips/v0195-workshop-fr.mp4",
      poster: "assets/clips/v0195-workshop-fr.webp",
      ariaLabel: {
        fr: "Aperçu vidéo de l’Atelier de blocs NovyDeck 0.19.5 : ajout et organisation de blocs d’actions dans une macro.",
        en: "Video preview of the NovyDeck 0.19.5 Block Workshop: adding and arranging action blocks in a macro (interface shown in French).",
      },
      width: 1600,
      height: 1000,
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
    caption: {
      fr: "Extrait vidéo de l’app réelle, rendu hors écran.",
      en: "Actual app clip, off-screen. Interface shown in French.",
    },
    clip: {
      webm: "assets/clips/v0195-onoff-fr.webm",
      mp4: "assets/clips/v0195-onoff-fr.mp4",
      poster: "assets/clips/v0195-onoff-fr.webp",
      ariaLabel: {
        fr: "Aperçu vidéo de l’éditeur de touche ON/OFF NovyDeck 0.19.5 : configuration des cartes 1er appui et 2e appui.",
        en: "Video preview of the NovyDeck 0.19.5 ON/OFF key editor: configuring First press and Second press cards (interface shown in French).",
      },
      width: 1600,
      height: 1000,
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

export const HERO_MOTION: Record<Locale, HeroMotionAsset> = {
  fr: {
    webm: "assets/motion/novydeck-motion-fr.webm",
    mp4: "assets/motion/novydeck-motion-fr.mp4",
    poster: "assets/motion/poster-fr.webp",
    alt: "Présentation animée de NovyDeck 0.19.5 : 15 touches, Atelier de blocs, touches ON/OFF, profils, plugins, assistant local et thèmes.",
    ariaLabel: "Vidéo de présentation de NovyDeck 0.19.5 en français.",
    width: 1600,
    height: 1000,
  },
  en: {
    webm: "assets/motion/novydeck-motion-en.webm",
    mp4: "assets/motion/novydeck-motion-en.mp4",
    poster: "assets/motion/poster-en.webp",
    alt: "Animated overview of NovyDeck 0.19.5: 15 keys, Block Workshop, ON/OFF keys, profiles, plugins, local assistant and themes.",
    ariaLabel: "NovyDeck 0.19.5 overview video in English (app UI shown in French).",
    width: 1600,
    height: 1000,
  },
};
