# NovyDeck 0.20.0 — Accelerated volume holds and dynamic plugin folders

## English

- **Opt-in accelerated volume holds**: enable “Hold to accelerate” on App Volume or Device Volume steps. A click changes volume by 1%; holding gradually accelerates, and releasing stops the adjustment. The app or device target is captured at the start of the hold instead of following a later foreground app or default-device change. Existing keys retain their previous behavior until the option is checked.
- **Safe cancellation**: volume holds are cancelled on stop, pause, page or profile change, disconnect, and import/export, as well as on release.
- **Dynamic plugin folders**: plugins can show a temporary choice overlay with Back on key 1, up to 12 choices per page, Previous/Next navigation and a limit of 200 choices. Closing the folder restores the original profile. This is needed by Home Assistant plugin 1.3.0 for effect, option and scene choices and a scenes folder; its brightness control also supports ±1% steps with a hold.

Validated with automated tests, Windows CI and a VM bench using simulated Home Assistant. Not yet tested on a physical deck or with a real Home Assistant server.

## Français

- **Maintien accéléré du volume, sur option** : cochez « Maintenir pour accélérer » dans les étapes Volume d'application ou Volume de périphérique. Un clic modifie le volume de 1 % ; le maintien accélère progressivement et le relâchement arrête l'ajustement. L'application ou le périphérique cible est figé au début du maintien, même si l'application au premier plan ou le périphérique par défaut change ensuite. Les anciennes touches conservent leur comportement tant que l'option n'est pas cochée.
- **Annulation sûre** : les maintiens sont annulés à l'arrêt, à la pause, au changement de page ou de profil, à la déconnexion et pendant l'import/export, ainsi qu'au relâchement.
- **Dossiers dynamiques de plugin** : les plugins peuvent afficher un overlay temporaire de choix avec Retour sur la touche 1, jusqu'à 12 choix par page, navigation Précédent/Suivant et une limite de 200 choix. À la fermeture du dossier, le profil d'origine est restauré. Ce mécanisme est nécessaire au plugin Home Assistant 1.3.0 pour les choix d'effet, d'option et de scène ainsi qu'un dossier de scènes ; la luminosité y prend aussi en charge les pas de ±1 % avec maintien.

Validé par tests automatisés, CI Windows et banc VM avec Home Assistant simulé. Pas encore testé sur deck physique ni avec un vrai serveur Home Assistant.
