# Icônes d'application — notes de développement 0.22.4

## Français

Livré sur `feat/app-icons` : les touches de volume d'application qui utilisent la jauge automatique générique (`app-generic-ring` ou `app-generic-bar`) peuvent afficher au centre l'icône du processus possédant une session audio. Le chemin de son exécutable est retrouvé depuis le PID de la session ; une extraction de la plus grande icône disponible est effectuée sur un thread de fond, puis conservée en mémoire et sous `%LOCALAPPDATA%/NovyDeck/app-icons`. Le rendu conserve la jauge et la pastille +/−. En l'absence de session ou en cas d'échec, l'icône générique reste affichée. Les images explicitement choisies par l'utilisateur ne sont pas remplacées.

Non livré : animation automatique des icônes par défaut des autres actions et table de correspondance actions ↔ `res/animated-icons`. Les animations audio déjà présentes restent inchangées. Ce document ne constitue pas un changement de version publié : pas de bump, de tag ni de déploiement.

Vérification : formatage Rust et `git diff --check`. La compilation et les tests Windows restent à exécuter par la CI Windows ; l'hôte local dispose de Rust 1.85.1, inférieur à la version requise par les dépendances verrouillées, et ne possède pas de cible Windows installée.

## English

Delivered on `feat/app-icons`: application-volume keys using the automatic generic gauge (`app-generic-ring` or `app-generic-bar`) can show the icon of the process owning an audio session. The executable path is resolved from the session PID; the largest available icon is extracted on a background thread and cached in memory and under `%LOCALAPPDATA%/NovyDeck/app-icons`. The gauge and +/− direction badge remain visible. Missing sessions or extraction failures retain the generic fallback. Explicitly selected user images are not replaced.

Not delivered: automatic animated default icons for other actions and an action-to-`res/animated-icons` mapping. Existing audio animations are unchanged. This document does not publish a release: no version bump, tag, or deployment.

Verification: Rust formatting and `git diff --check`. The Windows build and tests must still run in Windows CI: the local toolchain is Rust 1.85.1, below locked dependency requirements, and has no Windows target installed.
