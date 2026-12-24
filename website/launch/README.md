# Site NovyDeck

Site vitrine Next.js, exporté en statique pour GitHub Pages. Mis en ligne depuis la branche `gh-pages`. Aucune fusion dans `main` ni modification de `gh-pages` sans accord de Hatim.

## À chaque release

1. Rien à changer pour le téléchargement : `useRelease.ts` demande à GitHub la dernière version publiée et prend le fichier qui finit par `-Setup.exe`. Garder ce nom de fichier. Sans réponse de GitHub, les boutons mènent à `releases/latest`.
2. Vérifier `BRANDS` et les textes `brands` de `src/components/content.ts`. Le site suit la 0.23.5 : près de 100 modèles (`docs/DECKS.md`), 203 icônes animées, 84 actions prêtes. `python3 scripts/anim-icons.py ../../res` recopie les icônes animées de la section « Icônes ».

## Fichiers

- `src/components/content.ts` : tous les textes FR et EN, les liens, les marques.
- `src/components/Site.tsx`, `Sections.tsx` : la page et ses sections. `HeroDeck.tsx` : le deck de l'accueil.
- `src/components/Features.tsx` : les 20 fonctions incluses, 1 scène animée par touche. `Versus.tsx` : le comparatif avec FIFINE (temps, disque et mémoire dessinés à l'échelle des mesures).
- `src/deck3d/` : modèles 3D (`models.js`), éclairage (`env.js`), deck interactif (`live.ts`). Les modèles sont reconstruits d'après les photos et notices des fabricants.
- `scripts/render/` : rendus fixes de `public/assets/decks/` (`node scripts/render/render.mjs [nom…]`, demande `ffmpeg`).
- `src/components/Keys.tsx` : la section « 1 touche, 2 fonctions » (états, plus et moins, court et long).
- `public/assets/app/` : clips de la vraie interface (voir ci-dessous), tournés sur la 0.24.4.
- `scripts/film/` : studio qui tourne ces clips.
- `public/assets/film/` : bande-annonce, version française.

Statistiques : GoatCounter, sans cookies, sur https://hatiflash.goatcounter.com. Les clics suivis sont listés dans `src/components/Stats.tsx`.

Le nombre d'étoiles GitHub est lu au build ; `GITHUB_TOKEN` évite la limite anonyme.

## Tourner les clips de l'application

`scripts/film/film.rs` pilote la vraie interface hors écran à 60 images/s et dessine la souris, les zooms, les bulles et le doigt. Les appuis suivent le seuil, la cadence et l'inversion de l'application (`volume_hold`, `reverse_single_key`). Dans une copie de travail de l'application (ne pas le livrer) :

1. Copier `film.rs` dans `src/` et ajouter `include!("film.rs");` à la fin de `src/ui_tests.rs`.
2. Appliquer `ui.patch` (écrit pour la 0.24.4) : aperçus plus fins, touche qui s'enfonce. Les scénarios `readme-*.txt` s'en passent : ajouter seulement les déclarations de `FILM_HD` et `FILM_PRESS` à la fin de `src/ui_tests.rs`.
3. Lancer `cargo test --release --bin novydeck -- ui::tests::film --exact --ignored --nocapture` avec `NOVYDECK_FILM` (scénario `.txt`), `NOVYDECK_FILM_OUT` (dossier) et `NOVYDECK_FILM_LANG` (`fr` ou `en`). Les scénarios anglais sont dans `en/`. `res/` doit être à côté de l'exécutable de test (`target/release/build/novydeck/*/out/`).
   Le deck personnalisé : `node faces/render.cjs faces <dossier> public/fonts/InterDisplay-Bold.woff2` produit ses images (et celles de `eq.gif`, à assembler avec ffmpeg), à indiquer dans `NOVYDECK_FILM_FACES`. `faces/automatic.py <copie de res>` redessine en plus grand les icônes automatiques lecture, piste suivante et volume.
4. Assembler les images : `cat *.rgba | ffmpeg -f rawvideo -pix_fmt rgba -s 1600x1000 -r 60 -i - -c:v libx264 -crf 20 -pix_fmt yuv420p -movflags +faststart clip.mp4`.

## Vérifier

```bash
npm ci && npm run typecheck
NEXT_PUBLIC_SITE_BASE_PATH= npm run build && npm run test:e2e
```

`npm run test:e2e` contrôle le contenu FR/EN, axe (WCAG 2.1 AA), le deck, les démonstrations, les largeurs de 320 à 1920 px et la page sans JavaScript.

Pour GitHub Pages : construire avec `NEXT_PUBLIC_SITE_BASE_PATH=/NovyDeck`, servir `out/` sous `/NovyDeck/`, puis lancer `node tests/pages-smoke.mjs <url>`. Publier le contenu de `out/` et un fichier `.nojekyll` sur `gh-pages`.
