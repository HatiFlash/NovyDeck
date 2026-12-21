# Trailer NovyDeck

Film de 52 s en 1920 × 1080 à 60 i/s, calé sur une musique à 120 BPM. Rendu image par image avec three.js et Chromium (Playwright), sans GPU.

    npm ci && ./build.sh fr     # ou en

Prérequis : Node.js, Playwright avec Chromium, ffmpeg, Python 3 et numpy. Les segments déjà rendus dans `out/seg-*` sont repris ; les supprimer après une modification visuelle.

- `src/copy.js` : textes français et anglais
- `src/three.js` : deck et touche en 3D, caméra, flou de mouvement, profondeur de champ
- `src/decks.js` : vrais modèles en 3D (FIFINE D6, Elgato Stream Deck XL, AJAZZ AKP03, Mirabox HSV293S), proportions relevées sur les photos et notices officielles
- Format vertical 9:16 : `./build.sh fr-v` (mêmes scènes, recomposées ; textes hors des zones couvertes par les applis)
- `src/faces.js` : écrans de touches vectoriels animés
- `src/main.js` : montage, typographie, blocs, assistant, captures v0.19.5, logo
- `music.py` : musique et effets, entièrement synthétisés
- Contrôle d'images : `node render.mjs stills fr 4.3,9.7,32.1`
