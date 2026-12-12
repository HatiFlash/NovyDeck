# 0.22.3 — Touches de réglage

## Français

Les icônes générées de volume applicatif/périphérique et de luminosité D6 affichent le sens (+ ou −). Les jauges audio intégrées affichent également ce badge ; les images personnelles ne sont pas modifiées. Les jauges audio visibles partageant la même cible se repeignent ensemble au changement ou à la première mesure.

Le maintien progressif du volume applicatif et périphérique est optionnel : premier pas de 1 %, puis cadence et pas croissants tant que la touche reste enfoncée ; arrêt au relâchement. Dans l'éditeur de touche, l'option « Touche unique » est proposée pour une action relative unique de volume ou de luminosité D6, sans action longue ni plugin : un appui court (< 300 ms) inverse le sens sans changer la valeur ; un maintien ajuste dans le sens affiché, avec cadence accélérée. La luminosité D6 utilise la valeur de pas configurée puis des pas croissants. Le sens est sauvegardé par touche ; les icônes générées indiquent le sens actif. Sans cette option, les anciennes configurations gardent leur fonctionnement et leur format.

Limites : le mode « touche unique » ne couvre pas les lampes Home Assistant, les actions média ni les plugins : le contrôle des lampes passe par des plugins externes et il n'existe pas de bloc natif HA de réglage relatif dans ce dépôt. Aucune commande réelle audio/lumière n'a été exécutée lors des vérifications sur ce CT. Compilation et tests Rust non exécutables ici avec rustc 1.85.1, trop ancien pour les dépendances verrouillées ; validation Windows encore nécessaire.

## English

Generated app/device-volume and D6-brightness icons display a direction badge (+ or −). Built-in audio gauges also carry it; personal images remain unchanged. Visible audio gauges sharing the same endpoint refresh together after changes or initial readings.

Opt-in progressive app/device-volume hold starts with a 1% step, then increases cadence and step size while held; release stops it. The key editor offers an opt-in “Single key” setting for a single relative volume or D6-brightness action without a long action or plugin: a tap (< 300 ms) reverses direction without changing the level, while holding adjusts in the displayed direction at an accelerating cadence. D6 brightness starts with the configured step and increases its step size on a longer hold. Direction is saved per key and reflected on generated icons. Older configurations retain their behavior and format when the option is absent.

Limitations: single-key mode does not cover Home Assistant lamps, media actions, or plugins: lamps are controlled by external plugins, and this repository has no native HA relative-brightness step. No real audio/lighting commands were run during checks on this CT. Rust build and tests cannot run here with rustc 1.85.1, which is too old for locked dependencies; Windows validation remains necessary.
