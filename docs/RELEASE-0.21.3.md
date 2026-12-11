# NovyDeck 0.21.3 — Smoother window

## English

- **Much smoother window**: the configuration comparison no longer copies or serializes the whole configuration on every frame. Measured on a 240 Hz screen, a frame went from about 21 ms to about 7 ms.
- **Waiting animations capped**: they no longer redraw faster than needed.
- **GIF previews at their real timing**: previews follow the frame delays of the file.
- **Background task and autosave outside the UI lock**: disk writes are serialized so they cannot overlap.
- **`NOVYDECK_PRESENT_MODE`** (advanced option): chooses the presentation mode; an unsupported value falls back safely to the default and is logged.
- **`NOVYDECK_FRAME_STATS`** (diagnostic): reports the slowest update sections per frame; no cost when unset.
- **Update journal**: the log now states when the downloaded installer has been verified (SHA-256 and signature), or why it failed.
- Validated by unit tests (logic) and measurements on one machine. Not tested on physical hardware.

## Français

- **Fenêtre beaucoup plus fluide** : la comparaison de la configuration ne la copie ni ne la sérialise plus en entier à chaque image. Mesuré sur un écran 240 Hz, une image passe d'environ 21 ms à environ 7 ms.
- **Animations d'attente plafonnées** : elles ne se redessinent plus plus vite que nécessaire.
- **Aperçus GIF au rythme réel** : les aperçus suivent les délais d'image du fichier.
- **Tâche d'arrière-plan et sauvegarde automatique hors du verrou de l'interface** : les écritures sur disque sont sérialisées et ne peuvent plus se chevaucher.
- **`NOVYDECK_PRESENT_MODE`** (option avancée) : choisit le mode de présentation ; une valeur non prise en charge revient au mode par défaut et est journalisée.
- **`NOVYDECK_FRAME_STATS`** (diagnostic) : indique les sections de mise à jour les plus lentes par image ; aucun coût lorsqu'elle n'est pas définie.
- **Journal de mise à jour** : le journal indique quand l'installateur téléchargé a été vérifié (SHA-256 et signature), ou pourquoi la vérification a échoué.
- Validé par des tests unitaires (logique) et des mesures sur une machine. Non testé sur matériel physique.
