[English](README.md) · Français

<div align="center">
  <img src="res/branding/novydeck-logo.png" width="120" alt="Logo NovyDeck">
  <h1>NovyDeck</h1>
  <p>Logiciel libre pour Windows qui pilote les stream decks : touches, macros, médias et plugins, sans le logiciel officiel. Testé sur le FIFINE AmpliGame D6 et l'Elgato Stream Deck.</p>
  <p><a href="https://hatiflash.github.io/NovyDeck/">Découvrir le site NovyDeck</a></p>
  <p>
    <img src="https://img.shields.io/badge/Version-v0.23.4-3478F6.svg" alt="Version v0.23.4">
    <a href="LICENSE"><img src="https://img.shields.io/badge/Licence-MIT-22C58B.svg" alt="Licence MIT"></a>
    <img src="https://img.shields.io/badge/Windows-10%20%2F%2011-555.svg" alt="Windows 10/11">
  </p>
</div>

![Interface principale NovyDeck 0.19.5 avec le profil de démonstration](docs/images/v0195-main-fr.png)

<sub>Capture réelle de l'interface (v0.19.5, thème sombre), rendue hors écran à 2560 × 1600 avec le profil de démonstration, sans périphérique connecté.</sub>

## Vidéo de présentation

[![Voir le film de présentation NovyDeck](docs/media/novydeck-demo-poster.png)](docs/media/novydeck-demo.mp4)

Un film de présentation de 40 s en 1920 × 1080 à 60 i/s, avec son, réalisé avec Remotion et three.js. Il montre le pavé D6 en 3D, de vraies captures de l'interface et une musique synthétisée. Le film publié a été produit hors du dépôt.

## Démos vidéo

Courts extraits de l'interface v0.19.5 (cliquez sur un aperçu pour ouvrir la vidéo MP4).

| Atelier de blocs | Touche ON/OFF | Profils et pages |
|---|---|---|
| [![Démo de l'atelier de blocs](docs/media/clips/v0195-workshop-fr.gif)](docs/media/clips/v0195-workshop-fr.mp4) | [![Démo de la touche ON/OFF](docs/media/clips/v0195-onoff-fr.gif)](docs/media/clips/v0195-onoff-fr.mp4) | [![Démo des profils et pages](docs/media/clips/v0195-profiles-fr.gif)](docs/media/clips/v0195-profiles-fr.mp4) |
| Ajout d'actions et désactivation d'un bloc. | Bascule d'état et d'icône. | Changement de page et de profil (profils de démonstration). |

## Nouveautés 0.23.4

Prise en charge d'un châssis dédié piloté par le modèle pour l'**AJAZZ AKP153E rev. 2 (0300:3010)** : 15 touches LCD 3×5 et écran latéral droit (trois zones 82×82 adressables sur BAT 16–18). Chaque zone latérale est sélectionnable et éditable directement depuis la vue de l'appareil (texte, taille, couleur de fond, image) avec aperçu en direct et persistance par page ; les écrans auxiliaires non adressables restent affichés comme zones non éditables clairement indiquées. Voir les [notes de version 0.23.4](docs/RELEASE-0.23.4.md).

## Nouveautés 0.23.3

Les icônes automatiques Home Assistant priment désormais sur l'image d'exécution générée par le plugin (tout en conservant le pourcentage en surimpression et la priorité aux images personnalisées). La touche Home Assistant « Luminosité +/− » dessine en direct une ampoule et un cercle de progression selon la luminosité exacte (`setFeedback`, ou titre « NN % » à défaut) avec un badge `+` / `−` en haut à droite, les GIF ne servant qu'en repli ; un appui bref inverse le sens et un maintien règle la luminosité. La précision en direct nécessite le plugin Home Assistant avec `setFeedback` (sinon repli sur le titre « NN % ») ; les touches en mode « toggle » restent inchangées. Voir les [notes de version 0.23.3](docs/RELEASE-0.23.3.md).

## Nouveautés 0.23.2

Les touches Home Assistant dont l'image provient du manifeste du plugin affichent maintenant leur icône animée par défaut, dans l'aperçu de l'éditeur et sur le deck. Les profils existants ne sont pas réécrits ; une autre image personnelle, un symbole ou une face d'état explicite reste prioritaire. Voir les [notes de version 0.23.2](docs/RELEASE-0.23.2.md).

## Nouveautés 0.23.1

Les touches du plugin Home Assistant reçoivent désormais automatiquement une icône animée (ampoule pour la luminosité, avec un clip d’assombrissement pour « moins », la température de couleur et les lumières ; prise, ventilateur, volet, serrure, thermostat, scène… selon l’entité ou le service) quand la touche n’a pas d’image personnelle. Les images personnalisées, les faces d’état et les profils existants ne sont jamais modifiés. Voir les [notes de version 0.23.1](docs/RELEASE-0.23.1.md).

## Nouveautés 0.23.0

La touche de bascule audio peut désormais alterner entre trois sorties (casque, enceintes, écouteurs). Seules les sorties connectées sont parcourues ; une sortie débranchée est ignorée puis reprise à son retour. Un visuel écouteurs et quatre transitions animées sont ajoutés. L’éditeur permet d’ajouter ou retirer la 3e sortie, de définir titre et image personnels par sortie et de conserver un appareil sélectionné même débranché (affiché « non connecté »). Voir les [notes de version 0.23.0](docs/RELEASE-0.23.0.md).

## Nouveautés 0.22.7

La touche de volume d’application n’affiche plus de fenêtre générique ni de carré coloré derrière le logo : quand une application est détectée, seul son logo apparaît sur un disque sombre, pour toutes les variantes de face. Avant la détection, le centre reste vide (face générique) ou garde le pictogramme propre à la variante. Voir les [notes de version 0.22.7](docs/RELEASE-0.22.7.md).

## Nouveautés 0.22.6

La jauge de volume applicatif se remplit progressivement sans pictogramme générique : son centre reste vide avant la détection de l’application, puis n’affiche que son logo. Les touches de page précédente, page suivante et retour de dossier disposent de faces animées au trait. Voir les [notes de version 0.22.6](docs/RELEASE-0.22.6.md).

## Nouveautés 0.22.5

Le zoom pop des pages et dossiers part de faces vierges, sans aperçu des icônes de destination, avec au moins huit étapes à 12 images/s et l’image finale exacte. Les faces personnelles du switch audio restent visibles si l’état audio est inconnu, et le logo d’application tient dans l’anneau de la jauge. Pour des animations plus fluides, choisir 60 images/s dans Préférences → Animations ; le réglage 12 images/s existant est conservé. Voir les [notes de version 0.22.5](docs/RELEASE-0.22.5.md).

## Nouveautés 0.22.4

Jusqu’à 60 images/s et transitions de page adaptatives, jauges de volume plus réactives sans anneau d’exécution sur le deck, icônes d’application automatiques et icônes d’action animées par défaut. Voir les [notes de version 0.22.4](docs/RELEASE-0.22.4.md).

## Nouveautés 0.22.3

Transitions « zoom pop » des pages et dossiers, titres audio et diagnostics améliorés, badges de direction, jauges audio synchronisées et réglage accéléré optionnel à touche unique. Voir les [notes de version 0.22.3](docs/RELEASE-0.22.3.md).

## Nouveautés 0.22.2

Transitions plein deck plus fluides lors des changements de page et de dossier, icône animée casque ↔ enceintes facultative et intro Convergence adaptée aux grilles et tailles d'image compatibles. Voir les [notes de version 0.22.2](docs/RELEASE-0.22.2.md).

## Nouveautés 0.22.1

La nouvelle animation de démarrage « Convergence » traverse les 15 touches et rejoint leurs vraies faces en environ 1,8 s. Elle se joue une fois par lancement, peut être désactivée dans Préférences > Animations et est sautée si « Réduire les animations » est activé. Un appui l'interrompt ; si le worker d'animation prend du retard, une image sur deux est envoyée. Voir les [notes de version 0.22.1](docs/RELEASE-0.22.1.md).

## Nouveautés 0.22.0

Les animations de touches ajoutent des jauges, des effets d'état et des transitions de page, dans le respect de « Réduire les animations ». Le sélecteur propose 123 icônes animées en huit lots ; des icônes audio automatiques facultatives suivent les changements de périphérique et le volume des applications ou du système. Voir les [notes de version 0.22.0](docs/RELEASE-0.22.0.md).

## Nouveautés 0.21.3

Fenêtre plus fluide : la comparaison de la configuration ne la copie ni ne la sérialise plus à chaque image, les animations d'attente sont plafonnées, les aperçus GIF suivent leur rythme réel, et la tâche d'arrière-plan et la sauvegarde automatique s'exécutent hors du verrou de l'interface. Ajoute aussi l'option avancée `NOVYDECK_PRESENT_MODE`, le diagnostic `NOVYDECK_FRAME_STATS` et une ligne de journal pour la vérification de mise à jour. Voir les [notes de version 0.21.3](docs/RELEASE-0.21.3.md).

## Nouveautés 0.21.2

Correctifs de fiabilité : les macros et actions de plugin (comme l'OLED Saver automatique) ne sont plus annulées par l'attente répétée du périphérique, le bouton Déconnecter nettoie tout, les règles automatiques rejouent leur branche lorsqu'elles redeviennent valides, et l'infobulle « Automatiquement » est plus claire. Voir les [notes de version 0.21.2](docs/RELEASE-0.21.2.md).

## Nouveautés 0.21.1

Correctifs du chemin automatique : suspendre l'automatisme (édition, apply en attente) ne le réinitialise plus ni ne double une action en cours, les touches supprimées ne laissent plus d'état périmé et le journal des états de plugin est plus sobre. Voir les [notes de version 0.21.1](docs/RELEASE-0.21.1.md).

## Nouveautés 0.21.0

Les plugins peuvent désormais déclarer des états typés en direct (booléen, nombre, texte), avec choix d'entités filtrable, contrôle de fraîcheur et aperçu `Vrai` / `Faux` / `Inconnu` dans la condition « État d'un plugin » de l'Atelier. L'Atelier sépare **À l'appui** (blocs manuels) et **Automatiquement** (règle « Si… sinon » indépendante) ; le déclencheur « Quand un état de plugin change » utilise ce chemin automatique : ON quand la règle devient vraie, OFF lorsqu'elle devient fausse ou inconnue après un ON automatique réussi. Un état inconnu ne lance pas ON et OFF automatique n'annule pas un état possédé manuellement. Pour un Économiseur OLED conditionnel, installez séparément l'Économiseur OLED et un plugin compatible qui publie un état s'ils sont disponibles, choisissez cet état dans la condition automatique, placez des actions ON et OFF compatibles de l'Économiseur OLED dans les deux branches si le plugin installé les propose, puis ajoutez le déclencheur de changement d'état de plugin. Gardez toute bascule manuelle dans **À l'appui**. La disponibilité et la configuration dépendent des plugins ; aucune archive ni version précise de plugin n'est présumée. Tests unitaires et UI headless automatisés pour ces chemins logiciels ; matériel physique et fonctionnement réel des plugins non testés pour la 0.21.0 (CI Windows verte). Le lot de plugins first-party 1.2.5 (Home Assistant 1.5.0, Économiseur OLED 1.1.2, Activité PC 0.1.0) accompagne cette version. Voir les [notes de version 0.21.0](docs/RELEASE-0.21.0.md).

## Nouveautés 0.20.0

L'option « Maintenir pour accélérer » permet, pour le Volume d'application et le Volume de périphérique, un clic de 1 %, puis une accélération pendant le maintien et un arrêt au relâchement. La cible est figée au début du maintien ; arrêt, pause, changement de page ou de profil, déconnexion et import/export annulent le maintien. Les anciennes touches restent inchangées tant que l'option n'est pas cochée. Les plugins peuvent ouvrir des dossiers dynamiques temporaires : Retour sur la touche 1, jusqu'à 12 choix par page, Précédent/Suivant et 200 choix au maximum ; le profil d'origine est restauré à la sortie. Ces fonctions sont nécessaires au plugin Home Assistant 1.3.0 (luminosité ±1 % avec maintien, choix d'effet, d'option ou de scène, et dossier de scènes). Validation par tests automatisés, CI Windows et banc VM avec Home Assistant simulé ; pas encore testé sur deck physique ni avec un vrai Home Assistant. Voir les [notes de version 0.20.0](docs/RELEASE-0.20.0.md).

## Nouveautés 0.19.6

La touche de bascule audio n'affiche plus « Audio indisponible » après une erreur passagère de Windows : elle se rétablit seule et n'affiche ce message que lorsqu'un périphérique configuré est réellement absent depuis environ 3 secondes. Les transitions sont notées dans `logs/novydeck.log`, et des mises à jour de sécurité ont été appliquées aux dépendances. Voir les [notes de version 0.19.6](docs/RELEASE-0.19.6.md).

## Nouveautés 0.19.5

L'Atelier ne reste plus bloqué sur « Sauvegarde automatique… » quand un plugin renvoie des réglages identiques : les déclencheurs et appuis ne sont plus refusés pour « édition en cours ». Changer de sortie audio ne redessine plus que la touche audio : les autres touches de plugin ne clignotent plus. Le Journal est aussi écrit dans `logs/novydeck.log` à côté de `config.json` (rotation, secrets masqués), avec des journaux d'erreurs des plugins bornés et un bouton « Ouvrir le dossier des journaux ». Voir les [notes de version 0.19.5](docs/RELEASE-0.19.5.md).

## Nouveautés 0.19.4

Les actions de plugin en bloc démarrent leur surveillance sur la page active. L'état automatique Home Assistant peut sélectionner l'action ON/OFF selon le capteur ; le bloc ON/OFF est disponible dans l'Atelier et les cartes ON/OFF identifient les actions de plugin. Voir les [notes de version 0.19.4](docs/RELEASE-0.19.4.md) pour les tests et limites.

## Nouveautés 0.19.3

### Mises à jour et catalogue de plugins signés

- **Mises à jour signées** : avant de télécharger un installeur, NovyDeck vérifie une signature Ed25519 de sa version et de son empreinte SHA-256, faite avec une clé gardée hors de GitHub. Une signature absente ou fausse arrête la mise à jour : rien n'est téléchargé ni lancé.
- **Catalogue de plugins signé** : le magasin refuse un catalogue dont la signature ne correspond pas (« Catalogue non signé ou modifié : magasin indisponible »).
- **Qualité du code** : tout le code est formaté avec `cargo fmt`, et la CI vérifie maintenant le formatage et lance Clippy.

Voir les [notes de version 0.19.3](docs/RELEASE-0.19.3.md).

## Nouveautés 0.19.2

### Durcissement : plugins, secrets, téléchargements

- **Les plugins ne peuvent plus figer l'interface** : les réglages envoyés par les plugins sont enregistrés au plus toutes les 500 ms (et à la fermeture), chaque plugin est limité à 50 messages par seconde, et les réglages reçus pendant que tu modifies une touche sont appliqués ensuite au lieu d'être perdus.
- **Les secrets restent privés** : le mot de passe OBS est désormais chiffré par Windows (DPAPI) — un ancien mot de passe en clair est réenregistré chiffré automatiquement ; les réponses MCP masquent les réglages des plugins et tout champ mot de passe, jeton ou secret ; l'export de profil exclut les secrets par défaut (« Exporter sans secrets »).
- **Téléchargements plus sûrs** : les limites d'import de plugin comptent les octets réellement extraits, et l'empreinte SHA-256 de l'installeur de mise à jour est revérifiée juste avant son lancement.
- **Badges du magasin plus clairs** : « Antivirus : rien détecté » au lieu de « Analysé », et un avertissement pour les plugins qui contiennent un exécutable natif non signé.
- **Compilation et signalement** : actions GitHub épinglées, version d'Inno Setup figée et vérifiée, failles des dépendances contrôlées en CI, et une [politique de sécurité](SECURITY.md) avec signalement privé.

Voir les [notes de version 0.19.2](docs/RELEASE-0.19.2.md).

## Nouveautés 0.19.1

### Home Assistant passe dans le plugin, plugins plus sûrs

- **Home Assistant est désormais géré par le [plugin Home Assistant](https://github.com/HatiFlash/novydeck-plugins/tree/main/first-party/plugins/com.novydeck.homeassistant.sdPlugin) (1.1.1 ou plus récent)**. Son action **État automatique** suit une entité en direct (opérateur, valeur, « depuis N secondes », déclenchement au démarrage), met à jour l'image de la touche sans appui et exécute la touche lors des vrais changements. La connexion Home Assistant intégrée, le déclencheur « État Home Assistant » et la condition Home Assistant de la 0.19.0 sont retirés : tes préférences se chargent toujours, les anciens déclencheurs sont supprimés et les touches qui utilisent encore l'ancienne condition sont listées une fois dans une notification (pas de conversion automatique).
- **Authentification des plugins** : un plugin natif ne peut s'enregistrer que si sa connexion vient d'un processus lancé par NovyDeck (contrôle du Job Windows) ; tout autre processus local est refusé et journalisé.
- **Touches déclenchées par un plugin** : chaque `novydeckTrigger` refusé est inscrit au journal avec sa raison (contexte inconnu, pause, édition, limite de fréquence…), et les boucles macro ↔ plugin sont bloquées.
- **Réglages globaux des plugins** : `plugin-settings.json` est écrit de façon atomique avec une copie `.bak` ; un fichier illisible est signalé et jamais écrasé.

Voir les [notes de version 0.19.1](docs/RELEASE-0.19.1.md). Non testé avec un vrai serveur Home Assistant ni sur un deck physique.

## Nouveautés 0.19.0

> Remplacé en 0.19.1 : ces fonctions sont désormais dans le plugin Home Assistant.

### Déclencheurs Home Assistant en temps réel

- **Connexion** : dans les Réglages, saisis l'adresse de Home Assistant et un jeton d'accès longue durée. NovyDeck se connecte en WebSocket et suit les changements d'état en direct ; le jeton est stocké chiffré avec DPAPI de Windows. Tu peux aussi réutiliser l'adresse et le jeton du plugin Home Assistant (le plugin n'est pas modifié).
- **Déclencheur « État Home Assistant »** : choisis une entité (avec filtre), éventuellement un attribut, une comparaison (Égal / Différent…) et une valeur. « Depuis (secondes) » attend que la condition soit vraie depuis cette durée (0 = immédiat). Il peut aussi se déclencher au démarrage si la condition est déjà vraie.
- **Image de la touche selon le mode** : option du déclencheur. La touche (ou une autre touche de ton choix, par exemple une touche unique « OLED Saver ») affiche son image « actif » (2ᵉ état de « Adapter la touche à deux états ») tant que le mode est actif, c'est-à-dire entre le déclenchement et l'action de retour, et son image « inactif » sinon, y compris pendant le compte à rebours. Au démarrage et après une reconnexion, l'image reflète l'état réel sans exécuter l'action (sauf « Déclencher aussi au démarrage »). Si Home Assistant est déconnecté, la dernière image reste affichée avec la pastille « HA × ». La pause globale bloque les actions, mais l'image continue de suivre l'état réel. L'état est gardé en mémoire : le profil n'est pas modifié sur le disque. Sans image « actif », l'interface te l'indique.
- **Scénario OLED** : (1) sur la touche OLED, active « Adapter la touche à deux états » et ajoute les images de « Quand c'est vrai » (actif) et « Sinon » (inactif) ; la condition choisie dans cet éditeur est alors ignorée ; (2) crée un déclencheur « État Home Assistant » sur la touche qui lance l'économiseur OLED, avec ton capteur de présence, « Depuis » = la durée voulue et une touche de retour ; (3) coche « Image de la touche selon le mode » (et choisis la touche d'affichage si besoin).
- **Action de retour** : une seconde touche peut être déclenchée quand la condition redevient fausse.
- **Pastille sur la touche** : la touche peut afficher l'état (compte à rebours, déclenché, déconnecté).
- **Condition Home Assistant** : disponible aussi dans les blocs Si… sinon et Attendre que… de l'Atelier.

Voir les [notes de version 0.19.0](docs/RELEASE-0.19.0.md). Pas encore de captures ; non testé avec un vrai serveur Home Assistant.

## Nouveautés 0.18.2

- Les icônes personnalisées des touches de plugin restent visibles sur le deck ; relances limitées avec délai progressif ; aucun plugin lancé pendant l'arrêt de Windows ni boîte d'erreur lors d'un plantage. Voir les [notes de version 0.18.2](docs/RELEASE-0.18.2.md).

## Nouveautés 0.18.1

- Les touches à deux états pilotées par un plugin (ex. RivaTuner OSD) affichent ta face **Désactivé** au lieu de rester bloquées sur l'icône de base quand l'état du plugin est inconnu ; un appui bascule Activé/Désactivé jusqu'à ce que le plugin indique son vrai état. Voir les [notes de version 0.18.1](docs/RELEASE-0.18.1.md).

## Nouveautés 0.18.0

- **Onglets qui glissent** dans l'inspecteur, la bibliothèque et les Réglages.
- **Glisser-déposer avec une carte flottante** qui suit la souris, plonge dans la touche et fait un pop ; lâchée à côté, elle revient.
- **Atelier de blocs :** les blocs s'écartent, glissent vers leur nouvelle place et font un pop au dépôt.
- Les Réglages, « Activité récente », les pages du deck et le rebond des touches sont maintenant bien animés. Tout se coupe avec **Animations de l'interface**.

![Onglets de l'inspecteur qui glissent, 0.18.0, images du harnais Windows hors écran](docs/images/v018-tabs-fr.gif)

![Carte de glisser-déposer lâchée sur une touche, 0.18.0, images du harnais Windows hors écran](docs/images/v018-drag-fr.gif)

![Réorganisation dans l'Atelier de blocs, 0.18.0, images du harnais Windows hors écran](docs/images/v018-atelier-fr.gif)

Ces animations sont rendues à partir de vraies images de la fenêtre par le harnais de test Windows, pas filmées sur un deck connecté. Voir les [notes de version 0.18.0](docs/RELEASE-0.18.0.md).

## Nouveautés 0.17.0

- **Couleur du deck :** huit teintes (noir d'origine, graphite, blanc, argent, bleu nuit, rouge, vert, rose) ou une couleur libre, dans **Réglages › Général**. Les configurations existantes restent noires.
- **Aperçu du deck plus grand**, avec l'inspecteur de touche toujours utilisable en dessous.
- **Panneau « Activité récente » repliable** sur une seule ligne.
- **Animations sobres :** les touches s'éclairent au survol et rebondissent au clic, les panneaux et changements de couleur apparaissent en fondu. Le réglage **Animations de l'interface** permet de les couper ; elles suivent aussi le réglage d'animations de Windows.

![Aperçu du deck 0.17.0 en couleur libre violette, capture du harnais Windows hors écran](docs/images/v017-deck-color-free-fr.png)

![Aperçu du deck blanc 0.17.0, capture du harnais Windows hors écran](docs/images/v017-deck-white-fr.png)

![Panneau Activité récente replié 0.17.0, capture du harnais Windows hors écran](docs/images/v017-activity-collapsed-fr.png)

Ces captures proviennent du harnais d'interface Windows hors écran, pas d'un essai sur un deck connecté. Voir les [notes de version 0.17.0](docs/RELEASE-0.17.0.md).

## Nouveautés 0.16.1

- **Plus de pastille verte après une action de plugin :** quand un plugin signale une réussite (par exemple RivaTuner OSD), la touche n'affiche plus de pastille verte avec une coche pendant une seconde. Les alertes d'erreur restent affichées.
- **Onglet Plugins rangé :** le bouton **Magasin de plugins** est en haut, suivi des plugins installés. Les trois imports et « Actualiser » sont regroupés dans un seul menu **Importer…**, et les textes d'état techniques ont disparu.
- **Touche ON/OFF (Basculer) plus claire :** deux cartes côte à côte, **1er appui** et **2e appui**, chacune avec ses boutons Ajouter / Modifier / Retirer / Remplacer au-dessus de sa liste de blocs. Les touches existantes ne changent pas.

![Éditeur de touche ON/OFF 0.16.1 avec les cartes 1er appui et 2e appui, capture du harnais Windows hors écran](docs/images/v0161-onoff-cards-fr.png)

![Onglet Plugins 0.16.1 avec le bouton Magasin et le menu Importer, capture du harnais Windows hors écran](docs/images/v0161-plugins-tab-fr.png)

Ces captures proviennent du harnais d'interface Windows hors écran, pas d'un essai sur un deck connecté. Voir les [notes de version 0.16.1](docs/RELEASE-0.16.1.md).

## Nouveautés 0.16.0

### Corrections matérielles des touches ON/OFF (Stream Deck)

L'appui sur une touche ON/OFF ou bascule physique n'affiche plus de rond rouge persistant (le badge d'état interne « 1/2 » est supprimé de l'affichage matériel). De plus, l'appui met directement à jour la seule touche ciblée sans réémission globale de tout le deck, éliminant le flash transitoire du logo NovyDeck.

### Refonte complète de l'Atelier de blocs et glisser-déposer fluide

L'Atelier de blocs bénéficie d'une ergonomie moderne :
- Une nouvelle poignée de saisie avec grille de points discrets (2×3), sans carré vide.
- Suppression de la sélection de texte parasite en bleu lors du maintien d'un bloc.
- Carte fantôme qui suit fidèlement la souris et repère « Déposer ici » en pointillés écartant les cartes.
- Cartes compactes avec liseré et pastille colorée par catégorie, titre en demi-gras et résumé lisible sur une ligne.
- Branches ON/OFF (**ÉTAT 1 · ON**, **ÉTAT 2 · OFF**), Si/Sinon et Répéter clairement étiquetées, reliées par une ligne verticale de liaison, et repliables avec compteur de blocs.

![Cartes compactes et branches de l'Atelier dans le thème sombre français 0.16.0, capture du harnais Windows hors écran](docs/images/v016-workshop-cards-fr.png)

### Recherche instantanée, favoris et plugins dans l'Atelier

La bibliothèque de blocs intègre une barre de recherche instantanée (avec loupe et bouton d'effacement ×), une section **Favoris** pour épingler les blocs fréquents avec une étoile, et une intégration complète des plugins classés avec leurs icônes et un bouton « Réglages » directement accessible sur la carte.

![Bibliothèque de l'Atelier avec recherche et favoris en français 0.16.0, capture du harnais Windows hors écran](docs/images/v016-workshop-library-fr.png)

Ces captures proviennent du harnais d'interface Windows hors écran, pas d'un essai sur un deck connecté. Voir les [notes de version 0.16.0](docs/RELEASE-0.16.0.md).

## Nouveautés 0.15.1

### Actions ON/OFF directement dans l'inspecteur de touche

Sur l'écran principal, sélectionnez une touche, ouvrez **Action** puis activez **Actions ON/OFF**. Les étapes existantes de l'appui court deviennent **Action 1**. Dans l'onglet **Action 2**, choisissez un raccourci ou une autre action sans passer par l'Atelier. Les appuis alternent ensuite entre les deux actions. Le réglage d'affichage à deux états dans **Apparence** modifie le visuel de la touche, pas ses actions. L'Atelier reste disponible pour les séquences avancées ; la navigation racine et les touches avec plugin associé ne sont pas convertibles dans cet éditeur simplifié.

![Action 2 configurée avec F10 dans l'inspecteur principal français 0.15.1, capture du harnais Windows hors écran](docs/images/v0151-onoff-fr.png)

### Menus des blocs de l'Atelier rétablis

Le menu **…** s'ouvre pour les blocs racine et imbriqués. Choisissez **Supprimer** pour retirer le bloc sélectionné sans effacer les blocs voisins ni l'autre branche ; la sélection de carte ne recouvre plus le menu ni la poignée de déplacement.

![Menu d'un bloc imbriqué de l'Atelier avec Supprimer, capture française hors écran 0.15.1](docs/images/v0151-workshop-fr.png)

Ces captures proviennent du harnais d'interface Windows hors écran, pas d'un essai sur un deck connecté. Voir les [notes de version 0.15.1](docs/RELEASE-0.15.1.md).

## Nouveautés 0.15.0

### En-tête du deck et bibliothèque plus clairs

Sur l'écran principal du deck, l'en-tête indique si l'exécution des touches est active ou en pause. La bibliothèque nomme explicitement ses sections **Modèles** et **Enregistrés**.

![Écran principal français 0.15.0 avec l'en-tête du deck et la bibliothèque](docs/images/v015-main-fr.png)

### Plus de place dans l'inspecteur de touche

Sélectionnez une touche pour afficher ses étapes d'action dans l'inspecteur ; la disposition garde les premières étapes visibles en petite fenêtre et en HiDPI. L'onglet **Apparence** reste défilable pour accéder à ses réglages. L'option **Fond et ombre derrière le titre** existe depuis la 0.13.0 ; sa case carrée plus lisible fait partie des finitions de la 0.15.0.

![Inspecteur de touche français 0.15.0, avec l'onglet Apparence](docs/images/v015-appearance-fr.png)

### Conversations avec l'assistant et propositions à relire

Depuis une touche vide, choisissez **Demander à l’IA** pour ouvrir **Atelier → Assistant**. Les demandes et réponses apparaissent dans l'ordre de la conversation. Une proposition reconnue affiche son nombre de blocs et un aperçu structuré, y compris les branches imbriquées ; il faut la relire puis choisir **Ajouter** ou **Appliquer** avant de modifier la touche. Les règles déterministes intégrées restent disponibles sans modèle IA. Un modèle IA local facultatif peut traiter des demandes au-delà de ces règles ; il ne comprend pas universellement les plugins, et leurs actions et réglages sont validés plutôt que supposés. Cela ne garantit ni un modèle particulier ni un fonctionnement matériel réussi.

![Proposition et aperçu structuré de l'assistant en français 0.15.0 ; la demande d'exemple provient d'une fixture de test hors ligne](docs/images/v015-assistant-fr.png)

La vue distincte de clarification montre l'assistant demandant quel plugin ou quelle action est visé. Elle utilise la fixture SoundPad hors ligne, et non un vrai plugin installé ; elle ne démontre pas une compréhension réelle des plugins.

![Question de clarification de plugin en français 0.15.0 avec une fixture SoundPad hors ligne](docs/images/v015-question-fr.png)

## Nouveautés 0.14.0

### Modification directe des blocs dans l'Atelier

Ouvrez une touche, puis **Atelier → Simple**. Faites glisser un bloc par sa poignée pour le réordonner ou l'imbriquer dans **Alors**, **Sinon** ou **Répéter**. Maintenez **Ctrl** pour dupliquer pendant le glissement ; **Échap** l'annule. **Annuler** et **Rétablir** couvrent les modifications, et la liste défile automatiquement près de ses bords. Cliquez sur un bloc pour le modifier dans le panneau **Propriétés**.

![Atelier en mode Simple avec bibliothèque de blocs et branches Alors/Sinon, capture française hors écran du laboratoire Windows](docs/images/v014-workshop-fr.png)

### Cartes Quoi de neuf actualisées et progression honnête

Dans **Réglages → À propos**, vérifiez les mises à jour. L'offre et la fenêtre **Quoi de neuf** présentent les nouveautés sous forme de cartes. La fenêtre d'installation distingue Téléchargement, Vérification SHA-256, Installation et Relance. Si le nombre d'octets reçus n'est pas disponible, la progression reste indéterminée : aucun pourcentage n'est inventé.

| Offre de mise à jour | Quoi de neuf |
| --- | --- |
| ![Offre 0.13.0 vers 0.14.0, capture française hors ligne](docs/images/v014-update-fr.png) | ![Nouveautés 0.14.0, capture française hors écran](docs/images/v014-whats-new-fr.png) |

### Assistant et actions des plugins installés

Dans **Atelier → Assistant**, décrivez l'action voulue. L'assistant local cherche dans les manifestes des plugins installés et demande une précision si le plugin, l'action ou la cible est ambiguë. Il n'invente pas les réglages privés d'un inspecteur tiers : renseignez-les dans l'inspecteur du plugin. Cela ne garantit pas la compréhension de toute demande ; aucun bloc n'est inséré sans relecture et application de la proposition. Un modèle IA local est nécessaire pour les demandes au-delà des règles intégrées.

## Nouveautés 0.13.0

### Navigation physique sans action involontaire

Ouvrir un dossier ou revenir à l'accueil doit consommer l'appui de navigation, sans activer la touche située au même emplacement dans l'écran de destination. Le suivi de l'appui physique est conservé pendant la synchronisation de page et ignore les rapports d'appui répétés jusqu'au relâchement.

### Retour visuel plus réactif

Les événements de touche HID réveillent explicitement l'interface au lieu d'attendre un rafraîchissement déclenché par une autre activité. Le cache d'aperçu LCD suit également le choix du fond du titre. Ce sont les chemins logiciels testés qui sont corrigés : aucune mesure de latence sur un D6 physique n'est annoncée, et les mises à jour des plugins dépendent encore de leur réponse.

### Texte sans fond ajouté

Dans l'onglet **Apparence** d'une touche, décochez **Fond et ombre derrière le titre** pour garder seulement le texte sur votre image. Les profils existants conservent leur rendu par défaut. Ce choix est enregistré et s'applique à l'aperçu comme à l'image envoyée au périphérique.

| Fond activé | Fond désactivé |
| --- | --- |
| ![Titre avec son fond, capture française hors écran](docs/images/v013-text-overlay-on-fr.png) | ![Titre sans fond, capture française hors écran](docs/images/v013-text-overlay-off-fr.png) |

### Menu Ajouter une action défilable

Dans l'onglet **Action** de l'inspecteur de touche, le menu **Ajouter** a maintenant une hauteur bornée et permet d'atteindre la dernière action par défilement, y compris en petite fenêtre et en HiDPI.

![Menu Ajouter après défilement jusqu'à la dernière action](docs/images/v013-action-menu-fr.png)

### Wallpaper Engine : Arrêt / Lecture

Mettez à jour le plugin séparé Wallpaper Engine en **1.0.6** dans le magasin, puis choisissez **Stop / Play (all screens)** dans ses actions installées. Une touche alterne Arrêt et Lecture, sans supprimer les commandes séparées ni Pause / Lecture. La bascule utilise un **état local partagé des commandes**, pas une lecture en direct de Wallpaper Engine. Le premier appui envoie Arrêt ; une commande échouée ne fait pas basculer l'état. Mettre à jour NovyDeck ne met pas automatiquement ce plugin à jour.

![Réglages Wallpaper Engine Arrêt Lecture, inspecteur français hors ligne](docs/images/v013-wallpaper-stopplay-fr.png)

Les captures utilisent des médias de démonstration générés ou un inspecteur hors ligne, pas le profil de l'utilisateur. Les contrôles reposent sur le laboratoire Windows et des témoins inertes, pas sur un deck physique ni une installation Wallpaper Engine réelle. Voir les [notes 0.13.0](docs/RELEASE-0.13.0.md).

## Nouveautés 0.12.0

### Sélecteur d'état Google Home dans les blocs

Dans l'**Atelier**, sélectionnez un bloc d'action de commande Google Home. Ses propriétés proposent **Allumer**, **Éteindre** ou **Basculer** pour l'état à l'appui. Un réglage de luminosité existant reste intact et se modifie dans l'inspecteur du plugin ; ouvrir les propriétés d'un bloc non configuré ne le configure pas tout seul.

### Choisir un groupe

Depuis les **Réglages du plugin** du bloc sélectionné, utilisez **Commander → Groupe** dans l'inspecteur du plugin pour choisir les appareils. De retour dans les propriétés du bloc, NovyDeck indique le nombre d'appareils sélectionnés. Chaque bloc conserve ses propres réglages ; changer l'état garde les cibles choisies. Cette capture de test hors écran emploie un plugin Google Home témoin hors ligne (son action est nommée « Compteur »), pas un compte réel ni un plugin installé.

![Bloc Google Home témoin, choix de l'état et groupe de deux appareils, capture de test en français](docs/images/googlehome-block-properties-fr.png)

### Plugins séparés

Économiseur OLED et SignalRGB ne sont pas installés automatiquement avec NovyDeck. Installez ou mettez à jour les plugins compatibles séparément si nécessaire, selon leur disponibilité et leurs prérequis. Ces tests d'interface ne prouvent aucun effet sur des appareils Google Home, des écrans ou un deck physique. Voir les [notes 0.12.0](docs/RELEASE-0.12.0.md).

## Nouveautés 0.11.1

### Mise à jour des plugins du magasin

La version 0.11.0 refusait les archives officielles dont le manifeste n'a pas de champ `UUID` à la racine : après confirmation, l'ancienne version restait installée et le bouton **Mettre à jour** demeurait actif. Le remplacement accepte maintenant leur dossier canonique `{identifiant}.sdPlugin` **uniquement si l'identité et la version correspondent** ; les contrôles SHA-256, la sauvegarde, la protection des données locales et le retour arrière restent en place. Après le remplacement, l'application relit le plugin réellement installé avant d'afficher **À jour** ; un échec n'est pas annoncé comme une réussite. Sur la VM, les archives publiques Home Assistant 1.0.3 et Google Home 1.0.5 ont été mises à jour depuis des installations témoins 1.0.2 et 1.0.4 dans des dossiers temporaires, sans toucher aux plugins du PC ni au D6.

### Magasin plus lisible

La grille s'adapte à la largeur et au HiDPI, limite le nombre de colonnes, sépare les versions des badges et évite les libellés verticaux ou tronqués. Les contrôles de rendu couvrent 2614 × 1534 et 1366 × 768 en français et en anglais.

![Magasin de plugins réorganisé, capture de test hors écran](docs/images/v0111-store-fr.png)

## Nouveautés 0.11.0

### Mises à jour et désinstallation de plugins

Dans le **Magasin de plugins**, les versions installée et disponible sont distinguées. **Mettre à jour** demande confirmation, vérifie l'archive et remplace seulement le plugin choisi avec sauvegarde et retour arrière ; une version inférieure est refusée. **Désinstaller** signale les touches et blocs qui l'utilisent puis demande confirmation. Les profils, références, images et réglages restent conservés ; les actions indisponibles peuvent être réaffectées après réinstallation. La bibliothèque installée est compacte et repliable plugin par plugin.

![Versions dans le magasin](docs/images/v011-management-store-fr.png)
![Désinstallation locale et confirmation](docs/images/v011-management-local-fr.png)

### Bibliothèque défilable et vrais réglages des blocs

Dans l'**Atelier**, les actions sont classées par plugin installé puis catégorie ; la liste défile aussi en petite fenêtre et en HiDPI. Un clic sur un bloc d'action plugin, ou son bouton **Réglages du plugin**, ouvre le véritable inspecteur de l'action. Chaque bloc, même neuf, conserve ses réglages indépendants sans copier une autre touche. Le plugin doit fournir un inspecteur de propriétés pour que ce bouton soit disponible.

![Bloc et bouton des réglages du plugin](docs/images/v011-plugin-block-properties-fr.png)

### Faces ON/OFF issues des plugins

Dans l'onglet **Apparence** d'une touche, on peut sélectionner une action plugin directe ou un bloc comme source d'état, puis choisir séparément libellés et images ON/OFF. L'interface distingue l'état **confirmé** par le plugin de l'état **local** ; sans signal valide elle conserve la face de base et n'annonce pas OFF à tort. Les images personnalisées restent prioritaires et les profils existants ne sont pas réécrits. Google Home et Wallpaper Engine doivent passer en **1.0.5** pour émettre ces nouveaux états ; les installations 1.0.4 ne sont pas touchées sans votre choix de mise à jour.

![Face ON confirmée et choix de la source](docs/images/v011-plugin-state-on-fr.png)
![Réglage séparé des images selon l'état](docs/images/v011-plugin-state-editor-fr.png)

### Tester une action plugin directe

**Tester pour de vrai** accepte aussi une touche qui n'a qu'une action plugin directe, sans blocs de macro. La confirmation explicite et le délai sont conservés ; **Simuler** n'envoie toujours aucune commande au plugin. Les tests automatisés n'ont exercé ni D6 physique, ni compte Google, ni installation Wallpaper Engine réelle.

## Nouveautés 0.10.1

### En-tête du deck plus propre

L'en-tête de la scène du deck a été redessiné : le nom du profil et la phrase d'aide restent dans la carte arrondie avec de vraies marges (un nom de profil trop long est raccourci avec « … » et affiché en entier dans une infobulle), et la navigation entre pages devient un seul contrôle groupé à droite, avec des flèches nettes qui s'éclairent au survol et se grisent quand il n'y a qu'une page. Dans une fenêtre basse, l'en-tête se resserre pour garder des touches lisibles.

![En-tête du deck redessiné avec la pagination groupée](docs/images/redesign-dark-fr.png)

### Corrections de l'interface anglaise

Le bouton Annuler s'affiche désormais **Undo** en anglais (il indiquait « Cancel »), et les catégories de la bibliothèque (**System**, **Media**…), les noms d'étapes dans l'inspecteur et le menu **Add** des étapes sont traduits.

## Nouveautés 0.10.0

### Une interface redessinée

NovyDeck change de visage, avec un design inspiré de Linear, Raycast, Figma et du Stream Deck, toujours rendu nativement en Rust avec egui. La disposition que vous connaissez ne bouge pas (navigation à gauche, deck et inspecteur de la touche au centre, bibliothèque d'actions à droite) ; tout le reste a été redessiné :

- **Le deck au premier plan.** Fini le néon bleu : un châssis graphite avec une ombre portée douce, posé sur une scène arrondie. Les touches sont plus sobres, s'éclairent au survol et la touche sélectionnée est marquée par un anneau d'accent.
- **Des contrôles plus calmes.** Les boutons secondaires n'ont plus de contour et s'éclairent au survol ; seule l'action principale de chaque zone (**Simuler**, **Utiliser sur la touche**) est mise en avant. En petite fenêtre, Annuler et Rétablir se réduisent à leurs icônes.
- **Un inspecteur de touche plus clair.** Un en-tête avec l'aperçu de la touche, son nom et une pastille d'état ; des onglets soulignés **Action / Apparence / Avancé** avec le choix **Appui court / Appui long** sur la même ligne ; les étapes présentées en cartes.
- **Une bibliothèque d'actions épurée.** Des lignes sans cadre, une barre d'accent sur l'élément sélectionné, des noms en semi-gras et une carte de détail.
- **Un vrai design system.** Des couleurs plus profondes et moins saturées dans les quatre thèmes (le vôtre change aussi), Segoe UI Semibold pour les titres, petites capitales espacées pour les intitulés de section, une grille d'espacement de 4 pixels, des rayons cohérents, des ombres douces sur les menus et de courtes transitions au survol, coupées par **Réduire les animations**.

Vos profils, images de touches, macros et plugins ne changent pas, et les images envoyées au périphérique restent identiques.

| Thème sombre | Thème clair |
|:--:|:--:|
| ![Interface NovyDeck redessinée, thème sombre](docs/images/redesign-dark-fr.png) | ![Interface NovyDeck redessinée, thème clair](docs/images/redesign-light-fr.png) |

## Nouveautés 0.9.3

### Badges de sécurité dans le magasin de plugins

Ouvrez **Bibliothèque → Plugins → Magasin de plugins**. Chaque plugin affiche désormais jusqu'à trois badges : **Officiel** (publié par NovyDeck), **Analysé** (l'archive exacte a passé le contrôle automatique) et **Testé par NovyDeck** (cette version précise a été essayée à la main). Le contrôle tourne sur GitHub, sans intervention manuelle, à chaque modification du catalogue et chaque semaine : Microsoft Defender et inspection de l'archive (exécutables et signatures, scripts à risque, manifest, licence et source). Un plugin dont l'analyse est à examiner affiche un avertissement, repris dans la confirmation d'installation. La section **Sécurité** de chaque fiche explique les badges. Une analyse réduit les risques sans les supprimer.

| Magasin avec badges | Section Sécurité d'une fiche |
|:--:|:--:|
| ![Magasin de plugins avec badges Officiel, Analysé et Testé](docs/images/plugin-store-fr.png) | ![Section Sécurité qui explique les badges](docs/images/store-security-fr.png) |

### Plugins officiels 1.0.2 : logos et réglages repensés

Les sept plugins NovyDeck ont chacun leur logo, et leurs pages de réglages ont été refaites : une seule langue à la fois (celle de NovyDeck), cartes groupées, aides claires et contrôle des nombres. La fenêtre de réglages est plus compacte, titrée avec le plugin et l'action, et rattachée à NovyDeck. Le moniteur système lit la température du processeur quand Windows la fournit et affiche « N/D » quand un capteur manque. Mettez-les à jour depuis le magasin.

![Nouveaux logos et pages de réglages des plugins officiels](docs/images/official-plugins-fr.png)

### Mises à jour plus discrètes et finitions

- La mise à jour depuis NovyDeck n'ouvre plus de fenêtre de console noire (le passage 0.9.2 → 0.9.3 est encore lancé par la 0.9.2 et peut l'afficher une dernière fois).
- Les fenêtres secondaires (Réglages, À propos, Assistant IA…) restent centrées et ne se déplacent plus.
- Les touches ON/OFF gardent leur état quand on change de page pendant la session.
- Les textes encore en français dans l'interface anglaise sont traduits ; les touches de plugins affichent des noms lisibles.

Voir les [notes de version](docs/RELEASE-0.9.3.md).

## Nouveautés 0.9.2

### Deux images par touche : marche / arrêt

Sélectionne une touche, puis **Apparence → Adapter la touche à deux états → Interrupteur : change à chaque appui**. Choisis séparément les images **Activé** et **Désactivé** avec **Choisir une image…** ou la galerie. Chaque appui court physique alterne les deux images tout en exécutant l’action habituelle ; un appui long configuré ne change pas l’image. L’état revient à **Désactivé** au démarrage ou après un changement de page/profil. Les touches existantes à image unique ne changent pas.

| Activé (touche verte) | Désactivé (touche orange) |
|:--:|:--:|
| ![Image Activé choisie dans Apparence](docs/images/key-toggle-on-fr.png) | ![Image Désactivé choisie dans Apparence](docs/images/key-toggle-fr.png) |

### Autres corrections

La fenêtre **Windows et raccourcis** reste centrée et fixe. La barre d’état, le titre de l’Atelier et le journal de simulation respectent désormais la langue anglaise choisie. Les plugins officiels 1.0.1 retirent les cadres noirs autour du texte des touches ; les captures CPU et RAM utilisent des mesures d’un agent Windows de compilation (les données GPU indisponibles restent indiquées comme telles).

## Nouveautés 0.9.0

### Magasin de plugins

Ouvrez **Bibliothèque → Plugins → Magasin de plugins**. Le magasin est une page de l'application, comme l'Atelier de blocs : recherchez, filtrez par catégorie, ouvrez un plugin pour lire sa description, voir ses captures et ses prérequis, puis cliquez sur **Installer**. L'archive n'est téléchargée qu'après votre confirmation et son empreinte SHA-256 est vérifiée avant l'import.

| Magasin | Fiche d'un plugin |
|---|---|
| ![Magasin de plugins NovyDeck avec plugins officiels et open source](docs/images/plugin-store-fr.png) | ![Fiche d'un plugin avec captures et bouton Installer](docs/images/plugin-store-detail-fr.png) |

Disponibles dès maintenant : sept **plugins NovyDeck officiels** — Horloge, Compteur, Moniteur système, Lecture en cours, Économiseur OLED, Home Assistant et **Commande Google Assistant** (pilotez vos appareils Google Home avec une commande écrite comme « allume la lumière du salon ») — ainsi que des plugins open source testés dans NovyDeck (Elgato CPU, BarRaider Stopwatch).

### Actions de plugins dans l'Atelier de blocs

La palette **Plugins** liste les actions de chaque plugin installé. Enchaînez des actions de **plugins différents** dans une même macro, avec des attentes, des conditions et tous les autres blocs. L'assistant local comprend les noms des plugins et n'invente jamais une action non installée.

![Macro qui enchaîne NovyDeck Clock et Commande Google Assistant](docs/images/workshop-plugins-fr.png)

### Démarrer réduit

Quand NovyDeck se lance avec Windows, il peut maintenant rester réduit près de l'horloge sans afficher sa fenêtre (case sous **Lancer NovyDeck au démarrage de Windows**, dans **Windows et raccourcis…**).

![Option Démarrer réduit](docs/images/start-minimized-fr.png)

## Points forts

- **15 touches LCD personnalisables :** icônes, couleurs, images, GIF et vidéos courtes, avec un aperçu fidèle à l'écran du D6.
- **Profils, pages et dossiers :** changement automatique de profil selon l'application au premier plan.
- **Atelier de blocs :** macros sans script (raccourcis, texte, applications, médias, fenêtres, conditions, répétitions, variables) et simulation avant exécution réelle.
- **Assistant local :** une phrase en français ou en anglais devient des blocs présentés en aperçu. Rien n'est inséré sans validation ; l'IA locale facultative est désactivée par défaut.
- **Plugins Stream Deck / OpenAction :** import des archives `.streamDeckPlugin` et `.sdPlugin`, réglages HTML isolés ([compatibilité](docs/PLUGINS-COMPATIBILITE.md)).
- **Serveur MCP :** utilisation avec Claude, Codex ou Cursor et validation humaine de chaque modification proposée ([guide MCP](docs/MCP.md)).
- **Bibliothèque communautaire de plugins :** parcourez et installez les plugins partagés par la communauté depuis [novydeck-plugins](https://github.com/HatiFlash/novydeck-plugins). NovyDeck ne se connecte qu'avec votre accord, demande confirmation et vérifie l'empreinte SHA-256 de chaque téléchargement ; chaque plugin affiche ses badges de sécurité (Officiel, Analysé, Testé par NovyDeck).
- **Rapport matériel :** vous testez une autre marque de deck ? **Signaler un problème avec mon deck** prépare un rapport anonymisé (avec aperçu) et ouvre une issue GitHub préremplie ; il suffit d'indiquer le modèle du deck et ce qui ne va pas.

## Compatibilité

| Élément | État |
|---|---|
| Windows 10 et 11, 64 bits | Pris en charge ; installateur par utilisateur ou ZIP portable |
| FIFINE AmpliGame D6 (15 touches) | Pris en charge et testé ; périphérique principal |
| AJAZZ AKP153E rev. 2 (15 touches + écran latéral) | Pris en charge (expérimental ; châssis 3×5 + écran latéral droit dédié) |
| Elgato Stream Deck | Testé |
| Autres decks sur base Mirabox (Mirabox, AJAZZ / Stream Dock…) | Devrait fonctionner ; pas encore testé |
| Plugins Stream Deck | Plugins non chiffrés pris en charge ; plugins Elgato chiffrés non pris en charge |
| IA locale (llama.cpp ou Ollama) | Facultative ; désactivée par défaut |
| macOS, Linux | Non pris en charge |

NovyDeck est conçu pour être compatible avec tous les decks. Pour l'instant, il a été testé sur le **FIFINE AmpliGame D6** et l'**Elgato Stream Deck**. Le D6 reposant sur une base matérielle Mirabox, les autres marques qui utilisent cette même base devraient aussi être compatibles, mais elles n'ont pas encore été testées : vos retours sont les bienvenus : utilisez **Signaler un problème avec mon deck** dans l'application, ou ouvrez une [issue](https://github.com/HatiFlash/NovyDeck/issues/new?template=hardware-report.yml).

Fermez FIFINE Control Deck avant d'utiliser le D6 : ce logiciel conserve l'accès USB exclusif au périphérique.

## Démarrage rapide / installation

1. Téléchargez `NovyDeck-<version>-Setup.exe` depuis la [dernière version publiée](https://github.com/HatiFlash/NovyDeck/releases/latest) et lancez-le sans droits administrateur, ou extrayez le ZIP `NovyDeck-<version>-Windows.zip` correspondant. Utilisez la version réellement affichée sur cette page. Une nouvelle installation utilise `%LOCALAPPDATA%\Programs\NovyDeck`.
2. Pour une mise à jour, l'installateur met à jour l'installation existante en conservant profils, médias et plugins. En version portable, fermez l'application et remplacez les exécutables sans supprimer `config.json`, les préférences, `assets` ni `plugins`.
3. Lancez NovyDeck depuis le menu Démarrer (ou le dossier portable) et branchez le D6. Pour découvrir l'application sans toucher à vos profils, choisissez **Profils → ••• → Profil de démonstration (15 touches)**. Cette commande réinitialise aussi le profil de démonstration ; vous pouvez le supprimer comme tout autre profil.
4. Glissez une action de la bibliothèque sur une touche, ou ouvrez l'atelier de blocs.

## Galerie

| Thème sombre (v0.19.5) | Thème clair (v0.19.5) |
|---|---|
| ![Interface principale NovyDeck 0.19.5, thème sombre](docs/images/v0195-main-fr.png) | ![Interface principale NovyDeck 0.19.5, thème clair](docs/images/v0195-main-light-fr.png) |
| Vue principale du pavé en thème sombre. | Vue principale du pavé en thème clair. |

| Atelier de blocs (v0.19.5) | Magasin de plugins (v0.19.5) |
|---|---|
| ![Atelier de blocs NovyDeck 0.19.5](docs/images/v0195-workshop-fr.png) | ![Magasin de plugins NovyDeck 0.19.5](docs/images/v0195-store-fr.png) |
| Composez et modifiez des automatisations par blocs visuels. | Parcourez et gérez les plugins compatibles. |

| Touche ON/OFF (v0.19.5) | Assistant local (v0.19.5) |
|---|---|
| ![Éditeur de touche ON/OFF NovyDeck 0.19.5](docs/images/v0195-onoff-fr.png) | ![Assistant local NovyDeck 0.19.5](docs/images/v0195-assistant-fr.png) |
| Configurez des touches à deux états avec icônes et actions distinctes. | Prévisualisez une macro conditionnelle proposée par les règles locales avant son ajout. |

| Recadrage des médias | Coins arrondis des touches |
|---|---|
| ![Aperçu du recadrage pour une touche du D6](docs/images/novydeck-media-crop.png) | ![Avant](docs/images/key-corners-before.png) ![Après](docs/images/key-corners-after.png) |
| Aperçu sur la touche sans altérer le fichier d'origine. | Les fonds épousent désormais l'arrondi de chaque touche. |

| Réglages de plugin : Elgato | Réglages de plugin : VolumeController |
|---|---|
| ![Inspecteur de propriétés Elgato](docs/pi-product.png) | ![Inspecteur de propriétés VolumeController](docs/pi-volume.png) |
| ![Réglages SignalRGB](docs/pi-signalrgb.png) | ![Réglages du compteur Elgato](docs/pi-counter.png) |

Les captures des plugins utilisent des données du banc UI, et non des plugins installés par l'utilisateur.

## Fonctionnalités en détail

### Périphériques

Le **FIFINE AmpliGame D6** est le contrôleur principal : 15 touches LCD avec retour visuel, réglage de la luminosité et mise en veille automatique. L'**Elgato Stream Deck** a également été testé, avec un pilote HID direct, la synchronisation des touches et le retour d'état. Les autres contrôleurs sur base Mirabox (Mirabox, AJAZZ / Stream Dock…) partagent la plateforme matérielle du D6 et devraient fonctionner, mais n'ont pas encore été testés.

### Atelier de blocs

Composez des automatisations en glissant des blocs dans l'interface, sans AutoHotkey ni scripts.

![Atelier de blocs NovyDeck](docs/workflow.png)

- **Audio :** réglez le volume de l'application au premier plan ou d'un exécutable précis sans modifier le volume général de Windows ; basculez entre casque et enceintes avec mise à jour immédiate de l'icône et du titre de la touche.
- **Streaming et médias :** pilotez scènes, enregistrement, diffusion, replay buffer, sources et micro d'OBS Studio ; utilisez Discord, la soundboard intégrée et les commandes multimédias.
- **Logique :** les blocs si/alors/sinon s'appuient sur 14 conditions en temps réel, notamment fenêtre active, audio en cours, micro muet, casque branché et variables globales ; un bloc « Attendre que… » est aussi disponible.
- **Système et fenêtres :** déplacez ou ancrez les fenêtres, activez-les au premier plan, simulez des touches maintenues avec anti-rebond et déplacez la souris relativement.
- **Actions de plugins :** la palette **Plugins** liste les actions de chaque plugin installé ; enchaînez des actions de plugins différents dans une même macro, avec n'importe quel autre bloc. Chaque bloc garde ses propres réglages, et l'assistant local comprend les noms des plugins (« ajoute le chronomètre de NovyDeck Clock ») sans jamais inventer une action non installée.
- **Variables et déclencheurs :** réagissez à l'ouverture ou à la fermeture d'une application, à une heure donnée ou à un événement audio ; insérez `{heure}`, `{date}` et `{presse_papiers}` dans vos messages et requêtes.

### Plugins Stream Deck et OpenAction

Importez les archives `.streamDeckPlugin` et `.sdPlugin` depuis le magasin intégré, un fichier ou un dossier. Dans **Bibliothèque → Plugins**, cliquez sur **Importer ce plugin** sur une carte, ou utilisez **Importer tout**.

![Carte de plugin issue d'un banc UI](docs/plugins-store.png)

Les exécutables natifs C++/Rust/C#, les scripts Node.js (`@elgato/streamdeck` v2) et les plugins avec moteur HTML (`Runtime::Html`) sont pris en charge. Les inspecteurs de propriétés HTML s'exécutent dans un sous-processus WebView2 isolé (`--isolated-inspector`) derrière un proxy loopback restreint. Les composants `sdpi-components` v3/v4 et BarRaider EasyPI sont embarqués hors ligne, avec intégration du thème sombre. Les réglages se synchronisent dans les deux sens (`setSettings`, `setGlobalSettings`) entre l'interface et le matériel. Les plugins Elgato chiffrés ne sont pas pris en charge.

### Magasin de plugins et bibliothèque communautaire

Ouvrez **Bibliothèque → Plugins**. Le bouton **Magasin de plugins** apparaît en premier, avant les plugins installés. Il ouvre une fenêtre redimensionnable : après votre accord pour la connexion à GitHub, recherchez et filtrez les plugins, consultez leurs descriptions et captures, puis cliquez sur **Installer** dans la fiche détaillée. Les imports locaux restent disponibles hors ligne sous ce bouton.

1. **Installés dans NovyDeck** : les plugins déjà importés depuis un fichier, un dossier ou le catalogue intégré. Glissez leurs actions sur une touche comme n'importe quelle autre action.
2. **Communauté** : un annuaire public de plugins maintenu dans [HatiFlash/novydeck-plugins](https://github.com/HatiFlash/novydeck-plugins).

**Plugins NovyDeck officiels** (natifs, sans Node.js, compatibles aussi avec le logiciel Elgato ; sources dans [first-party/](https://github.com/HatiFlash/novydeck-plugins/tree/main/first-party)) : **Horloge** (horloge, minuteur, chronomètre), **Compteur** (compteur, note rapide, presse-papiers), **Moniteur système** (CPU, RAM, GPU), **Lecture en cours** (titre et pochette du morceau), **Économiseur OLED** (écran noir sur le moniteur choisi), **Home Assistant** (basculer des entités, appeler des services, afficher des capteurs) et **Commande Google Assistant** (envoie une commande écrite comme « allume la lumière du salon » à vos appareils Google Home, avec votre propre projet Google Cloud). Des plugins open source sélectionnés (Elgato CPU, BarRaider Stopwatch) sont listés après avoir été testés dans NovyDeck.

Fonctionnement de la bibliothèque communautaire :

- NovyDeck reste hors ligne tant que vous n'avez pas cliqué sur **Se connecter au magasin** ; il télécharge alors uniquement le catalogue (`registry.json`) depuis GitHub.
- Chaque carte indique le nom, la version, l'auteur, la licence, les decks testés et la version minimale de NovyDeck. Des badges indiquent si un plugin est **Officiel**, **Analysé** automatiquement et **Testé par NovyDeck** ; les autres plugins communautaires portent la mention **Communauté — non vérifié**.
- **Installer…** ouvre une confirmation avec l'adresse de téléchargement et l'empreinte SHA-256 attendue. NovyDeck télécharge l'archive, vérifie son empreinte et l'importe seulement ensuite. Une empreinte identique prouve que le fichier est bien celui référencé, pas que le code tiers est sûr : n'installez que des plugins de confiance.

```mermaid
flowchart LR
  A[Auteur du plugin] -->|pull request| B[Registre novydeck-plugins]
  B -->|CI : schéma, téléchargement, SHA-256, contrôle ZIP| C[Relecture et fusion par le mainteneur]
  C --> D[registry.json]
  D -->|après votre accord| E[NovyDeck : Bibliothèque → Plugins → Communauté]
  E -->|confirmation + SHA-256 vérifié| F[Plugin importé]
```

**Partager votre plugin :** publiez un `.streamDeckPlugin` (ou un `.zip` contenant un dossier `.sdPlugin`) à une adresse HTTPS stable, calculez son SHA-256 (`certutil -hashfile fichier SHA256` sous Windows), ajoutez une entrée à `registry.json` selon le [schéma](https://github.com/HatiFlash/novydeck-plugins/blob/main/schema/registry.schema.json) et ouvrez une pull request. La CI vérifie l'entrée automatiquement et le mainteneur décide de la publication. Guide complet : [CONTRIBUTING.fr.md](https://github.com/HatiFlash/novydeck-plugins/blob/main/CONTRIBUTING.fr.md). Le bouton **Proposer un plugin** de l'application ouvre la même page.

### Médias et recadrage

Recadrez images et vidéos sans modifier les originaux avant de les envoyer sur une touche : modes Remplir ou Ajuster/letterbox, zoom 0,5×–3,0×, recentrage et aperçu instantané sur la touche. Media Foundation sous Windows décode les vidéos courtes sans FFmpeg ; les GIF en boucle sont pris en charge. La galerie accepte les images PNG, JPEG, WebP et SVG transparents ainsi que les animations.

### Fiabilité et import Elgato

NovyDeck conserve les cinq dernières sauvegardes rotatives saines (`backups/config-*.bak`) et propose une restauration guidée sans écraser les données valides avec un fichier corrompu. Importez en une étape une archive Elgato `.StreamDeckProfilesBackup` complète, avec détection et conversion automatiques de ses profils. La simulation de macros ne provoque aucun effet de bord système non sollicité.

### Intégration MCP

Le serveur Model Context Protocol intégré se connecte à Claude Desktop, Claude Code, Codex CLI ou Cursor depuis la barre d'outils IA. Ces assistants peuvent explorer les profils et proposer des dispositions de touches et des macros ; chaque modification proposée apparaît en aperçu et exige une validation explicite avant application. La connexion en un clic ne nécessite aucune édition manuelle de configuration JSON.

### Interface et rendu

L'interface utilise le rendu matériel wgpu (DirectX 12 / Vulkan, avec repli OpenGL). La grille des touches s'adapte à la taille de la fenêtre et à la résolution de l'écran. Les touches LCD peuvent afficher des images, des GIF animés et de courtes vidéos en boucle. Les profils sont organisables en dossiers et peuvent changer automatiquement au lancement d'une application.

## Langues

L'interface est disponible en **français** et en **anglais**. Au premier démarrage, NovyDeck suit la langue de Windows ; changez-la dans **Réglages → Langue**. Chaque langue est un simple fichier JSON dans [`res/i18n/`](res/i18n) : pour ajouter la vôtre, copiez `en.json`, traduisez les valeurs et ouvrez une pull request. Voir le [guide de traduction](docs/TRANSLATING.md).

## Confidentialité

NovyDeck fonctionne hors ligne. L'IA locale reste sur votre PC ; elle est facultative et désactivée par défaut. L'IA connectée et les plugins réseau ne s'activent qu'avec votre accord explicite. Les actions proposées par un assistant s'affichent en aperçu avant insertion ou application.

## Documentation

[Identité visuelle](docs/DESIGN.md) · [MCP et IA](docs/MCP.md) · [Architecture des plugins](docs/PLUGINS-ARCHITECTURE.md) · [Compatibilité des plugins](docs/PLUGINS-COMPATIBILITE.md) · [Import Elgato](docs/ELGATO.md) · [Tests périphériques](docs/TEST-PERIPHERIQUES.md) · [Guide des médias](scripts/media/README.md)

## Historique des versions précédentes

- **0.15.0 :** en-tête du deck plus clair et sections Modèles/Enregistrés ; inspecteur de touche plus spacieux ; conversations avec l'assistant, propositions structurées à relire et clarification de plugin.
- **0.14.0 :** modification directe et glisser-déposer des blocs dans l'Atelier ; cartes Quoi de neuf et progression de mise à jour plus claires ; propositions de l'assistant pour les actions des plugins installés.
- **0.10.1 :** en-tête du deck plus propre (textes dans la carte, flèches de page groupées et grisées s'il n'y a qu'une page) ; corrections de l'interface anglaise (Undo, catégories, noms d'étapes, menu Add).
- **0.10.0 :** interface redessinée avec un nouveau design system : scène du deck graphite sans néon, boutons sans contour, inspecteur de touche plus clair avec onglets soulignés, bibliothèque épurée, couleurs plus profondes dans tous les thèmes et titres en semi-gras. Profils, médias et plugins conservés.
- **0.9.3 :** badges de sécurité dans le magasin (analyse automatique sur GitHub) ; plugins officiels 1.0.2 avec logos et réglages repensés ; plus de console pendant la mise à jour ; fenêtres secondaires fixes ; état ON/OFF conservé entre les pages.
- **0.9.2 :** deux images Activé/Désactivé par touche alternent à l’appui court physique ; textes anglais et panneau Windows fixe ; plugins officiels 1.0.1 sans cadres noirs, aperçus CPU/RAM mesurés.
- **0.9.1 :** le magasin de plugins devient une page fixe de l'application (plus de fenêtre flottante), avec bouton retour et Échap ; les blocs de plugins de l'Atelier affichent les noms lisibles du plugin et de l'action ; le README présente les nouveautés 0.9.0 avec captures.
- **0.9.0 :** fenêtre **Magasin de plugins** façon Play Store (recherche, catégories, fiche avec captures, installation en un clic avec contrôle SHA-256) ; sept plugins NovyDeck officiels et des plugins open source testés ; **actions de plugins dans l'Atelier de blocs**, combinables entre plugins et comprises par l'assistant local ; option **démarrer réduit** quand NovyDeck se lance avec Windows.
- **0.8.15 :** interface en anglais avec choix de la langue (**Réglages → Langue**) et traductions communautaires sous forme de simples fichiers JSON ; vérification facultative des mises à jour au démarrage (demandée une fois) ; notes de version affichées avant d'installer une mise à jour et fenêtre **Quoi de neuf** après.
- **0.8.14 :** mise à jour depuis l'application : **À propos → Vérifier les mises à jour** interroge la dernière release GitHub ; **Télécharger et installer** vérifie l'empreinte SHA-256 de l'installateur, ferme NovyDeck, installe par-dessus (profils, médias et plugins conservés) puis le relance. Les copies portables sont renvoyées vers la page de téléchargement.
- **0.8.13 :** l'action **Basculer l'audio** peut être déposée sur une touche avant de choisir ses deux périphériques, réglés ensuite dans l'inspecteur ; elle était auparavant refusée avec « Choisis deux périphériques audio différents ».
- **0.8.12 :** bibliothèque communautaire de plugins (Bibliothèque → Plugins → Communauté), rapport matériel anonymisé avec issue GitHub préremplie, et le bouton **Recadrer** sous l'aperçu de la touche n'est plus coupé.
- **0.8.11 :** inscription NOVYDECK sur le châssis, avec test UI et actualisation des captures et de la vidéo.
- **0.8.10 :** préservation de la transparence du logo utilisateur dans les PNG et toutes les tailles d'icônes Windows ; génération reproductible des ressources et test de non-régression du canal alpha.

Consultez les [versions publiées sur GitHub](https://github.com/HatiFlash/NovyDeck/releases) pour les notes complètes.

## Compiler depuis les sources

NovyDeck est développé en Rust. La compilation et les tests utilisent les dépendances verrouillées ; la création de l'installateur Windows nécessite Inno Setup 6 ou 7.

```bash
git clone https://github.com/HatiFlash/NovyDeck.git
cd NovyDeck
cargo build --release --locked
cargo test --locked
powershell -ExecutionPolicy Bypass -File tools\Build-Installer.ps1 -Version 0.21.0 -Build
```

## Licence et crédits

NovyDeck est distribué sous [licence MIT](LICENSE). Le dépôt source ne contient aucun binaire tiers propriétaire, aucune archive protégée ni aucun pack de ressources fermé. Les icônes d'interface proviennent d'[IconPark](https://github.com/bytedance/IconPark) (ByteDance), sous licence Apache 2.0 ; seuls les pictogrammes utilisés sont embarqués et recolorés pour NovyDeck ([notice](res/iconpark/NOTICE.md), [licence](res/iconpark/LICENSE)). Consultez [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt) pour les mentions relatives aux dépendances libres et bibliothèques embarquées.
