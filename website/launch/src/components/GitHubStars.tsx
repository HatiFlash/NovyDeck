"use client";

import { useEffect, useState } from "react";
import { ArrowUpRight, Star } from "lucide-react";
import {
  formatStarCount,
  formatStarsAriaLabel,
  GITHUB_REPO_API_URL,
  GITHUB_REPO_URL,
  parseStarCount,
  STARS_CACHE_KEY,
  STARS_CACHE_TTL_MS,
} from "./githubStars";
import type { Locale } from "./shots";

const CLIENT_FETCH_TIMEOUT_MS = 5_000;

interface CachedStars {
  count: number;
  ts: number;
}

function readCachedStars(): number | null {
  try {
    const raw = window.sessionStorage.getItem(STARS_CACHE_KEY);
    if (!raw) return null;
    const parsed: unknown = JSON.parse(raw);
    if (!parsed || typeof parsed !== "object") return null;
    const { count, ts } = parsed as Partial<CachedStars>;
    if (
      typeof count !== "number" ||
      !Number.isFinite(count) ||
      count < 0 ||
      typeof ts !== "number" ||
      !Number.isFinite(ts)
    ) {
      return null;
    }
    if (Date.now() - ts >= STARS_CACHE_TTL_MS) {
      return null;
    }
    return Math.floor(count);
  } catch {
    return null;
  }
}

function writeCachedStars(count: number): void {
  try {
    const payload: CachedStars = { count, ts: Date.now() };
    window.sessionStorage.setItem(STARS_CACHE_KEY, JSON.stringify(payload));
  } catch {
    // Ignore storage errors (private mode, quota, etc.)
  }
}

export function useGitHubStars(initialStars: number | null): number | null {
  const [stars, setStars] = useState<number | null>(initialStars);

  useEffect(() => {
    const cached = readCachedStars();
    if (cached !== null) {
      setStars(cached);
      return;
    }

    let active = true;
    const controller = new AbortController();
    const timer = window.setTimeout(() => controller.abort(), CLIENT_FETCH_TIMEOUT_MS);

    fetch(GITHUB_REPO_API_URL, {
      headers: { Accept: "application/vnd.github+json" },
      signal: controller.signal,
    })
      .then(async (response) => {
        if (!response.ok) return null;
        const data: unknown = await response.json();
        return parseStarCount(data);
      })
      .then((count) => {
        if (!active || count === null) return;
        setStars(count);
        writeCachedStars(count);
      })
      .catch(() => {
        // Silent fallback on network error, abort, or rate limit
      })
      .finally(() => {
        window.clearTimeout(timer);
      });

    return () => {
      active = false;
      window.clearTimeout(timer);
      controller.abort();
    };
  }, []);

  return stars;
}

function GitHubIcon({ size }: { size: number }) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="currentColor"
      aria-hidden="true"
      className="github-stars-icon"
    >
      <path d="M12 0.5C5.37 0.5 0 5.87 0 12.5c0 5.3 3.44 9.8 8.21 11.39.6.11.82-.26.82-.58 0-.29-.01-1.05-.02-2.05-3.34.73-4.04-1.61-4.04-1.61-.55-1.39-1.34-1.76-1.34-1.76-1.09-.75.08-.73.08-.73 1.21.09 1.84 1.24 1.84 1.24 1.07 1.84 2.81 1.31 3.5 1 .11-.78.42-1.31.76-1.61-2.67-.3-5.47-1.33-5.47-5.93 0-1.31.47-2.38 1.24-3.22-.12-.3-.54-1.52.12-3.18 0 0 1.01-.32 3.3 1.23a11.5 11.5 0 0 1 6.01 0c2.29-1.55 3.3-1.23 3.3-1.23.66 1.66.24 2.88.12 3.18.77.84 1.24 1.91 1.24 3.22 0 4.61-2.81 5.62-5.49 5.92.43.37.81 1.1.81 2.22 0 1.61-.01 2.9-.01 3.29 0 .32.22.7.83.58C20.56 22.3 24 17.8 24 12.5 24 5.87 18.63 0.5 12 0.5z" />
    </svg>
  );
}

export interface GitHubStarsProps {
  stars: number | null;
  locale: Locale;
  variant?: "nav" | "hero";
  label?: string;
}

export default function GitHubStars({
  stars,
  locale,
  variant = "nav",
  label = "GitHub",
}: GitHubStarsProps) {
  const formatted = stars !== null ? formatStarCount(stars, locale) : null;
  const ariaLabel = formatStarsAriaLabel(stars, locale, variant);
  const isHero = variant === "hero";

  return (
    <a
      className={isHero ? "button-secondary github-stars github-stars-hero" : "github-stars github-stars-nav"}
      href={GITHUB_REPO_URL}
      target="_blank"
      rel="noopener noreferrer"
      aria-label={ariaLabel}
      data-github-stars-variant={variant}
    >
      <GitHubIcon size={isHero ? 17 : 15} />
      <span className="github-stars-label">{label}</span>
      {formatted !== null ? (
        <>
          {" "}
          <span className="github-stars-count" data-stars-count={stars}>
            <Star size={isHero ? 14 : 13} className="github-stars-star" aria-hidden="true" />
            <span>{formatted}</span>
          </span>
        </>
      ) : null}
      {isHero ? <ArrowUpRight size={16} aria-hidden="true" /> : null}
    </a>
  );
}
