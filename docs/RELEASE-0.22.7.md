# NovyDeck 0.22.7 — Logo d’application sur la touche volume

## English

- **Application-volume key**: no more generic window or coloured square behind the logo. When an application is detected, only its logo is shown on a dark disc, for every application face variant (generic, browser, game, voice, music).
- **Before detection**: the generic face keeps an empty dark center; the other variants keep their own pictogram. Personal images are never rewritten.

Windows CI compilation/tests and rendering on a physical deck remain to be verified; this CT's Rust 1.85.1 is below the locked dependencies’ minimum requirement.

## Français

- **Touche volume d’application** : plus de fenêtre générique ni de carré coloré derrière le logo. Quand une application est détectée, seul son logo s’affiche sur un disque sombre, pour toutes les variantes de face d’application (générique, navigateur, jeu, voix, musique).
- **Avant la détection** : la face générique garde un centre sombre vide ; les autres variantes gardent leur propre pictogramme. Les images personnelles ne sont jamais réécrites.

Compilation/tests de la CI Windows et rendu sur deck physique restent à vérifier ; Rust 1.85.1 sur ce CT est inférieur au minimum des dépendances verrouillées.
