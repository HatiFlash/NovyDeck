# Site NovyDeck 0.23.4 — aperçu local

Site vitrine Next.js dans `website/launch/`, exporté statiquement pour GitHub Pages. La branche `site/0234` est un **aperçu non publié**. Aucune fusion dans `main` ni modification de `gh-pages` sans accord de Hatim. Le code de l’application Rust n’est pas modifié.

## Nouveautés montrées dans l’aperçu

La section `#new` (`src/components/ReleaseShowcase.tsx`) contient quatre onglets FR/EN. Tous les chemins sont dans `src/components/releaseShots.ts`.

| Onglet | Contenu | Origine |
| --- | --- | --- |
| Styles d’icônes | Grille de 15 touches, bascule Monochrome/iOS | `res/icons/base/{mono,ios}/png/` |
| Icônes animées | 8 touches qui jouent leur transition à l’appui, planche audio en boucle | `res/animated-icons{,-ios}/`, `docs/media/clips/v0234-audio-animation-preview-*.gif` convertis en WebM/MP4 |
| Glisser-déposer | Démonstration propre au site, fichiers fictifs | comportement relu dans `src/ui.rs` (`plan_file_drop`, puis `DragItem::Bind` : la touche visée est remplacée) |
| Plugin Météo | 6 touches rendues par le code du plugin, données de test | `first-party/previews/` de la branche `feat/weather-plugin` (`a7d59a6`) de `novydeck-plugins` |

Aucune capture de l’interface 0.23.4 n’existait au moment de ce travail. Pour en ajouter une, déposer les fichiers dans `public/assets/v0234/` et renseigner l’onglet voulu dans `RELEASE_CAPTURES` : la capture (ou le clip) remplace alors la démonstration. Les huit vues de `#app` restent celles des versions antérieures, et la vidéo du héros est inchangée.

Tant que la release 0.23.4 n’existe pas, tous les boutons de téléchargement pointent vers `releases/latest`.

Chiffres affichés et source : 81 icônes de base (`res/icons/base/{mono,ios}/png/*.png`), 127 icônes animées (somme de `lots[].icons` dans `res/animated-icons/catalog.json`, identique pour iOS), 15 conditions (liste `variants` du sélecteur dans `src/ui.rs`).

## Micro-animations

Le CSS des transitions et de l’attente à trois points (`release-enter`, `release-land`, `release-wait`) est écrit pour ce site. Tout est coupé avec `prefers-reduced-motion: reduce`. Les dépôts suivants ont servi de références ; **aucun code n’en est repris**. Licences vérifiées le 21 décembre 2026 :

| Dépôt | Licence |
| --- | --- |
| [tobiasahlin/SpinKit](https://github.com/tobiasahlin/SpinKit) | MIT |
| [ConnorAtherton/loaders.css](https://github.com/ConnorAtherton/loaders.css) | MIT (README et `package.json`, pas de fichier LICENSE) |
| [lukehaas/css-loaders](https://github.com/lukehaas/css-loaders) | MIT |
| [n3r4zzurr0/svg-spinners](https://github.com/n3r4zzurr0/svg-spinners) | MIT |
| [SamHerbert/SVG-Loaders](https://github.com/SamHerbert/SVG-Loaders) | MIT |
| [GriffinJohnston/ldrs](https://github.com/GriffinJohnston/ldrs) | MIT |
| [davidhu2000/react-spinners](https://github.com/davidhu2000/react-spinners) | MIT |
| [dvtng/react-loading-skeleton](https://github.com/dvtng/react-loading-skeleton) | MIT |

## Architecture et direction visuelle

Le site applique la direction **Bleu nuit** issue de `docs/DESIGN.md` et la spécification validée `docs/superpowers/specs/2026-11-28-site-redesign.md` :

1. **Hero compact (`<= 100svh`)** : titre factuel, contexte personnel, lien vers la dernière release publiée et vidéo hero actuelle inchangée.
2. **Nouveautés 0.23.4** : quatre onglets bilingues, provenance indiquée sous chaque texte.
3. **L’application** : présentation pas-à-pas des huit vues historiques (`Touches et profils`, `Atelier de blocs`, `Touches ON/OFF`, `Plugins et magasin`, `Plugins en bloc`, `Assistant et journal`, `Thèmes et couleur`, `Médias et audio`) avec navigation clavier et tactile.
4. **Compatibilité et limites** : tableau conservé, distinguant le matériel testé de celui non testé ; pas d’annonce de validation matérielle du build 0.23.4.
5. **FAQ et téléchargement** : lien `releases/latest`, pas d’asset 0.23.4 imaginaire.

## Captures centralisées

Les chemins, dimensions et textes alternatifs FR/EN des huit vues de l’application sont centralisés dans `src/components/shots.ts` (`SHOTS`). Deux vues disposent aussi de clips vidéo FR avec une capture de secours ; les captures des vues « Plugins en bloc » et « Médias et audio » proviennent de versions antérieures. Les captures et clips affichés proviennent de l’application réelle rendue hors écran, sans deck connecté ; le deck 3D du héros est une illustration distincte.

## Développement et vérification

- Typecheck : `npm run typecheck`
- Export GitHub Pages (`/NovyDeck`) : `NEXT_PUBLIC_SITE_BASE_PATH=/NovyDeck npx next build --webpack`, copier `out/` sous `<dir>/NovyDeck/`, servir sur un port libre puis exécuter `node tests/pages-smoke.mjs http://127.0.0.1:<port>/NovyDeck/`.
- Mise en page de la section `#new` (chevauchements, étiquettes coupées, empilement mobile, lien d’évitement) : `node tests/release-layout.mjs URL`, de 320 à 1440 px en FR et EN.
- Captures de revue : `node tests/release-shots.mjs URL dossier`. La fenêtre est agrandie à la hauteur de la section ; une capture d’élément plus haute que la fenêtre imprimerait l’en-tête fixe au milieu du contenu.
- Compteur d’étoiles GitHub : la valeur initiale est récupérée au build via `https://api.github.com/repos/HatiFlash/NovyDeck` (timeout 5 s), puis rafraîchie côté client avec un cache `sessionStorage` d’une heure (silencieux en cas d’erreur ou de limite 403). En CI ou si le quota anonyme est atteint, définir `GITHUB_TOKEN` dans l’environnement de build pour authentifier l’appel (aucune modification du workflow `.github/` requise).
- Export racine + tests E2E Playwright (avec audit axe WCAG 2.1 AA) : `NEXT_PUBLIC_SITE_BASE_PATH= npx next build --webpack && npm run test:e2e`.
- Publication `gh-pages` : copier uniquement le contenu de `out/` dans la branche `gh-pages` avec un fichier `.nojekyll` à la racine.

Lien actuel des boutons : `https://github.com/HatiFlash/NovyDeck/releases/latest`. Le lien d’installateur 0.23.4 sera ajouté seulement après publication et vérification de son asset.
