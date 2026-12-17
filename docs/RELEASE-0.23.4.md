# NovyDeck 0.23.4 — AJAZZ AKP153E rev. 2 dedicated chassis & side display

## English

- Add a dedicated, model-driven chassis for **AJAZZ AKP153E rev. 2 (0300:3010)**: 3×5 mechanical LCD keys plus three 82×82 right-hand preview zones aligned with the key rows. BAT addresses and touch tags have not been verified on rev. 2 hardware.
- The layout engine (`src/deck_chassis.rs`) uses `DeviceModel::auxiliary_displays()` (`DisplaySide::Left`, `Right`, `Below`) and keeps the existing FIFINE D6 chassis and other decks unchanged.
- The three side zones are visual previews only, not editable and not uploaded to the device. Image uploads are disabled until hardware addresses are confirmed. The auxiliary-slot data model is present for future use.
- Add unit and UI tests covering the AKP153E rev. 2 layout, key mapping, right-side alignment, generic layouts and auxiliary-slot persistence.

## Français

- Ajout d'un châssis dédié pour l'**AJAZZ AKP153E rev. 2 (0300:3010)** : 15 touches LCD 3×5 et trois zones latérales droites 82×82 en aperçu, alignées avec les rangées. Les adresses BAT et entrées tactiles ne sont pas confirmées sur ce matériel.
- Le moteur de mise en page (`src/deck_chassis.rs`) utilise `DeviceModel::auxiliary_displays()` et conserve le châssis du FIFINE D6 et les autres decks.
- Les trois zones latérales sont des aperçus non éditables : aucune image n'est envoyée au périphérique tant que les adresses matérielles ne sont pas vérifiées. Le modèle de données `AuxiliarySlot` prépare une prise en charge ultérieure.
- Tests unitaires et UI des proportions, des 15 touches, de l'alignement latéral, des dispositions génériques et de la persistance auxiliaire.
