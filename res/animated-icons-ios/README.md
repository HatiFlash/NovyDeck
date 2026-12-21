# Icônes animées NovyDeck — iOS

Le réglage « Style d'icônes » choisit aussi les animations ; le style monochrome (res/animated-icons/) est le défaut. Les deux catalogues ont la même arborescence et les mêmes entrées. Pictogrammes alignés sur Phosphor Bold (licence MIT, voir NOTICE.md et res/icons/base/NOTICE.md). Animations de sortie audio : morph en traits entre les états.

Chaque GIF contient une transition unique ; le moteur `src/key_render.rs` décode les frames et affiche le PNG de repos quand les animations sont réduites.
