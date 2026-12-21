import type { Locale, ShotClip, ShotEntry } from "./shots";

export type ReleaseViewId = "styles" | "animated" | "drop" | "weather";
export type IconStyle = "mono" | "ios";

const ROOT = "assets/v0234";

/**
 * Emplacements des captures RÉELLES de l'interface 0.23.4.
 * Tant qu'une entrée est absente, l'onglet montre sa démonstration (pictogrammes du pack).
 * Pour la remplacer : déposer les fichiers dans public/assets/v0234/ et renseigner l'entrée
 * (même format que SHOTS dans shots.ts ; `clip` facultatif).
 */
export const RELEASE_CAPTURES: Partial<Record<ReleaseViewId, ShotEntry>> = {};

/** Quinze pictogrammes du pack de base, dans l'ordre des touches du D6. */
export const STYLE_ICONS = [
  "home",
  "folder",
  "obs",
  "mic",
  "headphones",
  "play-pause",
  "volume-up",
  "lightbulb-on",
  "thermostat",
  "plug-on",
  "launch-app",
  "screenshot",
  "timer",
  "weather",
  "settings",
] as const;

export const iconSrc = (style: IconStyle, name: string) => `${ROOT}/icons/${style}/${name}.webp`;

export interface AnimatedIcon {
  id: string;
  /** Durée du GIF a→b et b→a, telle que déclarée dans catalog.json. */
  durationMs: number;
  label: Record<Locale, string>;
  states: Record<Locale, [string, string]>;
}

export const ANIMATED_ICONS: AnimatedIcon[] = [
  {
    id: "audio-output",
    durationMs: 360,
    label: { fr: "Sortie audio", en: "Audio output" },
    states: { fr: ["haut-parleur", "casque"], en: ["speaker", "headphones"] },
  },
  {
    id: "mic",
    durationMs: 360,
    label: { fr: "Micro", en: "Microphone" },
    states: { fr: ["actif", "muet"], en: ["on", "muted"] },
  },
  {
    id: "play-pause",
    durationMs: 360,
    label: { fr: "Lecture", en: "Playback" },
    states: { fr: ["lecture", "pause"], en: ["play", "pause"] },
  },
  {
    id: "obs-rec",
    durationMs: 360,
    label: { fr: "OBS", en: "OBS" },
    states: { fr: ["arrêt", "enregistre"], en: ["stopped", "recording"] },
  },
  {
    id: "plug",
    durationMs: 720,
    label: { fr: "Prise", en: "Smart plug" },
    states: { fr: ["éteinte", "allumée"], en: ["off", "on"] },
  },
  {
    id: "lock",
    durationMs: 400,
    label: { fr: "Serrure", en: "Lock" },
    states: { fr: ["fermée", "ouverte"], en: ["locked", "unlocked"] },
  },
  {
    id: "brightness",
    durationMs: 760,
    label: { fr: "Luminosité", en: "Brightness" },
    states: { fr: ["basse", "haute"], en: ["low", "high"] },
  },
  {
    id: "theme",
    durationMs: 440,
    label: { fr: "Thème", en: "Theme" },
    states: { fr: ["sombre", "clair"], en: ["dark", "light"] },
  },
];

export const restSrc = (style: IconStyle, id: string, toggled: boolean) =>
  `${ROOT}/anim/${style}/${id}-${toggled ? "b" : "a"}.webp`;
export const transitionSrc = (style: IconStyle, id: string, toggled: boolean) =>
  `${ROOT}/anim/${style}/${id}-${toggled ? "ba" : "ab"}.gif`;

const audioPreview = (style: IconStyle, name: string): ShotClip => ({
  webm: `${ROOT}/clips/v0234-audio-preview-${style}.webm`,
  mp4: `${ROOT}/clips/v0234-audio-preview-${style}.mp4`,
  poster: `${ROOT}/clips/v0234-audio-preview-${style}.webp`,
  ariaLabel: {
    fr: `Aperçu : planche des douze transitions de sortie audio, style ${name}. Rendu des icônes seules, pas une vidéo de l’application.`,
    en: `Preview: sheet of the twelve audio-output transitions, ${name} style. Icons rendered on their own, not app footage.`,
  },
  width: 756,
  height: 702,
});

export const AUDIO_PREVIEW: Record<IconStyle, ShotClip> = {
  mono: audioPreview("mono", "Monochrome"),
  ios: audioPreview("ios", "iOS"),
};

export interface WeatherKey {
  src: string;
  label: Record<Locale, string>;
}

/** Rendus produits par le code du plugin Météo avec des données de test. */
export const WEATHER_KEYS: WeatherKey[] = [
  { src: "current-sunny", label: { fr: "Soleil", en: "Sunny" } },
  { src: "current-rain", label: { fr: "Pluie", en: "Rain" } },
  { src: "current-storm", label: { fr: "Orage", en: "Storm" } },
  { src: "forecast-today", label: { fr: "Aujourd’hui", en: "Today" } },
  { src: "forecast-tomorrow", label: { fr: "Demain", en: "Tomorrow" } },
  { src: "offline", label: { fr: "Hors ligne", en: "Offline" } },
].map((key) => ({ ...key, src: `${ROOT}/weather/${key.src}.webp` }));
