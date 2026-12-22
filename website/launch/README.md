# Site NovyDeck

Site vitrine Next.js, exporté en statique pour GitHub Pages. Aucune fusion dans `main` ni modification de `gh-pages` sans accord de Hatim.

## À chaque release

1. Changer `VERSION` dans `src/components/content.ts`. Le lien de l'installateur (`releases/latest/download/NovyDeck-<version>-Setup.exe`), les boutons et les données JSON-LD en dépendent : avec un ancien numéro, **le téléchargement renvoie une 404** dès que la nouvelle release devient `latest`.
2. Vérifier `BRANDS` et les textes `brands` du même fichier. AJAZZ et Mirabox sont présentés comme compatibles à la demande de Hatim ; la 0.23.4 ne contient pas encore les AJAZZ, donc publier ce site avec la release qui les ajoute.

## Fichiers

- `src/components/content.ts` : tous les textes FR et EN, les liens, les marques.
- `src/components/Site.tsx`, `Sections.tsx` : la page et ses sections. `HeroDeck.tsx` : le deck de l'accueil.
- `src/deck3d/` : modèles 3D (`models.js`), éclairage (`env.js`), deck interactif (`live.ts`). Les modèles sont reconstruits d'après les photos et notices des fabricants.
- `scripts/render/` : rendus fixes de `public/assets/decks/` (`node scripts/render/render.mjs [nom…]`, demande `ffmpeg`).
- `public/assets/app/` : clips et captures réels de la 0.23.4, tirés de `docs/media/clips` et `docs/images`.
- `public/assets/film/` : bande-annonce, version française.

Le nombre d'étoiles GitHub est lu au build ; `GITHUB_TOKEN` évite la limite anonyme.

## Vérifier

```bash
npm ci && npm run typecheck
NEXT_PUBLIC_SITE_BASE_PATH= npm run build && npm run test:e2e
```

`npm run test:e2e` contrôle le contenu FR/EN, axe (WCAG 2.1 AA), le deck, les démonstrations, les largeurs de 320 à 1920 px et la page sans JavaScript.

Pour GitHub Pages : construire avec `NEXT_PUBLIC_SITE_BASE_PATH=/NovyDeck`, servir `out/` sous `/NovyDeck/`, puis lancer `node tests/pages-smoke.mjs <url>`. Publier le contenu de `out/` et un fichier `.nojekyll` sur `gh-pages`.
