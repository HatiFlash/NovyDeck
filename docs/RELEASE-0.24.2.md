# NovyDeck 0.24.2 — fixes

## English

- **Animations really play in the app.** They ran on the deck, but the window only redrew itself when the mouse moved over it, so you saw them once in a while. The window now follows every image sent to the deck: icon animations, keys drawn by plugins, gauges, widgets and states.
- **Dragging a key shows that key.** The generic card, whose icon did not match, is replaced by the real key: the image the deck will receive, lifted from the list or from the mockup, which takes the size of its slot when dropped.
- **An updated plugin shows its new face.** A key could keep the icon of the plugin's previous version, which hid the new animation. Images you picked yourself still win.
- **The window follows the mouse smoothly.** NovyDeck redrew its whole window for every pixel it moved, which made dragging it stutter, most visibly on high refresh rate screens. It now draws again once the window stops.
- **Hidden really means idle.** Once closed to the notification area, NovyDeck could keep a whole processor core busy waiting for a drawing Windows never asks for. It no longer does.
- **Keys are black by default.** Empty and new keys no longer get a blue-grey background. Keys you have already set up keep theirs, NovyDeck never changes a color you chose, and you can still set one in Appearance.

New to 0.24? See [everything 0.24.0 brought](https://github.com/HatiFlash/NovyDeck/releases/tag/v0.24.0).

**Only the FIFINE D6 has been validated on real hardware.** Side screens, knobs and every deck other than the Elgato models tested earlier remain experimental.

## Français

- **Les animations se jouent vraiment dans l'application.** Elles passaient sur le deck, mais la fenêtre ne se redessinait que si la souris bougeait dessus : on ne les voyait qu'une fois de temps en temps. La fenêtre suit maintenant chaque image envoyée au deck : icônes animées, touches dessinées par les plugins, jauges, widgets et états.
- **Glisser une touche montre cette touche.** La carte générique, dont l'icône ne correspondait pas, laisse place à la vraie touche : l'image que le deck recevra, soulevée depuis la liste ou la maquette, qui prend la taille de sa case une fois posée.
- **Un plugin mis à jour montre son nouveau visage.** Une touche pouvait garder l'icône de l'ancienne version du plugin, qui cachait la nouvelle animation. Les images que tu as choisies restent prioritaires.
- **La fenêtre suit la souris sans à-coups.** NovyDeck redessinait toute sa fenêtre à chaque pixel parcouru, et la déplacer saccadait, surtout sur un écran à haute fréquence. Le dessin reprend maintenant dès que la fenêtre s'arrête.
- **Cachée, l'application se repose vraiment.** Une fois fermée près de l'horloge, NovyDeck pouvait occuper un cœur entier du processeur à attendre un dessin que Windows ne demande jamais. C'est corrigé.
- **Les touches sont noires de base.** Les touches vides et les nouvelles n'ont plus de fond bleu-gris. Celles que tu as déjà configurées gardent le leur, NovyDeck ne change jamais une couleur que tu as choisie, et tu peux toujours en mettre une dans Apparence.

Tu découvres la 0.24 ? Voici [tout ce que la 0.24.0 a apporté](https://github.com/HatiFlash/NovyDeck/releases/tag/v0.24.0).

**Seul le FIFINE D6 a été validé sur le matériel.** Les écrans latéraux, les molettes et tous les decks autres que les modèles Elgato testés auparavant restent expérimentaux.
