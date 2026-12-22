# Trailer NovyDeck

Film de 72 s en 1920 × 1080 à 60 i/s, calé sur une musique à 120 BPM. Rendu image par image avec three.js et Chromium (Playwright), sans GPU.

    npm ci && ./build.sh fr     # ou en

Prérequis : Node.js, Playwright avec Chromium, ffmpeg, Python 3 et numpy. Les segments déjà rendus dans `out/seg-*` sont repris ; les supprimer après une modification visuelle.

- `src/copy.js` : textes français et anglais
- `src/three.js` : deck et touche en 3D, caméra, flou de mouvement, profondeur de champ
- `src/decks.js` : vrais modèles en 3D (FIFINE D6, Elgato Stream Deck XL, AJAZZ AKP153, Mirabox N3), proportions relevées sur les photos et notices officielles
- `src/fleet.js` : toute la gamme, 27 maquettes pour les 25 agencements du catalogue (cotes de `src/deck_mockup.rs`, branche `feat/compat-decks`)
- Clip de l'application : `build.sh` l'extrait du dossier `website/launch/public/assets/app`
- Les chiffres « 84 modèles, 21 marques » comptent les noms distincts de `docs/DECKS.md` (version 0.23.5, 97 identifiants USB) ; les mettre à jour avec le catalogue
- Format vertical 9:16 : `./build.sh fr-v` (mêmes scènes, recomposées ; textes hors des zones couvertes par les applis)
- `src/faces.js` : écrans de touches vectoriels animés
- `src/main.js` : montage, typographie, blocs, assistant, captures v0.23.4 et v0.23.5, logo
- `music.py` : musique et effets, entièrement synthétisés
- Contrôle d'images : `node render.mjs stills fr 4.3,9.7,32.1`
