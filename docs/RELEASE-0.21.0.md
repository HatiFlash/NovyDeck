# NovyDeck 0.21.0 — Plugin state conditions and live triggers

## English

- **Generic plugin state protocol**: plugins can declare typed states (`bool`, `number`, `text`) in `manifest.json` (`novydeckStates`), push live values to the host volatile registry (`setPluginState`), and serve searchable dynamic entity lists (`getStateOptions` / `novydeckStateOptions`). Values are kept in memory only, with freshness TTLs and automatic cleanup on disconnect.
- **Workshop `Plugin state` condition block**: build `If… else` rules directly on declared plugin states, with strict type-appropriate operators (`=`, `!=`, `<`, `>`, `>=`), optional stability duration (`For at least (s)`), searchable entity/instance picker for dynamic states, and a live preview of the current value and ternary verdict (`True`, `False`, `Unknown`). Missing, legacy, or disconnected plugins are clearly flagged without blocking the rest of the configuration.
- **Reactive `When a plugin state changes` trigger**: subscribe a key to the plugin states referenced in its automatic `If… else` rule. The true branch runs when the combined rule becomes true; after a successful automatic ON, the false or unknown verdict runs the OFF branch. Unknown never starts ON or undoes a manually owned overlay. Changes are coalesced for 200 ms; no action runs at startup without a fresh decision.
- **Home Assistant compatibility**: legacy built-in Home Assistant condition blocks are preserved in config with an explicit notice directing users to the Home Assistant plugin.

Validated with automated unit and headless UI tests and Windows CI.

## Français

- **Protocole générique d'états de plugins** : les plugins peuvent déclarer des états typés (`bool`, `number`, `text`) dans `manifest.json` (`novydeckStates`), publier des valeurs en direct dans le registre volatile de l'hôte (`setPluginState`) et fournir des listes dynamiques d'entités filtrables (`getStateOptions` / `novydeckStateOptions`). Les valeurs restent uniquement en mémoire, avec délai de fraîcheur et purge automatique à la déconnexion.
- **Bloc Atelier « État d'un plugin »** : composez des règles « Si… sinon » directement sur les états déclarés par les plugins, avec opérateurs filtrés selon le type (`=`, `!=`, `<`, `>`, `>=`), durée de stabilité (`Depuis ≥ (s)`), sélecteur d'entité avec recherche pour les états dynamiques et aperçu en direct de la valeur courante et du résultat ternaire (`Vrai`, `Faux`, `Inconnu`). Les plugins absents, trop anciens ou déconnectés sont signalés clairement.
- **Déclencheur « Quand un état de plugin change »** : abonne une touche aux états utilisés dans son unique règle automatique « Si… sinon ». La branche ALORS s'exécute quand la règle devient vraie ; après un ON automatique réussi, un verdict faux ou inconnu exécute la branche SINON (OFF). Un état inconnu ne lance jamais ON ni ne défait un masque possédé manuellement. Les changements sont regroupés pendant 200 ms ; pas d'action au démarrage sans verdict frais.
- **Compatibilité Home Assistant** : les anciennes conditions Home Assistant intégrées restent lisibles avec un message explicite invitant à utiliser le plugin Home Assistant.

Validé par tests unitaires et UI headless automatisés et CI Windows.
