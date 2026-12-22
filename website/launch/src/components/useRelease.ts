"use client";
import { useEffect, useState } from "react";
import { LATEST, REPO } from "./content";

const API = "https://api.github.com/repos/HatiFlash/NovyDeck/releases/latest";
const KEY = "novydeck:release:v1";
const TTL_MS = 10 * 60 * 1000;
type Release = { version: string; url: string };

/** Lit la réponse de GitHub : l'installateur Windows de la dernière version publiée, ou null. */
export function parseRelease(data: unknown): Release | null {
  const d = data as { tag_name?: unknown; assets?: { name?: unknown; browser_download_url?: unknown }[] } | null;
  const version = typeof d?.tag_name === "string" ? d.tag_name.replace(/^v/, "") : "";
  const url = Array.isArray(d?.assets) ? d.assets.find((a) => typeof a?.name === "string" && /-Setup\.exe$/i.test(a.name))?.browser_download_url : null;
  return /^\d+(\.\d+)+$/.test(version) && typeof url === "string" && url.startsWith(`${REPO}/releases/download/`) ? { version, url } : null;
}

/**
 * Lien de téléchargement : toujours la dernière version. Sans JavaScript ou si GitHub ne répond pas,
 * il mène à la page de la dernière version, sans numéro affiché. Aucun numéro n'est écrit dans le site.
 */
export function useRelease(): { version: string | null; url: string } {
  const [release, setRelease] = useState<Release | null>(null);
  useEffect(() => {
    try {
      const saved = JSON.parse(localStorage.getItem(KEY) || "null");
      if (saved && typeof saved.version === "string" && String(saved.url).startsWith(`${REPO}/releases/download/`) && Date.now() - saved.at < TTL_MS) { setRelease(saved); return; }
    } catch { /* stockage bloqué */ }
    const stop = new AbortController();
    fetch(API, { signal: stop.signal })
      .then((r) => (r.ok ? r.json() : null))
      .then((data) => {
        const found = parseRelease(data);
        if (!found) return;
        setRelease(found);
        try { localStorage.setItem(KEY, JSON.stringify({ ...found, at: Date.now() })); } catch { /* stockage bloqué */ }
      })
      .catch(() => { /* le lien vers la page de la dernière version reste en place */ });
    return () => stop.abort();
  }, []);
  return release ?? { version: null, url: LATEST };
}
