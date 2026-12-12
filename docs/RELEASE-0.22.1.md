# NovyDeck 0.22.1 — Convergence startup animation

## English

- **Convergence**: on the first deck connection after launch, the logo appears across the 15 keys and transitions to their actual faces in about 1.8 seconds. Reconnection does not replay the intro.
- **Animation settings**: “Startup animation” is enabled by default and can be turned off in Preferences > Animations. “Reduce animations” skips the intro.
- **Interruption and load**: pressing a key interrupts the intro and restores the current faces; the press is handled normally. If the animation worker misses a frame deadline, it switches to every other intermediate frame while always keeping the actual final faces.

The startup artwork is designed for the 5 × 3, 85-pixel deck grid; other grids display their regular faces without the intro. HID latency and visual timing have not been validated on every physical deck.

## Français

- **Convergence** : à la première connexion du deck après le lancement, le logo apparaît à travers les 15 touches et rejoint leurs vraies faces en environ 1,8 s. Une reconnexion ne relance pas l'introduction.
- **Réglages** : « Animation de démarrage » est activée par défaut et peut être désactivée dans Préférences > Animations. « Réduire les animations » saute l'introduction.
- **Interruption et charge** : un appui interrompt l'introduction et rétablit les faces courantes ; l'appui est traité normalement. Si le worker d'animation manque une échéance, il passe à une image intermédiaire sur deux, sans jamais omettre les vraies faces finales.

L'animation est conçue pour la grille de 5 × 3 touches de 85 pixels ; les autres grilles affichent directement leurs faces habituelles. La latence HID et le rythme visuel n'ont pas été validés sur tous les decks physiques.
