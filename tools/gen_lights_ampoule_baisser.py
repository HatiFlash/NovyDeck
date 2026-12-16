#!/usr/bin/env python3
"""Génère le clip « baisser » de l'ampoule (res/animated-icons/lights/ampoule/baisser.gif).

C'est l'exact inverse visuel de ajuster.gif (chaud-25 -> chaud-80) : mêmes images
dans l'ordre inverse, durées par image inversées, même taille, même palette,
même fond, pas de boucle. Première image = rest-chaud-80, dernière = rest-chaud-25.
ajuster.gif et les repos ne sont jamais réécrits.

Usage (depuis la racine du dépôt) :
  python3 tools/gen_lights_ampoule_baisser.py            # écrit baisser.gif
  python3 tools/gen_lights_ampoule_baisser.py --check    # régénère en mémoire et compare au disque
  python3 tools/gen_lights_ampoule_baisser.py --preview F.gif   # ajuster puis baisser côte à côte
"""
import argparse
import io
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
DIR = ROOT / 'res' / 'animated-icons' / 'lights' / 'ampoule'
SRC = DIR / 'ajuster.gif'
OUT = DIR / 'baisser.gif'


def load(path):
    """Images RGB complètes et durées (ms) d'un GIF."""
    frames, durs = [], []
    with Image.open(path) as g:
        for i in range(g.n_frames):
            g.seek(i)
            frames.append(g.convert('RGB'))
            durs.append(g.info.get('duration', 0))
    return frames, durs


def rest(name):
    return Image.open(DIR / f'rest-{name}.png').convert('RGB')


def encode(frames, durs):
    buf = io.BytesIO()
    frames[0].save(buf, format='GIF', save_all=True, append_images=frames[1:],
                   duration=durs, disposal=1, optimize=True)
    return buf.getvalue()


def build():
    frames, durs = load(SRC)
    return encode(frames[::-1], durs[::-1])


def same(a, b):
    return a.size == b.size and list(a.getdata()) == list(b.getdata())


def verify(path):
    src_f, src_d = load(SRC)
    f, d = load(path)
    with Image.open(path) as g:
        assert g.size == (85, 85), g.size
        assert g.n_frames == len(src_f) == 18, g.n_frames
        assert g.info.get('loop') is None, 'ne doit pas boucler'
        assert g.disposal_method == 1
    assert d == src_d[::-1] and sum(d) == sum(src_d) == 760, d
    for a, b in zip(f, src_f[::-1]):
        assert same(a, b), 'image différente de ajuster inversé'
    assert same(f[0], rest('chaud-80')), 'première image != rest-chaud-80'
    assert same(f[-1], rest('chaud-25')), 'dernière image != rest-chaud-25'


def preview(dest):
    a, ad = load(SRC)
    b, bd = load(OUT)
    sheet = []
    for x, y in zip(a, b):
        c = Image.new('RGB', (85 * 2 + 10, 85), (0, 0, 0))
        c.paste(x, (0, 0))
        c.paste(y, (95, 0))
        sheet.append(c)
    durs = [max(p, q) for p, q in zip(ad, bd)]
    sheet[0].save(dest, save_all=True, append_images=sheet[1:], duration=durs, loop=0,
                  disposal=1)
    print('aperçu', dest)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--check', action='store_true')
    ap.add_argument('--preview')
    args = ap.parse_args()
    if args.preview:
        preview(args.preview)
        return
    data = build()
    if args.check:
        if not OUT.exists():
            sys.exit('baisser.gif absent')
        verify(OUT)
        if OUT.read_bytes() != data:
            sys.exit('baisser.gif diffère du rendu régénéré')
        print('OK baisser.gif conforme')
        return
    OUT.write_bytes(data)
    verify(OUT)
    print('écrit', OUT)


if __name__ == '__main__':
    main()
