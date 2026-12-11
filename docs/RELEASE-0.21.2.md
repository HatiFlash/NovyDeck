# NovyDeck 0.21.2 — Device and automatic rule fixes

## English

- **Plugin macros and actions keep running**: they (the automatic OLED Saver in particular) are no longer cancelled by repeated waiting for the device. They now stop only on a real disconnection.
- **« Disconnect device » button**: full cleanup (held keys, hardware test, macro). The app now correctly returns to the virtual device if the first setting of a deck fails.
- **Automatic rules**: a rule that becomes valid again replays its branch; a stale end of action no longer releases a recreated key.
- **Plugin-state journal**: purged when a state goes away (the return is logged), and registry reading is lighter.
- **Tooltip**: clearer « Automatically » tooltip.
- Validated by unit tests (logic); Windows CI is green and a VM trial succeeded. Not tested on physical hardware.

## Français

- **Macros et actions de plugin non interrompues** : elles (l'OLED Saver automatique notamment) ne sont plus annulées par l'attente répétée du périphérique. Elles ne s'arrêtent plus qu'à une vraie déconnexion.
- **Bouton « Déconnecter le périphérique »** : nettoyage complet (touches maintenues, test matériel, macro). Retour correct au périphérique virtuel si le premier réglage d'un deck échoue.
- **Règles automatiques** : une règle redevenue valide rejoue sa branche ; une fin d'action périmée ne libère plus une touche recréée.
- **Journal des états de plugin** : purgé quand un état disparaît (le retour est journalisé), et lecture du registre allégée.
- **Infobulle** : l'infobulle « Automatiquement » est plus claire.
- Validé par des tests unitaires (logique) ; la CI Windows est verte et un essai en VM a réussi. Non testé sur matériel physique.
