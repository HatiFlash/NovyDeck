# NovyDeck 0.22.2 — Animations et icône audio

## English

- **Smooth deck-wide transitions (pages and folders)**: animation frames are sent to the deck as complete batches of key images, with acknowledgements before the next batch.
- **Optional headphones ↔ speakers icon**: enable “Automatic audio icon” then “Two-state icon” on an output-switch key configured for exactly one headphone and one speaker endpoint. The active output appears as the main icon and the other as a badge; changes to the default output, including outside NovyDeck, play the matching one-shot transition. Other endpoint types retain the existing audio icon; existing configurations remain off by default. “Reduce animations” displays the destination still.

## Français

- **Transitions fluides sur tout le deck (pages et dossiers)** : les images des touches sont envoyées en lots complets, avec accusé de réception avant le lot suivant.
- **Icône casque ↔ enceintes facultative** : activer « Icône audio automatique » puis « Icône à deux états » sur une touche de bascule entre exactement une sortie casque et une sortie enceintes. La sortie active est affichée au premier plan, l'autre en badge ; le changement de sortie par défaut, même hors NovyDeck, joue la transition correspondante. Les autres types de sorties conservent l'icône audio existante ; les configurations existantes restent désactivées par défaut. « Réduire les animations » affiche directement l'image finale.

La latence HID et le rythme visuel n'ont pas été validés sur tous les decks physiques. Physical deck timing has not been validated on every device.
