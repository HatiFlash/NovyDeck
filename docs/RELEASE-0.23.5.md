# NovyDeck 0.23.5 — every deck, every layout

## English

- NovyDeck now recognises nearly 100 decks: FIFINE, AJAZZ, Mirabox, Elgato, Corsair Galleon 100 SD, Ulanzi D200, Loupedeck, Razer Stream Controller and many Mirabox-based brands. See the [full list](https://github.com/HatiFlash/NovyDeck/blob/main/docs/DECKS.md).
- Each deck has its own 3D mockup in the app, with its real layout: keys, side screens, knobs, levers, buttons and touch strips.
- Every control can be configured. A knob has three actions: press, one step left, one step right.
- Settings → Device → Displayed deck lets you prepare a profile before plugging the deck in.
- The hardware test now covers knobs, levers, buttons and touch screens.
- Animated icons: all 127 have been redrawn with real movement (the flap of an envelope opens, the bulb fills with light, the globe spins), without empty frames or color bands. 76 new ones join them, 203 in total: weather, appliances, Spotify, Twitch, downloads, printer, VPN, dice and more.
- Animated icons are now the default for every action, preset, shortcut and multi-step key: the icon stays still, then moves when you press the key. The library shows the same icon the key will receive. Your own images are kept.
- With the iOS style, each key can have its own icon background color (Key → Appearance → iOS icon background), for still and animated icons. The symbol turns dark on light colors, and an off state keeps a duller shade.
- New plugin store: a featured plugin, categories with counts, Installed and New versions tabs, and an Install button on every card. Each plugin has a full page: large picture, highlights, every key it adds, setup steps, requirements and security checks.
- Clearer main window: a larger deck, icons placed directly on the key color without a black square, no shine over the keys, settings grouped by topic, and a library whose text no longer runs off the edge.
- Icons fill the key: an action's own name is no longer written on it, so the icon is centered and as large as the screen allows. Titles you typed stay. **Key → Appearance → Show** brings any title back.
- Common shortcuts have their own animated icon (copy, paste, cut, undo, save, search, new tab, screenshot and more), and Mute shows a crossed-out speaker instead of a microphone.
- Import from other software: NovyDeck finds the profiles of Elgato Stream Deck, FIFINE Control Deck and other Stream Dock apps on your PC, or reads an exported file. Keys, pages, folders, multi-actions, dials and icons are fitted to your deck. A preview lists every plugin (already installed, copied, replaced by a NovyDeck equivalent, or impossible to import) and every key that will be missing, with the reason.
- Guided deck check (Settings → Check my deck…): choose your deck in the full list even if it was not detected, or detected as another one, then test its screens, keys and knobs. NovyDeck corrects rotated or mirrored images, mixed-up keys and unknown key codes, and remembers it for that deck. Solved or not, it prepares a GitHub issue that is already filled in; you review it and send it yourself.
- First launch: an assistant finds your deck (or lets you choose it), looks for the brand's software and offers to import its profiles, then a nine-stop tour shows each part of the window. Everything can be skipped, and started again from Settings → General.
- Icon library: larger tiles with the full name and state of each icon.
- NovyDeck tells you when the manufacturer's software is running and may write to the same deck.
- The old project name is gone from the app, its files and its documentation. The connector for AI clients is now called `novydeck` and its tools start with `novydeck_`; clients set up with an older version keep working, and your profiles stay where they are.
- **Only the FIFINE D6 has been validated on real hardware, and not again for this release.** All other decks except the Elgato models tested earlier are experimental: their protocol follows public projects and has not been tried on the devices.

## Français

- NovyDeck reconnaît maintenant près de 100 decks : FIFINE, AJAZZ, Mirabox, Elgato, Corsair Galleon 100 SD, Ulanzi D200, Loupedeck, Razer Stream Controller et de nombreuses marques fondées sur Mirabox. Voir la [liste complète](https://github.com/HatiFlash/NovyDeck/blob/main/docs/DECKS.md).
- Chaque deck a sa maquette 3D dans l'application, avec sa vraie disposition : touches, écrans latéraux, molettes, leviers, boutons et bandes tactiles.
- Toutes les commandes se configurent. Une molette a trois actions : appui, un cran à gauche, un cran à droite.
- Réglages → Périphérique → Deck affiché permet de préparer un profil avant de brancher le deck.
- Le test du matériel couvre aussi les molettes, les leviers, les boutons et les écrans tactiles.
- Icônes animées : les 127 ont été refaites avec de vrais mouvements (le rabat de l'enveloppe s'ouvre, l'ampoule se remplit de lumière, le globe tourne), sans image vide ni bande de couleur. 76 nouvelles les rejoignent, soit 203 : météo, électroménager, Spotify, Twitch, téléchargement, imprimante, VPN, dé et d'autres.
- Les icônes animées sont maintenant utilisées par défaut pour chaque action, modèle, raccourci et touche à plusieurs étapes : l'icône reste fixe, puis s'anime quand tu appuies. La bibliothèque montre la même icône que celle posée sur la touche. Tes propres images sont conservées.
- Avec le style iOS, chaque touche peut avoir sa propre couleur de fond d'icône (Touche → Apparence → Fond de l'icône iOS), pour les icônes fixes et animées. Le pictogramme passe en foncé sur une couleur claire, et un état éteint garde une teinte plus sourde.
- Nouveau magasin de plugins : un plugin à découvrir, des catégories avec leur nombre, des onglets Installés et Nouvelles versions, et un bouton Installer sur chaque carte. Chaque plugin a une vraie fiche : grande image, points forts, toutes les touches ajoutées, mise en route, prérequis et contrôles de sécurité.
- Fenêtre principale plus claire : un deck plus grand, des icônes posées directement sur la couleur de la touche, sans carré noir, plus aucun reflet sur les touches, des réglages regroupés par sujet et une bibliothèque dont le texte ne déborde plus.
- Les icônes remplissent la touche : le nom de l'action n'y est plus écrit, l'icône est donc centrée et aussi grande que l'écran le permet. Les titres que tu as écrits restent. **Touche → Apparence → Afficher** remet n'importe quel titre.
- Les raccourcis courants ont chacun leur icône animée (copier, coller, couper, annuler, enregistrer, rechercher, nouvel onglet, capture et d'autres), et Muet montre un haut-parleur barré au lieu d'un micro.
- Import depuis un autre logiciel : NovyDeck trouve sur ton PC les profils d'Elgato Stream Deck, de FIFINE Control Deck et des autres logiciels Stream Dock, ou lit un fichier exporté. Touches, pages, dossiers, multi-actions, molettes et icônes sont adaptés à ton deck. Un aperçu liste chaque plugin (déjà installé, copié, remplacé par un équivalent NovyDeck ou impossible à importer) et chaque touche qui manquera, avec la raison.
- Diagnostic guidé (Réglages → Diagnostic de mon deck…) : choisis ton deck dans la liste complète même s'il n'a pas été détecté, ou l'a été sous un autre nom, puis teste ses écrans, ses touches et ses molettes. NovyDeck corrige les images tournées ou en miroir, les touches mélangées et les codes de touche inconnus, et s'en souvient pour ce deck. Réglé ou non, il prépare une demande GitHub déjà remplie ; tu la relis et tu l'envoies toi-même.
- Premier lancement : un assistant trouve ton deck (ou te laisse le choisir), cherche le logiciel de la marque et propose d'importer ses profils, puis une visite en neuf arrêts montre chaque partie de la fenêtre. Tout peut être passé, et relancé depuis Réglages → Général.
- Bibliothèque d'icônes : des vignettes plus grandes, avec le nom complet et l'état de chaque icône.
- NovyDeck prévient quand le logiciel du fabricant est ouvert et peut écrire sur le même deck.
- L'ancien nom du projet a disparu de l'application, de ses fichiers et de sa documentation. Le connecteur pour les clients IA s'appelle maintenant `novydeck` et ses outils commencent par `novydeck_` ; les clients réglés avec une ancienne version continuent de fonctionner, et tes profils restent à leur place.
- **Seul le FIFINE D6 a été validé sur le matériel, et pas de nouveau pour cette version.** Tous les autres decks, sauf les modèles Elgato testés auparavant, sont expérimentaux : leur protocole suit des projets publics, sans essai sur les appareils.
