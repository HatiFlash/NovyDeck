import type { Locale } from "./content";

export const GITHUB_REPO_URL = "https://github.com/HatiFlash/NovyDeck";
export const GITHUB_REPO_API_URL = "https://api.github.com/repos/HatiFlash/NovyDeck";
export const STARS_CACHE_KEY = "novydeck:github-stars:v1";
export const STARS_CACHE_TTL_MS = 60 * 60 * 1000;
const BUILD_FETCH_TIMEOUT_MS = 5_000;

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
  locale: Locale,
  variant: "nav" | "hero" = "nav"
): string {
  if (variant === "hero") {
    if (count === null) {
      return locale === "fr"
        ? "Voir sur GitHub (NovyDeck)"
        : "View on GitHub (NovyDeck)";
    }
    if (locale === "fr") {
      return count === 1
        ? "Voir sur GitHub, 1 étoile (NovyDeck)"
        : `Voir sur GitHub, ${count} étoiles (NovyDeck)`;
    }
    return count === 1
      ? "View on GitHub, 1 star (NovyDeck)"
      : `View on GitHub, ${count} stars (NovyDeck)`;
  }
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

export async function fetchGitHubStarsAtBuild(): Promise<number | null> {
  const controller = new AbortController();
  const timer = setTimeout(() => controller.abort(), BUILD_FETCH_TIMEOUT_MS);
  try {
    const headers: Record<string, string> = {
      Accept: "application/vnd.github+json",
      "User-Agent": "novydeck-website-build",
    };
    const token = process.env.GITHUB_TOKEN?.trim();
    if (token) {
      headers.Authorization = `Bearer ${token}`;
    }
    const response = await fetch(GITHUB_REPO_API_URL, {
      headers,
      signal: controller.signal,
    });
    if (!response.ok) {
      return null;
    }
    const data: unknown = await response.json();
    return parseStarCount(data);
  } catch {
    return null;
  } finally {
    clearTimeout(timer);
  }
}
