#!/usr/bin/env python3
"""Génère les ressources « écran » de la bascule audio (res/animated-icons/audio/switch-audio).

Reprend exactement le rendu de la maquette validée casque <-> enceintes
(tools/gen_audio_switch_ecouteurs.py) : 85x85, fond noir opaque, glyphe blanc 247 qui
glisse/rétrécit vers le coin bas-droit pendant que l'autre grossit depuis ce coin
(ease cubique, 14 images, 50 ms/image, pas de boucle), libellé qui s'estompe.
Première image = face de repos de départ, dernière = face d'arrivée.

Usage (depuis la racine du dépôt) :
  python3 tools/gen_audio_switch_ecran.py               # écrit les 6 GIF + rest-ecran.png
  python3 tools/gen_audio_switch_ecran.py --check       # régénère en mémoire et compare au disque
  python3 tools/gen_audio_switch_ecran.py --preview DIR # planche + GIF de cycle (non versionnés)

Les ressources casque/enceintes/écouteurs existantes ne sont jamais réécrites ;
casque <-> enceintes est seulement comparé au rendu (contrôle de fidélité du style).
"""
import argparse
import sys
from math import pi, sin
from pathlib import Path

from PIL import Image, ImageChops, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / 'res' / 'animated-icons' / 'audio' / 'switch-audio'
S = 4
N = 85
FRAMES = 14
DURATION = 50
WHITE = (247, 247, 247)
BADGE = (212, 214, 218)
DETAIL = (108, 111, 116)
LABELS = {
    'casque': 'Casque',
    'enceintes': 'Enceintes',
    'ecouteurs': 'Écouteurs',
    'ecran': 'Écran',
}
FONT_PATHS = ('/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf',
              'C:/Windows/Fonts/arialbd.ttf')
STATES = ('casque', 'enceintes', 'ecouteurs', 'ecran')


def load_font(size):
    for p in FONT_PATHS:
        if Path(p).exists():
            return ImageFont.truetype(p, size)
    raise SystemExit('police DejaVuSans-Bold introuvable')


FONT = load_font(11 * S)


def ease(t):
    return 4 * t * t * t if t < .5 else 1 - ((2 - 2 * t) ** 3) / 2


def icon(kind, size, color):
    """Calque RGBA suréchantillonné, coordonnées normalisées sur 100 unités."""
    layer = Image.new('RGBA', (size, size))
    d = ImageDraw.Draw(layer)
    def box(a): return tuple(round(v * size / 100) for v in a)
    def thick(v): return max(1, round(v * size / 100))
    ink = (*color, 255)
    grey = (*DETAIL, 255)
    if kind == 'casque':
        d.arc(box((14, 12, 86, 86)), 180, 360, fill=ink, width=thick(12))
        d.rounded_rectangle(box((9, 48, 29, 88)), radius=thick(7), fill=ink)
        d.rounded_rectangle(box((71, 48, 91, 88)), radius=thick(7), fill=ink)
        d.rounded_rectangle(box((16, 55, 24, 80)), radius=thick(3), fill=grey)
        d.rounded_rectangle(box((76, 55, 84, 80)), radius=thick(3), fill=grey)
    elif kind == 'enceintes':
        d.polygon([box((10, 39))[0:2], box((29, 39))[0:2], box((53, 19))[0:2],
                   box((53, 81))[0:2], box((29, 61))[0:2], box((10, 61))[0:2]], fill=ink)
        d.arc(box((43, 26, 78, 74)), -65, 65, fill=ink, width=thick(7))
        d.arc(box((40, 10, 98, 90)), -64, 64, fill=ink, width=thick(7))
    elif kind == 'ecouteurs':
        for cx, sx in ((27, (30, 42)), (73, (58, 70))):
            d.ellipse(box((cx - 17, 15, cx + 17, 49)), fill=ink)
            d.rounded_rectangle(box((sx[0], 38, sx[1], 90)), radius=thick(6), fill=ink)
            d.ellipse(box((cx - 6, 26, cx + 6, 38)), fill=grey)
    else:  # ecran : moniteur avec trois barres d'égaliseur et pied
        d.rounded_rectangle(box((6, 12, 94, 68)), radius=thick(8), outline=ink, width=thick(8))
        # Trois barres d'égaliseur à l'intérieur de l'écran (gauche moyenne, centre haute, droite courte)
        d.rounded_rectangle(box((29, 36, 38, 56)), radius=thick(3), fill=ink)
        d.rounded_rectangle(box((45, 24, 55, 56)), radius=thick(3), fill=ink)
        d.rounded_rectangle(box((62, 41, 71, 56)), radius=thick(3), fill=ink)
        # Pied du moniteur (colonne + socle)
        d.rectangle(box((45, 66, 55, 83)), fill=ink)
        d.rounded_rectangle(box((26, 81, 74, 89)), radius=thick(4), fill=ink)
    return layer


def place(canvas, kind, center, size, color, alpha=1):
    px = max(4, round(size * S))
    glyph = icon(kind, px, color)
    if alpha < 1:
        glyph.putalpha(glyph.getchannel('A').point(lambda v: round(v * alpha)))
    x, y = (round((center[0] - size / 2) * S), round((center[1] - size / 2) * S))
    canvas.alpha_composite(glyph, (x, y))


def label(canvas, text, opacity):
    if opacity <= 0:
        return
    overlay = Image.new('RGBA', canvas.size)
    d = ImageDraw.Draw(overlay)
    b = d.textbbox((0, 0), text, font=FONT)
    x = round((N * S - (b[2] - b[0])) / 2) - b[0]
    y = round(69 * S) - b[1]
    d.text((x, y), text, font=FONT, fill=(239, 239, 239, round(255 * opacity)))
    canvas.alpha_composite(overlay)


def frame(active, other=None, t=0):
    canvas = Image.new('RGBA', (N * S, N * S), (0, 0, 0, 255))
    p = ease(t)
    old_color = tuple(round(a + (b - a) * p) for a, b in zip(WHITE, BADGE))
    new_color = tuple(round(a + (b - a) * p) for a, b in zip(BADGE, WHITE))
    place(canvas, active, (42.5 + (64 - 42.5) * p, 34 + (57 - 34) * p), 48 + (20 - 48) * p,
          old_color, 1 - .14 * sin(pi * p))
    if other:
        place(canvas, other, (64 + (42.5 - 64) * p, 57 + (34 - 57) * p), 20 + (48 - 20) * p,
              new_color, 1 - .10 * sin(pi * p))
    label(canvas, LABELS[active], max(0, 1 - 2 * p))
    if other:
        label(canvas, LABELS[other], max(0, 2 * p - 1))
    return canvas.convert('RGB').resize((N, N), Image.Resampling.LANCZOS)


NEW = tuple((a, b) for a in STATES for b in STATES if a != b and 'ecran' in (a, b))
OLD = (('casque', 'enceintes'), ('enceintes', 'casque'))


def sequence(a, b):
    return [frame(a, b, i / (FRAMES - 1)) for i in range(FRAMES)]


def build():
    """Retourne (PNG indexé de repos, {(a, b): [images indexées]}) pour les nouveaux fichiers."""
    palette = Image.open(OUT / 'rest-casque.png')
    palette.load()
    q = lambda im: im.quantize(palette=palette, dither=Image.Dither.NONE)
    rests = {s: frame(s) for s in STATES}
    seqs = {k: sequence(*k) for k in NEW}
    indexed_rests = {'ecran': q(rests['ecran'])}
    for s in ('casque', 'enceintes', 'ecouteurs'):
        indexed_rests[s] = Image.open(OUT / f'rest-{s}.png').copy()
    out = {}
    for (a, b), seq in seqs.items():
        idx = [q(im) for im in seq]
        idx[0], idx[-1] = indexed_rests[a].copy(), indexed_rests[b].copy()
        out[(a, b)] = idx
    return indexed_rests['ecran'], out


def save_gif(path, frames):
    frames[0].save(path, save_all=True, append_images=frames[1:], duration=DURATION,
                   disposal=1, optimize=True)


def rgb_frames(path):
    with Image.open(path) as g:
        res = []
        for i in range(g.n_frames):
            g.seek(i)
            res.append(g.convert('RGB'))
        return res


def check_fidelity():
    """Le rendu casque<->enceintes doit rester proche des GIF livrés (quantification près)."""
    for a, b in OLD:
        ref = rgb_frames(OUT / f'{a}-vers-{b}.gif')
        mine = sequence(a, b)
        assert len(ref) == FRAMES
        worst = max(max(ImageChops.difference(r, m).getextrema(), key=lambda e: e[1])[1]
                    for r, m in zip(ref, mine))
        print(f'fidélité {a} → {b}: écart max par canal {worst}')
        assert worst <= 24, 'rendu divergent des ressources existantes'


def verify_files():
    rest = Image.open(OUT / 'rest-ecran.png').convert('RGB')
    assert rest.size == (N, N)
    for a, b in NEW:
        path = OUT / f'{a}-vers-{b}.gif'
        with Image.open(path) as g:
            assert g.size == (N, N) and g.n_frames == FRAMES and g.info.get('loop') is None
            durs = []
            for i in range(g.n_frames):
                g.seek(i)
                assert g.disposal_method == 1
                durs.append(g.info['duration'])
            assert durs == [DURATION] * FRAMES, durs
        fr = rgb_frames(path)
        for img, state in ((fr[0], a), (fr[-1], b)):
            ref = rest if state == 'ecran' else Image.open(OUT / f'rest-{state}.png').convert('RGB')
            assert ImageChops.difference(img, ref).getbbox() is None, (a, b, state)
        print(f'{a} → {b}: {FRAMES} images, {FRAMES * DURATION} ms, première/dernière = faces de repos')


def preview(dest):
    dest = Path(dest)
    dest.mkdir(parents=True, exist_ok=True)
    bg, fg = (30, 31, 36), (230, 230, 230)
    z = 2
    cell = N * z
    font = ImageFont.truetype(FONT_PATHS[0], 13)
    pairs = list(NEW)
    keys = (0, 3, 6, 9, 13)
    pad = 10
    left = 210
    W = left + len(keys) * (cell + pad) + pad
    H = pad + (len(pairs) + 1) * (cell + pad + 16)
    sheet = Image.new('RGB', (W, H), bg)
    d = ImageDraw.Draw(sheet)
    y = pad
    d.text((pad, y), 'Faces de repos (85 px, x2 puis 126 px)', font=font, fill=fg)
    y += 16
    for i, s in enumerate(STATES):
        im = Image.open(OUT / f'rest-{s}.png').convert('RGB')
        sheet.paste(im.resize((cell, cell), Image.NEAREST), (left + i * (cell + pad), y))
        d.text((pad, y + cell // 2), f'rest-{s}', font=font, fill=fg)
    big = Image.open(OUT / 'rest-ecran.png').convert('RGB').resize((126, 126), Image.LANCZOS)
    sheet.paste(big, (left + 4 * (cell + pad), y))
    y += cell + pad
    for a, b in pairs:
        fr = rgb_frames(OUT / f'{a}-vers-{b}.gif')
        d.text((pad, y + 16 + cell // 2), f'{a}-vers-{b}', font=font, fill=fg)
        for j, k in enumerate(keys):
            sheet.paste(fr[k].resize((cell, cell), Image.NEAREST), (left + j * (cell + pad), y + 16))
            d.text((left + j * (cell + pad), y), f'image {k + 1}', font=font, fill=(150, 150, 155))
        y += cell + pad + 16
    sheet = sheet.crop((0, 0, W, min(H, y)))
    sheet.save(dest / 'ecran-preview.png')
    frames, durs = [], []
    for a, b in (('ecran', 'casque'), ('casque', 'ecran'), ('ecran', 'enceintes'), ('enceintes', 'ecran')):
        fr = [f.resize((255, 255), Image.NEAREST) for f in rgb_frames(OUT / f'{a}-vers-{b}.gif')]
        frames.append(fr[0]); durs.append(500)
        frames.extend(fr[1:-1]); durs.extend([DURATION] * (FRAMES - 2))
    frames.append(frames[0]); durs.append(500)
    frames[0].save(dest / 'ecran-preview.gif', save_all=True, append_images=frames[1:],
                   duration=durs, loop=0, disposal=1)
    print('planche :', dest / 'ecran-preview.png', dest / 'ecran-preview.gif')


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--check', action='store_true')
    ap.add_argument('--preview', metavar='DIR')
    args = ap.parse_args()
    check_fidelity()
    rest, gifs = build()
    if args.check:
        ok = True
        for (a, b), idx in gifs.items():
            mine = [im.convert('RGB') for im in idx]
            ref = rgb_frames(OUT / f'{a}-vers-{b}.gif')
            ok &= len(ref) == len(mine) and all(ImageChops.difference(x, y).getbbox() is None
                                                for x, y in zip(ref, mine))
        ok &= ImageChops.difference(rest.convert('RGB'), Image.open(OUT / 'rest-ecran.png').convert('RGB')).getbbox() is None
        print('à jour' if ok else 'DIFFÉRENT du disque')
        sys.exit(0 if ok else 1)
    rest.save(OUT / 'rest-ecran.png')
    for (a, b), idx in gifs.items():
        save_gif(OUT / f'{a}-vers-{b}.gif', idx)
    verify_files()
    if args.preview:
        preview(args.preview)


if __name__ == '__main__':
    main()
