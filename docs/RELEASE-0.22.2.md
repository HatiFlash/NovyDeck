# NovyDeck 0.22.2 — Boot animation fix

## English

- **Fix**: The Convergence boot animation adapts to every deck (grid and key image size); previously it only started on 5 × 3 decks at 85 px.

Reduced motion or a disabled boot animation still skips the intro. Rendering and skip reasons have automated tests; timing has not been validated on a physical deck.

## Français

- **Correctif** : L'animation de démarrage s'adapte à tous les decks (taille de grille et d'image) ; elle ne se lançait auparavant qu'en 5×3 à 85 px.

Le mode réduit ou la désactivation de l'animation empêchent encore l'intro. Le rendu et les raisons de saut disposent de tests automatisés ; le rythme n'a pas été validé sur un deck physique.
