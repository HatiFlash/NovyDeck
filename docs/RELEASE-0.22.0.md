# NovyDeck 0.22.0 — Key animations and animated icon library

## English

- **Key animations**: value overlays (bar, ring and arc), a persistent muted volume ring, temporary confirmation and error effects for macros and plugins, a hold-progress ring, title transitions, and page/folder navigation effects. The last frame returns to the selected persistent key face.
- **Reduced motion**: the “Reduce animations” preference skips intermediate frames while keeping the final state visible. Optional plugin success signals have their own preference.
- **Animated icon library**: 123 icons in eight packs appear in the new “Animated icons” category of the icon picker. Selected icons are copied into user assets; the library is included in portable and installed packages.
- **Optional automatic audio icons**: switch keys can follow confirmed output/input device changes, with detected headset, speakers, HDMI, Bluetooth or soundbar type and a manually overridable choice. App and system volume keys can display 0–25–50–75–100 steps and mute. These features require explicit opt-in on the key.
- **Fixes**: icon-picker click targeting and pack labels; safer handling of linked asset paths and Windows cloud reparse points; audio icon updates across initial state, page/profile changes, sleep and folder overlays; fallback to the resting face when a GIF cannot be decoded.
- **Fix**: an imported configuration with an incomplete page no longer crashes the interface.

Logic and rendering have automated tests; device-type detection and visual timing have not been validated on every audio device or on a physical deck. Availability of a classified endpoint depends on what Windows reports.

## Français

- **Animations de touches** : jauges de valeur (barre, anneau et arc), anneau de volume discret au repos, effets temporaires de confirmation et d'erreur pour macros et plugins, anneau de maintien, transitions de titres et animations de navigation entre pages et dossiers. La dernière image rejoint la face persistante sélectionnée.
- **Réduire les animations** : cette préférence supprime les images intermédiaires tout en conservant l'état final. Les signaux de succès des plugins disposent d'un réglage facultatif distinct.
- **Bibliothèque d'icônes animées** : 123 icônes réparties en huit lots dans la nouvelle catégorie « Icônes animées » du sélecteur. L'icône choisie est copiée dans les ressources utilisateur ; la bibliothèque est incluse dans les versions portable et installée.
- **Icônes audio automatiques facultatives** : les touches de changement de sortie ou d'entrée peuvent suivre les changements confirmés de périphérique, avec détection du type casque, enceintes, HDMI, Bluetooth ou barre de son et choix modifiable manuellement. Les touches de volume d'application ou général peuvent afficher les paliers 0–25–50–75–100 et l'état muet. Ces fonctions nécessitent une activation explicite sur la touche.
- **Correctifs** : ciblage des clics et libellés des lots dans le sélecteur ; gestion plus sûre des chemins liés et des points de réanalyse cloud de Windows ; actualisation des icônes audio selon l'état initial, les changements de page/profil, la veille et les dossiers ; retour à la face de repos si un GIF ne se décode pas.
- **Correctif** : une configuration importée avec une page incomplète ne fait plus planter l'interface.

La logique et le rendu disposent de tests automatisés ; la détection des types de périphériques et le rythme visuel n'ont pas été validés sur tous les équipements audio ni sur un deck physique. La classification dépend des informations fournies par Windows.
