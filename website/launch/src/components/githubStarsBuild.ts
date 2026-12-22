import { GITHUB_REPO_API_URL, parseStarCount } from "./githubStars";

const BUILD_FETCH_TIMEOUT_MS = 5_000;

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
