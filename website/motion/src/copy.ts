export type Locale = "fr" | "en";

export interface MotionCopy {
  layersTitle: string;
  workshopTitle: string;
  onoffTitle: string;
  profilesTitle: string;
  storeTitle: string;
  assistantTitle: string;
  themeTitle: string;
}

export const MOTION_COPY: Record<Locale, MotionCopy> = {
  fr: {
    layersTitle: "Une touche, une macro en blocs",
    workshopTitle: "Atelier de blocs",
    onoffTitle: "Touches ON/OFF",
    profilesTitle: "Profils & pages",
    storeTitle: "Plugins & magasin",
    assistantTitle: "Assistant local",
    themeTitle: "Thème sombre & clair",
  },
  en: {
    layersTitle: "One key, a block macro",
    workshopTitle: "Block Workshop",
    onoffTitle: "ON/OFF keys",
    profilesTitle: "Profiles & pages",
    storeTitle: "Plugins & store",
    assistantTitle: "Local assistant",
    themeTitle: "Dark & light theme",
  },
};

// Exact 5x3 key rectangles measured on v0195-main-fr.png (2560x1600 -> scaled to 1600x1000)
export const KEY_GRID = {
  cols: 5,
  rows: 3,
  startX: 392,
  startY: 185,
  keyW: 124,
  keyH: 118,
  pitchX: 150,
  pitchY: 140,
  radius: 14,
} as const;

// Exact UI panel boundaries on 1600x1000 canvas (derived from 2560x1600 / 1.6)
export const UI_PANELS = {
  topH: 49,
  sidebarW: 199,
  inspectorX: 1304,
  libraryY: 660,
  statusY: 960,
} as const;

export const PALETTE = {
  bg: "#0B0F17",
  surface: "#111723",
  surfaceElevated: "#18202E",
  surfaceHover: "#222B3A",
  border: "#252F42",
  borderStrong: "#34415A",
  accent: "#3478F6",
  accentSoft: "rgba(52, 120, 246, 0.22)",
  success: "#22C58B",
  text: "#F0F4F8",
  textSecondary: "#A8B3C7",
} as const;
