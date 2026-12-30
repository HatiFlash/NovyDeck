[English](README.md) · Français

<div align="center">
  <img src="res/branding/novydeck-logo.png" width="104" alt="Logo NovyDeck">
  <h1>NovyDeck</h1>
  <p><strong>Un seul logiciel, libre, pour tous les Stream Decks.</strong><br>
  Touches animées, macros, profils et plugins sous Windows. Sans compte ni abonnement.</p>
  <p>
    <a href="https://github.com/HatiFlash/NovyDeck/releases/latest"><img src="https://img.shields.io/github/v/release/HatiFlash/NovyDeck?label=version&color=3478f6" alt="Dernière version"></a>
    <img src="https://img.shields.io/badge/Windows-10%20et%2011-3478f6" alt="Windows 10 et 11">
    <a href="LICENSE"><img src="https://img.shields.io/badge/licence-MIT-3478f6" alt="Licence MIT"></a>
  </p>
  <p>
    <a href="https://github.com/HatiFlash/NovyDeck/releases/latest"><strong>Télécharger</strong></a> ·
    <a href="https://hatiflash.github.io/NovyDeck/">Site web</a> ·
    <a href="docs/DECKS.md">Decks reconnus</a> ·
    <a href="https://github.com/HatiFlash/novydeck-plugins">Plugins</a>
  </p>
</div>

![La fenêtre de NovyDeck : un deck de 15 touches au centre, la bibliothèque d'actions à droite et le réglage de la touche en bas](docs/images/readme-main-fr.webp)

## Glissez, c'est prêt

Prenez une action et posez-la sur une touche : elle reçoit aussitôt son icône. Glissez une touche sur une autre pour les échanger. Un `.exe` ou un raccourci déposé sur le deck devient une touche, avec l'icône de l'application.

![La souris glisse Lecture / pause et Piste suivante de la bibliothèque vers deux touches vides, puis échange deux touches du deck](docs/media/clips/readme-drag-fr.webp)

## Des touches vivantes

203 icônes animées, en style **Monochrome** ou **iOS**. Vos images, vos GIF et de courtes vidéos marchent aussi.

![Quatorze icônes animées de NovyDeck, en style Monochrome puis en style iOS](docs/media/clips/readme-icons.webp)

## Une touche, toute une routine

Raccourcis, applications, texte, son, OBS, conditions, répétitions : assemblez des blocs, sans écrire de code. **Simuler** montre ce qui se passerait, sans rien lancer.

![Dans l'Atelier de blocs, la souris déplace un bloc de la macro, puis lance la simulation](docs/media/clips/readme-workshop-fr.webp)

## Votre deck, quelle que soit sa marque

Près de 100 modèles reconnus : FIFINE, Elgato, AJAZZ, Mirabox, Corsair, Ulanzi, Loupedeck, Razer et d'autres. Touches, molettes, écrans latéraux et bandes tactiles se règlent de la même façon.

![Douze maquettes dessinées par NovyDeck : FIFINE D6, AJAZZ AKP153E et AKP03, Mirabox N4, XL et N1, Elgato Plus, Neo et Pedal, Corsair Galleon 100 SD, Loupedeck CT et Live](docs/images/readme-decks.webp)

| Matériel | État |
|---|---|
| FIFINE AmpliGame D6 | **Testé**, deck principal du projet |
| Elgato Stream Deck à touches | Testé dans une version précédente |
| Tous les autres | **Expérimental** : protocole connu, pas d'essai sur l'appareil réel |

Vous avez un deck expérimental ? Lancez le **diagnostic** et envoyez le rapport en un clic, même si tout marche : c'est ce qui permet de le valider. [Liste complète](docs/DECKS.md)

## Un tour de l'application

| | |
|---|---|
| ![Magasin de plugins : grand bandeau, catégories et bouton Installer sur chaque carte](docs/images/readme-store-fr.webp)<br>**Magasin de plugins.** Home Assistant, météo, moniteur système, musique, YouTube, webcam EMEET, NVIDIA, Discord : 18 plugins au catalogue signé. | ![Fiche du plugin Home Assistant : vraies captures, points forts et toutes ses touches](docs/images/readme-store-detail-fr.webp)<br>**Fiches complètes.** De vraies captures et la liste des touches avant d'installer. |
| ![Fenêtre de choix d'icône : recherche, packs et icônes animées](docs/images/readme-icons-fr.webp)<br>**Bibliothèque d'icônes.** Une recherche, des packs, et vos propres images. | ![L'AJAZZ AKP03 dans NovyDeck, avec ses écrans, ses boutons et ses molettes](docs/images/readme-knobs-fr.webp)<br>**Molettes et écrans.** Une action pour l'appui, une pour chaque sens. |
| ![Aperçu d'un import : un plugin sera importé, un autre remplacé par son équivalent NovyDeck](docs/images/readme-import-fr.webp)<br>**Vos anciens profils.** Elgato, FIFINE et Stream Dock, avec un aperçu avant d'importer. [Guide](docs/ELGATO.md) | ![Diagnostic à l'étape Touches : NovyDeck demande si un code inconnu vient de la touche 3](docs/images/readme-check-fr.webp)<br>**Diagnostic guidé.** Il teste le deck et propose une réparation quand il en connaît une. [Guide](docs/TEST-PERIPHERIQUES.md) |
| ![Fenêtre Connecter une IA : Claude Desktop est relié, les autres applications ont un bouton Brancher](docs/images/readme-ai-fr.webp)<br>**Une IA, si vous voulez.** Elle propose des touches, vous validez. Désactivée au départ. [Guide](docs/MCP.md) | ![Fenêtre des réglages : pages à gauche, thèmes avec aperçu et taille de l'interface](docs/images/readme-settings-fr.webp)<br>**Réglages.** Thème clair ou sombre, taille, langue : tout dans une fenêtre. |

## Face au logiciel FIFINE

| Même PC, même FIFINE D6 | NovyDeck 0.24.3 | FIFINE Control Deck 3.10 |
|---|---:|---:|
| Ouverture de la fenêtre | **0,8 s** | 2,8 s |
| Taille installée | **240 Mo** | 931 Mo |
| Mémoire, caché près de l'horloge | 355 Mo | **273 Mo** |
| Processeur, caché (part d'un seul cœur) | 2,8 % | **2,1 %** |

| Seulement dans NovyDeck | Seulement chez FIFINE |
|---|---|
| Conditions, boucles et variables dans une macro | Mise à jour interne du deck (firmware) |
| Simuler une macro sans rien lancer | Version Mac |
| Reprendre un profil Elgato | 13 langues, contre 2 |
| Près de 100 decks de toutes marques | |
| Touches proposées par une IA, que vous validez | |
| Code public et libre | |

Les deux proposent OBS, les sons, les GIF, les profils automatiques, un magasin de plugins et des touches YouTube (par un plugin dans NovyDeck).

<details>
<summary>Comment on a mesuré</summary>

Le 24 décembre 2026, sous Windows 11 avec un Ryzen 7 9800X3D : 5 passages de chaque logiciel, valeurs médianes. Les plugins ne sont pas comptés, les programmes habituels du PC sont ouverts et les touches diffèrent de chaque côté. La mémoire est celle du Gestionnaire des tâches, le processeur une moyenne sur 40 s.

Fenêtre ouverte, NovyDeck anime le deck à l'écran et utilise plus de processeur : 14,6 % d'un cœur, contre 2,1 %. À l'ouverture, il joue aussi une animation d'environ 1 s. Les fonctions de FIFINE sont celles de la version 3.10 installée, sans plugin ajouté.

</details>

## Installer

1. Téléchargez `NovyDeck-0.27.0-Setup.exe` depuis la [dernière version](https://github.com/HatiFlash/NovyDeck/releases/latest).
2. Lancez-le. Il ne demande pas les droits administrateur, et vos réglages sont conservés lors d'une mise à jour.
3. Fermez le logiciel de la marque de votre deck, branchez-le et ouvrez NovyDeck.

Pas encore de deck ? **Profils → ••• → Profil de démonstration (15 touches)** permet de tout essayer. Il faut Windows 10 ou 11, 64 bits.

## Questions fréquentes

<details>
<summary>Une mise à jour efface-t-elle mes images et mes profils ?</summary>

Non, l'installateur les conserve. Avec une version portable, sauvegardez vos données avant de remplacer les fichiers.
</details>
<details>
<summary>L'import modifie-t-il mon ancien logiciel ?</summary>

Non. NovyDeck lit ses fichiers et en fait une copie adaptée.
</details>
<details>
<summary>NovyDeck envoie-t-il des données tout seul ?</summary>

Non. Il fonctionne hors ligne. Le rapport du diagnostic s'affiche en entier, et rien ne part sans vous. Les demandes de plugins non plus : elles partent seulement quand vous cliquez, sans votre nom ni vos réglages. Un code anonyme évite de compter deux fois le même PC.
</details>
<details>
<summary>Les plugins sont-ils sûrs ?</summary>

NovyDeck vérifie que le fichier téléchargé est bien celui du catalogue signé. Cela ne garantit pas qu'un plugin écrit par un tiers soit sans danger. Les paquets Stream Deck et OpenAction compatibles marchent aussi, sauf ceux qu'Elgato chiffre. <a href="docs/PLUGINS-COMPATIBILITE.md">Compatibilité</a>
</details>
<details>
<summary>Comment arrêter une macro en cours ?</summary>

Avec **Ctrl + Alt + F12**, à tout moment.
</details>
<details>
<summary>Quelles informations NovyDeck envoie-t-il ?</summary>

Si la case « Compter mon installation et mon deck » est cochée, une fois par mois : « un utilisateur de plus » et le modèle de votre deck. Rien d'autre, et aucun identifiant. Comme pour tout envoi sur Internet, le serveur voit passer l'adresse IP : elle sert à limiter les abus et n'est pas enregistrée. La case se décoche dans **Réglages → Général**. <a href="tools/report-relay/statistics.js">Le code qui compte</a>
</details>

## Contribuer

- **Un problème, une idée** : [issues](https://github.com/HatiFlash/NovyDeck/issues). Pour un deck, passez par le diagnostic de l'application.
- **Traduire** : [`res/i18n/`](res/i18n) et son [guide](docs/TRANSLATING.md).
- **Un plugin vous manque** : « Demander un plugin » dans le magasin, sans compte.
- **Écrire un plugin** : [novydeck-plugins](https://github.com/HatiFlash/novydeck-plugins).
- **Compiler** sous Windows : `cargo build --release --locked`, puis `cargo test --locked`.

[Nouveautés de la 0.26](docs/RELEASE-0.26.1.md) · [Celles de la 0.26.2](docs/RELEASE-0.26.2.md) · [Celles de la 0.25](docs/RELEASE-0.25.0.md) · [Historique](docs/HISTORY.md) · [Identité visuelle](docs/DESIGN.md)

## Licence

NovyDeck est créé par [HatiFlash](https://github.com/HatiFlash) et distribué sous [licence MIT](LICENSE). Icônes : [Phosphor](https://phosphoricons.com/) (MIT), [Simple Icons](https://simpleicons.org/) (CC0), [IconPark](https://github.com/bytedance/IconPark) (Apache 2.0) et dessins du projet. [Notices tierces](THIRD-PARTY-NOTICES.txt)

<sub>Les images viennent de la vraie interface de NovyDeck, rendue hors écran avec un deck simulé et des touches d'exemple. La souris est ajoutée au montage. Les applications d'IA et les plugins de l'aperçu d'import sont des exemples.</sub>
