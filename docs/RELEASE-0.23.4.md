# NovyDeck 0.23.4 — AJAZZ AKP153E rev. 2 dedicated chassis & side display

## English

- Add dedicated, model-driven device chassis rendering for decks with auxiliary displays, starting with **AJAZZ AKP153E rev. 2 (0300:3010)** (3×5 mechanical LCD keys + right-hand vertical side display with three 82×82 addressable zones mapped to BAT 16–18).
- The layout engine (`src/deck_chassis.rs`) is driven by `DeviceModel::auxiliary_displays()` (`DisplaySide::Left`, `Right`, `Below`), adapts cleanly to any window size at 60 fps, and keeps the existing FIFINE D6 3×5 SVG chassis and all other decks unchanged.
- Each addressable side display zone (`S1`–`S3`) can be selected directly on the device view and edited (text, title size, background colour, image) with live preview and per-page persistence (`AuxiliarySlot`), pushing updates to the device via `Command::AuxiliaryImage`. Non-addressable auxiliary surfaces are rendered as clearly marked read-only hardware zones.
- Add unit and UI tests covering AKP153E rev. 2 layout proportions, 3×5 key mapping, right-side alignment, generic Left/Below/non-addressable layouts, and auxiliary slot persistence.

## Français

- Ajout d'un châssis dédié piloté par le modèle pour les decks dotés d'écrans auxiliaires, à commencer par l'**AJAZZ AKP153E rev. 2 (0300:3010)** (15 touches LCD 3×5 + écran latéral droit à trois zones 82×82 adressables sur BAT 16–18).
- Le moteur de mise en page (`src/deck_chassis.rs`) s'appuie sur `DeviceModel::auxiliary_displays()` (`DisplaySide::Left`, `Right`, `Below`), s'adapte à toutes les tailles de fenêtre à 60 ips et laisse intacts le châssis SVG 3×5 du FIFINE D6 ainsi que tous les autres decks.
- Chaque zone latérale adressable (`S1`–`S3`) est sélectionnable directement sur la vue de l'appareil et éditable (texte, taille, couleur de fond, image) avec aperçu temps réel, persistance par page (`AuxiliarySlot`) et envoi au périphérique via `Command::AuxiliaryImage`. Les surfaces non adressables sont affichées comme zones matérielles non éditables clairement indiquées.
- Ajout de tests unitaires et UI couvrant les proportions AKP153E rev. 2, le mapping des 15 touches 3×5, l'alignement de l'écran latéral droit, les dispositions génériques gauche/dessous/non éditables et la persistance.
