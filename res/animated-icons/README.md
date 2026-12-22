# Icônes animées NovyDeck — monochrome

Le style Monochrome est celui par défaut ; le réglage « Style d'icônes » choisit aussi les animations iOS (res/animated-icons-ios/). Les deux catalogues ont la même arborescence et les mêmes entrées. Pictogrammes alignés sur Phosphor Bold (licence MIT, voir NOTICE.md et res/icons/base/NOTICE.md). Animations de sortie audio : morph en traits entre les états.

Chaque GIF contient une transition unique ; le moteur `src/key_render.rs` décode les frames et affiche le PNG de repos quand les animations sont réduites.

Les deux packs sont générés par `tools/animated_icons/build.py` à partir des tracés Phosphor de `tools/animated_icons/phosphor/`. Une icône est une fonction de dessin ; ses états sont des paramètres et chaque animation part et arrive exactement sur les faces de repos. `audio/switch-audio` garde son morphing d'origine, dont `smooth_switch.py` règle l'échelle.
