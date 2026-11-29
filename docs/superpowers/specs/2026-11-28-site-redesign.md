# Refonte du site vitrine NovyDeck (`website/launch`)

Date : 2026-11-28  
Branche : `redesign/site-v2` (basée sur `origin/main` ≥ `204a421`)  
Statut : Validé par Hatim — source de vérité pour les lots 1 et 2

---

## 1. Constat et objectif

Le site vitrine actuel (`website/launch`, Next.js exporté statiquement pour GitHub Pages) souffre de trois couches CSS empilées dans `globals.css` (~46 Ko), d'effets visuels génériques (halos radiaux, anneaux décoratifs, flou au défilement, dégradé de texte, boutons pill lumineux, ombres bleues), d'une hauteur excessive (hero sticky `170svh` + 5 chapitres + bento + bandeaux) et d'un ton marketing impersonnel.

L'objectif de cette refonte est de réaligner le site sur l'identité réelle de l'application (`docs/DESIGN.md`) et sur la nature du projet : un logiciel libre Windows développé par Hatim pour piloter son propre FIFINE AmpliGame D6 (et testé aussi sur Elgato Stream Deck).

---

## 2. Direction visuelle validée — Direction A « Poste de contrôle Bleu nuit »

Le site adopte exactement la palette **Bleu nuit** de `docs/DESIGN.md` (aucune seconde langue visuelle) :

### Jetons de couleurs

| Jeton CSS | Valeur | Rôle |
|---|---|---|
| `--canvas` | `#0B0F17` | Fond principal de la page |
| `--sunken` | `#090E16` | Zones encastrées, champs, pied de page |
| `--surface` | `#111723` | Panneaux, scène du deck, cartes de section |
| `--raised` | `#18202E` | Surfaces surélevées, boutons secondaires, survols |
| `--overlay` | `#1E2737` | Menus mobiles, éléments superposés |
| `--hairline` | `#222B3A` | Filets séparateurs 1 px |
| `--border-strong` | `#455266` | Contours marqués, bordures de focus hors accent |
| `--text-primary` | `#EFF3F9` | Titres et texte principal |
| `--text-secondary` | `#C7D1DF` | Descriptions et corps courant |
| `--text-tertiary` | `#A9B4C5` | Légendes, métadonnées discrètes |
| `--accent` | `#3478F6` | Accent unique (CTA principal, liens actifs, focus) |
| `--accent-hover` | `#4A88F8` | Survol de l'accent |
| `--accent-soft` | `rgba(52, 120, 246, 0.14)` | Fond discret d'état sélectionné |
| `--on-accent` | `#FFFFFF` | Texte sur fond accent |
| `--success` | `#22C58B` | État vérifié / testé |
| `--warning` | `#F5AD42` | Avertissement / non testé |
| `--danger` | `#F25F70` | Non pris en charge / erreur |

### Géométrie et rythme

- **Grille de 4 px** : espacements `4 / 8 / 12 / 16 / 24 / 32 / 48 / 64 px`.
- **Rayons** : `--radius-sm: 6px` (boutons, contrôles), `--radius-md: 10px` (cartes, lignes, vignettes), `--radius-lg: 14px` (panneaux, scène du deck, captures).
- **Ombres** : ombres neutres sobres uniquement si nécessaires à la séparation de plans (`rgba(0, 0, 0, ...)`), jamais d'ombre colorée bleue ni de halo.

### Typographie

- **Titres (`h1`, `h2`, `h3`)** : `var(--font-novy-display)` (`InterDisplay-Bold.woff2` chargée via `next/font/local` dans `layout.tsx`), avec repli `"Segoe UI Variable Display", "Segoe UI", system-ui, sans-serif`.
- **Corps** : `"Segoe UI Variable Text", "Segoe UI", system-ui, -apple-system, sans-serif`.
- **Suppression** de l'écrasement par `-apple-system, "SF Pro Display"` présent dans l'ancienne couche V2.
- **Hiérarchie purement typographique** : taille, graisse, contraste et proximité remplacent les eyebrows mono en majuscules et toute numérotation décorative.

### Deck 3D (`DeckScene.tsx`)

- **Conservé** sur bureau (`>= 900px`), **simplifié** :
  - Suppression des anneaux `.stage-rings`, des badges techniques (`ND—D6`, `15 / LCD`) et du hero sticky `170svh`.
  - Éclairage neutre (suppression des lumières cyan `#087db7` et `#a8e9ff`) et matériaux châssis graphite fidèles à `docs/DESIGN.md` (coque graphite foncé, accent de touche `#3478F6` mesuré sans sur-émission néon).
  - Conservation du fallback statique (`StaticDeck`) sur `< 900px` ou sans WebGL, de `contain: strict` sur `.stage-deck` pour empêcher l'expansion intrinsèque WebGL, et du respect de `prefers-reduced-motion: reduce` (arrêt du mouvement autonome, réaction au pointeur conservée).

---

## 3. Ton éditorial

- **Personnel et honnête** : projet open source développé par Hatim pour son propre FIFINE AmpliGame D6.
- **Voix** : « je » ou « nous » sobre, phrases courtes et concrètes, zéro slogan creux (« Chaque touche. Une possibilité. », « Du pouvoir, sans bruit. »).
- **Véracité** : distinguer clairement ce qui fonctionne, ce qui a été testé (FIFINE AmpliGame D6, Elgato Stream Deck), ce qui est attendu mais non testé (autres decks Mirabox), et ce qui n'est pas pris en charge (macOS, Linux, plugins Elgato chiffrés). Identifier explicitement les illustrations 3D et les captures hors écran.

---

## 4. Architecture cible (Lot 2)

Hauteur cible : **~3600–4400 px à 1440 px** (contre > 7000 px auparavant). Langues FR/EN conservées. SEO intact (`metadata`, `canonical`, `google-site-verification`, JSON-LD `SoftwareApplication`, `robots.ts`, `sitemap.ts`).

1. **Hero compact (`<= 100svh`)** : titre factuel, 2 lignes de contexte, CTA principal « Télécharger 0.19.5 » + lien notes de version, scène 3D du deck à droite sans légende visible (`aria-label` accessible « Illustration 3D du FIFINE D6 », fallback statique sur mobile/tablette).
2. **L'application en 8 vues pas-à-pas** (boutons Précédent / Suivant, onglets et points cliquables, flèches clavier, swipe tactile mobile, compteur discret `2 / 8`, transitions directionnelles sobres sans flou/rebond, hauteur stable, préchargement de l'image suivante et champ optionnel `clip` vidéo dans `shots.ts`) :
   - Touches et profils (`v0195-main`)
   - Atelier de blocs (`v0195-workshop`)
   - Touches ON/OFF (`v0195-onoff`)
   - Plugins et magasin (`v0195-store`, catalogue de démonstration)
   - Plugins en bloc (`workshop-plugins`, capture antérieure)
   - Assistant et journal (`v0195-assistant`)
   - Thèmes et couleur (`v0195-main-light`)
   - Médias et audio (`novydeck-media-crop`, capture antérieure)
3. **Compatibilité et limites** : un tableau unique clair (matériel / système / statut vérifié / remarques).
4. **FAQ** : éléments `<details>` natifs sans numéros décoratifs.
5. **Téléchargement et pied de page** : lien direct vers l'installateur `v0.19.5`, notes de version, `releases/latest`, lien GitHub, mention licence MIT.

---

## 5. Liste anti-slop (interdictions strictes)

Tout élément ci-dessous est interdit dans le CSS et le HTML générés (`out/`) :

- **Zéro dégradé de texte** (`background-clip: text`, `-webkit-text-fill-color: transparent`, `gradient(` appliqué au texte).
- **Zéro flou** (`backdrop-filter: blur(...)`, `filter: blur(...)` sur les révélations au défilement ou l'en-tête).
- **Zéro ombre colorée / glow** (`box-shadow` coloré bleu/vert/cyan, `radial-gradient` de halo, `.hero-glow`).
- **Zéro anneau ni badge décoratif** (`.stage-rings`, `ND—D6`, `15 / LCD`).
- **Zéro bouton pill lumineux** (`border-radius: 100px` / `9999px` avec halo bleu). Les boutons utilisent `--radius-sm` (6 px).
- **Zéro numérotation décorative** (`01 / 05`, `01 — ...`, `FIG. 01`, compteurs sur la FAQ ou les appareils).
- **Zéro eyebrow mono en majuscules** (`letter-spacing: .19em`, `text-transform: uppercase` systématique au-dessus de chaque titre).
- **Zéro empilement de couches CSS** : un seul `globals.css` structuré par variables CSS, sans overrides contradictoires ni imports shadcn/tw-animate inutilisés.
- **Zéro fichier mort ou asset orphelin** dans `website/launch/src/` et `website/launch/public/assets/`.

---

## 6. Plan d'exécution par lots

### Lot 1 — Spec + table rase visuelle + purge (présent lot)
1. Rédiger et commiter la présente spécification (`docs/superpowers/specs/2026-11-28-site-redesign.md`).
2. Réécrire `website/launch/src/app/globals.css` en une seule couche propre basée sur les jetons Bleu nuit, rétablir `InterDisplay`, épurer `DeckScene.tsx` (éclairage neutre graphite), et garder `LaunchExperience.tsx` compilable et lisible (retrait minimal des éléments visuels supprimés comme `.stage-rings`, `.hero-glow`, `.stage-index`, sans réécriture éditoriale).
3. Purger les fichiers sources non importés (`AnimationEngine.tsx`, `ui/tabs.tsx`, `ui/button.tsx`, `lib/utils.ts`) et les assets orphelins de `website/launch/public/assets/` (en conservant `og-novydeck.png`, `novydeck-logo.webp`, `key-00..14.webp`, et tout asset référencé dans `src/`).
4. Valider : `npm run typecheck`, build `/NovyDeck` avec `--webpack`, grep anti-slop sur `out/`, et smoke test Playwright (`tests/pages-smoke.mjs`) sur port local dédié.

### Lot 2 — Contenu, architecture 5 sections et captures 0.19.5 (ultérieur)
- Réécriture de `LaunchExperience.tsx` selon l'architecture cible en 5 sections et le ton personnel/honnête.
- Intégration des captures 0.19.5 (issues de `docs/images/` une fois disponibles).
- Vérification visuelle complète (320 / 768 / 1440 px) et mise à jour des tests E2E.

---

## 7. Critères d'acceptation (Lot 1)

- [ ] `npm run typecheck` retourne le code `0`.
- [ ] `NEXT_PUBLIC_SITE_BASE_PATH=/NovyDeck npx next build --webpack` retourne le code `0`.
- [ ] Dans `out/` : aucun dégradé de texte (`text-fill-color`, `background-clip:text`), aucun `blur(`, aucun `box-shadow` coloré bleu.
- [ ] `node tests/pages-smoke.mjs` sur l'export `/NovyDeck/` passe sans erreur sur 320, 390, 768, 1024 et 1440 px.
- [ ] Aucun fichier source mort ni asset orphelin ne subsiste dans `website/launch/`.
- [ ] `docs/images/`, `main` et `gh-pages` ne sont pas touchés.

---

## 8. Révision v2 — mise en page inspirée de Voltius (Lot 7)

Date : 2026-11-29  
Statut : Validé par Hatim — évolution de la mise en page conservant tout le contenu actuel (8 fonctionnalités, captures 0.19.5, 2 clips vidéo, compatibilité, FAQ, téléchargement) et la palette Bleu nuit (`#0B0F17` / `#111723` / `#3478F6`). Aucun texte, logo, illustration ou marque de Voltius n’est repris : seuls les principes de composition et de rythme sont transposés.

### Structure validée (dans cet ordre)

1. **Navigation fixe sobre** : logo, `L’application`, `Compatibilité`, `Questions`, `Télécharger`, bouton CTA principal (`Télécharger 0.19.5`), sélecteur `FR/EN` (menu mobile sur `< 900px`).
2. **Hero centré** :
   - Petits badges factuels discrets vérifiés dans le dépôt : `Open source · MIT`, `Windows 10/11`, `Écrit en Rust`, `FIFINE D6`.
   - Grand titre sur 2 lignes (`h1` ~64–72 px desktop, `letter-spacing` négatif léger) dont la 2e partie est en bleu accent `#3478F6` (couleur unie, **aucun dégradé de texte**).
   - Une phrase d’introduction concise et 2 boutons : `Télécharger 0.19.5` (primaire) et `Voir sur GitHub` (secondaire).
   - Grande fenêtre de l’application (capture `v0195-main` selon la langue ou aperçu vidéo `v0195-workshop`, cadre fin, rayon `14px`) qui dépasse le bas du premier écran.
   - Une **seule** lueur bleue très légère et statique derrière cette fenêtre (opacité `<= 0.25`) et une grille de fond très discrète (opacité `<= 0.05`, masquée en fondu sur les bords). Aucune autre lueur ailleurs sur la page.
3. **Récit au défilement avec le deck 3D (`#story`)** :
   - Section haute (`≈ 4–5` écrans desktop) : à gauche le `DeckScene` 3D en `position: sticky`, à droite 4 étapes texte courtes qui défilent.
   - À chaque étape active (pilotée par `IntersectionObserver` / progression de scroll, transitions douces 400–600 ms), le deck 3D réagit :
     1. Touche illuminée / macro lancée ;
     2. Touche ON/OFF qui bascule d’état / d’icône ;
     3. Changement de profil / page (mise en avant d’un autre groupe de touches et orientation) ;
     4. Changement de thème / couleur du châssis (ex. bleu nuit / graphite clair).
   - Étape active en blanc (`--text-primary`), les autres atténuées.
   - Sur `< 900px` et sous `prefers-reduced-motion: reduce` : deck fixe en haut de section (fallback statique sans WebGL sous 900 px) et étapes empilées sans `sticky`.
4. **Grille des 8 fonctionnalités (`#features`)** :
   - Cartes sobres (icône `lucide-react` en ligne, titre, 2 lignes), 4 colonnes desktop / 2 tablette / 1 mobile.
   - Un clic sur une carte sélectionne la vue correspondante et fait défiler vers la section détaillée suivante.
5. **« L’application en détail » (`#app`)** :
   - Réutilisation du carrousel actuel (Précédent / Suivant, 8 vues, onglets, points, clavier, swipe, lightbox, 2 clips vidéo lus uniquement lorsque visibles).
6. **Compatibilité (`#compatibility`), FAQ (`#faq`), Téléchargement (`#download`) et pied de page** :
   - Tableau de compatibilité actuel (fiches empilées sous 640 px), FAQ `<details>` natifs.
   - Grand bloc Téléchargement centré : titre, badge/mention version `0.19.5`, bouton installateur + lien ZIP portable / releases + notes de version.
   - Pied de page sobre.

### Typographie, révélations et garde-fous

- Titres plus grands et serrés (`h1` ~64–72 px desktop, `h2` 36–48 px), corps `17–18 px`.
- Apparitions au scroll : fondu + `translateY(12px)`, `600 ms`, une seule fois, désactivées sous `prefers-reduced-motion: reduce`. **Aucun contenu caché sans JavaScript** (classe d’animation ajoutée uniquement côté JS).
- SEO (`metadata`, `canonical`, `google-site-verification`, JSON-LD, `robots`, `sitemap`), accessibilité (focus visible, contraste `>= 4,5:1`, `alt` FR/EN, axe), FR/EN complet et lecture des clips uniquement lorsqu’actifs et visibles restent inchangés.
