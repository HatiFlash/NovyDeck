# NovyDeck 0.22.4 — Ajustements d'animation (candidat)

## Français

- L'anneau bleu indiquant l'exécution d'une macro n'est plus envoyé sur les touches du deck. L'état d'exécution reste visible sur le PC ; l'anneau distinct d'armement d'un appui long reste actif.
- Les touches de volume relatif affichent une valeur anticipée dès l'appui quand leur source est connue, avant la capture et la lecture audio ; les touches visibles liées reçoivent la même cible. La confirmation réelle reprend le rendu animé.
- L'interpolation de la jauge progresse vers sa cible sans revenir à sa valeur précédente entre deux images. La première image utile n'attend plus une image de repos ; une légère réaction de taille de l'icône reste visible. Aucun changement de l'animation casque ↔ enceintes ni du choix des icônes.
- Limites : le trajet jauge utilise encore les images individuelles non acquittées, et la luminosité D6 ne reçoit pas encore de rendu optimiste. Validation sur Windows et deck physique requise. La compilation et les tests Rust ne tournent pas avec rustc 1.85.1 présent sur ce CT (dépendances exigeant 1.89 ou plus).

## English

- The blue macro-execution ring is no longer sent to deck keys. Execution state remains available on the PC; the separate long-press arming ring stays enabled.
- Relative volume keys predict a visual value immediately on press when the source is known, ahead of audio capture and readback; visible keys bound to the same source receive the same target. Real readback resumes animated rendering.
- The gauge interpolation advances toward its target without resetting mid-transition. The first useful image no longer waits for a rest image; a subtle icon-scale reaction remains. Headphones ↔ speakers animation and icon selection are unchanged.
- Limitations: gauge frames still use unacknowledged individual images; D6 brightness does not yet predict its face. Windows and physical-deck validation are required. Rust build and tests cannot run with this CT's rustc 1.85.1 (dependencies require 1.89 or newer).
