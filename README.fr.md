[English](README.md) · Français

<div align="center">
  <img src="res/branding/novydeck-logo.png" width="100" alt="Logo NovyDeck">
  <h1>NovyDeck</h1>
  <p>Personnalisez votre stream deck : touches, profils, macros et plugins dans une application libre pour Windows.</p>
  <p><a href="https://hatiflash.github.io/NovyDeck/">Site web</a> · <a href="https://github.com/HatiFlash/NovyDeck/releases/latest">Dernière version publiée</a></p>
</div>

> Branche de développement : 0.23.4. Les captures et le film ci-dessous documentent des versions antérieures : ils ne prouvent **pas** que l'interface finale 0.23.4 ou le matériel ont été filmés. Téléchargez la dernière version **publiée** sur la page des versions, pas à partir d'un badge de développement.

![Fenêtre principale sombre de NovyDeck 0.19.5 avec profil de démonstration de 15 touches et bibliothèque d'actions, interface française](docs/images/v0195-main-fr.png)

<sub>Vraie capture de l'interface Windows 0.19.5 rendue hors écran à 2560 × 1600 ; aucun deck physique connecté. La nouvelle capture 0.23.4 reste à produire.</sub>

[Voir le film de présentation existant (MP4)](docs/media/novydeck-demo.mp4) · [Affiche du film](docs/media/novydeck-demo-poster.png). Cet ancien film présente une illustration 3D du D6 et de vraies captures de l'application ; ce n'est pas le nouveau trailer 0.23.4.

## Que peut-on faire ?

- **Personnaliser les touches :** actions, images, GIF ou courtes vidéos sur les écrans LCD ; inspecteur séparant action et apparence. Profils avec pages et dossiers, et changement selon l'application au premier plan.
- **Assembler des macros :** raccourcis, applications, audio, fenêtres, conditions, délais et actions de plugins dans l'Atelier de blocs. Prévisualiser et simuler avant l'exécution réelle.
- **Contrôler le son et le streaming :** bascule des sorties audio, volume d'application ou de périphérique, médias, OBS et Discord. Le résultat dépend des périphériques et services effectivement disponibles.
- **Étendre par plugins :** importer des paquets Stream Deck/OpenAction compatibles non chiffrés ou parcourir le catalogue communautaire après accord. Le comportement dépend de la version et de la configuration du plugin.
- **Utiliser l'assistant local ou MCP :** vérifier les propositions avant de changer une touche. L'IA locale facultative est désactivée par défaut ; MCP demande une validation. [Guide MCP](docs/MCP.md).

[![Ancien clip de l'interface française 0.19.5 : réorganisation de blocs dans l'Atelier](docs/media/clips/v0195-workshop-fr.gif)](docs/media/clips/v0195-workshop-fr.mp4)

<sub>Ancienne interaction dans l'Atelier 0.19.5, et non un enregistrement 0.23.4.</sub>

## Styles d'icônes et animations des touches

La version de développement 0.23.4 ajoute les styles de base **Monochrome** (par défaut) et **style iOS**, avec des packs animés correspondants. Le choix du style se fait dans les réglages ; vos images personnelles restent prioritaires. Les pictogrammes de base s'appuient sur [Phosphor Icons](https://phosphoricons.com/) (MIT) et [Simple Icons](https://simpleicons.org/) (CC0), avec quelques SVG propres au projet. L'interface utilise aussi [IconPark](https://github.com/bytedance/IconPark) (Apache 2.0) ; voir les [notices tierces](THIRD-PARTY-NOTICES.txt).

| Aperçu de l'animation Monochrome | Aperçu de l'animation style iOS |
|---|---|
| ![Aperçu de prototype du morphing d'icône de sortie audio Monochrome, pas une capture de NovyDeck](docs/media/clips/v0234-audio-animation-preview-mono.gif) | ![Aperçu de prototype du morphing d'icône de sortie audio style iOS, pas une capture de NovyDeck](docs/media/clips/v0234-audio-animation-preview-ios.gif) |

Ces **aperçus d'animations** sont des ressources prototypes, pas une vidéo de bascule audio dans l'application ni une preuve de transition sur un deck physique. Chaque GIF dure 1,2 seconde. Le clip d'interaction réel 0.23.4 reste à produire.

## Matériel et prérequis

| Matériel / plateforme | État |
|---|---|
| FIFINE AmpliGame D6 (15 touches) | Pris en charge et testé ; périphérique principal |
| Elgato Stream Deck | Testé |
| Autres decks fondés sur Mirabox | Compatibilité possible, **non testée** ; aucun modèle particulier annoncé |
| Windows 10 / 11, 64 bits | Pris en charge |
| macOS / Linux | Non pris en charge |
| Plugins Elgato chiffrés | Non pris en charge |

Fermez FIFINE Control Deck avant de brancher un D6 : il peut garder l'accès USB exclusif. [Signaler un périphérique non testé](https://github.com/HatiFlash/NovyDeck/issues/new?template=hardware-report.yml) ; l'application propose un aperçu du rapport anonymisé.

## Installer et essayer

1. Téléchargez `NovyDeck-<version>-Setup.exe` ou le ZIP portable `NovyDeck-<version>-Windows.zip` depuis la [dernière version publiée](https://github.com/HatiFlash/NovyDeck/releases/latest). Vérifiez la version et les fichiers réellement disponibles : une branche de développement n'est pas une release installable.
2. Installez sans droits administrateur pour votre compte ou extrayez le ZIP. Pour la version portable, conservez configuration, ressources et plugins lors des mises à jour.
3. Ouvrez NovyDeck. Pour essayer sans toucher aux autres profils : **Profils → ••• → Profil de démonstration (15 touches)**. Glissez une action de la bibliothèque sur une touche ou ouvrez l'Atelier.

L'application peut fonctionner hors ligne. Le magasin de plugins se connecte à GitHub après votre accord ; il contrôle l'empreinte du téléchargement, ce qui ne **garantit pas** l'innocuité d'un plugin tiers.

## Plugins

Le projet distinct [NovyDeck Plugins](https://github.com/HatiFlash/novydeck-plugins) comprend notamment **Home Assistant**, **Moniteur système**, Horloge, Compteur, Lecture en cours et Économiseur OLED, selon les versions disponibles et installées. Aucun plugin **Météo** ne figurait parmi les paquets officiels du dépôt lors de cette vérification ; consultez le catalogue actuel avant de compter sur sa disponibilité. Les commandes Home Assistant demandent une configuration du service ; une capture de test ne prouve pas une connexion à un vrai compte. Les actions de plugins s'utilisent sur les touches ou dans les blocs de l'Atelier. Consultez la [compatibilité des plugins](docs/PLUGINS-COMPATIBILITE.md) avant l'import d'un plugin tiers.

## FAQ

**Peut-on l'utiliser sans deck ?** Oui, pour découvrir le profil démo et l'éditeur ; l'aperçu logiciel ne remplace pas un test matériel.

**Mes images et profils seront-ils écrasés ?** L'installateur est conçu pour les conserver. Sauvegardez vos données avant de remplacer les fichiers d'une version portable ; vos images de touche personnelles priment sur les icônes générées.

**L'assistant agit-il sans demander ?** Les propositions doivent être relues et validées. La simulation ne lance pas de vraies commandes de plugins.

**Où sont les anciennes nouveautés ?** [Historique 0.15–0.19](docs/HISTORY.md), [notes de version](https://github.com/HatiFlash/NovyDeck/releases) et [identité visuelle](docs/DESIGN.md).

## Contribuer et compiler

Signalez les anomalies reproductibles et les problèmes matériels dans les [issues](https://github.com/HatiFlash/NovyDeck/issues). Les traductions sont dans [`res/i18n/`](res/i18n) ([guide](docs/TRANSLATING.md)) ; les contributions aux plugins sont expliquées dans leur [dépôt](https://github.com/HatiFlash/novydeck-plugins). Sous Windows, avec la chaîne Rust du dépôt : `cargo build --release --locked` puis `cargo test --locked`. L'installateur nécessite aussi Inno Setup.

## Licence

NovyDeck est distribué sous [licence MIT](LICENSE). Les ressources et dépendances tierces conservent leurs licences : Phosphor MIT, Simple Icons CC0, IconPark Apache 2.0. Consultez [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt) et les notices des ressources. Aucun binaire de plugin propriétaire ni archive chiffrée n'est distribué dans ce dépôt.
