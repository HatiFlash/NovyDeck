# NovyDeck 0.21.1 — Automatic path fixes

## English

- **Suspension no longer resets automation**: editing, a pending apply with a device, or an invalid configuration now only suspend the automatic evaluation. The last executed path, retry counters and any action in flight are kept, so an action in flight is never doubled and ALORS/THEN is not replayed after an edit when the decision is unchanged.
- **Removed keys are forgotten**: the state of an automatic key that was deleted or renamed (or whose profile was removed) is purged, so a recreated key no longer inherits a stale last path.
- **Plugin cleanup**: when an automatic trigger disappears, a plugin synchronization is forced so its automatic contexts receive `willDisappear`. A plugin stays started while a condition depends on it (unchanged).
- **Quieter journal**: the « plugin state received » line is written only when the value (or known/absent) changes, once per dependency, however many triggers share it.
- **Reminder — scope**: automatic keys are evaluated on ALL profiles and pages, whatever is displayed. The same key duplicated in two profiles with the same condition runs its action once per copy (distinct identities); nothing is de-duplicated.
- Translations: French is the source language and `en.json` is the only other file; there was nothing to add.
- Validated by unit tests (logic); Windows CI decides. Not tested on physical hardware.

## Français

- **La suspension ne réinitialise plus l'automatisme** : édition, apply en attente avec périphérique ou configuration invalide ne font que suspendre l'évaluation automatique. Le dernier chemin exécuté, les compteurs d'essais et toute action en cours sont conservés : une action en vol n'est jamais doublée et l'ALORS n'est pas rejoué après une édition si la décision est inchangée.
- **Touches supprimées oubliées** : l'état d'une touche automatique supprimée ou renommée (ou dont le profil a disparu) est purgé ; une touche recréée n'hérite plus d'un ancien dernier chemin.
- **Nettoyage côté plugin** : quand un déclencheur automatique disparaît, une synchronisation des plugins est forcée afin que ses contextes automatiques reçoivent `willDisappear`. Un plugin reste démarré tant qu'une condition en dépend (inchangé).
- **Journal plus sobre** : la ligne « état plugin reçu » n'est écrite que lorsque la valeur (ou connu/absent) change, une fois par dépendance, quel que soit le nombre de déclencheurs qui la partagent.
- **Rappel — portée** : les touches automatiques sont évaluées sur TOUS les profils et pages, indépendamment de l'affichage. Une même touche dupliquée dans deux profils avec la même condition exécute son action une fois par copie (identités distinctes) ; rien n'est dédoublonné.
- Traductions : le français est la langue source et `en.json` est le seul autre fichier ; rien à ajouter.
- Validé par des tests unitaires (logique) ; la CI Windows tranche. Non testé sur matériel physique.
