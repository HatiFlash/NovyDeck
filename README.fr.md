[English](README.md) · Français

<div align="center">
  <img src="res/branding/novydeck-logo.png" width="100" alt="Logo NovyDeck">
  <h1>NovyDeck</h1>
  <p>Personnalisez votre stream deck : touches, profils, macros et plugins dans une application libre pour Windows.</p>
  <p><a href="https://hatiflash.github.io/NovyDeck/">Site web</a> · <a href="https://github.com/HatiFlash/NovyDeck/releases/latest">Dernière version publiée</a></p>
</div>

![Fenêtre principale sombre de NovyDeck 0.23.5 avec le profil de démonstration 15 touches, la bibliothèque d'actions et l'inspecteur de touche](docs/images/v0235-main-fr.png)

<sub>Vraie capture de l'interface Windows 0.23.4 rendue hors écran à 2160 × 1350 (style Monochrome, profil de démonstration ; aucun deck physique connecté).</sub>

[Voir le film de présentation existant (MP4)](docs/media/novydeck-demo.mp4) · [Affiche du film](docs/media/novydeck-demo-poster.png). Cet ancien film présente une illustration 3D du D6 et de vraies captures de l'application ; ce n'est pas le nouveau trailer 0.23.4.

## Que peut-on faire ?

- **Personnaliser les touches et déposer des apps :** actions, images, GIF animés ou courtes vidéos sur les écrans LCD ; glissez-déposez un `.exe` ou un raccourci `.lnk` directement sur une touche pour créer le lancement et extraire automatiquement l'icône Windows. Profils avec pages et dossiers, et changement selon l'application au premier plan.
- **Assembler des macros :** raccourcis, applications, audio, fenêtres, conditions, délais et actions de plugins dans l'Atelier de blocs. Prévisualiser et simuler avant l'exécution réelle.
- **Contrôler le son et le streaming :** bascule des sorties audio, volume d'application ou de périphérique, médias, OBS et Discord. Le résultat dépend des périphériques et services effectivement disponibles.
- **Étendre par plugins :** importer des paquets Stream Deck/OpenAction compatibles non chiffrés ou parcourir le catalogue communautaire après accord. Le comportement dépend de la version et de la configuration du plugin.
- **Utiliser l'assistant local ou MCP :** vérifier les propositions avant de changer une touche. L'IA locale facultative est désactivée par défaut ; MCP demande une validation. [Guide MCP](docs/MCP.md).

| Glisser-déposer une app (.exe / .lnk) sur une touche | Parcourir les blocs dans l'Atelier |
|---|---|
| [![Clip réel de NovyDeck 0.23.4 : dépôt de notepad.exe et d'un raccourci Paint.lnk sur des touches vides avec extraction automatique de l'icône Windows](docs/media/clips/v0234-drop-app-fr.gif)](docs/media/clips/v0234-drop-app-fr.mp4) | [![Clip réel de NovyDeck 0.23.4 : inspection des blocs de macro et de leurs propriétés dans l'Atelier de blocs](docs/media/clips/v0234-workshop-fr.gif)](docs/media/clips/v0234-workshop-fr.mp4) |

<sub>Vrais clips de l'interface Windows 0.23.4 enregistrés dans le harnais hors écran (cliquez sur un GIF pour ouvrir le MP4 H.264).</sub>

| Inspecteur d'une touche avec GIF animé | Atelier de blocs |
|---|---|
| ![Inspecteur de touche NovyDeck 0.23.4 sur la touche contenant le GIF animé d'égaliseur du profil démo](docs/images/v0234-inspector-gif-fr.png) | ![Atelier de blocs NovyDeck 0.23.4 éditant une macro de 5 étapes et ses propriétés](docs/images/v0234-workshop-fr.png) |

## Styles d'icônes et animations des touches

NovyDeck 0.23.4 ajoute les styles de base **Monochrome** (par défaut) et **style iOS**, avec des packs animés correspondants. Le choix du style se fait dans les réglages ; vos images personnelles restent prioritaires. La version 0.23.5 porte les packs animés à 185 icônes et ajoute, pour le style iOS, une couleur de fond par touche. Les pictogrammes de base s'appuient sur [Phosphor Icons](https://phosphoricons.com/) (MIT) et [Simple Icons](https://simpleicons.org/) (CC0), avec quelques SVG propres au projet. L'interface utilise aussi [IconPark](https://github.com/bytedance/IconPark) (Apache 2.0) ; voir les [notices tierces](THIRD-PARTY-NOTICES.txt).

| Style Monochrome (par défaut) | Style iOS |
|---|---|
| ![Fenêtre principale NovyDeck 0.23.4 avec le pack d'icônes Monochrome](docs/images/v0234-main-mono-fr.png) | ![Fenêtre principale NovyDeck 0.23.4 avec le pack d'icônes style iOS](docs/images/v0234-main-ios-fr.png) |

[![Clip réel de NovyDeck 0.23.4 : bascule entre les styles d'icônes Monochrome et iOS dans les réglages](docs/media/clips/v0234-icon-style-fr.gif)](docs/media/clips/v0234-icon-style-fr.mp4)

<sub>Vrai clip de l'interface Windows 0.23.4 : ouverture des Réglages et bascule Monochrome ↔ iOS (cliquez pour le MP4).</sub>

| Réglages → Style d'icônes | Sélecteur d'icônes (packs locaux et icônes animées) |
|---|---|
| ![Fenêtre Réglages de NovyDeck 0.23.4 montrant le sélecteur de style d'icônes](docs/images/v0234-settings-icons-fr.png) | ![Sélecteur d'icônes NovyDeck 0.23.4 montrant le pack de base et la bibliothèque locale étendue](docs/images/v0234-icon-picker-fr.png) |

| Aperçu de l'animation Monochrome | Aperçu de l'animation style iOS |
|---|---|
| ![Aperçu de prototype du morphing d'icône de sortie audio Monochrome, pas une capture de NovyDeck](docs/media/clips/v0234-audio-animation-preview-mono.gif) | ![Aperçu de prototype du morphing d'icône de sortie audio style iOS, pas une capture de NovyDeck](docs/media/clips/v0234-audio-animation-preview-ios.gif) |

<sub>Ces **aperçus d'animations** sont des ressources prototypes autonomes (GIF de 1,2 s) montrant la séquence de morphing audio (écran → casque → enceintes), pas un enregistrement d'une bascule audio dans NovyDeck ni sur un deck physique.</sub>

## Matériel et prérequis

| Matériel / plateforme | État |
|---|---|
| FIFINE AmpliGame D6 (15 touches) | Pris en charge et testé ; périphérique principal |
| Elgato Stream Deck (touches) | Testé dans une version précédente ; pilote remanié en 0.23.5 |
| Elgato Neo, Plus, Plus XL, Studio, Pedal ; Corsair Galleon 100 SD | **Expérimental**, non testé sur le matériel |
| AJAZZ, Mirabox, Mars Gaming, Soomfon, Redragon, VSDinside et autres decks fondés sur Mirabox | **Expérimental**, non testé sur le matériel |
| Ulanzi D200 ; Loupedeck Live, Live S, CT ; Razer Stream Controller et Controller X | **Expérimental**, non testé sur le matériel |
| Windows 10 / 11, 64 bits | Pris en charge |
| macOS / Linux | Non pris en charge |
| Plugins Elgato chiffrés | Non pris en charge |

Fermez FIFINE Control Deck avant de brancher un D6 : il peut garder l'accès USB exclusif. [Signaler un périphérique non testé](https://github.com/HatiFlash/NovyDeck/issues/new?template=hardware-report.yml) ; l'application propose un aperçu du rapport anonymisé.

La [liste complète des decks](docs/DECKS.md) donne les identifiants USB reconnus, les limites connues et les projets publics d'où viennent les informations. « Expérimental » veut dire que le protocole suit ces projets, sans essai sur l'appareil réel.

![Maquettes de decks dessinées par NovyDeck : touches, écrans, molettes, leviers et boutons de chaque modèle](docs/images/decks-0235.png)

<sub>Maquettes rendues par l'interface de NovyDeck 0.23.5, sans deck branché. Réglages → Périphérique → Deck affiché permet de préparer un deck avant de le brancher.</sub>

## Installer et essayer

1. Téléchargez `NovyDeck-0.23.5-Setup.exe` depuis la [dernière version publiée](https://github.com/HatiFlash/NovyDeck/releases/latest). Vérifiez la version réellement disponible : une branche de développement n'est pas une release installable. Les fichiers `.sha256` et `.sig` servent aux mises à jour authentifiées dans l'application ; GitHub fournit aussi les archives du code source du tag.
2. Installez sans droits administrateur pour votre compte. Configuration, ressources et plugins sont conservés lors des mises à jour par l'installateur.
3. Ouvrez NovyDeck. Pour essayer sans toucher aux autres profils : **Profils → ••• → Profil de démonstration (15 touches)**. Glissez une action de la bibliothèque sur une touche, déposez un `.exe`/`.lnk`, ou ouvrez l'Atelier.

L'application peut fonctionner hors ligne. Le magasin de plugins se connecte à GitHub après votre accord ; il contrôle l'empreinte du téléchargement, ce qui ne **garantit pas** l'innocuité d'un plugin tiers.

## Plugins

Le projet distinct [NovyDeck Plugins](https://github.com/HatiFlash/novydeck-plugins) comprend notamment **Home Assistant**, **Moniteur système**, Horloge, Compteur, Lecture en cours, Économiseur OLED et **Météo**, selon les versions disponibles et installées. Les commandes Home Assistant demandent une configuration du service ; une capture de test ne prouve pas une connexion à un vrai compte. Les actions de plugins s'utilisent sur les touches ou dans les blocs de l'Atelier. Consultez la [compatibilité des plugins](docs/PLUGINS-COMPATIBILITE.md) avant l'import d'un plugin tiers.

| Magasin de plugins | Fiche d'un plugin |
| --- | --- |
| ![Magasin de plugins de NovyDeck 0.23.5 : plugin à découvrir, catégories et bouton Installer sur chaque carte](docs/images/v0235-store-fr.png) | ![Fiche du plugin Home Assistant dans NovyDeck 0.23.5 : image, points forts, touches, prérequis et sécurité](docs/images/v0235-store-detail-fr.png) |

## FAQ

**Peut-on l'utiliser sans deck ?** Oui, pour découvrir le profil démo et l'éditeur ; l'aperçu logiciel ne remplace pas un test matériel.

**Mes images et profils seront-ils écrasés ?** L'installateur est conçu pour les conserver. Sauvegardez vos données avant de remplacer les fichiers d'une version portable ; vos images de touche personnelles priment sur les icônes générées.

**L'assistant agit-il sans demander ?** Les propositions doivent être relues et validées. La simulation ne lance pas de vraies commandes de plugins.

**Où sont les anciennes nouveautés ?** [Historique 0.15–0.19](docs/HISTORY.md), [notes de version](https://github.com/HatiFlash/NovyDeck/releases) et [identité visuelle](docs/DESIGN.md).

## Contribuer et compiler

Signalez les anomalies reproductibles et les problèmes matériels dans les [issues](https://github.com/HatiFlash/NovyDeck/issues). Les traductions sont dans [`res/i18n/`](res/i18n) ([guide](docs/TRANSLATING.md)) ; les contributions aux plugins sont expliquées dans leur [dépôt](https://github.com/HatiFlash/novydeck-plugins). Sous Windows, avec la chaîne Rust du dépôt : `cargo build --release --locked` puis `cargo test --locked`. L'installateur nécessite aussi Inno Setup.

## Licence

NovyDeck est distribué sous [licence MIT](LICENSE). Les ressources et dépendances tierces conservent leurs licences : Phosphor MIT, Simple Icons CC0, IconPark Apache 2.0. Consultez [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt) et les notices des ressources. Aucun binaire de plugin propriétaire ni archive chiffrée n'est distribué dans ce dépôt.
