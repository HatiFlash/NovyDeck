# NovyDeck 0.23.1 — Icônes animées automatiques pour Home Assistant

## English

- **Automatic animated icons for the Home Assistant plugin**: Brightness +/- (bulb, rising clip for "up"), Color temperature +/- and Cycle themes (bulb colour clip), Scene / effect and Scenes folder (scene clip), and Toggle / Call service according to the entity domain or service: light (bulb), switch (plug), fan, cover (shutter), lock, climate (AC / thermostat), alarm, vacuum, media player (play/pause, skip, volume), scene / script / automation / button.
- Two-state toggles use the existing state display to pick the resting face. "Display state" and "Automatic state" keep their static icon (read-only actions).
- Applied only when the key has no image, symbol or state face of its own, and when the plugin does not push its own image: custom faces and existing profiles are never overwritten or rewritten. Reduce-motion and disabled animations keep the resting PNG.
- No new artwork: existing catalog resources only. The "down" brightness key reuses the bulb pulse clip because no reverse clip exists.

Windows CI compilation/tests and rendering on a physical deck remain to be verified; this CT's Rust 1.85.1 is below the locked dependencies' minimum requirement.

## Français

- **Icônes animées automatiques pour le plugin Home Assistant** : Luminosité +/- (ampoule, clip montant pour « plus »), Température de couleur +/- et Cycle de thèmes (clip couleur de l'ampoule), Scène / effet et Dossier de scènes (clip scène), et Basculer / Appeler un service selon le domaine de l'entité ou le service : lumière (ampoule), interrupteur (prise), ventilateur, volet, serrure, climatisation / thermostat, alarme, aspirateur, lecteur multimédia (lecture/pause, suivant, volume), scène / script / automatisation / bouton.
- Les bascules à deux états utilisent l'affichage d'état existant pour choisir la face de repos. « Afficher l'état » et « État automatique » gardent leur icône statique (actions en lecture seule).
- Appliqué uniquement quand la touche n'a ni image, ni symbole, ni face d'état personnels, et que le plugin n'envoie pas sa propre image : les faces personnalisées et les profils existants ne sont jamais écrasés ni réécrits. Mouvement réduit ou animations désactivées : la face de repos PNG reste affichée.
- Aucun nouveau visuel : ressources du catalogue existantes uniquement. La touche luminosité « moins » réutilise le clip de pulsation de l'ampoule, faute de clip inverse.

Compilation/tests de la CI Windows et rendu sur deck physique restent à vérifier ; Rust 1.85.1 sur ce CT est inférieur au minimum des dépendances verrouillées.
