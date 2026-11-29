# Site NovyDeck 0.19.5

Site vitrine Next.js dans `website/launch/`, exporté statiquement pour GitHub Pages. Le code de l’application Rust n’est pas modifié.

## Architecture et direction visuelle

Le site applique la direction **Bleu nuit** issue de `docs/DESIGN.md` et la spécification validée `docs/superpowers/specs/2026-11-28-site-redesign.md` :

1. **Hero compact (`<= 100svh`)** : titre factuel, contexte personnel, CTA direct `Télécharger 0.19.5` + lien notes de version, scène 3D simplifiée du D6 (`DeckScene.tsx`) sur bureau (`>= 900px`, `aria-label` sans légende visible) et fallback statique CSS sur mobile/tablette ou sans WebGL.
2. **L’application** : présentation pas-à-pas en huit vues (`Touches et profils`, `Atelier de blocs`, `Touches ON/OFF`, `Plugins et magasin`, `Plugins en bloc`, `Assistant et journal`, `Thèmes et couleur`, `Médias et audio`) avec boutons Précédent / Suivant, onglets `role=tablist`, points cliquables, flèches clavier, swipe mobile, transitions directionnelles sobres, hauteur stable, agrandissement modal, support optionnel `clip` vidéo (`ClipPlayer.tsx`) et repli `<noscript>` complet.
3. **Compatibilité et limites** : un tableau unique distinguant ce qui est testé (FIFINE AmpliGame D6, Elgato Stream Deck, Windows 10/11 64 bits), non testé (autres decks Mirabox ; build 0.19.5 non encore testé sur deck physique) et non pris en charge (macOS, Linux, plugins Elgato chiffrés).
4. **FAQ** : éléments `<details>` natifs.
5. **Téléchargement et pied de page** : installateur Windows `v0.19.5`, ZIP portable et autres fichiers (`releases/latest`), notes de version, GitHub et licence MIT.

## Captures centralisées

Les chemins, dimensions et textes alternatifs FR/EN des huit vues de l’application sont centralisés dans `src/components/shots.ts` (`SHOTS`). Deux vues disposent aussi de clips vidéo FR avec une capture de secours ; les captures des vues « Plugins en bloc » et « Médias et audio » proviennent de versions antérieures. Les captures et clips affichés proviennent de l’application réelle rendue hors écran, sans deck connecté ; le deck 3D du héros est une illustration distincte.

## Développement et vérification

- Typecheck : `npm run typecheck`
- Export GitHub Pages (`/NovyDeck`) : `NEXT_PUBLIC_SITE_BASE_PATH=/NovyDeck npx next build --webpack`, copier `out/` sous `<dir>/NovyDeck/`, servir sur un port libre puis exécuter `node tests/pages-smoke.mjs http://127.0.0.1:<port>/NovyDeck/`.
- Compteur d’étoiles GitHub : la valeur initiale est récupérée au build via `https://api.github.com/repos/HatiFlash/NovyDeck` (timeout 5 s), puis rafraîchie côté client avec un cache `sessionStorage` d’une heure (silencieux en cas d’erreur ou de limite 403). En CI ou si le quota anonyme est atteint, définir `GITHUB_TOKEN` dans l’environnement de build pour authentifier l’appel (aucune modification du workflow `.github/` requise).
- Export racine + tests E2E Playwright (avec audit axe WCAG 2.1 AA) : `NEXT_PUBLIC_SITE_BASE_PATH= npx next build --webpack && npm run test:e2e`.
- Publication `gh-pages` : copier uniquement le contenu de `out/` dans la branche `gh-pages` avec un fichier `.nojekyll` à la racine.

Lien direct de l’installateur : `https://github.com/HatiFlash/NovyDeck/releases/download/v0.19.5/NovyDeck-0.19.5-Setup.exe` ; notes de version : `https://github.com/HatiFlash/NovyDeck/releases/tag/v0.19.5` ; autres fichiers : `https://github.com/HatiFlash/NovyDeck/releases/latest`.
