# NovyDeck 0.22.3 — Page pop and audio labels

## English

- **Zoom-pop page and folder transitions**: each new key starts at 40% scale on black, briefly overshoots, then settles on its actual destination face. Keys start diagonally staggered on both 5 × 3 and 3 × 2 grids, at 85 or 126 px. Complete acknowledged image batches adapt to slow decks; “Reduce animations” or disabled D6 animations display the final faces directly. Animated, volume and gauge faces resume their live rendering after the final batch.
- **No duplicate two-state audio title**: when the optional headphones ↔ speakers artwork already contains the state name, NovyDeck no longer overlays the key title. Other keys and the audio icon without two-state mode retain their titles.
- **Transition diagnosis**: the local HID session report now records each completed page transition’s generation, submitted image count, acknowledgements received and whether it finished normally or fell back after the 500 ms acknowledgement timeout. This distinguishes a slow or unacknowledged batch from a rendering issue; no physical-deck diagnosis has been confirmed yet.

Pure rendering and navigation tests cover the zoom curve, both grid offsets, both image sizes, exact final JPEG bytes and conditional audio-title hiding. Physical deck timing has not been validated on every device.

## Français

- **Transitions « zoom pop » des pages et dossiers** : chaque nouvelle touche part à 40 % sur fond noir, dépasse légèrement sa taille finale, puis affiche sa vraie face. Le départ est décalé en diagonale sur les grilles 5 × 3 et 3 × 2, en 85 ou 126 px. Les lots complets avec accusés de réception s’allègent si le deck ralentit ; « Réduire les animations » ou les animations D6 désactivées affichent directement les faces finales. Les touches animées, volume et jauge reprennent leur rendu dynamique après le dernier lot.
- **Titre audio à deux états non dupliqué** : quand l’illustration casque ↔ enceintes facultative contient déjà le nom de l’état, NovyDeck ne superpose plus le titre de la touche. Les autres touches et l’icône audio sans mode deux états conservent leur titre.
- **Diagnostic des transitions** : le rapport HID local indique désormais pour chaque transition terminée sa génération, le nombre d’images soumises, les accusés reçus et une fin normale ou un repli après 500 ms sans accusé. Cela distingue un lot lent ou non acquitté d’un problème de rendu ; la cause sur le deck physique reste à confirmer.

Des tests purs couvrent la courbe, les deux décalages de grille, les deux tailles d’image, les octets JPEG finaux exacts et le masquage conditionnel du titre audio. Le rythme n’a pas été validé sur tous les decks physiques.
