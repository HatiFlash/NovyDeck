# NovyDeck Hero Motion (Remotion v2.1)

Sources Remotion pour la vidéo de présentation du Hero (1600×1000, 30 fps, 20 s, FR et EN).

## Prérequis

- Node.js 20+ et `npm install`
- Python 3 avec Pillow (`pip install pillow`) pour générer les découpes (`public/crops/`)
- `ffmpeg` (avec `libvpx-vp9` et `libwebp`)

## Préparer les assets sources (non versionnés ici)

```bash
mkdir -p public/images public/clips
cp ../../docs/images/v0195-*.png public/images/
cp ../../website/launch/public/assets/clips/v0195-*-fr.mp4 public/clips/
python3 make-v2-crops.py
```

Note : la variante `en` réutilise les clips vidéo FR (`clips/*-fr.mp4`, interface applicative en français) avec titres et captures EN.

## Re-rendre FR et EN

```bash
npm install
mkdir -p out

for LOC in fr en; do
  npx remotion render src/index.ts NovyDeckHeroMotion out/novydeck-motion-${LOC}.mp4 \
    --props="{\"locale\":\"${LOC}\"}" --crf=25 --codec=h264 --pixel-format=yuv420p
  npx remotion still src/index.ts NovyDeckHeroMotion out/poster-${LOC}.png \
    --frame=0 --props="{\"locale\":\"${LOC}\"}"
  ffmpeg -y -i out/novydeck-motion-${LOC}.mp4 -c:v libvpx-vp9 -crf 33 -b:v 0 -row-mt 1 -cpu-used 4 -an \
    out/novydeck-motion-${LOC}.webm
  ffmpeg -y -i out/poster-${LOC}.png -c:v libwebp -quality 82 \
    out/poster-${LOC}.webp
done
```

## Intégrer dans le site

```bash
cp out/novydeck-motion-{fr,en}.{mp4,webm} out/poster-{fr,en}.webp ../launch/public/assets/motion/
```
