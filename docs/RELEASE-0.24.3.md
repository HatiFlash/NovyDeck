# NovyDeck 0.24.3 — lighter in the background

## English

- **Much less processor use once hidden.** NovyDeck sent the same key list to its plugins twenty times a second, enlarged every plugin image twice for nothing and read the name of every sound device each second. It now works only when something changes. On the test PC, hidden, it went from 12% to 2.3% of a single core.
- **Minimized to the taskbar, the window rests too.** It kept redrawing itself although nothing was visible.
- **AJAZZ AKP153 and similar: the right-hand column can be filled.** It is one tall screen, but NovyDeck drew three square images with black between them. In the deck check, the side screens step now sets their height and width; each background then continues to the edge. NovyDeck also treats this column as display only: it is not a touch screen. Not tested on a real AKP153 yet.
- **Sharper plugin keys.** Images drawn by plugins are no longer enlarged before being fitted to the key.

Fixes from the previous version: [NovyDeck 0.24.2](https://github.com/HatiFlash/NovyDeck/releases/tag/v0.24.2).

**Only the FIFINE D6 has been validated on real hardware.** Side screens, knobs and every deck other than the Elgato models tested earlier remain experimental.

## Français

- **Beaucoup moins de processeur une fois caché.** NovyDeck renvoyait la même liste de touches à ses plugins vingt fois par seconde, agrandissait deux fois chaque image de plugin pour rien et relisait chaque seconde le nom de tous les périphériques audio. Il ne travaille plus que si quelque chose change. Sur le PC de test, caché, il passe de 12 % à 2,3 % d'un seul cœur.
- **Réduite dans la barre des tâches, la fenêtre se repose aussi.** Elle continuait à se redessiner alors que rien n'était visible.
- **AJAZZ AKP153 et proches : la colonne de droite peut être remplie.** C'est un seul écran en hauteur, mais NovyDeck y dessinait trois images carrées séparées par du noir. Dans le diagnostic, l'étape des écrans annexes règle maintenant leur hauteur et leur largeur ; chaque fond se prolonge ensuite jusqu'au bord. NovyDeck considère aussi cette colonne comme un simple affichage : elle n'est pas tactile. Pas encore essayé sur un vrai AKP153.
- **Touches de plugins plus nettes.** Les images dessinées par les plugins ne sont plus agrandies avant d'être ajustées à la touche.

Corrections de la version précédente : [NovyDeck 0.24.2](https://github.com/HatiFlash/NovyDeck/releases/tag/v0.24.2).

**Seul le FIFINE D6 a été validé sur le matériel.** Les écrans latéraux, les molettes et tous les decks autres que les modèles Elgato testés auparavant restent expérimentaux.
