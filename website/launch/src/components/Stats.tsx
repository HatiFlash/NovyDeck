"use client";
import { useEffect } from "react";
import { STATS } from "./content";

type Counter = { count?: (o: { path: string; title: string; event: boolean }) => void };
/** Clics suivis : où l’on clique dans la page, et le nom affiché dans GoatCounter. */
const CLICKS: [selector: string, path: string, title: string][] = [
  ["header .btn.small", "clic-telecharger-menu", "Télécharger (en-tête)"],
  [".hero-side a.btn", "clic-telecharger-accueil", "Télécharger (accueil)"],
  [".end a.btn", "clic-telecharger-fin", "Télécharger (bas de page)"],
  [".send button", "clic-envoyer-lien", "Envoyer le lien à mon PC"],
  ["header .gh, .end footer nav a", "clic-github", "Liens GitHub"],
  [".film > button", "clic-film", "Lire le film"],
];

/** Statistiques anonymes, sans cookies (GoatCounter). Rien n’est chargé tant que STATS est vide. */
export default function Stats() {
  useEffect(() => {
    if (!STATS) return;
    if (!document.querySelector("script[data-goatcounter]")) {
      const s = document.createElement("script");
      s.async = true; s.src = "https://gc.zgo.at/count.js"; s.dataset.goatcounter = `https://${STATS}.goatcounter.com/count`;
      document.head.append(s);
    }
    const click = (e: MouseEvent) => {
      const hit = CLICKS.find(([selector]) => (e.target as Element).closest?.(selector));
      if (hit) (window as unknown as { goatcounter?: Counter }).goatcounter?.count?.({ path: hit[1], title: hit[2], event: true });
    };
    document.addEventListener("click", click, true);
    return () => document.removeEventListener("click", click, true);
  }, []);
  return null;
}
