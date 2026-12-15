# NovyDeck 0.22.8 — Faces de la bascule audio

## English

- **Headphones/speakers switch**: an opted-in two-state key shows its configured resting artwork even before Core Audio identifies the devices, after navigating to a page, or while the default output is temporarily unknown. A known previous face is retained across an unknown poll. The existing switch animation is unchanged.
- **Personal per-state images**: explicit images and labels remain higher priority than catalog artwork, including on an unknown first poll. Keys without a configured two-state face keep their existing default icon behavior.
- No installed user configuration or images are changed.

Windows CI compilation/tests and rendering on a physical deck remain to be verified; this CT's Rust 1.85.1 is below the locked dependencies’ minimum requirement.

## Français

- **Bascule casque/enceintes** : la touche à deux faces activée affiche son visuel configuré même avant l’identification des périphériques par Core Audio, après un changement de page ou lorsque la sortie par défaut est temporairement inconnue. Une face connue est conservée pendant une lecture incertaine. L’animation de bascule reste inchangée.
- **Images personnelles par état** : les images et titres explicites restent prioritaires sur le catalogue, même lors d’une première lecture audio inconnue. Les touches sans face à deux états conservent leur icône par défaut.
- Ni la configuration installée ni les images de l’utilisateur ne sont modifiées.

Compilation/tests de la CI Windows et rendu sur deck physique restent à vérifier ; Rust 1.85.1 sur ce CT est inférieur au minimum des dépendances verrouillées.
