# NovyDeck 0.22.2 — Boot animation fix

## English

- **Fix**: The Convergence boot animation now works at any key image size (previously it would not start unless the size was 85 px).

The grid must still be 5 × 3, and reduced motion or a disabled boot animation still skips the intro. Rendering and skip reasons have automated tests; timing has not been validated on a physical deck.

## Français

- **Correctif** : L'animation de démarrage fonctionne quelle que soit la taille d'image des touches (elle ne se lançait pas avec une taille autre que 85 px).

La grille doit toujours être de 5 × 3 ; le mode réduit ou la désactivation de l'animation empêchent encore l'intro. Le rendu et les raisons de saut disposent de tests automatisés ; le rythme n'a pas été validé sur un deck physique.
