"use client";
import { useEffect, useState } from "react";
import { GITHUB_REPO_API_URL, parseStarCount, STARS_CACHE_KEY, STARS_CACHE_TTL_MS } from "./githubStars";

/** Nombre relevé à la construction, puis rafraîchi chez le visiteur (au plus 1 fois par heure). */
export function useStars(built: number | null): number | null {
  const [stars, setStars] = useState(built);
  useEffect(() => {
    try {
      const saved = JSON.parse(localStorage.getItem(STARS_CACHE_KEY) || "null");
      if (saved && Number.isFinite(saved.count) && Date.now() - saved.at < STARS_CACHE_TTL_MS) { setStars(saved.count); return; }
    } catch { /* stockage bloqué */ }
    const stop = new AbortController();
    fetch(GITHUB_REPO_API_URL, { signal: stop.signal })
      .then((r) => (r.ok ? r.json() : null))
      .then((data) => {
        const count = parseStarCount(data);
        if (count === null) return;
        setStars(count);
        try { localStorage.setItem(STARS_CACHE_KEY, JSON.stringify({ count, at: Date.now() })); } catch { /* stockage bloqué */ }
      })
      .catch(() => { /* hors ligne ou limite atteinte : on garde le nombre connu */ });
    return () => stop.abort();
  }, []);
  return stars;
}
