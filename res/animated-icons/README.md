# Icônes produit NovyDeck

Régénérer : `python3 /root/.hermes/novy-bench/anim-design/export_product.py` ; contrôler : `python3 /root/.hermes/novy-bench/anim-design/export_product.py --check`. Sources : `anim-design/library/*/gen.py` et `anim-design/lights.py` (Pillow).

Chaque GIF contient une seule transition, sans extension de boucle (lecture unique pour les lecteurs respectant GIF), disposal=1. Le moteur `src/key_render.rs::animated` décode les frames avec `image::GifDecoder`, ignore l'indication de boucle GIF, s'arrête après 10 s et échantillonne à ~50 ms ; il appartient à l'appelant de ne pas répéter les frames. Pour réduire les animations, afficher directement l'état cible `rest-*.png`.
