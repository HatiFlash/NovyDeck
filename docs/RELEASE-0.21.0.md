# NovyDeck 0.21.0 — Plugin state conditions and automatic key paths

## English

- **Two paths per key in the Workshop**: `On press` keeps the key's manual blocks; `Automatically` holds a separate `If… else` rule, so a physical press does not run the automatic branches. Existing manual configurations remain intact.
- **Plugin state conditions**: plugins can declare typed states (`bool`, `number`, `text`) and push live values (for example a Home Assistant sensor). The `Plugin state` block builds `If… else` rules on them with type-appropriate operators, an optional stability duration, a searchable entity picker and a live `True` / `False` / `Unknown` preview. Missing, outdated or disconnected plugins are flagged without blocking the rest of the configuration.
- **Automatic path without manual setup**: the `Automatically` path works without creating a trigger by hand, even with no device connected, and the required plugins are started automatically.
- **Unknown state**: when the state is unknown (Home Assistant unreachable, entity `unavailable` / `unknown`, outage), no branch runs and the previous effect is kept. As soon as a known state returns, the right branch runs if it differs from the last one executed.
- **Automatic failure handling**: if an automatic path fails, it is retried after 5 s, 15 s and 60 s, then abandoned until the next state change. An invalid block is not retried.
- **Interface**: readable buttons in the light theme; a summary of the settings (mode / state / action) on plugin action cards; a scrollable `+ Add a block` menu that closes after insertion and on Esc; an explicit empty slot.
- **Recipe — hide the screen when nobody is there**: with OLED Saver, hide the screen when a Home Assistant presence sensor reports absence, while keeping a manual press on the same key. Required plugins: Home Assistant 1.5.0 and OLED Saver 1.1.2 (first-party bundle 1.2.5, catalog). PC Activity 0.1.0 is available.
- **Home Assistant compatibility**: legacy built-in Home Assistant condition blocks are preserved in config with a notice directing users to the Home Assistant plugin.

Validated in CI and end to end on a Windows VM with a simulated Home Assistant. Not yet validated on a physical device. Exporting/importing a single key is postponed to a later version.

## Français

- **Deux chemins par touche dans l'Atelier** : `À l'appui` conserve les blocs manuels ; `Automatiquement` contient une règle « Si… sinon » séparée, dont les branches ne s'exécutent pas lors d'un appui physique. Les configurations manuelles existantes restent intactes.
- **Conditions sur l'état d'un plugin** : les plugins peuvent déclarer des états typés (`bool`, `number`, `text`) et publier des valeurs en direct (par exemple un capteur Home Assistant). Le bloc « État d'un plugin » permet de composer des règles « Si… sinon » avec des opérateurs adaptés au type, une durée de stabilité facultative, un sélecteur d'entité avec recherche et un aperçu `Vrai` / `Faux` / `Inconnu` en direct. Les plugins absents, trop anciens ou déconnectés sont signalés sans bloquer le reste de la configuration.
- **Chemin automatique sans réglage manuel** : le chemin `Automatiquement` fonctionne sans créer de déclencheur à la main, même sans périphérique branché, et les plugins nécessaires sont démarrés automatiquement.
- **État inconnu** : quand l'état est inconnu (Home Assistant injoignable, entité `unavailable` / `unknown`, coupure), aucune branche n'est exécutée et l'effet précédent est conservé. Dès le retour d'un état connu, la bonne branche s'exécute si elle diffère de la dernière exécutée.
- **Échec d'un chemin automatique** : nouveaux essais après 5 s, 15 s et 60 s, puis abandon jusqu'au prochain changement d'état. Un bloc invalide n'est pas relancé.
- **Interface** : boutons lisibles en thème clair ; résumé des réglages (mode / état / action) sur les cartes d'action de plugin ; menu « + Ajouter un bloc » défilant, fermé après l'insertion et sur Échap ; emplacement vide explicite.
- **Recette — masquer l'écran en cas d'absence** : avec OLED Saver, masquez l'écran quand un capteur de présence Home Assistant indique l'absence, tout en gardant un appui manuel sur la même touche. Plugins requis : Home Assistant 1.5.0 et OLED Saver 1.1.2 (lot first-party 1.2.5, catalogue). Activité PC 0.1.0 est disponible.
- **Compatibilité Home Assistant** : les anciennes conditions Home Assistant intégrées restent lisibles avec un message invitant à utiliser le plugin Home Assistant.

Validé en CI et en bout en bout sur une VM Windows avec un faux Home Assistant. Pas encore validé sur un périphérique physique. L'export/import d'une touche est reporté à une version ultérieure.
