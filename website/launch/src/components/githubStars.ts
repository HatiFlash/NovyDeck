import type { Locale } from "./content";

export const GITHUB_REPO_URL = "https://github.com/HatiFlash/NovyDeck";
export const GITHUB_REPO_API_URL = "https://api.github.com/repos/HatiFlash/NovyDeck";
export const STARS_CACHE_KEY = "novydeck:github-stars:v1";
export const STARS_CACHE_TTL_MS = 60 * 60 * 1000;

export function parseStarCount(data: unknown): number | null {
  if (!data || typeof data !== "object" || !("stargazers_count" in data)) {
    return null;
  }
  const raw = (data as { stargazers_count?: unknown }).stargazers_count;
  if (typeof raw !== "number" || !Number.isFinite(raw) || raw < 0) {
    return null;
  }
  return Math.floor(raw);
}

export function formatStarCount(count: number, locale: Locale): string {
  if (count <= 999) {
    return String(count);
  }
  const rounded = Math.round((count / 1000) * 10) / 10;
  const text = Number.isInteger(rounded) ? String(rounded) : rounded.toFixed(1);
  return locale === "fr" ? `${text.replace(".", ",")} k` : `${text}k`;
}

export function formatStarsAriaLabel(
  count: number | null,
  locale: Locale
): string {
  if (count === null) {
    return locale === "fr" ? "NovyDeck sur GitHub" : "NovyDeck on GitHub";
  }
  if (locale === "fr") {
    return count === 1
      ? "NovyDeck sur GitHub, 1 étoile"
      : `NovyDeck sur GitHub, ${count} étoiles`;
  }
  return count === 1
    ? "NovyDeck on GitHub, 1 star"
    : `NovyDeck on GitHub, ${count} stars`;
}
