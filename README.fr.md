[English](README.md) · Français

<div align="center">
  <img src="res/branding/novydeck-logo.png" width="110" alt="Logo NovyDeck">
  <h1>NovyDeck</h1>
  <p><strong>L'application libre qui fait marcher votre deck, quelle que soit sa marque.</strong><br>
  Touches animées, macros, profils et plugins sous Windows. Sans compte, sans abonnement.</p>
  <p>
    <a href="https://github.com/HatiFlash/NovyDeck/releases/latest"><strong>Télécharger</strong></a> ·
    <a href="https://hatiflash.github.io/NovyDeck/">Site web</a> ·
    <a href="docs/DECKS.md">Decks reconnus</a> ·
    <a href="https://github.com/HatiFlash/novydeck-plugins">Plugins</a>
  </p>
</div>

![Fenêtre principale de NovyDeck : un deck de 15 touches, la bibliothèque d'actions à droite et le réglage de la touche en bas](docs/images/readme-main-fr.webp)

## En bref

- **Votre deck, dessiné tel qu'il est.** NovyDeck reconnaît près de 100 modèles de FIFINE, Elgato, AJAZZ, Mirabox, Corsair, Ulanzi, Loupedeck, Razer et d'autres, avec leurs molettes, écrans, leviers et bandes tactiles. [Voir ce qui est testé](#matériel).
- **Des touches vivantes.** 203 icônes animées, vos images, vos GIF ou de courtes vidéos.
- **Un clic ou toute une routine.** Raccourcis, applications, son, OBS, texte, conditions et répétitions, sans écrire de code.
- **Vos anciens profils repris.** Ceux d'Elgato Stream Deck, de FIFINE Control Deck et des logiciels Stream Dock.
- **Un magasin de plugins.** Home Assistant, météo, moniteur système, musique et d'autres.
- **Chez vous.** L'application fonctionne hors ligne, et son code est ouvert.

## Glissez, c'est prêt

Prenez une action dans la bibliothèque et posez-la sur une touche : elle reçoit aussitôt son icône. Activez ensuite les touches en haut de la fenêtre. Vous pouvez aussi déposer un `.exe` ou un raccourci `.lnk` : NovyDeck crée le lancement et reprend l'icône de l'application.

![Trois actions de lecture sont glissées de la bibliothèque vers des touches vides, qui reçoivent chacune leur icône](docs/media/clips/readme-drag-fr.gif)

## Les nouveautés de la 0.24

| | |
|---|---|
| **Deck en direct** | Les animations du deck se jouent aussi dans l'application |
| **Widgets** | Heure, date, processeur, mémoire, disque et batterie sur une touche ou un écran latéral |
| **Magasin de plugins** | Un bandeau qui défile, de vraies captures sur chaque fiche, des touches animées pour tous les plugins NovyDeck |
| **Diagnostic** | Écrans, molettes, écrans latéraux et gestes, réparations, rapport envoyé en un clic sans compte GitHub |
| **Interface** | Une seule fenêtre de réglages, un bandeau de touche plus clair, des mouvements naturels |
| **Vitesse** | Des changements de page fluides et moins de travail au repos |
| **IA** | Claude, ChatGPT / Codex ou Cursor branchés en un clic |

[Toutes les nouveautés de la 0.24.0](docs/RELEASE-0.24.0.md) · [Corrections de la 0.24.3](docs/RELEASE-0.24.3.md) · [Versions précédentes](https://github.com/HatiFlash/NovyDeck/releases)

## Toutes les commandes, pas seulement les touches

Une molette a trois actions : appui, un cran à gauche, un cran à droite. Les boutons, leviers, écrans latéraux et bandes tactiles se règlent de la même façon. Un écran latéral peut aussi afficher un widget : heure, date, processeur, mémoire, disque ou batterie. Vous pouvez choisir un deck et le préparer avant de le brancher.

![L'AJAZZ AKP03 dans NovyDeck, avec ses six écrans, ses trois boutons et ses trois molettes ; le cran droit de la première molette monte le volume](docs/images/readme-knobs-fr.webp)

![Douze maquettes dessinées par NovyDeck : FIFINE D6, AJAZZ AKP153E et AKP03, Mirabox N4, XL et N1, Elgato Plus, Neo et Pedal, Corsair Galleon 100 SD, Loupedeck CT et Live](docs/images/readme-decks.webp)

## Des icônes qui bougent

L'icône reste fixe, puis s'anime quand vous appuyez : l'enveloppe s'ouvre, la lampe s'allume, le dé roule. Choisissez le style **Monochrome** ou **iOS** dans les réglages. Vos propres images passent toujours en premier.

![Quatorze icônes animées de NovyDeck, en style Monochrome puis en style iOS](docs/media/clips/readme-icons.gif)

| Style iOS sur le deck | Bibliothèque d'icônes |
|---|---|
| ![Le même deck avec les icônes de style iOS, sur fonds de couleur](docs/images/readme-main-ios-fr.webp) | ![Fenêtre de choix d'icône : recherche, packs et icônes animées avec leurs états](docs/images/readme-icons-fr.webp) |

## L'Atelier de blocs

Assemblez une macro bloc par bloc : raccourcis, applications, texte, son, fenêtres, OBS, délais, conditions, répétitions, variables et actions de plugins. **Simuler** montre ce qui se passerait sans rien lancer.

![Atelier de blocs : une macro de cinq blocs, la bibliothèque à gauche et les propriétés du bloc à droite](docs/images/readme-workshop-fr.webp)

## Une IA pour vous aider, si vous voulez

Un assistant facultatif peut proposer des blocs ou des touches à partir d'une phrase, avec une IA locale ou votre propre application. NovyDeck repère Claude Desktop, Claude Code, ChatGPT / Codex et Cursor : **Brancher** écrit le réglage et vérifie la liaison, puis vous rouvrez l'application. Rien n'est activé au départ, et vous validez chaque proposition. [Guide MCP](docs/MCP.md)

| Brancher une IA | Réglages |
|---|---|
| ![Fenêtre Connecter une IA : Claude Desktop est relié, les autres applications ont un bouton Brancher](docs/images/readme-ai-fr.webp) | ![Fenêtre des réglages : pages à gauche, thèmes avec aperçu et taille de l'interface](docs/images/readme-settings-fr.webp) |

## Bien démarrer

Au premier lancement, NovyDeck cherche votre deck et vos anciens profils, puis montre chaque partie de la fenêtre. Tout peut être passé, et relancé depuis **Réglages → Général**.

| Assistant de démarrage | Visite de l'interface |
|---|---|
| ![Première étape de l'assistant : deck, anciens profils, visite et choix de la langue](docs/images/readme-welcome-fr.webp) | ![La visite met en avant la bibliothèque d'actions et explique comment glisser une action](docs/images/readme-tour-fr.webp) |

**Vous venez d'un autre logiciel ?** NovyDeck adapte vos pages, dossiers, multi-actions, molettes et icônes. Avant d'importer, un aperçu indique pour chaque plugin s'il est déjà installé, copié, remplacé par un équivalent ou impossible à reprendre, et pourquoi une touche manquera. [Guide d'import](docs/ELGATO.md)

**Une touche ne répond pas ?** Le diagnostic trouve votre modèle, teste écrans, touches et gestes, et propose une réparation quand il en connaît une. À la fin, un clic envoie le rapport, sans compte GitHub. Il est public, et vous pouvez le relire avant. [Guide du diagnostic](docs/TEST-PERIPHERIQUES.md)

| Aperçu d'un import | Diagnostic guidé |
|---|---|
| ![Aperçu d'un import : trois plugins, l'un importé, l'autre remplacé par un équivalent NovyDeck, le dernier impossible à importer](docs/images/readme-import-fr.webp) | ![Diagnostic à l'étape Touches : NovyDeck a reçu un code inconnu et demande s'il vient de la touche 3](docs/images/readme-check-fr.webp) |

## Plugins

Le magasin est dans l'onglet **Plugins** : Home Assistant, Moniteur système, Horloge, Compteur, Lecture en cours, Météo, Économiseur OLED et d'autres. NovyDeck accepte aussi les paquets Stream Deck et OpenAction compatibles et non chiffrés. [Compatibilité des plugins](docs/PLUGINS-COMPATIBILITE.md)

| Magasin | Fiche d'un plugin |
|---|---|
| ![Magasin de plugins : grand bandeau qui défile, catégories et bouton Installer sur chaque carte](docs/images/readme-store-fr.webp) | ![Fiche du plugin Home Assistant : vraies captures, points forts et toutes ses touches](docs/images/readme-store-detail-fr.webp) |

NovyDeck vérifie que le fichier téléchargé est bien celui du catalogue. Cela ne garantit pas qu'un plugin écrit par un tiers soit sans danger.

## Rapide

| Temps de calcul de l'interface | Version 0.23.5 | Version 0.24.0 |
|---|---:|---:|
| Afficher une image de la page principale | 61 à 76 ms | **3 ms** |
| Ouvrir une page jamais vue | 930 à 1090 ms | **74 ms** |
| Revenir sur une page déjà vue | 900 ms | **3 ms** |

<sub>Mesures d'une version de test sous Linux, avec une émulation de Windows qui exagère surtout les temps de la 0.23.5. L'écart est plus petit sur un vrai PC. Pour les refaire : test `perf_report` avec la variable `NOVYDECK_PERF`.</sub>

### Face au logiciel FIFINE

| Même PC, même FIFINE D6, 5 passages de chaque | NovyDeck 0.24.2 | FIFINE Control Deck 3.10 |
|---|---:|---:|
| Ouverture de la fenêtre | **0,74 s** | 2,8 s |
| Taille installée | **240 Mo** | 931 Mo |
| Processus du logiciel | **1** | 10 |
| Mémoire, caché près de l'horloge | 354 Mo | **265 Mo** |
| Processeur, caché (part d'un seul cœur) | 8,9 % | **1,8 %** |

| Fonctions | NovyDeck | FIFINE Control Deck |
|---|---|---|
| Conditions, boucles et variables dans une macro | **Oui** | Non |
| Simuler une macro sans rien lancer | **Oui** | Non |
| Reprendre un profil Elgato | **Oui** | Non |
| Decks pris en charge | **Près de 100 modèles, toutes marques** | Ceux de FIFINE |
| Une IA peut proposer des touches, tu valides | **Oui** | Non |
| Code public et libre | **Oui** | Non |
| OBS, soundboard, dossiers, GIF et vidéos | Oui | Oui |
| Profil qui suit l'application ouverte | Oui | Oui |
| Magasin de plugins | Oui, 14 plugins au catalogue signé | Oui |
| Touches YouTube intégrées (chat, spectateurs) | Non | **Oui** |
| Mise à jour interne du deck (firmware) | Non | **Oui** |
| Version Mac | Non | **Oui** |
| Langues | 2 | **13** |

<sub>Mesuré le 24 décembre 2026 sous Windows 11 avec un Ryzen 7 9800X3D. Valeurs médianes, sans compter les plugins, avec les programmes habituels du PC ouverts et des touches différentes de chaque côté. Mémoire : celle du Gestionnaire des tâches. Processeur : moyenne sur 40 s. À l'ouverture, NovyDeck joue aussi une animation d'environ 1 s. Fonctions de FIFINE : relevées dans la version 3.10 installée, sans plugin ajouté.</sub>

## Installer

1. Téléchargez `NovyDeck-0.24.3-Setup.exe` depuis la [dernière version publiée](https://github.com/HatiFlash/NovyDeck/releases/latest).
2. Lancez l'installation. Elle ne demande pas les droits administrateur et conserve vos réglages lors d'une mise à jour.
3. Fermez le logiciel de la marque (FIFINE Control Deck, Elgato Stream Deck, Stream Dock), branchez votre deck et ouvrez NovyDeck.

Pas encore de deck ? **Profils → ••• → Profil de démonstration (15 touches)** permet de tout essayer.

## Matériel

| Matériel | État |
|---|---|
| FIFINE AmpliGame D6 | Testé, deck principal du projet |
| Elgato Stream Deck à touches | Testé dans une version précédente ; pilote remanié en 0.23.5 |
| Elgato Neo, Plus, Plus XL, Studio et Pedal ; Corsair Galleon 100 SD | **Expérimental** |
| AJAZZ, Mirabox, Mars Gaming, Soomfon, Redragon, VSDinside et decks proches | **Expérimental** |
| Ulanzi D200 ; Loupedeck Live, Live S et CT ; Razer Stream Controller et Controller X | **Expérimental** |

« Expérimental » veut dire que NovyDeck suit un protocole documenté par des projets publics, sans essai sur l'appareil réel. Vous avez l'un de ces decks ? Lancez le diagnostic et envoyez le résultat, même si tout marche : c'est ce qui permet de le valider. La [liste complète](docs/DECKS.md) donne les identifiants USB, les limites connues et les sources.

NovyDeck fonctionne sous Windows 10 et 11, 64 bits. macOS, Linux et les plugins Elgato chiffrés ne sont pas pris en charge.

## Questions fréquentes

**Mes images et mes profils seront-ils écrasés par une mise à jour ?** Non, l'installateur les conserve. Avec une version portable, sauvegardez vos données avant de remplacer les fichiers.

**L'import modifie-t-il mon ancien logiciel ?** Non. NovyDeck lit ses fichiers et en fait une copie adaptée.

**Le diagnostic envoie-t-il des données tout seul ?** Non. Le rapport s'affiche en entier, et rien ne part sans vous.

**Puis-je arrêter une macro en cours ?** Oui, avec **Ctrl + Alt + F12**, à tout moment.

## Contribuer

- Un problème ou une idée : [issues](https://github.com/HatiFlash/NovyDeck/issues). Pour un deck, passez par le diagnostic de l'application.
- Traduire : [`res/i18n/`](res/i18n) et son [guide](docs/TRANSLATING.md).
- Écrire un plugin : [novydeck-plugins](https://github.com/HatiFlash/novydeck-plugins).
- Compiler sous Windows avec la chaîne Rust du dépôt : `cargo build --release --locked`, puis `cargo test --locked`. L'installateur demande aussi Inno Setup.
- En savoir plus : [historique](docs/HISTORY.md) et [identité visuelle](docs/DESIGN.md).

## Auteur et licence

NovyDeck est créé et maintenu par [HatiFlash](https://github.com/HatiFlash), et distribué sous [licence MIT](LICENSE). Icônes : [Phosphor](https://phosphoricons.com/) (MIT), [Simple Icons](https://simpleicons.org/) (CC0), [IconPark](https://github.com/bytedance/IconPark) (Apache 2.0) et des dessins propres au projet. Voir les [notices tierces](THIRD-PARTY-NOTICES.txt).

<sub>Toutes les images viennent de l'interface de NovyDeck, rendue hors écran avec un profil de démonstration. Aucun deck n'était branché ; celui du diagnostic et les applications d'IA sont simulés, et les plugins de l'aperçu d'import sont des exemples.</sub>
