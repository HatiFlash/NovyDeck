# NovyDeck 0.22.4 — Animation cadence (draft; no version bump or tag)

## English

- **Up to 60 fps**: new installations default to 60 frames/s; the Preferences → Animations slider now allows 1–60. Existing saved preferences, including 12 fps, remain unchanged. Set “Max frames/s” to 60 yourself to opt in.
- **Adaptive page and folder zoom-pop**: the transition targets 480 ms, with 6, 15 or 29 batches at 12, 30 or 60 fps respectively. Full key batches are acknowledged; if an upload runs late, intermediate frames are skipped and the final batch uses the exact destination JPEG bytes. Frames are encoded off the UI thread before the transition starts. The actual cadence depends on HID throughput.
- **Diagnostics**: the local HID session report includes target fps, planned and submitted batches, elapsed milliseconds and effective fps for page transitions.
- No version bump, tag or physical-deck test in this branch. Rust compilation and the full test suite require a compiler newer than the available local rustc 1.85.1; Windows CI validation is pending.

## Français

- **Jusqu’à 60 images/s** : les nouvelles installations démarrent à 60 images/s ; le curseur Préférences → Animations accepte désormais 1 à 60. Les préférences déjà enregistrées, notamment 12 images/s, ne changent pas. Réglez vous-même « Images/s max » sur 60 pour en profiter.
- **Zoom pop adaptatif des pages et dossiers** : la transition vise 480 ms, avec respectivement 6, 15 ou 29 lots à 12, 30 ou 60 images/s. Les lots complets sont acquittés ; si l’envoi prend du retard, des images intermédiaires sont sautées et la dernière utilise les octets JPEG exacts de destination. Les images sont encodées hors du thread UI avant le début de la transition. La cadence réelle dépend du débit HID.
- **Diagnostic** : le rapport de session HID indique la cadence cible, les lots prévus et envoyés, la durée réelle en millisecondes et la cadence effective des transitions de page.
- Aucun changement de version, tag ou essai sur deck physique dans cette branche. La compilation Rust et la suite complète exigent un compilateur plus récent que le rustc 1.85.1 local ; la validation CI Windows reste à faire.
