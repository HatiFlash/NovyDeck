export type Locale = "fr" | "en";

export type ShotId = "keys" | "workshop" | "plugins" | "assistant";

export interface ShotEntry {
  src: Record<Locale, string>;
  alt: Record<Locale, string>;
  width: number;
  height: number;
}

export const LOGO_SHOT = {
  src: "assets/novydeck-logo.webp",
  width: 220,
  height: 220,
} as const;

/**
 * Table unique des captures de l'application.
 * Pour passer aux captures v0.19.5, remplacer uniquement les chemins, dimensions et textes alternatifs ici.
 */
export const SHOTS: Record<ShotId, ShotEntry> = {
  keys: {
    src: {
      fr: "assets/main-hi.webp",
      en: "assets/main-hi.webp",
    },
    alt: {
      fr: "Fenêtre principale de NovyDeck affichant les 15 touches du profil de démonstration, rendu hors écran sans périphérique connecté.",
      en: "Main NovyDeck window showing the 15 keys of the demo profile, rendered off-screen with no device connected.",
    },
    width: 1900,
    height: 1188,
  },
  workshop: {
    src: {
      fr: "assets/v016-workshop-cards-fr.webp",
      en: "assets/v016-workshop-cards-en.webp",
    },
    alt: {
      fr: "Atelier de blocs NovyDeck en français avec séquences, conditions et cartes d’actions, rendu hors écran.",
      en: "NovyDeck Block Workshop in English showing sequences, conditions and action cards, rendered off-screen.",
    },
    width: 1600,
    height: 1000,
  },
  plugins: {
    src: {
      fr: "assets/v0161-plugins-tab-fr.webp",
      en: "assets/v0161-plugins-tab-fr.webp",
    },
    alt: {
      fr: "Onglet Plugins de NovyDeck avec le bouton Magasin et les plugins installés, interface française rendue hors écran.",
      en: "NovyDeck Plugins tab with the Store button and installed plugins, French UI rendered off-screen.",
    },
    width: 1180,
    height: 860,
  },
  assistant: {
    src: {
      fr: "assets/v015-assistant-fr.webp",
      en: "assets/v015-assistant-en.webp",
    },
    alt: {
      fr: "Assistant local NovyDeck en français avec proposition de blocs hors ligne, rendu hors écran.",
      en: "NovyDeck local assistant in English with an offline block proposal, rendered off-screen.",
    },
    width: 1366,
    height: 768,
  },
};
