#!/usr/bin/env python3
"""Génère les transitions hdmi <-> headphones sans libellé incrusté
pour res/animated-icons/audio/output-switch.

Reprend exactement le rendu de anim-design/library/audio/gen.py (output-switch) :
85x85, fond noir opaque, glyphes blancs en glissement croisé (séparation 68 px,
EaseInOutCubic, 9 images, 40 ms/image, pas de boucle, disposal=1), point bleu
#2F7BFF en bas, sans aucun texte incrusté.
Première image = rest-<source>.png, dernière image = rest-<destination>.png.

Usage (depuis la racine du dépôt) :
  python3 tools/gen_audio_output_switch_hdmi.py          # écrit les 2 GIF
  python3 tools/gen_audio_output_switch_hdmi.py --check  # vérifie les 2 GIF
"""
import argparse
import math
import sys
from pathlib import Path

from PIL import Image, ImageChops, ImageDraw

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / 'res' / 'animated-icons' / 'audio' / 'output-switch'
N, SS, STEP = 85, 4, 40
BLACK = (0, 0, 0)
WHITE = (255, 255, 255)
BLUE = (47, 123, 255)
RED = (217, 54, 62)
TRACK = (58, 62, 70)
GRAY = (153, 153, 153)
PAIRS = (
    ('hdmi-to-headphones.gif', 'hdmi', 'headphones'),
    ('headphones-to-hdmi.gif', 'headphones', 'hdmi'),
)


def eio(t):
    return 4 * t ** 3 if t < 0.5 else 1 - (-2 * t + 2) ** 3 / 2


def lerp(a, b, t):
    return a + (b - a) * t


def blend(a, b, t):
    return tuple(round(lerp(x, y, t)) for x, y in zip(a, b))


def build_palette():
    colors = [BLACK, WHITE, BLUE, RED, TRACK, GRAY]
    for base, count in ((WHITE, 63), (BLUE, 63), (RED, 47), (TRACK, 31), (GRAY, 31)):
        for i in range(1, count + 1):
            colors.append(blend(BLACK, base, i / (count + 1)))
    colors = list(dict.fromkeys(colors))[:256]
    pal = Image.new('P', (1, 1))
    pal.putpalette([v for rgb in colors for v in rgb] + [0] * (768 - 3 * len(colors)))
    lut = {rgb: i for i, rgb in enumerate(colors)}
    return pal, lut


PALETTE, LUT = build_palette()


class Canvas:
    def __init__(self):
        self.im = Image.new('RGB', (N * SS, N * SS), BLACK)
        self.d = ImageDraw.Draw(self.im)

    def finish(self):
        raw = self.im.resize((N, N), Image.Resampling.LANCZOS)
        return raw.quantize(palette=PALETTE, dither=Image.Dither.NONE).convert('RGB')


def ellipse(c, x, y, r, color, outline=None, width=0):
    c.d.ellipse(
        [(x - r) * SS, (y - r) * SS, (x + r) * SS, (y + r) * SS],
        fill=color,
        outline=outline,
        width=round(width * SS),
    )


def line(c, points, width, color):
    pts = [(round(x * SS), round(y * SS)) for x, y in points]
    c.d.line(pts, fill=color, width=round(width * SS), joint='curve')
    for x, y in (points[0], points[-1]):
        ellipse(c, x, y, width / 2, color)


def box(c, x0, y0, x1, y1, radius, color=None, outline=None, width=0):
    c.d.rounded_rectangle(
        (x0 * SS, y0 * SS, x1 * SS, y1 * SS),
        radius=radius * SS,
        fill=color,
        outline=outline,
        width=round(width * SS),
    )


def arc(c, x, y, r, a, b, w, color):
    count = max(4, round(abs(b - a) / 3))
    pts = [
        (
            x + r * math.cos(math.radians(a + (b - a) * i / count)),
            y + r * math.sin(math.radians(a + (b - a) * i / count)),
        )
        for i in range(count + 1)
    ]
    line(c, pts, w, color)


def glyph(c, name, x=42.5, y=41, scale=1, color=WHITE):
    def p(dx, dy):
        return x + dx * scale, y + dy * scale

    def ln(pts, w=4.5):
        line(c, [p(*pt) for pt in pts], max(2, w * scale), color)

    def bx(a, b, d, e, r=3, fill=None, outline=None, w=0):
        box(c, *p(a, b), *p(d, e), r * scale, fill, outline, w * scale)

    if name == 'headphones':
        arc(c, *p(0, 0), 20 * scale, 184, 356, 5 * scale, color)
        bx(-24, 0, -15, 21, 4, color)
        bx(15, 0, 24, 21, 4, color)
    elif name == 'hdmi':
        bx(-27, -24, 27, 11, 4, outline=color, w=4)
        ln([(-10, 23), (10, 23)], 4)
        ln([(0, 12), (0, 22)], 4)
        for xx, top in ((-10, -9), (0, -15), (10, -7)):
            ln([(xx, top), (xx, -2)], 4)
    else:
        raise ValueError(f'unknown glyph: {name}')


def render_frame(src, dst, t):
    c = Canvas()
    if t < 1:
        glyph(c, src, x=42.5 - 68 * t, color=blend(WHITE, BLACK, t))
    if t > 0:
        glyph(c, dst, x=42.5 + 68 * (1 - t), color=blend(BLACK, WHITE, t))
    ellipse(c, 42.5, 75, 2.8, BLUE)
    return c.finish()


def shared_palette():
    with Image.open(OUT / 'rest-hdmi.png') as sample:
        pal = Image.new('P', (1, 1))
        raw = sample.getpalette()
        assert raw is not None, 'rest-hdmi.png must be paletted'
        pal.putpalette(raw)
        return pal


def build_frames(src, dst):
    pal = shared_palette()
    rest_src = Image.open(OUT / f'rest-{src}.png').convert('RGB')
    rest_dst = Image.open(OUT / f'rest-{dst}.png').convert('RGB')
    raw_frames = [render_frame(src, dst, eio(i / 8)) for i in range(9)]
    quantized = [im.quantize(palette=pal, dither=Image.Dither.NONE) for im in raw_frames]
    assert ImageChops.difference(quantized[0].convert('RGB'), rest_src).getbbox() is None, (
        src,
        dst,
        'start mismatch',
    )
    assert ImageChops.difference(quantized[-1].convert('RGB'), rest_dst).getbbox() is None, (
        src,
        dst,
        'end mismatch',
    )
    return quantized, rest_src, rest_dst


def check():
    for filename, src, dst in PAIRS:
        path = OUT / filename
        assert path.is_file(), f'missing {path}'
        expected_frames, rest_src, rest_dst = build_frames(src, dst)
        with Image.open(path) as gif:
            n_frames = getattr(gif, 'n_frames', 1)
            assert gif.size == (N, N), (path, gif.size)
            assert gif.info.get('loop') is None, (path, gif.info.get('loop'))
            assert n_frames == len(expected_frames), (path, n_frames)
            elapsed = 0
            for i in range(n_frames):
                gif.seek(i)
                disposal = getattr(gif, 'disposal_method', None)
                assert disposal == 1, (path, i, disposal)
                assert gif.info['duration'] == STEP, (path, i, gif.info['duration'])
                elapsed += gif.info['duration']
                diff = ImageChops.difference(gif.convert('RGB'), expected_frames[i].convert('RGB'))
                assert diff.getbbox() is None, (path, i, diff.getextrema())
            gif.seek(0)
            assert ImageChops.difference(gif.convert('RGB'), rest_src).getbbox() is None
            gif.seek(n_frames - 1)
            assert ImageChops.difference(gif.convert('RGB'), rest_dst).getbbox() is None
            assert elapsed == len(expected_frames) * STEP
    print(f'--check: {len(PAIRS)}/{len(PAIRS)} GIF validés')
    return 0


def generate():
    for filename, src, dst in PAIRS:
        frames, _, _ = build_frames(src, dst)
        path = OUT / filename
        frames[0].save(
            path,
            save_all=True,
            append_images=frames[1:],
            duration=[STEP] * len(frames),
            disposal=1,
            optimize=True,
        )
    return check()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true', help='vérifier sans réécrire')
    args = parser.parse_args()
    return check() if args.check else generate()


if __name__ == '__main__':
    sys.exit(main())
