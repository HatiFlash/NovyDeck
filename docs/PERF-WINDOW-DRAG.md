# Fluidité au déplacement de la fenêtre / Window-drag smoothness

## Procédure de mesure (FR)

1. Lancer NovyDeck avec `NOVYDECK_FRAME_STATS=1` (PowerShell : `$env:NOVYDECK_FRAME_STATS="1"; .\novydeck.exe`).
2. Glisser la fenêtre par la barre de titre pendant 10 s, sans rien d'autre à l'écran.
3. Relever les lignes `frame-stats : …` du journal de l'application (dossier des journaux, une ligne toutes les 5 s) :
   - `update` : travail de l'application ; `hors update` : intervalle moins update (tessellation, rendu, présentation, attente) ;
   - `peinture` / `présentation` : rendu wgpu total et temps passé dans `present` (vsync inclus) ; vides avec `--glow` ;
   - `repaints` : les 3 sources les plus fréquentes (`fichier:ligne ×n`) ;
   - `intervalle` p95/max : plus c'est bas, plus c'est fluide.
4. Refaire la même mesure trois fois et comparer :
   - défaut ;
   - `--glow` (moteur OpenGL au lieu de wgpu) ;
   - `NOVYDECK_PRESENT_MODE=mailbox` (autres valeurs : `fifo`, `immediate`, `autonovsync` ; défaut `AutoVsync`).
   Le mode effectif est journalisé au démarrage (« mode de présentation wgpu : … »). Une valeur invalide revient au défaut et le dit.

Mailbox/Immediate peuvent faire diminuer la saccade au prix de tearing ou d'une charge GPU plus haute : à valider avant tout changement de défaut.

## Measurement procedure (EN)

1. Start NovyDeck with `NOVYDECK_FRAME_STATS=1`.
2. Drag the window by its title bar for 10 s.
3. Read the `frame-stats : …` lines in the application journal (every 5 s): `update`, `hors update` (interval minus update), `peinture`/`présentation` (wgpu paint / present incl. vsync; empty with `--glow`), `repaints` (top 3 sources, `file:line ×n`), `intervalle` p95/max.
4. Compare default, `--glow`, and `NOVYDECK_PRESENT_MODE=mailbox` (`fifo|mailbox|immediate|autonovsync`; default `AutoVsync`). The effective mode is logged at startup; an invalid value falls back to the default.

## Correctifs liés / Related changes

- `src/window_drag.rs` (0.24.2) : aucune image tant que la fenêtre bouge, reprise à l'arrêt / no frame while the window is moving, drawing resumes once it stops. `frame-stats` n'a donc plus d'images pendant le glisser / so `frame-stats` shows no frames during the drag.
- Wait animations (loader, status dot) capped at ~30 fps; immediate repaint while the window position changes (Windows modal move loop does not serve `request_repaint_after`).
- Key GIF previews repaint at the real next-frame time (20 ms floor).
