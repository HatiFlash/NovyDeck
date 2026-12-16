# NovyDeck 0.23.3 — Home Assistant animated bulb priority & single-key brightness switch

## English

- Give Home Assistant automatic animated icons priority over the runtime image pushed by the plugin (such as "Service 80 %"), while preserving the plugin's percentage title overlay when no custom label is set. User custom images, explicit symbols, and state faces still take priority; read-only Home Assistant actions without an animated default keep their plugin runtime image.
- Make the Home Assistant Brightness +/− key (`com.novydeck.homeassistant.brightness`) work like the single-key per-app volume switch: a short tap reverses the stored up/down direction without changing the light and switches the bulb face/animation between brightening (`rest-chaud-25.png` / `ajuster.gif`) and dimming (`rest-chaud-80.png` / `baisser.gif`).
- Holding the key sends the current direction to the Home Assistant plugin (`didReceiveSettings` followed by `keyDown`, then `keyUp` on release) and plays the matching bulb animation, with no plugin update required.

## Français

- Priorité aux icônes animées automatiques Home Assistant sur l'image d'exécution générée par le plugin (par exemple « Service 80 % »), tout en conservant le titre pourcentage en surimpression lorsqu'aucun libellé personnalisé n'est défini. Les images personnalisées, symboles et faces d'état explicites restent prioritaires ; les actions Home Assistant en lecture seule sans icône animée conservent leur image d'exécution.
- La touche Home Assistant Luminosité +/− (`com.novydeck.homeassistant.brightness`) fonctionne désormais comme une touche unique de volume par application : un appui bref inverse la direction mémorisée (monter/baisser) sans agir sur la lumière et bascule la face/animation de l'ampoule entre monter (`rest-chaud-25.png` / `ajuster.gif`) et baisser (`rest-chaud-80.png` / `baisser.gif`).
- Le maintien envoie la direction courante au plugin Home Assistant (`didReceiveSettings` puis `keyDown`, puis `keyUp` au relâchement) et joue l'animation correspondante, sans modification requise du plugin.
