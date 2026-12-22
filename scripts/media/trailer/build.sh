#!/usr/bin/env bash
# Trailer NovyDeck, 72 s, 60 i/s, 1920x1080 ou vertical 1080x1920 (-v). Usage : ./build.sh [fr|en|fr-v|en-v] [processus]
set -euo pipefail; cd "$(dirname "$0")"; L=${1:-fr}; mkdir -p out
[ -d node_modules ] || npm ci
# clip de l'application : vraie interface filmée pour le site (website/launch/public/assets/app)
C=${CLIPS:-../../../website/launch/public/assets/app}/add-action-${L%-v}.mp4;mkdir -p "out/clip-${L%-v}"
[ -f "out/clip-${L%-v}/240.jpg" ] || ffmpeg -v error -ss 1.0 -t 5.6 -i "$C" -vf "setpts=PTS/1.4,fps=60" -frames:v 240 -q:v 2 "out/clip-${L%-v}/%03d.jpg"
node render.mjs video "$L" "${2:-4}"
python3 music.py out/music.wav
G=$(ffmpeg -hide_banner -i out/music.wav -af ebur128 -f null - 2>&1 | grep 'I:' | tail -1 | awk '{print -14-$2}')
ffmpeg -v error -y -i out/music.wav -af "volume=${G}dB,aresample=192000,alimiter=limit=0.84:attack=2:release=60:level=0,aresample=48000" out/master.wav
ffmpeg -v error -y -f concat -safe 0 -i "out/seg-$L/list.txt" -i out/master.wav -c:v libx264 -preset slow -crf 16 -pix_fmt yuv420p -profile:v high \
  -colorspace bt709 -color_primaries bt709 -color_trc bt709 -c:a aac -b:a 256k -movflags +faststart -t 72 "out/novydeck-trailer-$L.mp4"
echo "out/novydeck-trailer-$L.mp4"
