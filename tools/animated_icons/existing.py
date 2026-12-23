"""Icônes déjà au catalogue : mêmes identifiants, états et transitions, animations refaites."""
import math

from engine import (A, S, back, bounce, clamp, hump, inout, mv, osc, out, rise, rot, sc, turn, win)

ICONS = {}


def icon(key, states, anims):
    # Un paramètre absent d'un état y vaut zéro.
    names = {name: 0 for state in states.values() for name in state}
    states = {name: {**names, **state} for name, state in states.items()}

    def register(draw):
        ICONS[key] = (draw, states, anims)
        return draw
    return register


def linear(u):
    return clamp(u)


# ---------------------------------------------------------------- Maison

@icon('home/plug', dict(off=S(c='dim', bolt=0), on=S(tile='green', bolt=1),
                        forte=S(tile='orange', bolt=1, hot=1, badge=('amber', '!'))),
      dict(allumer=A(800, fx_y=lambda u: -34 * hump(u, 0, .55) ** 1.0, w={'bolt': (.5, .8, back), 'c': (.45, .6)},
                     spark=lambda u: win(u, .5, .98, linear) if u < .98 else 0),
           eteindre=A(700, fx_y=rise(-26, .25, .95), w={'bolt': (0, .35), 'c': (.3, .6)}),
           conso=A(900, beat=rise(.5, 0, 1), fx_rot=osc(5, 5), w={'hot': (.2, .6)})))
def plug(g, p):
    g.ph('plug-charging', 0, 1, 2, 3, 4)
    if p.bolt > .02:
        beat = getattr(p, 'beat', 0) * abs(math.sin(p.t * math.pi * 5))
        g.ph('plug-charging', 5, c='amber' if p.hot > .5 else 'green', tf=sc(p.bolt * (1 + beat), 128, 132))
    g.sparks(getattr(p, 'spark', 0), 128, 128, 104, 146, 10, c='green', w=12)


def slats(g, x, top, bottom, width, count, c=None, w=16):
    for i in range(count):
        y = top + (bottom - top) * (i + 1) / count
        g.line(x + 14, y, x + width - 14, y, c=c, w=w)


@icon('home/shutter', dict(ferme=S(c='dim', open=0), mi=S(tile='teal', open=.5), ouvert=S(tile='teal', open=.86)),
      dict(ouvrir=A(1100, w={'open': (.02, .95)}), fermer=A(1100, w={'open': (.02, .9, bounce)}),
           **{'mi-course': A(800, w={'open': (.02, .95)})}))
def shutter(g, p):
    g.rect(40, 40, 176, 176, 10, w=20)
    low = 40 + 176 * (1 - p.open)
    if p.open > .02:
        g.line(128, low, 128, 216, w=14)
        g.line(50, low, 206, low, w=20)
    step = 29.3
    y = low - step
    while y > 48:
        g.line(50, y, 206, y, w=13)
        y -= step


def padlock(g, p):
    # L'anse se soulève et sa branche droite sort du corps.
    lift = 16 * p.open
    g.ph('lock', 2, tf=mv(0, -lift * .4 - getattr(p, 'hop', 0)) + ' ' + rot(-9 * p.open, 88, 88),
         trim=(0, 1 - .24 * p.open))
    g.ph('lock', 0)
    g.ph('lock', 1, tf=sc(1 + getattr(p, 'key', 0), 128, 152))


LOCKING = A(650, w={'open': (.05, .5, bounce), 'c': (.35, .6)}, fx_y=rise(12, .35, .7), key=rise(.7, .4, .9),
            fx_rot=lambda u: 5 * math.sin(14 * u) * hump(u, .45, .95))
UNLOCKING = A(650, w={'open': (.3, .75, back), 'c': (.3, .6)}, hop=rise(10, .25, .8), key=rise(.8, 0, .4),
              fx_rot=lambda u: 6 * math.sin(16 * u) * hump(u, 0, .4))
icon('home/lock', dict(verrouille=S(tile='teal', open=0), deverrouille=S(tile='green', open=1)),
     dict(deverrouiller=UNLOCKING, verrouiller=LOCKING))(padlock)
icon('system/lock', dict(verrouille=S(tile='blue', open=0), deverrouille=S(c='dim', open=1)),
     dict(lock=LOCKING, unlock=UNLOCKING))(padlock)


@icon('home/door', dict(fermee=S(c='dim', open=0), ouverte=S(tile='teal', open=1)),
      dict(ouvrir=A(800, w={'open': (.05, .95, back)}), fermer=A(700, w={'open': (.02, .7)}, fx_x=osc(5, 3))))
def door(g, p):
    g.line(24, 216, 232, 216)
    g.path('M56,216V48a8,8,0,0,1,8,-8H192a8,8,0,0,1,8,8V216')
    # Le battant pivote sur la gauche : il se raccourcit et son bord libre s'avance.
    edge, push = 200 - 78 * p.open, 26 * p.open
    if p.open > .03:
        g.path(f'M56,44L{edge:.1f},{44 + push:.1f}V{216 + push * .4:.1f}', op=clamp(p.open * 6))
    g.dot(edge - 38 + 12 * p.open, 132 + push * .5, 15)


@icon('home/garage', dict(ferme=S(c='dim', open=0), ouvert=S(tile='teal', open=1)),
      dict(ouvrir=A(1000, w={'open': (.02, .92)}, car=lambda u: 0), fermer=A(1000, w={'open': (.02, .9, bounce)})))
def garage(g, p):
    g.ph('garage', 0, 1)
    low = 216 - 96 * p.open
    g.path(f'M72,{low:.1f}V112H184V{low:.1f}', w=20)
    y = low
    while y > 124:
        g.line(72, y, 184, y, w=16, op=clamp((y - 118) / 14))
        y -= 34


@icon('home/gate', dict(ferme=S(c='dim', open=0), ouvert=S(tile='teal', open=1)),
      dict(ouvrir=A(1000, w={'open': (.05, .95)}), fermer=A(1000, w={'open': (.02, .75)}, fx_x=osc(4, 4))))
def gate(g, p):
    for side in (-1, 1):
        x = lambda v: 128 + side * v
        g.line(x(104), 48, x(104), 208)
        near = 12 + 52 * p.open
        g.path(f'M{x(100)},76H{x(near):.1f}V180H{x(100)}', w=20)
        g.line(x(near), 128, x(100), 128, w=18)


def thermometer(g, level, c=None, tilt=0):
    tf = rot(tilt)
    g.ph('thermometer-simple', 1, tf=tf)
    g.ph('thermometer-simple', 2, tf=tf, c=c)
    g.line(128, 172, 128, 172 - 110 * level, c=c, tf=tf, w=22)


def heat(g, k, c):
    for i, x in enumerate((-1, 1)):
        g.path(f'M{128 + x * 82},176q{16 * x},-24,0,-48t0,-48', c=c, w=14, trim=(clamp(k * 1.6 - .6), clamp(k * 1.6)),
               op=hump(k))


@icon('home/thermostat', dict(repos19=S(tile='teal', ring=.38, ring_c='blue', lv=.35, hot=0),
                              repos22=S(tile='teal', ring=.5, ring_c='blue', lv=.5, hot=0),
                              chauffe21=S(tile='orange', ring=.6, ring_c='amber', lv=.72, hot=1, badge='amber')),
      {'chauffe-on': A(1000, wave=lambda u: win(u, .25, .99, linear), w={'ring': (.1, .8), 'lv': (.1, .8)}),
       'chauffe-off': A(900, w={'ring': (.05, .8), 'lv': (.05, .8)}),
       'consigne': A(650, w={'ring': (.05, .8, back), 'lv': (.05, .8, back)}, fx_rot=osc(5, 1.5))})
def thermostat(g, p):
    thermometer(g, p.lv, 'amber' if p.hot > .5 else 'blue')
    heat(g, getattr(p, 'wave', 0), 'amber')


def warm(g, p):
    thermometer(g, p.lv, p.ring_c)


THERMO = dict(up=A(900, w={'ring': (.05, .85), 'lv': (.05, .85, back)}, fx_rot=osc(4, 3)),
              down=A(900, w={'ring': (.05, .85), 'lv': (.05, .85)}))
icon('home/thermo', dict(t21=S(tile='teal', ring=.42, ring_c='sky', lv=.35),
                         t29=S(tile='orange', ring=.8, ring_c='amber', lv=.85)),
     dict(monter=THERMO['up'], descendre=THERMO['down']))(warm)
icon('system/thermo', dict(froid=S(tile='mint', ring=.35, ring_c='sky', lv=.3),
                           chaud=S(tile='red', ring=.9, ring_c='red', lv=.95)),
     dict(heat=THERMO['up'], cool=THERMO['down']))(warm)


@icon('home/ac', dict(off=S(c='dim', on=0), froid=S(tile='teal', on=1)),
      dict(allumer=A(1100, flow=lambda u: u * 2 if u < 1 else 0, w={'on': (.1, .5), 'c': (.05, .3)}),
           eteindre=A(700, w={'on': (.05, .7)}, flow=lambda u: u if u < 1 else 0)))
def ac(g, p):
    # Éteint, l'appareil est seul : il descend au centre.
    g.group(lambda: ac_shape(g, p), tf=mv(0, 30 * (1 - p.on)))


def ac_shape(g, p):
    g.rect(24, 60, 208, 76, 14, w=20)
    g.line(64, 106, 192, 106, w=14)
    for i, x in enumerate((76, 128, 180)):
        shift = 9 * math.sin(2 * math.pi * (getattr(p, 'flow', 0) + i / 6)) if p.t else 0
        g.path(f'M{x},162q{12 + shift:.1f},14,0,28t0,28', c='sky', w=16, op=min(1, p.on * 2),
               trim=(0, clamp(p.on * 1.5 - i * .15)))


@icon('home/fan', dict(off=S(c='dim', a=0), vit1=S(tile='teal', a=0), vit3=S(tile='teal', a=0, wind=1)),
      dict(demarrer=A(1100, spin=lambda u: 480 * u * u * (1.6 - .6 * u) if u < 1 else 0),
           accelerer=A(1000, spin=lambda u: 960 * u if u < 1 else 0),
           arreter=A(1200, spin=lambda u: 720 * out(u) if u < 1 else 0)))
def fan(g, p):
    spin = getattr(p, 'spin', 0)
    g.ph('fan', 1, 2, 3, tf=rot(spin, 128, 128))
    g.ph('fan', 0)
    for i in range(3):
        a = spin + 120 * i + 10
        g.group(lambda: g.path('M128,16A112,112,0,0,1,184,31', w=11, c='sky'), tf=rot(a), op=p.wind * .9)


def person(g, p):
    g.ph('user', 0, tf=mv(0, -getattr(p, 'nod', 0)))
    g.ph('user', 1)
    g.ripple(getattr(p, 'wave', 0), 70, 150, c='green')


@icon('home/presence', dict(absent=S(c='dim', here=0), present=S(tile='green', here=1, badge='green')),
      dict(detecter=A(900, wave=lambda u: win(u, .02, .6, linear), wave2=lambda u: win(u, .25, .85, linear),
                      nod=rise(14, .35, .8), w={'here': (.3, .6)}),
           partir=A(700, fx_x=rise(30, .1, .9), w={'here': (.2, .6)})))
def presence(g, p):
    person(g, p)
    g.ripple(getattr(p, 'wave2', 0), 70, 150, c='green')


@icon('home/window', dict(fermee=S(c='dim', open=0), ouverte=S(tile='teal', open=1)),
      dict(ouvrir=A(800, w={'open': (.05, .85, back)}), fermer=A(700, w={'open': (.02, .7)}, fx_x=osc(4, 3))))
def window(g, p):
    g.rect(36, 40, 184, 176, 8, w=20)
    # Deux battants qui s'ouvrent vers l'extérieur depuis le milieu.
    gap, tilt = 58 * p.open, 20 * p.open
    for side in (-1, 1):
        x, hinge = 128 + side * gap, 128 + side * 92
        if p.open < .02 and side > 0:
            break
        g.path(f'M{hinge},44L{x:.1f},{44 + tilt:.1f}V{212 - tilt:.1f}L{hinge},212', w=16)
    g.line(40, 128, 128 - gap, 128, w=16)
    g.line(128 + gap, 128, 216, 128, w=16)


@icon('home/alarm', dict(desarmee=S(c='dim', chk=0, warn=0), armee=S(tile='green', chk=1, warn=0),
                         declenchee=S(tile='red', c='red', chk=0, warn=1)),
      dict(armer=A(750, w={'chk': (.35, .85, out), 'c': (.15, .45)}, fx_sc=rise(.1, .1, .6)),
           desarmer=A(600, w={'chk': (.05, .55)}),
           declencher=A(1100, w={'chk': (0, .2), 'warn': (.15, .4, back), 'c': (.05, .25)}, fx_rot=osc(16, 6),
                        wave=lambda u: win(u, .1, .6, linear), wave2=lambda u: win(u, .4, .95, linear)),
           couper=A(600, w={'warn': (.1, .5)})))
def alarm(g, p):
    g.ph('shield-check', 0)
    if p.chk > .02:
        g.ph('shield-check', 1, c='green', trim=(0, p.chk))
    if p.warn > .02:
        g.ph('shield-warning', 1, 2, c='red', tf=sc(p.warn, 128, 124))
    for k in ('wave', 'wave2'):
        g.ripple(getattr(p, k, 0), 96, 150, c='red')


@icon('home/vacuum', dict(**{'base': S(c='dim', on=0), 'en-cours': S(tile='teal', on=1, badge='green')}),
      dict(demarrer=A(1400, turnaround=lambda u: 360 * inout(u) if u < 1 else 0, dust=lambda u: u,
                      fx_x=lambda u: 34 * math.sin(4 * math.pi * u) * hump(u)),
           retour=A(1300, turnaround=lambda u: -360 * inout(u) if u < 1 else 0, fx_y=rise(-30))))
def vacuum(g, p):
    g.circle(128, 128, 96)
    a = getattr(p, 'turnaround', 0)
    g.path('M76,86A67,67,0,0,1,180,86', w=18, tf=rot(a))
    g.circle(128, 128, 24, w=20)
    if p.t and hasattr(p, 'dust'):
        for i in range(4):
            k = (p.dust * 2.5 + i / 4) % 1
            x, y = 128 + (1 - k) * 150 * math.cos(i * 1.7 + .6), 128 + (1 - k) * 150 * math.sin(i * 1.7 + .6)
            g.dot(x, y, 9 * hump(k), op=hump(k) * hump(p.t))


def video(g, p):
    g.ph('video-camera', 0)
    g.ph('video-camera', 1, tf=mv(getattr(p, 'lens', 0), 0))
    if getattr(p, 'live', 0) > .02:
        g.dot(96, 128, 17 * p.live, c='red')
    g.slash(p.off)


CUT = A(650, w={'off': (.1, .6, inout), 'c': (.35, .65)}, fx_rot=osc(6, 2.5))
UNCUT = A(650, w={'off': (.02, .5), 'c': (.2, .5)}, fx_sc=rise(.1, .35, .9))
icon('home/camera', dict(live=S(tile='teal', off=0, live=1), prive=S(c='dim', off=1, live=0)),
     {'mode-prive': CUT, 'mode-live': UNCUT})(video)
icon('comms/camera', dict(on=S(tile='green', off=0), off=S(tile='red', off=1)),
     dict(couper=CUT, allumer=UNCUT))(video)
icon('media/obs-vcam', dict(arretee=S(c='dim', off=1), active=S(tile='purple', off=0)),
     dict(start=UNCUT, stop=CUT))(video)

DROP = 'M208,144a80,80,0,0,1-160,0c0-57.92,51.68-108.56,72.68-126.77a11.7,11.7,0,0,1,14.64,0C156.32,35.44,208,86.08,208,144Z'


@icon('home/humidity', dict(h45=S(tile='teal', lv=.38), h70=S(tile='blue', lv=.68)),
      dict(monter=A(1000, slosh=lambda u: (1 - u), w={'lv': (.05, .85, back)}),
           descendre=A(1000, slosh=lambda u: (1 - u), w={'lv': (.05, .9)})))
def humidity(g, p):
    y = 224 - 190 * p.lv
    amp, phase = 12 * getattr(p, 'slosh', 0), p.t * 16
    points = ' '.join(f'L{x},{y + amp * math.sin(x / 26 + phase):.1f}' for x in range(40, 217, 8))
    g.group(lambda: g.path(f'M40,240{points}L216,240Z', w=0, fill='sky', op=.75 if g.ios else 1), clip=DROP)
    g.path(DROP, w=22)


@icon('home/scene', dict(repos=S(tile='teal')),
      dict(activer=A(900, star=turn(90, 0, .8), twinkle=lambda u: u, wave=lambda u: win(u, .05, .7, linear))))
def scene(g, p):
    g.ph('sparkle', 0, tf=rot(getattr(p, 'star', 0), 116, 140) + ' ' + sc(1 + .14 * hump(p.t), 116, 140))
    for index, (x, y), phase in (((1, 3), (176, 40), 0), ((2, 4), (224, 88), .5)):
        k = 1 - abs(math.sin(math.pi * (2 * p.t + phase))) * hump(p.t) if p.t else 1
        g.ph('sparkle', *index, tf=sc(k, x, y))
    g.ripple(getattr(p, 'wave', 0), 60, 140, c='amber')


# ---------------------------------------------------------------- Médias

def play_pause(g, p):
    m = p.m
    mix = lambda a, b: a + (b - a) * m
    # Phosphor cale le triangle à droite ; seul sur une touche, il paraît décentré.
    nudge = mv(mix(-14, 0))
    g.group(lambda: play_pause_shape(g, m, mix), tf=nudge)


def play_pause_shape(g, m, mix):
    # Le triangle se fend en deux moitiés qui deviennent les deux barres.
    a = (mix(72, 48), mix(40, 40)), (mix(150, 104), mix(88, 40)), (mix(150, 104), mix(168, 216)), (mix(72, 48), mix(216, 216))
    b = (mix(150, 152), mix(88, 40)), (mix(230, 208), mix(128, 40)), (mix(230, 208), mix(128, 216)), (mix(150, 152), mix(168, 216))
    d = lambda pts, order: 'M' + 'L'.join(f'{pts[i][0]:.1f},{pts[i][1]:.1f}' for i in order)
    if m < .02:
        g.ph('play')
        return
    if m > .98:
        g.ph('pause')
        return
    seam = clamp(m * 4)
    g.path(d(a, (1, 0, 3, 2)))
    g.path(d(b, (0, 1, 2, 3)))
    g.path(d(a, (1, 2)), op=seam)
    g.path(d(b, (0, 3)), op=seam)


MORPH = dict(m=(.05, .8, inout))
icon('media/play-pause', dict(lecture=S(tile='pink', m=0), pause=S(tile='pink', m=1)),
     {'to-pause': A(550, w=MORPH, fx_sc=rise(-.1, 0, .6)), 'to-play': A(550, w=MORPH, fx_sc=rise(.1, .3, 1))})(play_pause)
icon('creative/debug-pause', dict(execution=S(tile='indigo', m=0), pause=S(c='amber', tile='orange', m=1)),
     dict(pause=A(550, w=MORPH), reprise=A(550, w=MORPH, fx_x=rise(18, .4, 1))))(play_pause)


def slide_through(g, draw, k, direction, reach=210):
    """Le dessin sort d'un côté pendant que son double entre de l'autre."""
    x = reach * k * direction
    g.group(draw, tf=mv(x), op=1 - clamp(abs(k) * 1.5 - .4))
    if k > 0:
        g.group(draw, tf=mv(x - reach * direction), op=clamp(k * 1.6 - .3))


def skipper(name, direction):
    def draw(g, p):
        k = getattr(p, 'go', 0)
        slide_through(g, lambda: g.ph(name, 1), k, direction, 150)
        g.ph(name, 0, tf=mv(direction * 20 * hump(p.t, .15, .6) if k else 0))
    return draw


SKIP = dict(skip=A(600, go=lambda u: inout(u) if u < 1 else 0), disable=A(450, fx_sc=rise(-.1)), enable=A(450, fx_sc=rise(.1)))
icon('media/next', dict(actif=S(tile='pink'), inactif=S(c='dim')), SKIP)(skipper('skip-forward', 1))
icon('media/previous', dict(actif=S(tile='pink'), inactif=S(c='dim')), SKIP)(skipper('skip-back', -1))


@icon('media/track', dict(lecture=S(tile='pink'), pause=S(c='dim')),
      {'next-track': A(700, go=lambda u: inout(u) if u < 1 else 0), 'prev-track': A(700, go=lambda u: -inout(u) if u < 1 else 0),
       'to-pause': A(500, fx_y=rise(14)), 'to-play': A(800, dance=lambda u: hump(u))})
def track(g, p):
    k = getattr(p, 'go', 0)
    sway = getattr(p, 'dance', 0) * math.sin(p.t * 20)
    notes = lambda: g.ph('music-notes', tf=rot(9 * sway, 128, 200) + ' ' + mv(0, -10 * abs(sway)))
    slide_through(g, notes, abs(k), 1 if k < 0 else -1, 230)


def flip(g, first, second, k):
    """Retourne la face comme une pièce ; jamais d'image vide."""
    wide = max(.24, abs(math.cos(math.pi * k)))
    g.group(first if k < .5 else second, tf=sc(wide, ky=1 + .06 * math.sin(math.pi * k)))


def swap(g, first, second, k):
    """Passage de relais : l'ancien appareil s'écarte en rapetissant, le nouveau surgit avec un rebond."""
    gone, here = clamp(k / .5), clamp((k - .22) / .78)
    if gone < 1:
        u = gone ** 2
        g.group(first, tf=mv(-96 * u, 10 * u) + ' ' + rot(-22 * u) + ' ' + sc(1 - .62 * u), op=1 - gone ** 3)
    if here > 0:
        u = back(here)
        g.group(second, tf=mv(104 * (1 - u), -8 * (1 - u)) + ' ' + rot(24 * (1 - u)) + ' ' + sc(.38 + .62 * u), op=clamp(here * 3.2))


def fly(g, draw, k, dx, dy, reach=270):
    """Traverse la touche : le dessin sort d'un côté et revient par l'autre."""
    g.group(draw, tf=mv(dx * reach * k, dy * reach * k), op=clamp((1 - k) * 6))
    if k > 0:
        g.group(draw, tf=mv(dx * reach * (k - 1), dy * reach * (k - 1)), op=clamp(k * 6))


def pulse(k, u):
    """Fait battre une opacité pendant l'animation, sans saut aux deux bouts."""
    return 1 - (1 - k) * clamp(u * 6) * clamp((1 - u) * 6)


def soundbar(g):
    g.rect(16, 92, 224, 72, 30, w=22)
    for x in (72, 128, 184):
        g.dot(x, 128, 13)


OUTPUTS = {
    'headphones': lambda g: g.ph('headphones'), 'speakers': lambda g: g.ph('speaker-hifi'),
    'hdmi': lambda g: g.ph('monitor'), 'bluetooth': lambda g: g.ph('bluetooth'), 'soundbar': soundbar,
}


def two_faces(first, second):
    return lambda g, p: swap(g, lambda: OUTPUTS[first](g), lambda: OUTPUTS[second](g), p.m)


FLIP = A(600, w=dict(m=(.02, .95, inout)))
SWAP = A(650, w=dict(m=(0, 1, linear)))
icon('media/audio-output', {'haut-parleur': S(tile='orange', m=0), 'casque': S(tile='orange', m=1)},
     {'to-headphones': SWAP, 'to-speaker': SWAP})(two_faces('speakers', 'headphones'))


@icon('audio/output-switch', {k: S(tile='orange', which=float(i)) for i, k in enumerate(OUTPUTS)},
      {k: A(650, w=dict(which=(0, 1, linear))) for k in
       ('to-speakers to-headphones to-hdmi hdmi-to-speakers hdmi-to-headphones headphones-to-hdmi to-bluetooth '
        'bluetooth-to-headphones to-soundbar soundbar-to-hdmi cycle-headphones cycle-speakers cycle-hdmi '
        'cycle-bluetooth cycle-soundbar').split()})
def output_switch(g, p):
    faces = list(OUTPUTS.values())
    a, b = p.which_ends if p.t else (p.which, p.which)
    k = (p.which - a) / (b - a) if a != b else 0
    swap(g, lambda: faces[int(a)](g), lambda: faces[int(b)](g), k)


def output(kind):
    def draw(g, p):
        OUTPUTS[kind](g)
        for key in ('wave', 'wave2'):
            g.ripple(getattr(p, key, 0), 90, 150, c='green')
    return draw


for name, kind in (('headphones', 'headphones'), ('speakers', 'speakers'), ('hdmi', 'hdmi'), ('bluetooth', 'bluetooth'),
                   ('soundbar', 'soundbar')):
    icon(f'audio/output-{name}', dict(disponible=S(c='dim'), selectionne=S(tile='orange', badge=('green', '✓'))),
         dict(select=A(750, wave=lambda u: win(u, 0, .6, linear), wave2=lambda u: win(u, .25, .85, linear),
                       fx_sc=rise(.09, .1, .6)), deselect=A(500, fx_sc=rise(-.08))))(output(kind))


@icon('audio/input-switch', dict(**{'casque': S(tile='orange', m=0), 'usb-studio': S(tile='orange', m=1)}),
      {'to-studio': SWAP, 'to-headset': SWAP})
def input_switch(g, p):
    def studio():
        g.rect(80, 24, 96, 128, 48, w=22)
        for y in (72, 108):
            g.line(88, y, 168, y, w=14)
        g.line(128, 156, 128, 214)
        g.line(80, 216, 176, 216)
    swap(g, lambda: g.ph('microphone'), studio, p.m)


@icon('audio/disconnected', dict(connecte=S(tile='orange', gap=0, off=0), indisponible=S(c='dim', gap=1, off=1)),
      dict(lost=A(750, w=dict(gap=(.02, .45, back), off=(.4, .9)), fx_rot=osc(5, 3)),
           restored=A(750, w=dict(gap=(.25, .65), off=(0, .35)), spark=lambda u: win(u, .6, .99, linear))))
def disconnected(g, p):
    d = 24 * p.gap
    g.ph('plugs', 0, 1, 2, 6, 7, tf=mv(-d + 22 * (1 - p.gap), d - 22 * (1 - p.gap)))
    g.ph('plugs', 3, 4, 5, 8, 9, tf=mv(d - 22 * (1 - p.gap), -d + 22 * (1 - p.gap)))
    g.sparks(getattr(p, 'spark', 0), 128, 128, 62, 104, 8, c='amber')
    g.slash(p.off)


def mic(g, p):
    level = getattr(p, 'level', 0)
    if level:
        fill = .5 + .5 * math.sin(p.t * 26) * math.sin(p.t * 9 + 1)
        y = 168 - 110 * clamp(fill * hump(p.t) * 1.2)
        g.group(lambda: g.path(f'M88,{y:.1f}H168V180H88Z', w=0, fill='green'),
                clip='M128,24a40,40,0,0,1,40,40v64a40,40,0,0,1-80,0V64a40,40,0,0,1,40-40Z')
    g.ph('microphone')
    talk = getattr(p, 'talk', 0)
    if talk:
        for i, side in enumerate((-1, 1)):
            for j in range(2):
                k = (talk * 1.8 + j * .5) % 1
                g.path(f'M{128 + side * (70 + 40 * k):.1f},{66 - 14 * k:.1f}a80,80,0,0,{int(side > 0)},0,{60 + 28 * k:.1f}',
                       c='green', w=13, op=hump(k) * hump(p.t))
    g.slash(p.off)


for key, tile, on, off, names in (
        ('media/mic', 'orange', 'actif', 'muet', ('mute', 'unmute')),
        ('media/discord-mute', 'discord', 'actif', 'muet', ('mute', 'unmute')),
        ('comms/micmute', 'green', 'actif', 'muet', ('couper', 'reactiver'))):
    anims = {names[0]: CUT, names[1]: UNCUT}
    if key == 'media/mic':
        anims['level'] = A(1200, level=lambda u: 1)
    icon(key, {on: S(tile=tile, off=0), off: S(tile='red', off=1)}, anims)(mic)
icon('gaming/ptt', dict(muet=S(c='dim', off=1), parle=S(tile='violet', off=0)),
     dict(parler=A(1000, w=dict(off=(.02, .35)), talk=lambda u: u), relacher=CUT))(mic)


@icon('media/discord-deafen', dict(actif=S(tile='discord', off=0), sourdine=S(tile='red', off=1)),
      dict(deafen=CUT, undeafen=UNCUT))
def deafen(g, p):
    g.ph('headphones')
    g.slash(p.off)


@icon('media/discord-voice', {'hors-vocal': S(c='dim'), 'en-vocal': S(tile='discord', badge='green')},
      dict(join=A(900, wave=lambda u: win(u, 0, .6, linear), wave2=lambda u: win(u, .3, .9, linear), wink=rise(1, .4, .75)),
           leave=A(600, fx_y=rise(12), wink=rise(1, .1, .5))))
def discord_voice(g, p):
    g.ph('discord-logo', 2, 3, 4, 5)
    for index, x in ((0, 92), (1, 164)):
        g.ph('discord-logo', index, tf=sc(1, x, 140, 1 - .85 * getattr(p, 'wink', 0)))
    g.ripple(getattr(p, 'wave', 0), 100, 150, c='green')
    g.ripple(getattr(p, 'wave2', 0), 100, 150, c='green')


def record(g, p):
    g.circle(128, 128, 96)
    g.circle(128, 128, 48 * (1 - p.on) + 8, op=clamp(1 - p.on * 1.6))
    beat = 1 + .16 * getattr(p, 'beat', 0) * math.sin(p.t * 19)
    g.dot(128, 128, 54 * clamp(p.on, 0, 1.2) * beat * (1 - p.hold), c='red')
    if p.hold > .02:
        for x in (104, 152):
            g.line(x, 128 - 34 * p.hold, x, 128 + 34 * p.hold, c='amber')
    g.ripple(getattr(p, 'wave', 0), 96, 142, c='red')


START = A(900, w=dict(on=(.1, .55, back), c=(.1, .4)), wave=lambda u: win(u, .35, .98, linear), beat=lambda u: hump(u, .5, 1))
STOP = A(600, w=dict(on=(.05, .6)), fx_sc=rise(-.08))
REC = dict(on=1, hold=0, tile='red')
icon('media/obs-rec', dict(arret=S(c='dim', on=0, hold=0), enregistrement=S(**REC)), dict(start=START, stop=STOP))(record)
icon('gaming/record', dict(arret=S(c='dim', on=0, hold=0), enregistre=S(**REC)), dict(demarrer=START, arreter=STOP))(record)
icon('comms/meetrec', dict(arret=S(c='dim', on=0, hold=0), enregistre=S(**REC), pause=S(on=1, hold=1, tile='orange')),
     dict(demarrer=START, pause=A(550), reprendre=A(550), arreter=STOP))(record)
icon('creative/breakpoint', dict(aucun=S(c='dim', on=0, hold=0), pose=S(tile='red', on=1, hold=0),
                                 atteint=S(tile='red', on=1, hold=0, badge=('amber', '!'))),
     dict(poser=A(600, w=dict(on=(.05, .7, bounce)), fx_y=lambda u: -18 * hump(u, 0, .4)),
          atteindre=A(800, fx_rot=osc(12, 4), wave=lambda u: win(u, .02, .7, linear)), retirer=STOP))(record)


@icon('media/obs-live', {'hors-ligne': S(c='dim', on=0), 'en-direct': S(tile='red', on=1)},
      {'go-live': A(1100, air=lambda u: u, w=dict(on=(.05, .4))), 'end-live': A(600)})
def live(g, p):
    g.circle(128, 128, 24, op=1 - p.on)
    g.dot(128, 128, 36 * p.on * (1 + .18 * math.sin(p.t * 19) * hump(p.t)), c='red')
    air = getattr(p, 'air', None)
    for index, step in ((2, 0), (3, 0), (1, .28), (4, .28)):
        # Les ondes partent du centre, l'une après l'autre, deux fois.
        k = 1 if air is None else pulse(max(.2, hump((air * 2 - step) % 1, 0, .8)), p.t)
        g.ph('broadcast', index, op=k)


def carousel(g, p, frame):
    ends = p.pos_ends if p.t else (p.pos, p.pos)
    a, b = ends
    go = getattr(p, 'go', 0)
    if go:
        # Sans numéro connu : l'image s'en va, la suivante prend sa place.
        frame(-inout(go))
        frame(1 - inout(go))
        return
    if a == b:
        frame(0)
        return
    k, way = (p.pos - a) / (b - a), 1 if b > a else -1
    frame(-way * k)
    frame(way * (1 - k))


@icon('media/obs-scene', {**{f'scene-{n}': S(tile='purple', pos=float(n), badge=('purple', str(n))) for n in (1, 2, 3)},
                          'repos': S(tile='purple')},
      {'changer': A(700, go=lambda u: u), 'to-2': A(650, w=dict(pos=(0, .85))), 'to-3': A(650, w=dict(pos=(0, .85))), 'to-1': A(650, w=dict(pos=(0, .85)))})
def obs_scene(g, p):
    def frame(x):
        g.rect(128 - 60 + 168 * x, 52, 120, 152, 8, op=1 - .75 * clamp(abs(x)))
    g.group(lambda: carousel(g, p, frame), clip='M44,0H212V256H44Z')
    g.ph('slideshow', 1, 2)


@icon('media/obs-source', dict(visible=S(tile='purple', off=0), masquee=S(c='dim', off=1)),
      dict(hide=A(700, w=dict(off=(.35, .9)), blink=rise(1, 0, .45)), show=A(700, w=dict(off=(0, .4)), blink=rise(1, .35, .8))))
def obs_source(g, p):
    lid = 1 - .9 * getattr(p, 'blink', 0)
    g.ph('eye', 0, tf=sc(1, ky=max(.25, lid)))
    g.ph('eye', 1, tf=sc(1, ky=max(.05, lid)), op=clamp(lid * 2))
    g.slash(p.off)


@icon('media/obs-replay', dict(actif=S(tile='purple'), inactif=S(c='dim')),
      dict(saved=A(1000, back=turn(-360, 0, .7), hand=lambda u: -720 * win(u, 0, .7) if u < 1 else 0, badge_pop=('green', '✓')),
           disable=A(450, fx_sc=rise(-.08)), enable=A(600, back=turn(-360))))
def replay(g, p):
    g.ph('clock-counter-clockwise', 1, 2, tf=rot(getattr(p, 'back', 0)))
    g.ph('clock-counter-clockwise', 0, tf=rot(getattr(p, 'hand', getattr(p, 'back', 0))))


def snapshot(g, p):
    g.ph('camera', 0)
    k = getattr(p, 'iris', 0)
    g.circle(128, 132, 36 - 25 * k)
    if k > .4:
        g.dot(128, 132, 24 * (k - .4))


SNAP = A(750, iris=rise(1, .05, .55), fx_sc=rise(-.07, 0, .4), flash=lambda u: .92 * hump(u, .22, .72) ** 2, fx_y=rise(8, .1, .5))
icon('media/screenshot', dict(repos=S(tile='blue')), dict(capture=SNAP))(snapshot)
icon('gaming/capture', dict(repos=S(tile='violet')), dict(capturer=SNAP))(snapshot)


@icon('media/clip', dict(repos=S(tile='purple')),
      dict(saved=A(1000, arm=lambda u: -24 * hump(u, 0, .42) if u < .21 else -24 * (1 - bounce(clamp((u - .21) / .25))),
                   spark=lambda u: win(u, .32, .8, linear) if u < .8 else 0, badge_pop=('green', '✓'))))
def clip_saved(g, p):
    g.ph('film-slate', 0)
    g.ph('film-slate', 1, 2, 3, tf=rot(getattr(p, 'arm', 0), 40, 108))
    k = getattr(p, 'spark', 0)
    if 0 < k < 1:
        g.sparks(k, 214, 78, 14, 48, 6, w=11)


# ---------------------------------------------------------------- Système

def sky(g, p):
    """Le soleil se couche d'un côté pendant que la lune se lève de l'autre."""
    a = 64 * p.night
    def sun():
        k = 1 - .5 * hump(p.night)
        g.ph('sun', 1)
        g.ph('sun', 0, 2, 3, 4, 5, 6, 7, 8, tf=rot(90 * p.night), op=k)
    if p.night < .99:
        g.group(sun, tf=rot(-a, 128, 330), op=1 - clamp(p.night * 1.3 - .3))
    if p.night > .01:
        g.group(lambda: g.ph('moon'), tf=rot(64 - a, 128, 330), op=clamp(p.night * 1.3))


DUSK = dict(night=(.03, .92, inout), c=(.3, .7))
icon('system/sleep', dict(eveille=S(tile='blue', night=0), veille=S(c='dim', night=1)),
     dict(sleep=A(900, w=DUSK), wake=A(900, w=DUSK)))(sky)
icon('system/theme', dict(sombre=S(tile='indigo', night=1), clair=S(tile='indigo', night=0)),
     {'to-light': A(900, w=DUSK), 'to-dark': A(900, w=DUSK)})(sky)


@icon('system/power', dict(repos=S(c='red', tile='red')),
      {'hold-confirm': A(1000, k=lambda u: win(u, .02, .7, linear) * (1 - win(u, .86, .99)), pulse=rise(1, .68, 1)),
       'hold-cancel': A(600, k=lambda u: .6 * hump(u), pulse=lambda u: 0)})
def power(g, p):
    k = getattr(p, 'k', 0)
    size = 1 - .22 * clamp(k * 4) + .12 * getattr(p, 'pulse', 0)
    g.ph('power', tf=sc(size))
    if k > .01:
        g.circle(128, 128, 118, c='track', w=13, op=clamp(k * 5))
        g.circle(128, 128, 118, c='red', w=13, trim=(0, k))


@icon('system/restart', dict(repos=S(tile='blue')), {'hold-spin': A(1000, spin=turn(720))})
def restart(g, p):
    a = getattr(p, 'spin', 0)
    g.ph('arrows-clockwise', tf=rot(a) + ' ' + sc(1 - .1 * hump(p.t)))


@icon('system/brightness', dict(basse=S(c='dim', lv=0), haute=S(tile='indigo', lv=1)),
      dict(up=A(850, w=dict(lv=(.05, .85, back)), spin=turn(45)), down=A(850, w=dict(lv=(.05, .85)), spin=turn(-45))))
def brightness(g, p):
    g.circle(128, 128, 40 + 8 * p.lv, fill=None)
    for i in range(8):
        a = math.radians(45 * i + getattr(p, 'spin', 0))
        r, n = 84 + 4 * p.lv, 4 + 20 * max(p.lv, 0)
        g.line(128 + r * math.cos(a), 128 + r * math.sin(a), 128 + (r + n) * math.cos(a), 128 + (r + n) * math.sin(a))


@icon('system/wifi', dict(connecte=S(tile='blue', off=0, lv=3), faible=S(c='amber', tile='orange', off=0, lv=1),
                          deconnecte=S(c='dim', off=1, lv=3)),
      {'connect': A(1100, w=dict(off=(0, .3), c=(.2, .5)), scan=lambda u: win(u, .25, 1, linear)),
       'disconnect': A(700, w=dict(off=(.2, .8), c=(.4, .7))), 'signal-drop': A(700, w=dict(lv=(.1, .8))),
       'scan': A(1200, scan=lambda u: u)})
def wifi(g, p):
    scan = getattr(p, 'scan', None)
    g.ph('wifi-high', 0)
    for level, index in enumerate((3, 2, 1), 1):
        k = .28 + .72 * clamp(p.lv - level + 1)
        if scan is not None and 0 < scan < 1:
            k = pulse(max(.3, hump((scan * 2) % 1, .1 * level, .1 * level + .75)), scan)
        g.ph('wifi-high', index, op=k)
    g.slash(p.off)


def needle(g, a, c=None):
    g.ph('gauge', 0, 1, 3, 4)
    g.ph('gauge', 2, tf=rot(a, 104, 200), c=c)


@icon('system/netspeed', dict(repos=S(tile='blue')),
      dict(rate=A(1100, a=lambda u: 46 * hump(u, .35, 1) + 5 * math.sin(40 * u) * hump(u, .4, .9) - 52 * hump(u, 0, .4))))
def netspeed(g, p):
    needle(g, getattr(p, 'a', 0))
    if p.t:
        for i in range(3):
            k = (p.t * 2.4 + i / 3) % 1
            g.line(252 - 250 * k, 28 + 9 * i, 226 - 250 * k, 28 + 9 * i, w=9, op=hump(k) * hump(p.t) * .8)


@icon('system/battery', dict(normale=S(tile='green', lv=.62, bolt=0), charge=S(c='green', tile='green', lv=1, bolt=1),
                             faible=S(c='red', tile='red', lv=.16, bolt=0)),
      dict(plug=A(1100, w=dict(lv=(.1, .75), bolt=(.6, .95, back))), unplug=A(700, w=dict(bolt=(0, .35), lv=(.3, .9))),
           drain=A(1000, w=dict(lv=(.02, .7)), fx_rot=lambda u: 9 * math.sin(44 * u) * hump(u, .6, 1))))
def battery(g, p):
    g.ph('battery-medium', 0, 3)
    x = 52
    g.rect(x, 92, max(16, 124 * p.lv), 72, 6, w=0, fill='ink')
    if p.bolt > .02:
        d = 'M124,72L92,132H124L108,184L148,120H116Z'
        g.cut(f'<path d="{d}" transform="{sc(p.bolt, 118, 128)}" fill="#000" stroke="#000" stroke-width="6"/>')


def ram(g):
    g.rect(28, 68, 200, 88, 8, w=20)
    for x in (68, 128, 188):
        g.rect(x - 14, 96, 28, 34, 3, w=13)
    for x in range(52, 212, 38):
        g.line(x, 162, x, 194, w=14)


def cpu_chip(g, p):
    g.ph('cpu', 1)
    g.ph('cpu', 0, tf=sc(1 + .2 * hump(p.t) * abs(math.sin(p.t * 15)), 128, 128))
    for i in range(2, 10):
        k = 1 if not p.t else 1 - .8 * hump((p.t * 2.5 + i * .37) % 1) * hump(p.t)
        g.ph('cpu', i, op=k)


def gpu_card(g, p):
    g.line(24, 44, 24, 212, w=18)
    g.rect(24, 64, 212, 112, 8, w=18)
    g.line(72, 184, 72, 208, w=16)
    g.line(116, 184, 116, 208, w=16)
    spin = 540 * inout(p.t) if p.t else 0
    for x in (84, 176):
        g.circle(x, 120, 33, w=12)
        for i in range(4):
            a = math.radians(spin + 90 * i + 45)
            g.line(x, 120, x + 24 * math.cos(a), 120 + 24 * math.sin(a), w=11)


def ram_stick(g, p):
    g.rect(24, 72, 208, 84, 8, w=20)
    for i, x in enumerate((72, 128, 184)):
        k = hump((p.t * 2.2 - i * .18) % 1) * hump(p.t) if p.t else 0
        g.rect(x - 14, 98, 28, 32, 3, w=13)
        if k > .02:
            g.rect(x - 14, 98, 28, 32, 3, w=0, fill='green', op=k)
    for x in (48, 88, 128, 168, 208):
        g.line(x, 164, x, 190, w=14)


def gauge_icon(draw):
    def wrapped(g, p):
        k = getattr(p, 'k', 0)
        shown = clamp(hump(p.t) * 4) if p.t else 0
        g.group(lambda: draw(g, p), tf=sc(1 - .34 * shown))
        if shown:
            hot = p.anim == 'overload'
            g.circle(128, 128, 118, c='track', w=15, op=shown)
            g.circle(128, 128, 118, c='red' if hot else 'green', w=15, trim=(0, k), op=shown)
    return wrapped


for name, draw in (('cpu', cpu_chip), ('gpu', gpu_card), ('ram', ram_stick)):
    icon(f'system/{name}', dict(repos=S(tile='mint')),
         dict(gauge=A(1200, k=lambda u: .68 * win(u, .08, .55, back) * (1 - win(u, .75, .98))),
              overload=A(1300, k=lambda u: win(u, .08, .5) * (1 - win(u, .8, .98)),
                         fx_rot=lambda u: 7 * math.sin(60 * u) * hump(u, .4, .85))))(gauge_icon(draw))


@icon('system/clipboard', dict(repos=S(tile='indigo')),
      dict(copied=A(1100, write=lambda u: u, badge_pop=('green', '✓'), fx_y=rise(-10, 0, .3))))
def clipboard(g, p):
    g.ph('clipboard-text', 2)
    g.ph('clipboard-text', 3, tf=mv(0, -12 * hump(p.t, 0, .3)))
    for index, start in ((1, .12), (0, .34)):
        g.ph('clipboard-text', index, trim=None if not p.t else (0, win(p.t, start, start + .24)))


@icon('system/timer', dict(repos=S(tile='indigo')),
      dict(countdown=A(1600, sand=lambda u: u), chrono=A(1200, hand=lambda u: 1)))
def timer(g, p):
    if p.anim == 'chrono':
        # Le sablier laisse place au chronomètre, qui fait un tour.
        k = win(p.t, 0, .2) * (1 - win(p.t, .82, 1))
        flip(g, lambda: g.ph('hourglass'), lambda: watch(g, 360 * win(p.t, .15, .85)), k)
        return
    u = p.t
    a = 180 * win(u, .74, .98) if u else 0
    def glass():
        k = win(u, .05, .72, linear)
        top, bottom = 'M88,52H168V74L128,112L88,74Z', 'M88,204H168V182L128,144L88,182Z'
        if u:
            g.group(lambda: g.path(f'M60,{52 + 58 * k:.1f}H196V128H60Z', w=0, fill='amber'), clip=top)
            g.group(lambda: g.path(f'M60,{204 - 54 * k:.1f}H196V210H60Z', w=0, fill='amber'), clip=bottom)
            g.line(128, 112, 128, 196, c='amber', w=7, op=hump(u, 0, .74))
        g.ph('hourglass')
    g.group(glass, tf=rot(a))


def watch(g, angle):
    g.ph('timer', 0, 2)
    g.ph('timer', 1, tf=rot(angle, 128, 128))


@icon('system/pomodoro', dict(inactif=S(c='dim', ring=0, ring_op=0, a=0), focus=S(tile='red', ring=.75, ring_c='red', a=0),
                              pause=S(tile='green', ring=.25, ring_c='green', a=0)),
      dict(start=A(1000, hand=lambda u: 360 * inout(u) if u < 1 else 0, w=dict(ring=(.1, .95), ring_op=(0, .3))),
           session=A(1300, hand=lambda u: 360 * u if u < 1 else 0, w=dict(ring=(.05, .85), c=(.6, .9)))))
def pomodoro(g, p):
    g.circle(128, 140, 84)
    g.path('M128,52C132,30,152,22,170,26M128,52C116,34,100,32,88,38', c='green', w=18)
    g.line(128, 140, 128, 96, tf=rot(getattr(p, 'hand', 0), 128, 140), w=20)
    g.line(128, 140, 158, 140, tf=rot(getattr(p, 'hand', 0) / 12 if p.t else 0, 128, 140), w=20)


@icon('system/dnd', dict(actives=S(c='dim', w=1), npd=S(c='red', tile='red', w=1)),
      {'dnd-on': A(750, fx_sc=rise(.12, .25, .8)), 'dnd-off': A(600, fx_rot=osc(10, 2))})
def dnd(g, p):
    g.ph('minus-circle', 1)
    k = 1 if p.anim != 'dnd-on' else win(p.t, .3, .75, back)
    g.line(128 - 40 * k, 128, 128 + 40 * k, 128)


@icon('system/launch', dict(repos=S(tile='blue')), dict(launch=A(1000, go=lambda u: u)))
def launch(g, p):
    for i, (x, y) in enumerate(((76, 76), (180, 76), (180, 180), (76, 180))):
        index = (0, 1, 3, 2)[i]
        k = hump(p.t, .08 + .16 * i, .42 + .16 * i) if p.t else 0
        g.ph('squares-four', index, tf=rot(90 * win(p.t, .08 + .16 * i, .42 + .16 * i) if p.t else 0, x, y) + ' ' + sc(1 + .22 * k, x, y))


def travel(name, dx, reach=150):
    def draw(g, p):
        slide_through(g, lambda: g.ph(name), getattr(p, 'go', 0), dx, reach)
    return draw


GO = dict(navigate=A(800, go=lambda u: inout(u) if u < 1 else 0))
icon('system/page-previous', dict(repos=S(tile='silver')), GO)(travel('caret-left', -1))
icon('system/page-next', dict(repos=S(tile='silver')), GO)(travel('caret-right', 1))
icon('system/folder-back', dict(repos=S(tile='silver')), GO)(travel('arrow-left', -1, 220))


@icon('system/folder', dict(ferme=S(tile='silver', open=0), ouvert=S(tile='silver', open=1)),
      dict(open=A(700, w=dict(open=(.05, .8, back)), sheet=rise(1, .2, .9)), close=A(600, w=dict(open=(.05, .7)))))
def folder(g, p):
    o = p.open
    k = getattr(p, 'sheet', 0)
    if k > .02:
        g.path(f'M84,112V{104 - 54 * k:.1f}H172V112', w=16, op=clamp(k * 2))
    # Dos du dossier, puis rabat avant qui bascule vers l'avant.
    g.path(f'M32,208V64a8,8,0,0,1,8-8H93.33a8,8,0,0,1,4.8,1.6L128,80H{216 - 16 * o:.1f}a8,8,0,0,1,8,8V{88 + 24 * o:.1f}')
    left, right, top = 32 + 32 * o, 224 + 20 * o, 80 + 32 * o
    g.path(f'M32,208L{left:.1f},{top:.1f}H{right:.1f}L{224 - 16 * o:.1f},208Z', op=1 if o > .02 else 0)
    if o <= .02:
        g.path('M32,80H224V200a8,8,0,0,1-8,8H40a8,8,0,0,1-8-8Z')


@icon('system/browser', dict(repos=S(tile='blue')), dict(navigate=A(1200, spin=turn(360))))
def globe(g, p):
    g.ph('globe', 0, 2, 3)
    for i in range(6):
        a = (30 + 60 * i + getattr(p, 'spin', 0)) % 360
        # Seuls les méridiens de la face visible sont dessinés.
        if not (a < 89 or a > 271):
            continue
        x = 82 * math.sin(math.radians(a))
        g.path(f'M128,32C{128 + x * 1.33:.1f},72,{128 + x * 1.33:.1f},184,128,224', w=22)


@icon('system/calc', dict(repos=S(tile='indigo')), dict(compute=A(1200, type=lambda u: u)))
def calc(g, p):
    g.ph('calculator', 0)
    g.line(92, 76, 164, 76, trim=None if not p.t else (0, max(.02, win(p.t, .08, .8, linear))))
    for i, (x, y) in enumerate(((104, 128), (152, 176), (152, 128), (104, 176))):
        k = hump(p.t, .06 + .18 * i, .28 + .18 * i) if p.t else 0
        g.dot(x, y, 16 + 10 * k, c='green' if k > .3 else None)


def bolt(g, p):
    g.ph('lightning', tf=mv(0, -70 * (1 - win(p.t, 0, .22, linear)) if p.anim in ('send', 'activer') and p.t < .22 and p.t else 0))
    g.sparks(getattr(p, 'spark', 0), 128, 128, 84, 134, 10, c='amber', w=12)


STRIKE = dict(spark=lambda u: win(u, .2, .8, linear) if u < .8 else 0, fx_rot=lambda u: 10 * math.sin(38 * u) * hump(u, .2, .8),
              fx_sc=rise(.14, .18, .6))
icon('system/macro', dict(repos=S(tile='indigo')), dict(send=A(850, **STRIKE)))(bolt)
icon('gaming/gamemode', dict(off=S(c='dim'), on=S(tile='violet', badge='green')),
     dict(activer=A(900, **STRIKE), desactiver=A(500, fx_sc=rise(-.1))))(bolt)


@icon('system/desktops', {**{f'bureau{n}': S(tile='blue', pos=float(n), badge=('blue', str(n))) for n in (1, 2, 3)},
                          'repos': S(tile='blue')},
      {'changer': A(700, go=lambda u: u), **{k: A(650, w=dict(pos=(0, .85))) for k in ('next', 'prev', 'jump', 'wrap')}})
def desktops(g, p):
    def page(x):
        g.group(lambda: g.ph('app-window', 1, 2), tf=mv(190 * x), op=1 - clamp(abs(x)))
        if p.t:
            g.line(76, 150, 180, 150, tf=mv(190 * x), w=16, op=hump(p.t) * (1 - clamp(abs(x))))
    g.group(lambda: carousel(g, p, page), clip='M40,40H216V216H40Z')
    g.ph('app-window', 0)


@icon('system/display', {**{f'ecran{n}': S(tile='blue', pos=float(n), badge=('blue', str(n))) for n in (1, 2)},
                         'repos': S(tile='blue')},
      {'changer': A(700, go=lambda u: u), 'to-screen2': A(700, w=dict(pos=(0, .85))), 'to-screen1': A(700, w=dict(pos=(0, .85)))})
def display(g, p):
    g.group(lambda: carousel(g, p, lambda x: g.group(lambda: g.ph('monitor'), tf=mv(250 * x), op=1 - .6 * clamp(abs(x)))))
