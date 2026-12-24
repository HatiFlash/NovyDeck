"""Clip des icônes animées du README : les vrais fichiers de l'application, sans retouche.
Usage : python scripts/media/readme-icons.py docs/media/clips/readme-icons.webp   (demande Pillow et numpy)"""
import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw

RES = Path(__file__).resolve().parents[2] / "res"
ICONS = ["comms/mail", "media/play-pause", "home/lamp", "home/lock", "gaming/dice", "comms/bell", "media/spotify",
         "system/wifi", "gaming/trophy", "home/coffee", "media/mic", "daily/heart", "media/obs-rec", "system/theme"]
COLS, TILE, GAP, PAD, RATE, LENGTH = 7, 106, 18, 26, 20, 92


def frames(path):
    gif = Image.open(path)
    out = []
    for i in range(gif.n_frames):
        gif.seek(i)
        out.append(gif.convert("RGB"))
    return out


def gap(a, b):
    return np.abs(np.asarray(a, int) - np.asarray(b, int)).mean()


def cycle(folder):
    """Les deux animations qui s'enchaînent le mieux : aller puis retour. Sinon une seule, rejouée."""
    films = [frames(p) for p in sorted(folder.glob("*.gif"))]
    pairs = [(gap(a[-1], b[0]) + gap(b[-1], a[0]), i, j) for i, a in enumerate(films) for j, b in enumerate(films) if i != j]
    if not pairs:
        return films[0], films[0]
    _, i, j = min(pairs)
    return films[i], films[j]


def at(films, t):
    """Repos, aller, repos, retour : la pause dure le temps qui reste."""
    go, back = films
    half = LENGTH // 2
    film, local = (go, t) if t < half else (back, t - half)
    return film[min(local, len(film) - 1)]


rows = -(-len(ICONS) // COLS)
block = rows * TILE + (rows - 1) * GAP
size = (2 * PAD + COLS * TILE + (COLS - 1) * GAP, 2 * PAD + 2 * block + 2 * GAP)
mask = Image.new("L", (TILE * 4, TILE * 4), 0)
ImageDraw.Draw(mask).rounded_rectangle((0, 0, TILE * 4 - 1, TILE * 4 - 1), TILE * 0.88, fill=255)
mask = mask.resize((TILE, TILE), Image.Resampling.LANCZOS)
packs = [[cycle(RES / pack / icon) for icon in ICONS] for pack in ("animated-icons", "animated-icons-ios")]
clip = []
for t in range(LENGTH):
    image = Image.new("RGB", size, (13, 19, 32))
    for p, pack in enumerate(packs):
        for i, films in enumerate(pack):
            x = PAD + i % COLS * (TILE + GAP)
            y = PAD + p * (block + 2 * GAP) + i // COLS * (TILE + GAP)
            # Départs décalés d'une colonne à l'autre : l'œil suit une vague.
            tile = at(films, (t - 3 * (i % COLS)) % LENGTH).resize((TILE, TILE), Image.Resampling.LANCZOS)
            image.paste(tile, (x, y), mask)
    clip.append(image)
clip[0].save(sys.argv[1], save_all=True, append_images=clip[1:], duration=1000 // RATE, loop=0, quality=86, method=5)
print(size, len(clip), Path(sys.argv[1]).stat().st_size // 1024, "Ko")
