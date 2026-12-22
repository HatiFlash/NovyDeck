"""Moteur des icônes animées : pictogrammes Phosphor découpés en tracés, états et transitions.

Une icône est une fonction `draw(g, p)` : `p` porte les paramètres de l'état (couleur, tuile,
ouverture, niveau…). Une animation interpole ces paramètres entre deux états et y ajoute des
effets nuls aux deux bouts : la première et la dernière image sont donc exactement les faces
de repos. Chaque face est rendue en Monochrome et en style iOS par le même dessin.
"""
import io
import math
import re
from functools import lru_cache
from pathlib import Path
from types import SimpleNamespace

import resvg_py
from PIL import Image
from svgelements import Path as SvgPath

HERE = Path(__file__).resolve().parent
SIZE = 85
# Le moteur de NovyDeck échantillonne à 50 ms : plus court, il saute une image sur deux.
DELAY = 50

MONO = {
    'ink': (247, 249, 251), 'dim': (139, 144, 163), 'track': (44, 48, 56), 'bg': (8, 8, 9),
    'green': (52, 211, 153), 'red': (248, 113, 113), 'amber': (251, 191, 36),
    'blue': (59, 130, 246), 'sky': (56, 189, 248), 'purple': (168, 85, 247),
    'pink': (244, 114, 182), 'orange': (251, 146, 60),
}
TILES = {
    'grey': ((76, 76, 77), (43, 43, 45)), 'green': ((44, 156, 76), (18, 112, 45)),
    'orange': ((208, 116, 21), (168, 78, 0)), 'teal': ((41, 151, 172), (12, 107, 129)),
    'red': ((231, 69, 60), (195, 30, 22)), 'blue': ((31, 141, 252), (0, 94, 194)),
    'pink': ((240, 64, 101), (197, 26, 64)), 'discord': ((100, 112, 241), (64, 74, 212)),
    'purple': ((179, 89, 229), (133, 45, 194)), 'indigo': ((107, 105, 228), (64, 62, 193)),
    'mint': ((36, 156, 135), (9, 114, 95)), 'silver': ((132, 132, 136), (84, 84, 88)),
    'violet': ((133, 80, 232), (88, 37, 192)), 'gold': ((253, 215, 32), (238, 162, 0)),
    'spotify': ((36, 178, 92), (12, 128, 58)), 'twitch': ((152, 92, 246), (104, 48, 206)),
}
WHITE, DARK = (252, 253, 254), (34, 30, 22)


# --- Courbes ---

def clamp(x, a=0.0, b=1.0):
    return max(a, min(b, x))


def inout(u):
    u = clamp(u)
    return 4 * u ** 3 if u < .5 else 1 - (2 - 2 * u) ** 3 / 2


def out(u):
    return 1 - (1 - clamp(u)) ** 3


def back(u):
    """Arrivée avec un léger dépassement."""
    u = clamp(u) - 1
    return 1 + 2.4 * u ** 3 + 1.4 * u ** 2


def bounce(u):
    u = clamp(u)
    for a, b, c in ((0, 1 / 2.75, 0), (1 / 2.75, 2 / 2.75, .75), (2 / 2.75, 2.5 / 2.75, .9375)):
        if u < b:
            m = (a + b) / 2 if a else 0
            return 7.5625 * (u - m) ** 2 + c
    return 7.5625 * (u - 2.625 / 2.75) ** 2 + .984375


def win(u, a, b, ease=inout):
    """Progression de 0 à 1 entre les instants a et b."""
    return ease(clamp((u - a) / (b - a)))


def hump(u, a=0.0, b=1.0):
    """Monte puis redescend entre a et b ; nul dehors."""
    return math.sin(math.pi * clamp((u - a) / (b - a)))


# Effets : fonctions du temps nulles à 0 et 1 (à une période près).
def osc(amp, cycles=2.5):
    return lambda u: amp * math.sin(2 * math.pi * cycles * u) * (1 - u) ** 1.3


def rise(amp, a=0.0, b=1.0):
    return lambda u: amp * hump(u, a, b)


def turn(degrees, a=0.0, b=1.0):
    """Tour complet (ou multiple de la symétrie du dessin)."""
    return lambda u: degrees * win(u, a, b) if u < 1 else 0


# --- Transformations SVG, dans le repère 256 des pictogrammes ---

def rot(a, x=128, y=128):
    return f'rotate({a:.3f} {x} {y})'


def mv(x=0, y=0):
    return f'translate({x:.3f} {y:.3f})'


def sc(k, x=128, y=128, ky=None):
    ky = k if ky is None else ky
    # Une échelle nulle n'est pas inversible : la forme est alors invisible.
    k, ky = k if abs(k) > .002 else .002, ky if abs(ky) > .002 else .002
    return f'translate({x} {y}) scale({k:.4f} {ky:.4f}) translate({-x} {-y})'


# --- Pictogrammes ---

@lru_cache(None)
def parts(name):
    """Tracés d'un pictogramme : [(balise, est un trait)]."""
    text = (HERE / 'phosphor' / f'{name}.svg').read_text()
    found = []
    for tag in re.findall(r'<(?:path|line|circle|rect|polyline|polygon|ellipse)\b[^>]*/>', text):
        if 'width="256" height="256"' in tag:
            continue
        stroked = 'stroke="currentColor"' in tag
        tag = re.sub(r' (?:fill|stroke|stroke-linecap|stroke-linejoin|stroke-width)="[^"]*"', '', tag)
        found.append((tag[:-2], stroked))
    return found


@lru_cache(None)
def length(d):
    return SvgPath(d).length(error=1e-3)


def hexa(c):
    return '#%02x%02x%02x' % tuple(int(clamp(v, 0, 255) + .5) for v in c)


def blend(a, b, t):
    return tuple(x + (y - x) * t for x, y in zip(a, b))


class Face:
    """Une image en cours de dessin, dans un des deux styles."""

    def __init__(self, ios, p):
        self.ios, self.p = ios, p
        self.body, self.defs = [], []
        self.count = 0
        top, bottom, ink = p.tile
        self.tile, self.ink = (top, bottom), ink if ios else p.c

    def color(self, c):
        if c is None:
            return self.ink
        if isinstance(c, tuple):
            return self.ink if self.ios else c
        if c == 'ink':
            return self.ink
        if self.ios:
            return blend(self.ink, self.tile[1], .5) if c in ('dim', 'track') else self.ink
        return MONO[c]

    def _add(self, markup, tf, op, layer):
        if op <= .004:
            return
        attrs = (f' transform="{tf}"' if tf else '') + (f' opacity="{op:.3f}"' if op < .996 else '')
        layer.append(f'<g{attrs}>{markup}</g>' if attrs else markup)

    def path(self, d, c=None, w=24, tf='', op=1, trim=None, fill=None, layer=None, cap='round'):
        """Tracé libre ; `trim=(a, b)` n'en dessine qu'une portion."""
        dash = ''
        if trim is not None:
            a, b = clamp(trim[0]), clamp(trim[1])
            if b - a <= .002:
                return
            if (a, b) != (0, 1):
                total = length(d)
                dash = f' stroke-dasharray="0 {a * total:.2f} {(b - a) * total:.2f} {total * 2:.2f}"'
        stroke = f' stroke="{hexa(self.color(c))}" stroke-width="{w:.2f}"' if w else ''
        inside = hexa(self.color(fill)) if fill is not None else 'none'
        self._add(f'<path d="{d}" fill="{inside}"{stroke} stroke-linecap="{cap}"'
                  f' stroke-linejoin="round"{dash}/>', tf, op, self.body if layer is None else layer)

    def line(self, x1, y1, x2, y2, **kw):
        self.path(f'M{x1:.2f},{y1:.2f}L{x2:.2f},{y2:.2f}', **kw)

    def dot(self, x, y, r, c=None, tf='', op=1, layer=None):
        if r > .05:
            self._add(f'<circle cx="{x:.2f}" cy="{y:.2f}" r="{r:.2f}" fill="{hexa(self.color(c))}"/>',
                      tf, op, self.body if layer is None else layer)

    def circle(self, x, y, r, trim=None, **kw):
        r = max(r, .1)
        self.path(f'M{x:.2f},{y - r:.2f}A{r:.2f},{r:.2f},0,0,1,{x:.2f},{y + r:.2f}'
                  f'A{r:.2f},{r:.2f},0,0,1,{x:.2f},{y - r:.2f}' + ('' if trim else 'Z'), trim=trim, **kw)

    def rect(self, x, y, width, height, r=8, **kw):
        wide, tall = max(width, .1), max(height, .1)
        r = min(r, wide / 2, tall / 2)
        self.path(f'M{x + r:.2f},{y:.2f}H{x + wide - r:.2f}a{r:.2f},{r:.2f},0,0,1,{r:.2f},{r:.2f}'
                  f'V{y + tall - r:.2f}a{r:.2f},{r:.2f},0,0,1,{-r:.2f},{r:.2f}H{x + r:.2f}'
                  f'a{r:.2f},{r:.2f},0,0,1,{-r:.2f},{-r:.2f}V{y + r:.2f}'
                  f'a{r:.2f},{r:.2f},0,0,1,{r:.2f},{-r:.2f}Z', **kw)

    def ph(self, name, *which, c=None, w=24, tf='', op=1, trim=None, fill=None):
        """Tracés `which` d'un pictogramme Phosphor (tous par défaut)."""
        everything = parts(name)
        for index in which or range(len(everything)):
            tag, stroked = everything[index]
            color = hexa(self.color(c))
            if not stroked:
                self._add(f'{tag} fill="{color}"/>', tf, op, self.body)
                continue
            dash = ''
            if trim is not None:
                a, b = clamp(trim[0]), clamp(trim[1])
                if b - a <= .002:
                    continue
                if (a, b) != (0, 1):
                    total = shape_length(name, index)
                    dash = (f' stroke-dasharray="0 {a * total:.2f} {(b - a) * total:.2f}'
                            f' {total * 2:.2f}"')
            inside = hexa(self.color(fill)) if fill is not None else 'none'
            self._add(f'{tag} fill="{inside}" stroke="{color}" stroke-width="{w:.2f}"'
                      f' stroke-linecap="round" stroke-linejoin="round"{dash}/>', tf, op, self.body)

    def group(self, draw, tf='', op=1, clip=None):
        """Dessine à part puis transforme, estompe ou découpe l'ensemble."""
        saved, self.body = self.body, []
        draw()
        inner, self.body = ''.join(self.body), saved
        if clip:
            self.count += 1
            self.defs.append(f'<clipPath id="c{self.count}"><path d="{clip}"/></clipPath>')
            inner = f'<g clip-path="url(#c{self.count})">{inner}</g>'
        self._add(inner, tf, op, self.body)

    def cut(self, markup):
        """Efface une forme de tout ce qui est déjà dessiné."""
        self.count += 1
        self.defs.append(f'<mask id="m{self.count}" maskUnits="userSpaceOnUse" x="-256" y="-256"'
                         f' width="768" height="768"><rect x="-256" y="-256" width="768" height="768"'
                         f' fill="#fff"/>{markup}</mask>')
        self.body = [f'<g mask="url(#m{self.count})">{"".join(self.body)}</g>']

    def slash(self, k, c='red'):
        """Barre d'un état coupé, tirée de gauche à droite."""
        if k <= .01:
            return
        x, y = 44 + 168 * clamp(k), 40 + 176 * clamp(k)
        self.cut(f'<line x1="44" y1="40" x2="{x:.1f}" y2="{y:.1f}" stroke="#000" stroke-width="62"'
                 f' stroke-linecap="round"/>')
        self.line(44, 40, x, y, c=c)

    def sparks(self, k, x=128, y=128, near=70, far=118, n=8, c='ink', w=14, phase=0):
        """Éclats qui jaillissent d'un point ; rien pour k = 0 ou 1."""
        if not 0 < k < 1:
            return
        head, tail = near + (far - near) * out(k), near + (far - near) * out(clamp(k * 1.5 - .5))
        for i in range(n):
            a = 2 * math.pi * (i + phase) / n
            self.line(x + tail * math.cos(a), y + tail * math.sin(a), x + head * math.cos(a),
                      y + head * math.sin(a), c=c, w=w * (1 - k * .5), op=1 - k ** 3)

    def ripple(self, k, r0=50, r1=132, c='ink', x=128, y=128, w=12):
        if 0 < k < 1:
            self.circle(x, y, r0 + (r1 - r0) * out(k), c=c, w=w * (1 - k * .6), op=.8 * (1 - k))

    def svg(self):
        p, ios = self.p, self.ios
        out_, ring = [], p.ring
        track = hexa(self.color('track'))
        if ios:
            self.defs.append(f'<linearGradient id="t" x1="0" y1="0" x2="0" y2="1"><stop offset="0"'
                             f' stop-color="{hexa(self.tile[0])}"/><stop offset="1"'
                             f' stop-color="{hexa(self.tile[1])}"/></linearGradient>')
            out_.append('<rect x="3.5" y="3.5" width="78" height="78" rx="20" fill="url(#t)"/>')
        cy = 42.5
        if ring is not None:
            r, w = (29.3, 3.7) if ios else (35, 4.6)
            shade = ' stroke-opacity=".45"' if ios else ''
            out_.append(f'<circle cx="42.5" cy="42.5" r="{r}" fill="none" stroke="{track}"'
                        f' stroke-width="{w}"{shade} opacity="{p.ring_op:.3f}"/>')
            a = clamp(ring) * 2 * math.pi
            if a > .02:
                big, a = int(a > math.pi), min(a, 2 * math.pi - .002)
                out_.append(f'<path d="M42.5,{42.5 - r}A{r},{r},0,{big},1,{42.5 + r * math.sin(a):.3f},'
                            f'{42.5 - r * math.cos(a):.3f}" fill="none" stroke="{hexa(self.color(p.ring_c))}"'
                            f' stroke-width="{w}" stroke-linecap="round" opacity="{p.ring_op:.3f}"/>')
        if p.bar is not None:
            x, y, w, h = (17, 63.4, 51, 6.4) if ios else (12, 67.4, 61, 7.6)
            shade = ' fill-opacity=".45"' if ios else ''
            out_.append(f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{h / 2}" fill="{track}"{shade}/>')
            if p.bar > .01:
                out_.append(f'<rect x="{x}" y="{y}" width="{max(h, w * clamp(p.bar)):.2f}" height="{h}"'
                            f' rx="{h / 2}" fill="{hexa(self.color(p.ring_c))}"/>')
            cy = 36 if ios else 34
        full = .185 if ios else .292
        small = .125 if ios else .19
        k = full + (small - full) * (p.ring_op if ring is not None else 0)
        k = (.15 if ios else .22) if p.bar is not None else k
        k *= p.zoom * (1 + p.fx_sc)
        body = ''.join(self.body)
        if ios:
            self.defs.append('<clipPath id="tile"><rect x="3.5" y="3.5" width="78" height="78" rx="20"/></clipPath>')
            out_.append('<g clip-path="url(#tile)">')
        out_.append(f'<g transform="translate({42.5 + p.fx_x * k:.3f} {cy + p.fx_y * k:.3f})'
                    f' rotate({p.fx_rot:.3f}) scale({k:.5f}) translate(-128 -128)">{body}</g>' + ('</g>' if ios else ''))
        for color, text, k in p.badges:
            if k <= .02:
                continue
            x, y, r = (63, 21.5, 8.6) if ios else (67, 18, 10.4)
            r *= .84 if not text else 1
            fill = WHITE if ios else MONO[color]
            edge = hexa(self.tile[0] if ios else MONO['bg'])
            tint = blend(DARK, self.tile[1], .2) if ios else (8, 8, 9) if color in ('green', 'amber') else WHITE
            mark = ''
            if text == '✓':
                mark = (f'<path d="M{x - r * .42:.2f},{y + r * .05:.2f}l{r * .3:.2f},{r * .32:.2f}'
                        f'l{r * .56:.2f},{-r * .66:.2f}" fill="none" stroke="{hexa(tint)}"'
                        f' stroke-width="{r * .26:.2f}" stroke-linecap="round" stroke-linejoin="round"/>')
            elif text:
                size = r * (1.25 if len(text) == 1 else 1.05)
                mark = (f'<text x="{x}" y="{y + size * .365:.2f}" font-family="DejaVu Sans" font-weight="bold"'
                        f' font-size="{size:.2f}" text-anchor="middle" fill="{hexa(tint)}">{text}</text>')
            out_.append(f'<g transform="translate({x} {y}) scale({k:.4f}) translate({-x} {-y})">'
                        f'<circle cx="{x}" cy="{y}" r="{r:.2f}" fill="{hexa(fill)}" stroke="{edge}"'
                        f' stroke-width="1.6"/>{mark}</g>')
        if p.flash > .01:
            shape = '<rect x="3.5" y="3.5" width="78" height="78" rx="20"' if ios else '<rect width="85" height="85"'
            out_.append(f'{shape} fill="#fff" opacity="{p.flash:.3f}"/>')
        return (f'<svg xmlns="http://www.w3.org/2000/svg" width="85" height="85" viewBox="0 0 85 85">'
                f'<defs>{"".join(self.defs)}</defs><rect width="85" height="85" fill="{hexa(MONO["bg"])}"/>'
                f'{"".join(out_)}</svg>')


@lru_cache(None)
def shape_length(name, index):
    tag = parts(name)[index][0]
    get = lambda key, default=0.0: float((re.search(rf'\b{key}="([^"]*)"', tag) or [0, default])[1])
    if tag.startswith('<path'):
        return length(re.search(r'\bd="([^"]*)"', tag)[1])
    if tag.startswith('<line'):
        return math.hypot(get('x2') - get('x1'), get('y2') - get('y1'))
    if tag.startswith('<circle'):
        return 2 * math.pi * get('r')
    if tag.startswith('<rect'):
        return 2 * (get('width') + get('height')) - (8 - 2 * math.pi) * get('rx')
    points = [float(v) for v in re.findall(r'-?[\d.]+', re.search(r'points="([^"]*)"', tag)[1])]
    pairs = list(zip(points[::2], points[1::2]))
    if tag.startswith('<polygon'):
        pairs.append(pairs[0])
    return sum(math.dist(a, b) for a, b in zip(pairs, pairs[1:]))


# --- États et animations ---

DEFAULTS = dict(c='ink', tile='grey', ring=None, ring_c='ink', ring_op=1.0, bar=None, badge=None,
                flash=0.0, zoom=1.0, fx_x=0.0, fx_y=0.0, fx_rot=0.0, fx_sc=0.0)
COLORS = ('c', 'ring_c')


def S(**values):
    """État de repos d'une icône."""
    return {**DEFAULTS, **values}


def A(ms=650, w=None, **effects):
    """Transition : durée, fenêtres `w={paramètre: (début, fin, courbe)}` et effets ajoutés."""
    return SimpleNamespace(ms=ms, w=w or {}, effects=effects)


def resolve(a, b, u, anim, name):
    p = SimpleNamespace(t=u if 0 < u < 1 else 0.0, anim=name if 0 < u < 1 else None)
    windows = anim.w if anim else {}
    for key in {**a, **b}:
        x, y = a.get(key, DEFAULTS.get(key, 0.0)), b.get(key, DEFAULTS.get(key, 0.0))
        if key in COLORS:
            k = win(u, *windows.get('c', (.2, .65)))
            setattr(p, key, blend(MONO[x], MONO[y], k))
        elif key == 'tile':
            k = win(u, *windows.get('c', (.2, .65)))
            ink = [DARK if t == 'gold' else WHITE for t in (x, y)]
            top, bottom = (blend(m, n, k) for m, n in zip(TILES[x], TILES[y]))
            # L'encre bascule d'un coup : claire sur sombre ou l'inverse, elle reste lisible.
            p.tile = top, bottom, ink[k >= .5]
        elif key == 'badge':
            x, y = [(v, '') if isinstance(v, str) else v for v in (x, y)]
            if x == y:
                p.badges = [(*x, 1.0)] if x else []
            else:
                p.badges = ([(*x, 1 - win(u, 0, .35))] if x else []) + \
                           ([(*y, win(u, *windows.get('badge', (.5, .85)), back))] if y else [])
        elif x is None or y is None:
            setattr(p, key, y if u >= .5 else x)
        elif isinstance(x, (int, float)):
            setattr(p, f'{key}_ends', (x, y))
            k = 1.0 if u >= 1 else 0.0 if u <= 0 else win(u, *windows.get(key, (.1, .75)))
            setattr(p, key, x + (y - x) * k)
        else:
            setattr(p, key, y if u >= .5 else x)
    if anim and 0 < u < 1:
        for key, effect in anim.effects.items():
            if key == 'badge_pop':
                k = win(u, .3, .5, back) * (1 - win(u, .84, .98))
                p.badges = p.badges + [(*effect, k)]
            else:
                setattr(p, key, (getattr(p, key, 0.0) or 0.0) + effect(u))
    return p


def render(draw, p, ios):
    face = Face(ios, p)
    draw(face, p)
    png = resvg_py.svg_to_bytes(svg_string=face.svg(), font_family='DejaVu Sans')
    return Image.open(io.BytesIO(bytes(png))).convert('RGB')


def frames(draw, a, b, anim, name, ios):
    count = max(6, round(anim.ms / DELAY)) + 1
    return [render(draw, resolve(a, b, i / (count - 1), anim, name), ios) for i in range(count)]


def encode(images, path):
    """GIF à une seule lecture, chaque image entière avec sa propre palette : pas de bande ni de
    bord parasite pendant les changements de couleur."""
    indexed = [im.quantize(colors=255, method=Image.Quantize.MEDIANCUT, dither=Image.Dither.NONE)
               for im in images]
    indexed[0].save(path, save_all=True, append_images=indexed[1:], duration=DELAY, disposal=1,
                    optimize=True)
