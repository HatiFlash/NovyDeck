# NovyDeck 0.23.0 — Bascule audio à trois sorties

## English

- **Three-output audio switch**: the switch key cycles through headphones, speakers and an optional third output (earbuds). Only connected outputs are visited; a disconnected output is skipped and used again when it reappears. With two outputs the behavior is unchanged.
- **Artwork**: new earbuds resting face and four animated transitions (headphones/speakers to and from earbuds). If a file is missing, another resting face is used as fallback.
- **Editor**: add or remove the third output, set a custom title and image for each output, and keep a device selected while unplugged (shown as “not connected”).
- Existing two-output configurations are read and saved unchanged; no installed user configuration or images are modified.

Windows CI compilation/tests and rendering on a physical deck remain to be verified; this CT's Rust 1.85.1 is below the locked dependencies’ minimum requirement.

## Français

- **Bascule audio à trois sorties** : la touche alterne entre casque, enceintes et une troisième sortie facultative (écouteurs). Seules les sorties connectées sont parcourues ; une sortie débranchée est ignorée puis reprise à son retour. Avec deux sorties, le comportement est inchangé.
- **Visuels** : nouvelle face de repos écouteurs et quatre transitions animées (casque/enceintes vers et depuis écouteurs). Si un fichier manque, une autre face de repos sert de repli.
- **Éditeur** : ajout ou retrait de la 3e sortie, titre et image personnels par sortie, appareil conservé même débranché (affiché « non connecté »).
- Les configurations à deux sorties sont lues et enregistrées sans changement ; ni la configuration installée ni les images de l’utilisateur ne sont modifiées.

Compilation/tests de la CI Windows et rendu sur deck physique restent à vérifier ; Rust 1.85.1 sur ce CT est inférieur au minimum des dépendances verrouillées.
