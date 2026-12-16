# NovyDeck 0.23.2 — Home Assistant animated icon fix

## English

- Fix existing Home Assistant keys created from the plugin picker: the picker saves the action's static manifest image in the key. Version 0.23.1 required an empty image, so its animated icon never appeared on those keys.
- When the saved path equals the installed action's initial manifest image, the rendering copy treats it as an automatic default. The profile on disk is not changed. The editor preview and the deck use the same normalized face. Unrelated custom pictures, explicit symbols and state faces still win. The plugin's own runtime images still win.
- Brightness +/−, colour temperature, cycle, scenes and the supported toggle/service actions follow the existing 0.23.1 mapping; read-only state actions retain their static icon. The animation setting and reduced-motion behavior are unchanged.
- Windows installation, actual profile contents, installed plugin manifest and device rendering could not be inspected: the Windows permission bridge timed out. Windows CI compilation and tests remain necessary; local Rust 1.85 is too old for this project.

## Français

- Correction des touches Home Assistant déjà créées depuis le catalogue : celui-ci enregistre l'image statique du manifeste dans la touche. La version 0.23.1 exigeait une image vide et n'affichait donc jamais l'icône animée sur ces touches.
- Si le chemin enregistré correspond exactement à l'image initiale du manifeste de l'action installée, seule la copie utilisée pour le rendu le considère comme automatique. Le profil sur disque n'est pas modifié. Aperçu de l'éditeur et deck utilisent la même face. Une autre image personnelle, un symbole ou une face d'état explicite conserve la priorité. Une image transmise par le plugin à l'exécution reste prioritaire.
- Luminosité +/−, température de couleur, cycle, scènes et actions de bascule/service reconnues conservent les correspondances de la 0.23.1 ; les actions d'état en lecture seule restent statiques. Réglages d'animation et réduction des mouvements inchangés.
- Installation Windows, contenu réel des profils, manifeste installé et rendu sur appareil non inspectés : délai dépassé sur la passerelle Windows. Compilation et tests de la CI Windows encore nécessaires ; Rust 1.85 local est trop ancien.
