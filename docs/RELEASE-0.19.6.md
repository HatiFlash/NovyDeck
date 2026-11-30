# NovyDeck 0.19.6 — Reliable audio switch recovery and security updates

## English

- **No more false “Audio unavailable” on the audio switch key**: after a temporary Windows audio error, the key no longer stays stuck on “Audio unavailable” and recovers on its own. The message is now shown only when a configured audio device has genuinely been absent for about 3 seconds (unconfigured slots are ignored).
- **Clearer audio diagnostics**: transitions into and out of the audio unavailable state are recorded in `logs/novydeck.log` to make troubleshooting easier.
- **Dependency security updates**: updated internal dependencies (`cookie`, `curve25519-dalek` via `ed25519-dalek`, `url`, `zip`) to address known security advisories.

Validated by Windows builds, automated tests, and `cargo audit`. Not yet tested on a physical deck.

## Français

- **Plus de faux message « Audio indisponible » sur la touche de bascule audio** : après une erreur passagère de Windows, la touche ne reste plus bloquée sur « Audio indisponible » et se rétablit toute seule. Le message ne s'affiche désormais que lorsqu'un périphérique audio configuré est réellement absent depuis environ 3 secondes (les emplacements non configurés sont ignorés).
- **Suivi plus clair dans le journal** : les transitions d'état audio sont notées dans `logs/novydeck.log` pour faciliter le diagnostic.
- **Mises à jour de sécurité des dépendances** : mise à jour de dépendances internes (`cookie`, `curve25519-dalek` via `ed25519-dalek`, `url`, `zip`) pour corriger des failles de sécurité connues.

Validé par compilation Windows, tests automatisés et `cargo audit`. Pas encore testé sur un deck physique.
