"""Volumes (anneau ou barre) : la géométrie de l'anneau et de la barre est celle que lit NovyDeck."""
import math

from engine import A, S, back, clamp, hump, inout, mv, out, rise, rot, sc, win
from existing import icon


def speaker(g, p):
    kick = 1 + .1 * getattr(p, 'kick', 0) * abs(math.sin(p.t * 16))
    g.ph('speaker-simple-high', 0, tf=mv(30 * (1 - clamp(p.vol * 2)), 0) + ' ' + sc(kick, 60, 128))
    shift = 30 * (1 - clamp(p.vol * 2))
    for i, (d, start) in enumerate((('M184,102a34,34,0,0,1,0,52', .02), ('M214,76a72,72,0,0,1,0,104', .3))):
        k = win(p.vol, start, start + .2)
        push = 8 * getattr(p, 'kick', 0) * math.sin(p.t * 16 - i)
        g.path(d, op=k, tf=mv(shift + push - 14 * (1 - k)))


def faders(g, p):
    # Les trois curseurs suivent le niveau, chacun à son rythme.
    for i, (x, rest) in enumerate(((56, 152), (128, 88), (200, 168))):
        y = rest - 34 * getattr(p, 'kick', 0) * math.sin(p.t * 9 + i * 1.3) * hump(p.t)
        g.line(x, 40, x, max(40, y - 24))
        g.line(x, min(216, y + 24), x, 216)
        g.circle(x, y, 20, w=20)


def browser(g, p):
    g.ph('globe', 0, 2, 3)
    spin = 60 * inout(p.t) * (1 if getattr(p, 'kick', 0) else 0) if p.t else 0
    for i in range(6):
        a = (30 + 60 * i + spin) % 360
        if a < 89 or a > 271:
            x = 109 * math.sin(math.radians(a))
            g.path(f'M128,32C{128 + x:.1f},72,{128 + x:.1f},184,128,224', w=22)


def game(g, p):
    k = getattr(p, 'kick', 0)
    g.ph('game-controller', tf=rot(9 * k * math.sin(p.t * 18), 128, 140))


def voice(g, p):
    k = getattr(p, 'kick', 0)
    g.ph('discord-logo', 2, 3, 4, 5, tf=mv(0, -8 * k * abs(math.sin(p.t * 9))))
    for i, x in ((0, 92), (1, 164)):
        g.ph('discord-logo', i, tf=mv(0, -8 * k * abs(math.sin(p.t * 9))) + ' ' + sc(1, x, 140, 1 - .8 * hump(p.t, .3, .7) * (k > 0)))


def music(g, p):
    k = getattr(p, 'kick', 0)
    g.ph('music-notes', tf=mv(0, -12 * k * abs(math.sin(p.t * 9))) + ' ' + rot(9 * k * math.sin(p.t * 9), 128, 200))


def muted(draw):
    def wrapped(g, p):
        g.group(lambda: draw(g, p))
        g.slash(p.off)
    return wrapped


KICK = lambda u: hump(u) ** .7
SLIDE = dict(ring=(.02, .85, back), bar=(.02, .85, back), vol=(.05, .8))
ANIMS = {
    'raise': A(650, w=SLIDE, kick=KICK), 'lower': A(600, w=dict(ring=(.02, .85), bar=(.02, .85), vol=(.05, .8))),
    'mute': A(600, w=dict(off=(.1, .65), c=(.3, .65), ring_c=(.3, .65)), fx_x=lambda u: 9 * math.sin(30 * u) * hump(u, .1, .8)),
    'unmute': A(650, w=dict(off=(.02, .45), c=(.15, .5)), kick=lambda u: hump(u, .3, 1)),
    'from-zero': A(650, w=SLIDE, kick=KICK), 'to-max': A(800, w=SLIDE, kick=KICK, fx_sc=rise(.09, .2, .8)),
}
for app, draw, tile in (('app-generic', faders, 'orange'), ('app-browser', browser, 'blue'), ('app-game', game, 'violet'),
                        ('app-voice', voice, 'discord'), ('app-music', music, 'pink'), ('master-speaker', speaker, 'pink')):
    for shape in ('ring', 'bar') if app in ('app-generic', 'master-speaker') else ('ring',):
        states = {}
        for level in (0, 25, 50, 75, 100, 'muet'):
            value = .5 if level == 'muet' else level / 100
            quiet = level in (0, 'muet')
            states[str(level)] = S(c='dim' if quiet else 'ink', ring_c='dim' if quiet else 'ink', tile='grey' if quiet else tile,
                                   vol=value, off=float(level == 'muet'), **{shape: value})
        icon(f'audio/{app}-{shape}', states, ANIMS)(muted(draw))
