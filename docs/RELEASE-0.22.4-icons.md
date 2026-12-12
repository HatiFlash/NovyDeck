# Icônes d'application — notes de développement 0.22.4

## Français

Livré sur `feat/app-icons` : les touches de volume d'application qui utilisent la jauge automatique générique (`app-generic-ring` ou `app-generic-bar`) peuvent afficher au centre l'icône du processus possédant une session audio. Le chemin de son exécutable est retrouvé depuis le PID de la session ; une extraction de la plus grande icône disponible est effectuée sur un thread de fond, puis conservée en mémoire et sous `%LOCALAPPDATA%/NovyDeck/app-icons`. Le rendu conserve la jauge et la pastille +/−. En l'absence de session ou en cas d'échec, l'icône générique reste affichée. Les images explicitement choisies par l'utilisateur ne sont pas remplacées.

Livré aussi sur `feat/app-icons` : les actions ci-dessous sans image choisie ni symbole explicite utilisent les PNG de repos du catalogue `res/animated-icons`, et une transition GIF unique lors d'un appui autorisé. Une touche avec affichage d'état bascule entre les deux repos uniquement si cet affichage fournit effectivement l'état ; sans état disponible, l'icône revient au repos initial après l'appui (elle ne prétend pas connaître l'état d'OBS ou du système). `reduce_motion` et `d6_animations=false` gardent le repos PNG sans GIF. Toute image choisie par l'utilisateur, icône audio automatique et face de plugin restent prioritaires. Si un asset manque, l'icône IconPark statique reste le repli. Aucun champ de profil n'est modifié : l'état temporaire est ignoré par serde.

| Action | Icône catalogue | Repos → transition (état secondaire si fourni) |
| --- | --- | --- |
| Média lecture/pause | media/play-pause | rest-lecture → to-pause ; rest-pause → to-play |
| Média piste suivante/précédente | media/next, media/previous | rest-actif → skip |
| Média muet ; OBS entrée muette | media/mic | rest-actif → mute ; rest-muet → unmute |
| OBS enregistrement / diffusion / caméra virtuelle | media/obs-rec, media/obs-live, media/obs-vcam | repos arrêté → start/go-live/start ; repos actif → stop/end-live/stop |
| OBS replay / visibilité source | media/obs-replay, media/obs-source | repos actif/visible → saved/hide ; repos inactif/masqué → enable/show |
| Notification ; dossier | comms/bell, system/folder | rest-repos → sonner ; rest-ferme → open (rest-ouvert → close si état fourni) |
| Lancer application ; URL ; presse-papiers | system/launch, system/browser, system/clipboard | rest-repos → launch/navigate/copied |
| Veille ; luminosité haut/bas | system/sleep, system/brightness | rest-eveille → sleep ; rest-basse → up / rest-haute → down |

Non couvert : les autres actions sans correspondant explicite conservent leur icône statique. Les animations audio déjà présentes restent inchangées. Ce document ne constitue pas un changement de version publié : pas de bump, de tag ni de déploiement.

Vérification : formatage Rust et `git diff --check`. La compilation et les tests Windows restent à exécuter par la CI Windows ; l'hôte local dispose de Rust 1.85.1, inférieur à la version requise par les dépendances verrouillées, et ne possède pas de cible Windows installée.

## English

Delivered on `feat/app-icons`: application-volume keys using the automatic generic gauge (`app-generic-ring` or `app-generic-bar`) can show the icon of the process owning an audio session. The executable path is resolved from the session PID; the largest available icon is extracted on a background thread and cached in memory and under `%LOCALAPPDATA%/NovyDeck/app-icons`. The gauge and +/− direction badge remain visible. Missing sessions or extraction failures retain the generic fallback. Explicitly selected user images are not replaced.

Also delivered on `feat/app-icons`: actions below without a user-selected image or explicit symbol use resting PNGs from `res/animated-icons`, plus a single GIF transition on an authorized press. A key with state display uses its second resting image only when that display actually supplies state; otherwise it returns to the initial rest (no inferred OBS/system state). `reduce_motion` and `d6_animations=false` suppress the GIF. User-selected images, automatic audio faces and plugin faces always take priority. Missing assets fall back to the original static IconPark icon. No profile field changes: transient state is skipped by serde.

| Action | Catalog icon | Rest → transition (secondary state when available) |
| --- | --- | --- |
| Media play/pause | media/play-pause | rest-lecture → to-pause; rest-pause → to-play |
| Media next/previous | media/next, media/previous | rest-actif → skip |
| Media mute; OBS input mute | media/mic | rest-actif → mute; rest-muet → unmute |
| OBS recording / stream / virtual camera | media/obs-rec, media/obs-live, media/obs-vcam | stopped → start/go-live/start; active → stop/end-live/stop |
| OBS replay / source visibility | media/obs-replay, media/obs-source | active/visible → saved/hide; inactive/hidden → enable/show |
| Notification; folder | comms/bell, system/folder | rest-repos → sonner; rest-ferme → open (rest-ouvert → close when state is supplied) |
| Launch application; URL; clipboard | system/launch, system/browser, system/clipboard | rest-repos → launch/navigate/copied |
| Sleep; brightness up/down | system/sleep, system/brightness | rest-eveille → sleep; rest-basse → up / rest-haute → down |

Unmapped actions retain their original static icons. Existing audio animations are unchanged. This document does not publish a release: no version bump, tag, or deployment.

Verification: Rust formatting and `git diff --check`. The Windows build and tests must still run in Windows CI: the local toolchain is Rust 1.85.1, below locked dependency requirements, and has no Windows target installed.
