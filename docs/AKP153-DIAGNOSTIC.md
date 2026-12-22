# AJAZZ AKP153 : état et diagnostic (Windows)

> Depuis la 0.23.5, toutes les variantes, rev. 2 comprises, ont un pilote expérimental : voir [DECKS.md](DECKS.md). Le texte ci-dessous décrit l'état de la 0.23.2 ; la méthode de collecte reste valable.

NovyDeck v0.23.2 possède déjà une entrée expérimentale et un pilote MiraboxV1 pour AKP153 5548:6674, AKP153E 0300:1010 et AKP153R 0300:1020 (`src/devices/mod.rs`, catalogue et détection ; `src/device.rs`, transport). Ces trois appareils ne sont pas validés sur le matériel de Hatim. Le pilote D6 3142:0060 reste prioritaire. Les variantes AKP153E/R rev. 2 (0300:3010/3011) utilisent le protocole v3 selon OpenDeck : elles ne sont PAS activées par ce changement (le pilote NovyDeck ne pilote que MiraboxV1/V2). Les VID/PID ne suffisent pas à garantir la compatibilité des firmwares.

Références indépendantes :
- https://github.com/4ndv/opendeck-akp153/blob/main/README.md (liste des VID/PID, avertissement Windows non testé par ce projet).
- https://github.com/4ndv/opendeck-akp153/blob/main/src/mappings.rs (usage page 0xFFA0, usage 1 ; JPEG 85×85, rotation 90°, miroir sur les deux axes ; protocole v1 pour les trois premières variantes et v3 pour rev. 2).
- https://github.com/4ndv/mirajazz/blob/main/src/device.rs (CRT/LIG, longueur de rapport v1 512, transfert image découpé en rapports HID).
- https://github.com/4ndv/mirajazz/blob/main/src/images.rs (encodage image ; protocole à comparer avec une capture réelle).

Collecte sûre une fois le PC allumé : extraire l'artefact « NovyDeck-Windows » de la CI de cette branche ; lancer `novydeck-diag.exe --diag-devices` (ou sans argument) depuis PowerShell. Le programme ouvre uniquement les interfaces des vendeurs de decks connus pour lire le descripteur HID ; il n'envoie ni rapport de sortie ni feature report, et masque les numéros de série et chemins HID. Il affiche VID/PID, usage page, usage, interface, produit, fabricant. Si le Bureau est redirigé et que USERPROFILE/Desktop n'existe pas, utiliser le script PowerShell ci-dessous et signaler l'erreur : le binaire ne choisit pas silencieusement un autre dossier.

Pour enregistrer les rapports d'entrée pendant 30 secondes : `novydeck-diag.exe --diag-keys 5548:6674` (remplacer VID:PID exactement par celui indiqué dans l'inventaire ; exemple pour AKP153E : `0300:1010`). Appuyer une fois puis relâcher chacune des 15 touches. Une seule interface HID vendor-defined ouverte est lue, aucun octet n'est envoyé au deck. Le test d'image et de luminosité n'est PAS implémenté : `--diag-test-image` est refusé. Ne pas lancer NovyDeck et l'outil de diagnostic simultanément, pour éviter de se disputer la même interface HID.

Lancer aussi `powershell -NoProfile -ExecutionPolicy Bypass -File tools/diag-akp153.ps1` depuis le dossier extrait. Le script collecte Get-PnpDevice, propriétés du pilote et Win32_PnPEntity pour VID_0300, VID_5548 et VID_3142 sans ouvrir le matériel. Les journaux sont écrits sur le Bureau. Vérifier les noms de produits et chemins d'instance PnP (éventuelles données personnelles) avant partage ; ne partager aucune clé ni secret. Aucun transfert automatique.

À confirmer avec le matériel : existence/format effectif des rapports, sélection de l'interface et taille du rapport HID, ordre et états d'appui, orientation des images, brightness/initialisation, ainsi que tout firmware/protocole divergent. La CI valide la compilation et les tests logiciels, pas le deck physique.
