# NovyDeck 0.22.5 — Zoom pop et faces audio

## English

- **Page and folder zoom-pop**: a transition starts with blank D6 faces rather than showing the destination icons before the animation. Popping out of a page starts at zero scale; at 12 fps the transition uses at least eight steps, and the final batch retains the exact destination image bytes.
- **Custom audio-switch faces**: user-selected faces take priority over automatic audio artwork and remain visible when the audio state is unknown.
- **Application-volume gauge**: the executable's logo is scaled down to fit inside the gauge ring without covering it.
- **Animation setting**: for smoother transitions, choose 60 fps in Preferences → Animations. An existing 12 fps setting is preserved, not reset.

Windows CI compilation/tests and timing on a physical deck remain to be verified; this CT's Rust 1.85.1 is below the locked dependencies’ minimum requirement.

## Français

- **Zoom pop des pages et dossiers** : une transition démarre avec les faces D6 vierges, sans afficher les icônes de destination avant l’animation. La sortie d’une page démarre à l’échelle zéro ; à 12 images/s, la transition comporte au moins huit étapes, et le dernier lot conserve les octets exacts de l’image de destination.
- **Faces personnelles du switch audio** : les images choisies par l’utilisateur ont priorité sur les images audio automatiques et restent visibles lorsque l’état audio est inconnu.
- **Jauge de volume applicatif** : le logo de l’exécutable est réduit pour tenir dans l’anneau de la jauge sans le masquer.
- **Réglage des animations** : pour des transitions plus fluides, choisir 60 images/s dans Préférences → Animations. Un réglage existant à 12 images/s est conservé, sans réinitialisation.

Compilation/tests de la CI Windows et rythme sur deck physique restent à vérifier ; Rust 1.85.1 sur ce CT est inférieur au minimum des dépendances verrouillées.
