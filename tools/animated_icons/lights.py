"""Ampoule connectée : allumage, niveau, couleur, indisponibilité."""
import math

from engine import A, S, back, clamp, hump, rise, sc, win
from existing import icon, linear


def level(value, color='amber', tile='gold'):
    return S(tile=tile, ring=value / 100, ring_c=color, ring_op=1, lit=1, off=0)


OFF = dict(ring=0, ring_op=0, lit=0, ring_c='amber')
WAVE = dict(wave=lambda u: win(u, .05, .7, linear), wave2=lambda u: win(u, .3, .97, linear))


@icon('lights/ampoule', {'eteinte': S(**OFF, off=0), 'chaud-25': level(25), 'chaud-60': level(60), 'chaud-80': level(80),
                         'chaud-100': level(100), 'bleu-60': level(60, 'blue', 'blue'),
                         'injoignable': S(**{**OFF, 'ring': .6}, c='dim', off=1), 'chaud-30': level(30)},
      dict(allumer=A(750, w=dict(ring_op=(0, .4), ring=(.15, .95), lit=(.12, .5, back), c=(.1, .4)), rays=lambda u: win(u, .3, .98, linear)),
           eteindre=A(600, w=dict(ring=(0, .7), ring_op=(.45, .95), lit=(.2, .8), c=(.4, .8))),
           ajuster=A(750, w=dict(ring=(.05, .9, back)), rays=lambda u: win(u, .25, .95, linear)),
           baisser=A(750, w=dict(ring=(.05, .9)), fx_sc=rise(-.08)),
           couleur=A(700, w=dict(c=(.15, .85), ring_c=(.15, .85)), fx_sc=rise(.12), **WAVE),
           indisponible=A(700, w=dict(off=(.3, .9), ring_op=(.1, .6), lit=(.1, .6), c=(.3, .7)), fx_rot=lambda u: 8 * math.sin(34 * u) * hump(u, 0, .7)),
           groupe=A(900, fx_sc=rise(.1, 0, .6), **WAVE),
           externe=A(600, w=dict(ring=(.05, .9, back)), **WAVE)))
def ampoule(g, p):
    if p.lit > .02:
        # Le globe se remplit de la couleur de la lampe.
        g.path('M128,40a64,64,0,0,1,64,64c0,34,-18,56,-40,76H104C82,160,64,138,64,104a64,64,0,0,1,64,-64Z', w=0, fill=p.ring_c,
               tf=sc(clamp(p.lit, 0, 1.1), 128, 108), op=clamp(p.lit) * (.3 if g.ios else 1))
    g.ph('lightbulb', 1)
    g.ph('lightbulb', 0)
    if g.ios:
        g.ph('lightbulb', 2, op=p.lit)
    g.sparks(getattr(p, 'rays', 0), 128, 104, 112, 160, 9, c='amber', w=13, phase=.75)
    for key in ('wave', 'wave2'):
        g.ripple(getattr(p, key, 0), 104, 170, c=p.ring_c, y=112)
    g.slash(p.off)
