# Importer ses profils depuis un autre logiciel

NovyDeck reprend les profils d'**Elgato Stream Deck** et des logiciels de la famille **Stream Dock** :
FIFINE Control Deck, AJAZZ, Mirabox et les marques qui en dérivent.

**Réglages → Importer depuis un autre logiciel…**

- Si le logiciel de la marque est installé sur ce PC, NovyDeck trouve ses profils : clique sur **Importer**.
  Ils sont lus sur place, sans rien modifier chez lui.
- Sinon, choisis un fichier exporté : `.streamDeckProfile`, `.StreamDeckProfilesBackup`, `.sdProfile`
  compressé, `.streamDeckAction` ou un manifeste JSON.

Un aperçu montre ce qui est repris, ce qui est déplacé et ce qui manquera, avant de toucher à quoi que ce
soit. Tes profils actuels ne changent pas, et les touches restent en pause après l'import.

## Adaptation à ton deck

La disposition suit le deck branché, ou celui choisi dans **Réglages → Mon deck → Deck affiché**.

- Une touche garde sa colonne et sa rangée quand elles existent sur ton deck.
- Les touches en trop remplissent les places libres, puis des dossiers « suite » avec leur touche Retour.
- Une molette devient une molette si ton deck en a une, sinon trois touches (moins, appui, plus).

## Ce qui est repris

- Raccourcis, y compris plusieurs combinaisons à la suite, et alternance entre deux raccourcis.
- Texte, sites, applications avec leurs arguments, dossiers et documents.
- Lecture, volume, micro, sons, luminosité et veille.
- Pages, dossiers, retour et changement de profil.
- Multi-actions, pauses et multi-actions à deux états.
- Les principales commandes OBS des plugins Elgato et Stream Dock, que NovyDeck fait lui-même.
- Les images PNG, JPEG, BMP, GIF, SVG et WebP de tes touches. Une image animée, GIF ou WebP, reste animée.
  Un titre s'affiche seulement si tu l'avais écrit.
- Les vidéos MP4, WebM, MOV, MKV et AVI, que les logiciels Stream Dock acceptent comme images de touches.
  Leurs 10 premières secondes deviennent une image animée au moment de l'import. Fermer la fenêtre pendant
  la conversion annule tout : aucun profil n'est ajouté.

## Les plugins

| Dans l'aperçu | Ce que NovyDeck fait |
| --- | --- |
| Déjà installé | La touche garde ses réglages et marche tout de suite. |
| Sera importé | Le plugin est copié depuis le logiciel de la marque. Case à décocher pour ne pas le faire. |
| Équivalent NovyDeck | Météo, horloge, chronomètre, minuteur ou note : la touche utilise notre plugin, à installer depuis le magasin s'il manque. Ses réglages sont à vérifier. |
| À installer | Le plugin n'est pas sur ce PC. La touche marchera s'il est installé dans NovyDeck. |
| Non importable | Plugin chiffré ou réservé au logiciel de la marque. La touche garde son titre, sans action. |

Quand un plugin n'a pas d'équivalent, la fenêtre de fin d'import propose **Demander ces plugins**. NovyDeck
envoie alors le nom du plugin et de ses actions, avec un code anonyme pour ne compter qu'une voix par PC, et peut te prévenir de sa sortie dans le magasin.

Un plugin copié peut encore dépendre d'une fonction propre au logiciel de la marque : essaie ses touches.

## Ce qui n'est pas repris

- Les plugins protégés d'Elgato, comme Discord ou Wave Link.
- Une molette pilotée par un plugin.
- Un mot de passe enregistré dans une touche, par sécurité.
- Une multi-action dont une étape est impossible : elle est laissée vide plutôt qu'à moitié faite.
- Une vidéo de plus de 50 Mo, ou que Windows ne sait pas lire. La touche garde son action et NovyDeck lui
  donne son icône habituelle.
- Les applications enregistrées sur un Mac, dont le chemin n'existe pas sous Windows.

Chaque cas est listé avec sa raison dans **Ce qui manquera**.

## Fichiers et vérifications

Les images importées sont dans `assets/import-…/`, près de l'exécutable. Garde ce dossier avec
`config.json`.

L'import est borné en taille, en nombre de fichiers et en profondeur ; les chemins sont contrôlés. Aucun
programme contenu dans un profil n'est extrait ni lancé.

La conversion est testée sur des profils synthétiques, et a été essayée sur des manifestes publics de
profils Elgato pour quatre dispositions (15 touches, 6 touches, Stream Deck +, N4). La lecture d'un
logiciel réellement installé n'a pas encore été essayée sur un PC. Les formats ont été relevés dans des
projets publics, sans reprise de code : Portfifine-Deck, LiteDock, FreeDock, OpenDeck et
StreamDock-Plugins.
