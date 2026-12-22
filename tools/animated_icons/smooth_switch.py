"""Bascule audio : garde le morphing d'origine et supprime le saut de taille aux deux bouts.

Les images intermédiaires étaient plus petites que les faces de repos. Chacune est remise à
l'échelle entre celle du départ et celle de l'arrivée. Relancer l'outil ne change presque rien.
"""
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageSequence

from build import ROOTS
from engine import SIZE


def coverage(image, tile):
    """Opacité du trait blanc au-dessus du fond."""
    a = np.asarray(image.convert('RGB'), float)
    return np.clip(((a - tile) / np.maximum(252 - tile, 1)).max(axis=2), 0, 1)


def height(alpha):
    rows = np.nonzero((alpha[8:77, 8:77] > .5).any(axis=1))[0]
    return rows[-1] - rows[0] + 1


def scaled(alpha, factor):
    side = SIZE / factor
    x = (SIZE - side) / 2
    im = Image.fromarray((alpha * 255).astype('uint8'))
    return np.asarray(im.resize((SIZE, SIZE), Image.Resampling.BICUBIC, box=(x, x, x + side, x + side)) if factor >= 1 else im, float) / 255


def smooth(path, ios):
    with Image.open(path) as gif:
        images = [im.convert('RGB') for im in ImageSequence.Iterator(gif)]
        delay = gif.info['duration']
    tile = np.full((SIZE, SIZE, 3), 8.0)
    if ios:
        # Le dégradé de la tuile est lu à gauche du pictogramme, puis prolongé.
        rows, column = np.arange(24, 62), np.asarray(images[0], float)[:, 9]
        for c in range(3):
            tile[..., c] = np.polyval(np.polyfit(rows, column[rows, c], 1), np.arange(SIZE))[:, None]
    # Seul l'intérieur est redessiné : les bords de la tuile restent ceux de la face de repos.
    mask = Image.new('L', (SIZE, SIZE))
    ImageDraw.Draw(mask).rounded_rectangle((9, 9, 75, 75) if ios else (3, 3, 81, 81), 17 if ios else 0, fill=255)
    inside = np.asarray(mask) > 0
    masks = [coverage(im, tile) for im in images]
    start, end = height(masks[0]) / height(masks[1]), height(masks[-1]) / height(masks[-2])
    n = len(images)
    for i in range(1, n - 1):
        k = (i - 1) / (n - 3)
        alpha = scaled(masks[i], max(1, start + (end - start) * k))[..., None]
        face = np.asarray(images[0], float).copy()
        face[inside] = (tile * (1 - alpha) + 252 * alpha)[inside]
        images[i] = Image.fromarray(np.clip(face, 0, 255).round().astype('uint8'))
    indexed = [im.quantize(colors=255, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE) for im in images]
    indexed[0].save(path, save_all=True, append_images=indexed[1:], duration=delay, disposal=1, optimize=True)


for ios, root in ROOTS.items():
    for path in sorted((Path(root) / 'audio/switch-audio').glob('*-vers-*.gif')):
        smooth(path, ios)
