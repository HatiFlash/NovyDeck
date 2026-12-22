"""Suite des icônes déjà au catalogue : jeu, communication, création et volumes."""
import math

from engine import (A, S, back, bounce, clamp, hump, inout, mv, osc, out, rise, rot, sc, turn, win)
from existing import FLIP, carousel, flip, fly, icon, linear, needle, pulse


# ---------------------------------------------------------------- Jeu

@icon('gaming/gamepad', {'deconnectee': S(c='dim', off=1), 'connectee': S(tile='violet', off=0, badge='green'),
                         'batterie-faible': S(tile='orange', off=0, badge=('amber', '!'))},
      dict(connecter=A(900, w=dict(off=(.02, .35), c=(.1, .4)), press=lambda u: 1, fx_rot=lambda u: 6 * math.sin(50 * u) * hump(u, .3, .7)),
           deconnecter=A(650, w=dict(off=(.1, .6)), fx_rot=osc(6, 2.5)),
           batterie=A(800, fx_rot=osc(8, 3))))
def gamepad(g, p):
    k = p.t if getattr(p, 'press', 0) else 0
    g.ph('game-controller', 0, 4)
    g.ph('game-controller', 2, 3, tf=rot(18 * math.sin(k * 25) * hump(k), 92, 108))
    g.ph('game-controller', 1, tf=mv(0, 7 * abs(math.sin(k * 16)) * hump(k)))
    g.slash(p.off)


@icon('gaming/launch', dict(pret=S(tile='violet', sent=0), lance=S(tile='violet', sent=0, badge='green')),
      dict(lancer=A(1100, fly=lambda u: u), quitter=A(500, fx_y=rise(14))))
def rocket(g, p):
    u = getattr(p, 'fly', 0)
    # Vibre, part en haut à droite puis revient par le bas.
    d = -14 * hump(u, 0, .3)
    shake = 4 * math.sin(90 * u) * hump(u, 0, .4)
    def body():
        g.ph('rocket-launch', 0, 1, 2)
        k = 1 + .5 * abs(math.sin(u * 45)) * hump(u) if u else 1
        g.ph('rocket-launch', 3, c='amber', tf=sc(k, 92, 164))
    g.group(lambda: fly(g, body, win(u, .24, .92) if u else 0, 1, -1), tf=mv(d + shake, -d + shake))


@icon('gaming/fps', dict(f60=S(tile='violet', a=0), f144=S(c='green', tile='green', a=42), f24=S(c='red', tile='red', a=-72)),
      dict(monter=A(900, w=dict(a=(.05, .85, back)), jit=lambda u: 3 * math.sin(50 * u) * hump(u, .5, 1)),
           chute=A(900, w=dict(a=(.05, .7, bounce)), fx_rot=osc(6, 4))))
def fps(g, p):
    needle(g, p.a + getattr(p, 'jit', 0))


@icon('gaming/ping', dict(bon=S(c='green', tile='green', lv=5), moyen=S(c='amber', tile='orange', lv=3), mauvais=S(c='red', tile='red', lv=1)),
      dict(degrader=A(700, w=dict(lv=(.05, .85))), effondrer=A(750, w=dict(lv=(.05, .8)), fx_rot=osc(6, 4)),
           retablir=A(900, w=dict(lv=(.05, .9)), pop=lambda u: 1)))
def ping(g, p):
    for i in range(5):
        x, h = 40 + 44 * i, 24 + 38 * i
        k = clamp(p.lv - i)
        jump = 14 * hump(k) if getattr(p, 'pop', 0) else 0
        g.line(x, 208, x, 208 - h, c='dim')
        if k > .02:
            g.line(x, 208, x, 208 - max(1, (h + jump) * k), op=1)


@icon('gaming/trophy', dict(verrouille=S(c='dim', on=0), debloque=S(c='amber', tile='gold', on=1)),
      dict(debloquer=A(1300, fx_y=lambda u: -26 * hump(u, .1, .6) - 8 * hump(u, .6, .85), w=dict(c=(.25, .5), on=(.3, .6)),
                       fx_rot=osc(9, 3), spark=lambda u: win(u, .3, .75, linear) if u < .75 else 0,
                       spark2=lambda u: win(u, .5, .97, linear))))
def trophy(g, p):
    g.ph('trophy')
    g.sparks(getattr(p, 'spark', 0), 128, 104, 86, 140, 10, c='amber', w=12)
    g.sparks(getattr(p, 'spark2', 0), 128, 104, 90, 150, 10, c='ink', w=9, phase=.5)


@icon('gaming/status', {'en-ligne': S(c='green', tile='green', v=0), 'absent': S(c='amber', tile='orange', v=1),
                        'dnd': S(c='red', tile='red', v=2)},
      dict(absent=A(700, w=dict(v=(.05, .9, inout))), dnd=A(700, w=dict(v=(.05, .9, inout))),
           retour=A(800, w=dict(v=(.05, .8, inout)), wave=lambda u: win(u, .45, 1, linear))))
def status(g, p):
    a, b = p.v_ends if p.t else (p.v, p.v)
    k = (p.v - a) / (b - a) if a != b else 0
    def face(v):
        g.dot(128, 128, 92)
        if v == 1:
            g.cut('<circle cx="72" cy="88" r="76" fill="#000"/>')
        elif v == 2:
            g.cut('<line x1="88" y1="128" x2="168" y2="128" stroke="#000" stroke-width="30" stroke-linecap="round"/>')
    def isolated(v, tf):
        keep, g.body = g.body, []
        face(v)
        inner, g.body = ''.join(g.body), keep
        g._add(inner, tf, 1, g.body)
    if k < .5:
        isolated(int(a), sc(max(.24, math.cos(math.pi * k)), ky=1))
    else:
        isolated(int(b), sc(max(.24, -math.cos(math.pi * k)), ky=1))
    g.ripple(getattr(p, 'wave', 0), 92, 140, c='green')


@icon('gaming/overlay', dict(off=S(c='dim', on=0), on=S(tile='violet', on=1)),
      dict(afficher=A(800, w=dict(on=(.05, .9))), masquer=A(600, w=dict(on=(.05, .8)))))
def overlay(g, p):
    g.path('M96,40H216V160', trim=None)
    g.rect(40, 88, 128, 128, 8)
    for i, w in enumerate((64, 40, 56)):
        k = clamp(p.on * 2 - i * .4)
        g.line(72, 124 + 28 * i, 72 + w, 124 + 28 * i, c='green', w=15, trim=(0, out(k)))


@icon('gaming/rgb', {f'p{i + 1}': S(tile='violet', h=float(i), badge=('purple', str(i + 1))) for i in range(3)},
      {k: A(900, w=dict(h=(0, .95, linear)), wave=lambda u: u) for k in ('p1-vers-p2', 'p2-vers-p3', 'p3-vers-p1')})
def rgb(g, p):
    g.ph('keyboard', 0, w=20)
    colors = ((168, 85, 247), (56, 189, 248), (52, 211, 153), (251, 191, 36), (248, 113, 113))
    a, b = p.h_ends if p.t else (p.h, p.h)
    n = 0
    for y, keys in ((104, (68, 98, 128, 158, 188)), (132, (68, 98, 128, 158, 188)), (160, (68, (98, 158), 188))):
        for key in keys:
            x0, x1 = key if isinstance(key, tuple) else (key, key)
            k = win(p.t, .02 + (x0 - 60) / 128 * .55, .3 + (x0 - 60) / 128 * .55) if p.t else 1
            wave = hump(k) if p.t else 0
            c = colors[(n + int(b if k > .5 else a)) % 5]
            g.line(x0, y - 9 * wave, x1, y - 9 * wave, w=17 + 4 * wave, c=None if g.ios else c, op=(.55 + .45 * wave if p.t else .85) if g.ios else 1)
            if not g.ios:
                g.body[-1] = g.body[-1].replace('stroke="%s"' % ('#%02x%02x%02x' % tuple(int(v + .5) for v in g.p.c)), 'stroke="#%02x%02x%02x"' % c)
            n += 1


@icon('gaming/crosshair', dict(libre=S(c='dim', on=0), verrouille=S(c='red', tile='red', on=1)),
      dict(verrouiller=A(800, spin=turn(180, 0, .7), zoomer=lambda u: .28 * hump(u, 0, .6), w=dict(on=(.45, .8, back), c=(.3, .6)),
                         wave=lambda u: win(u, .6, 1, linear)),
           liberer=A(600, spin=turn(-90), w=dict(on=(.05, .5)))))
def crosshair(g, p):
    g.ph('crosshair', 0, 1, 2, 3, 4, tf=rot(getattr(p, 'spin', 0)) + ' ' + sc(1 + getattr(p, 'zoomer', 0)))
    g.circle(128, 128, 32 * (1 - p.on) + .1, op=1 - p.on)
    g.dot(128, 128, 30 * p.on)
    g.ripple(getattr(p, 'wave', 0), 40, 110, c='red')


@icon('gaming/victory', dict(partie=S(c='dim'), victoire=S(c='amber', tile='gold')),
      dict(gagner=A(1300, drop=lambda u: -150 * (1 - win(u, 0, .4, bounce)) if u else 0, w=dict(c=(0, .2)),
                   gems=lambda u: u, spark=lambda u: win(u, .3, .85, linear))))
def crown(g, p):
    g.ph('crown-simple', tf=mv(0, getattr(p, 'drop', 0)))
    for i, (x, y) in enumerate(((16, 88), (128, 40), (240, 88))):
        k = hump(p.t, .4 + .13 * i, .7 + .13 * i) if p.t else 0
        g.dot(x, y, 26 * k, c='amber')
    g.sparks(getattr(p, 'spark', 0), 128, 128, 92, 150, 12, c='amber', w=11)


@icon('gaming/endgame', {'en-cours': S(tile='violet', on=0), 'terminee': S(c='dim', on=1)},
      dict(terminer=A(1100, flap=lambda u: u, w=dict(on=(.1, .5), c=(.5, .9))), rejouer=A(900, flap=lambda u: u, fx_rot=osc(6, 2))))
def endgame(g, p):
    amp, phase = 14 * hump(p.t), 26 * p.t
    y = lambda x, base: base + 14 * math.sin((x - 40) / 28) + amp * math.sin((x - 40) / 30 - phase) * (x - 40) / 176
    xs = range(40, 217, 8)
    top = ' '.join(f'L{x},{y(x, 58):.1f}' for x in xs)
    low = ' '.join(f'L{x},{y(x, 160):.1f}' for x in reversed(xs))
    d = f'M40,{y(40, 58):.1f}{top}{low}Z'
    def checks():
        for i in range(4):
            for j in range(3):
                if (i + j) % 2 == 0:
                    x0, x1 = 40 + 44 * i, 84 + 44 * i
                    g.path(f'M{x0},{y(x0, 58 + 34 * j):.1f}L{x1},{y(x1, 58 + 34 * j):.1f}V{y(x1, 92 + 34 * j):.1f}L{x0},{y(x0, 92 + 34 * j):.1f}Z', w=0, fill='ink')
    if p.on > .02:
        g.group(checks, op=p.on)
    g.path(d, w=20)
    g.line(40, 48, 40, 224)


# ---------------------------------------------------------------- Communication

@icon('comms/call', {'libre': S(tile='green', st=0), 'entrant': S(c='green', tile='green', st=0, badge='green'),
                     'en-appel': S(tile='red', st=1)},
      dict(sonner=A(1200, fx_rot=lambda u: 13 * math.sin(48 * u) * (hump(u, 0, .42) + hump(u, .5, .95)), tone=lambda u: u),
           decrocher=A(800, w=dict(st=(.1, .75, back), c=(.2, .5))), raccrocher=A(700, w=dict(st=(.05, .8)), fx_y=rise(12))))
def call(g, p):
    # Combiné levé pour décrocher, à plat pour raccrocher.
    g.group(lambda: g.ph('phone'), tf=rot(135 * p.st))
    u = getattr(p, 'tone', 0)
    if u:
        for i, index in enumerate((2, 1)):
            g.ph('phone-call', index, op=hump((u * 2 - .16 * i) % 1) * hump(u) ** .5, c='green')


@icon('comms/share', dict(off=S(c='dim', on=0), on=S(tile='green', on=1, badge='green')),
      dict(partager=A(1100, air=lambda u: u, w=dict(on=(.05, .4))), arreter=A(600, w=dict(on=(.05, .7)))))
def share(g, p):
    g.ph('screencast', 0)
    for i, index in enumerate((3, 2, 1)):
        k = .45 + .55 * p.on
        if hasattr(p, 'air') and p.t:
            k = pulse(max(.2, hump((p.air * 2 - .16 * i) % 1, 0, .85)), p.air)
        g.ph('screencast', index, op=k)


@icon('comms/hand', dict(baissee=S(c='dim', up=0), levee=S(c='amber', tile='gold', up=1)),
      dict(lever=A(1100, wave=lambda u: 17 * math.sin(30 * u) * hump(u, .2, 1), fx_y=lambda u: 60 * (1 - win(u, 0, .3, back)) * (u > 0)),
           baisser=A(600, fx_y=rise(40))))
def hand(g, p):
    g.ph('hand', tf=rot(getattr(p, 'wave', 0), 128, 220))


@icon('comms/mail', {'lu': S(c='dim', open=1), 'nouveau': S(tile='blue', open=0, badge=('red', '1')),
                     'envoye': S(tile='green', open=0, badge=('green', '✓'))},
      dict(recevoir=A(1000, w=dict(open=(.35, .7), c=(.2, .5)), letter=lambda u: 1, fx_y=lambda u: -12 * hump(u, .65, .95)),
           lire=A(900, w=dict(open=(.05, .5)), out_=lambda u: 1),
           envoyer=A(1100, w=dict(open=(.02, .3)), fly=lambda u: u)))
def mail(g, p):
    def envelope():
        o = p.open
        # Le rabat bascule du haut fermé vers le haut ouvert.
        tip = 146 - 142 * o
        g.path('M32,72V200a8,8,0,0,0,8,8H216a8,8,0,0,0,8-8V72')
        letter = p.t if hasattr(p, 'letter') else 1 - p.t if hasattr(p, 'out_') and p.t else 0
        if letter and o > .1:
            g.group(lambda: g.rect(72, 72 - 90 * (1 - win(letter, .02, .5)), 112, 96, 6, w=16), clip='M0,-60H256V130L128,190L0,130Z', op=clamp(o * 2) * clamp(letter * 6))
        g.path(f'M32,72L128,{tip:.1f}L224,72')
        if o > .02:
            g.path(f'M32,84L{128 - 24 * o:.1f},{146}H{128 + 24 * o:.1f}L224,84', op=o)
        elif True:
            g.path('M32,72H224')
    if hasattr(p, 'fly') and p.t:
        u = p.fly
        k = win(u, .28, .95)
        for i in range(3):
            g.line(-30, 90 + 40 * i, 20 + 10 * i, 90 + 40 * i, w=12, op=hump(u, .3, .6), tf=mv(60 * k))
        fly(g, envelope, k, 1, 0)
        return
    envelope()


@icon('comms/chat', dict(aucun=S(c='dim', n=0), trois=S(tile='green', n=1, badge=('red', '3')), douze=S(tile='green', n=2, badge=('red', '12'))),
      dict(recevoir=A(1200, typing=lambda u: u, fx_sc=lambda u: -.2 * (1 - win(u, 0, .25, back)) * (u > 0)),
           compteur=A(900, typing=lambda u: u, fx_rot=osc(6, 3)), **{'tout-lire': A(600, fx_sc=rise(-.1))}))
def chat(g, p):
    g.ph('chat-dots', 0)
    for i in range(3):
        k = getattr(p, 'typing', 0)
        lift = 18 * max(0, math.sin(2 * math.pi * (k * 2.2 - i * .16))) * hump(k)
        g.dot(80 + 40 * i + 8, 124 - lift, 15)


def bell_swing(g, p):
    a = getattr(p, 'swing', 0)
    g.ph('bell', 1, tf=rot(a, 128, 24))
    g.ph('bell', 0, tf=rot(a * .35, 128, 24) + ' ' + mv(-a * 1.1, 0))
    k = getattr(p, 'waves', 0)
    if k:
        g.ph('bell-ringing', 1, 2, op=k, tf=sc(1.06, 128, 110), c='amber')
    if getattr(p, 'off', 0):
        g.slash(p.off)


SWING = dict(swing=lambda u: 24 * math.sin(2 * math.pi * 3.5 * u) * (1 - u), waves=lambda u: abs(math.sin(22 * u)) * hump(u, 0, .75))
icon('comms/bell', dict(repos=S(c='dim', off=0), notif=S(c='amber', tile='orange', off=0, badge='red'), silence=S(c='dim', tile='red', off=1)),
     dict(sonner=A(1300, **SWING, w=dict(c=(.02, .25))), lire=A(500, swing=osc(8, 1.5)),
          silencer=A(700, w=dict(off=(.15, .7))), reactiver=A(800, w=dict(off=(0, .4)), swing=lambda u: 14 * math.sin(2 * math.pi * 2 * u) * hump(u, .3, 1))))(bell_swing)


@icon('comms/calendar', dict(agenda=S(tile='green', late=0), imminent=S(c='amber', tile='orange', late=1, badge=('red', '!'))),
      dict(rappel=A(1000, page=lambda u: u, fx_rot=lambda u: 9 * math.sin(40 * u) * hump(u, .5, 1)), passee=A(700, page=lambda u: u)))
def calendar(g, p):
    g.ph('calendar-blank', 0, 1, 2, 3)
    k = win(getattr(p, 'page', 0), 0, .5)
    for i, (x, y) in enumerate(((88, 128), (128, 128), (168, 128), (88, 168), (128, 168), (168, 168))):
        if i == 4:
            g.dot(x, y, 14 + 12 * hump(p.t, .4, .8), c='amber' if p.late > .5 else 'green')
        else:
            g.dot(x, y, 10)
    if 0 < k < 1:
        # Une feuille se détache par le haut.
        g.group(lambda: g.path(f'M48,96H208V{200 - 96 * k:.1f}Q128,{214 - 130 * k:.1f},48,{200 - 96 * k:.1f}Z', w=14, fill='track'), op=1 - k * .6)


@icon('comms/presence', dict(disponible=S(c='green', tile='green', badge='green'), occupe=S(c='red', tile='red', badge='red'),
                             absent=S(c='amber', tile='orange', badge='amber')),
      dict(occuper=A(700, wave=lambda u: win(u, .1, .9, linear), nod=rise(12, .2, .7)), absenter=A(700, fx_x=osc(16, 1.5)),
           revenir=A(800, wave=lambda u: win(u, .1, .9, linear), nod=rise(16, .1, .7))))
def comms_presence(g, p):
    g.ph('user', 0, tf=mv(0, -getattr(p, 'nod', 0)))
    g.ph('user', 1)
    g.ripple(getattr(p, 'wave', 0), 76, 150)


@icon('comms/reaction', dict(neutre=S(tile='green')), dict(pouce=A(1000, th=lambda u: u), coeur=A(1100, he=lambda u: u)))
def reaction(g, p):
    if p.anim == 'coeur':
        u = p.he
        k = win(u, 0, .22) * (1 - win(u, .84, 1))
        def heart():
            beat = 1 + .16 * abs(math.sin(2 * math.pi * 1.5 * win(u, .2, .8, linear))) * hump(u, .2, .8)
            g.ph('heart', c='red', fill='red', tf=sc(beat, 128, 128))
            for i in range(3):
                v = win(u, .25 + .12 * i, .7 + .12 * i, linear)
                if 0 < v < 1:
                    g.ph('heart', c='red', fill='red', w=40, tf=mv((-70, 78, 20)[i], 20 - 130 * v) + ' ' + sc(.2, 128, 128), op=1 - v)
        flip(g, lambda: g.ph('thumbs-up'), heart, k)
        return
    u = getattr(p, 'th', 0)
    a = 16 * hump(u, 0, .25) - 26 * hump(u, .2, .6) + 8 * hump(u, .6, .9) if u else 0
    g.ph('thumbs-up', tf=rot(a, 60, 200) + ' ' + sc(1 + .1 * hump(u, .2, .6), 60, 200))
    if .3 < u < .8:
        g.sparks(win(u, .3, .8, linear), 150, 60, 50, 92, 7, c='amber', w=12, phase=.6)


@icon('comms/translate', dict(off=S(c='dim'), on=S(tile='green', badge='green')),
      dict(activer=A(1100, write=lambda u: u, w=dict(c=(.05, .3))), desactiver=A(500, fx_sc=rise(-.08))))
def translate(g, p):
    u = getattr(p, 'write', 0)
    if u:
        g.ph('translate', op=.35)
    for i, index in enumerate((2, 3, 5, 4)):
        g.ph('translate', index, trim=None if not u else (0, win(u, .02 + .1 * i, .24 + .1 * i)))
    for i, index in enumerate((0, 1)):
        g.ph('translate', index, trim=None if not u else (0, win(u, .45 + .2 * i, .75 + .2 * i)))


@icon('comms/captions', dict(off=S(c='dim', off=1), on=S(tile='green', off=0)),
      dict(activer=A(1100, w=dict(off=(0, .3), c=(.15, .4)), write=lambda u: u), desactiver=A(650, w=dict(off=(.1, .7)))))
def captions(g, p):
    u = getattr(p, 'write', 0)
    g.ph('closed-captioning', 0)
    for i, index in enumerate((1, 2)):
        if u:
            g.ph('closed-captioning', index, op=.3)
        g.ph('closed-captioning', index, trim=None if not u else (0, win(u, .35 + .22 * i, .65 + .22 * i)))
    g.slash(p.off)


# ---------------------------------------------------------------- Création

OK, KO = ('green', '✓'), ('red', '!')


@icon('creative/terminal', dict(repos=S(tile='indigo'), succes=S(tile='green', badge=OK), echec=S(tile='red', badge=KO)),
      {'lancer': A(1200, type=lambda u: u, w=dict(c=(.6, .8), badge=(.65, .9))),
       'lancer-echec': A(1200, type=lambda u: u, w=dict(c=(.6, .8), badge=(.65, .9)), fx_x=lambda u: 12 * math.sin(60 * u) * hump(u, .65, .95)),
       'effacer': A(500, type=lambda u: 0), 'echec': A(800, fx_x=osc(12, 5))})
def terminal(g, p):
    u = getattr(p, 'type', 0)
    g.ph('terminal-window', 2)
    g.ph('terminal-window', 0, tf=mv(8 * hump(u, 0, .2)))
    if u:
        # Une commande défile puis le curseur clignote.
        k = win(u, .1, .5, linear)
        g.line(136, 152, 136 + 56 * k, 152, op=1 if u < .5 else abs(math.cos(24 * (u - .5))) if u < .9 else 1, trim=(0, 1))
        if u > .5:
            return
    if not u:
        g.ph('terminal-window', 1)


@icon('creative/git-commit', dict(avant=S(c='dim', on=0), commit=S(tile='orange', on=1, badge=OK)),
      dict(commit=A(900, w=dict(on=(.4, .8, back)), draw=lambda u: u), annuler=A(600, w=dict(on=(.05, .6)))))
def git_commit(g, p):
    u = getattr(p, 'draw', 0)
    x = 232 * win(u, 0, .4) if u else 232
    if u:
        g.line(8, 128, 232, 128, op=.4 * (1 - win(u, .3, .6)))
    g.line(8, 128, min(x, 72), 128)
    if x > 184:
        g.line(184, 128, max(184, x + 16), 128)
    if u and x < 230:
        g.dot(x, 128, 20)
    g.circle(128, 128, 56 if not u else 56 * win(u, .15, .55, back))
    g.dot(128, 128, 28 * p.on, c='green')


def pushpull(sign):
    def draw(g, p):
        name = 'upload-simple' if sign < 0 else 'download-simple'
        tray = [i for i in range(3) if i == 1][0]
        g.ph(name, tray, tf=mv(0, 10 * hump(p.t, .45, .75) if getattr(p, 'go', 0) else 0))
        k = getattr(p, 'go', 0)
        def arrow():
            slide = 170 * sign * k
            g.ph(name, 0, 2, tf=mv(0, slide), op=1 - clamp(abs(slide) / 90 - .3))
            if k:
                g.ph(name, 0, 2, tf=mv(0, slide - 170 * sign), op=clamp(k * 2 - .7))
        g.group(arrow, clip='M0,-20H256V186H0Z')
    return draw


ARROW = lambda: A(900, go=lambda u: win(u, .02, .7, inout) if u < 1 else 0, w=dict(badge=(.6, .9), c=(.4, .7)))
icon('creative/git-push', dict(local=S(tile='orange'), pousse=S(tile='green', badge=OK)), dict(pousser=ARROW(), reinit=A(500, fx_sc=rise(-.08))))(pushpull(-1))
icon('creative/git-pull', dict(local=S(tile='orange'), tire=S(tile='green', badge=OK)), dict(tirer=ARROW(), reinit=A(500, fx_sc=rise(-.08))))(pushpull(1))
icon('creative/export', dict(pret=S(tile='indigo'), exporte=S(tile='green', badge=OK)), dict(exporter=ARROW(), reinit=A(500, fx_sc=rise(-.08))))(pushpull(-1))

HIT = lambda u: 38 * hump(u, 0, .22) - 26 * hump(u, .2, .3) + 34 * hump(u, .3, .5) - 26 * hump(u, .48, .58) + 0


@icon('creative/build', dict(repos=S(tile='indigo'), reussi=S(tile='green', badge=OK), echoue=S(tile='red', badge=KO)),
      {'construire': A(1200, hit=HIT, s1=lambda u: win(u, .24, .48, linear), s2=lambda u: win(u, .52, .8, linear), w=dict(c=(.6, .8), badge=(.68, .92))),
       'construire-echec': A(1200, hit=HIT, s1=lambda u: win(u, .24, .48, linear), w=dict(c=(.6, .8), badge=(.68, .92)),
                             fx_x=lambda u: 14 * math.sin(60 * u) * hump(u, .6, .95))})
def build(g, p):
    g.ph('hammer', tf=rot(getattr(p, 'hit', 0), 56, 200))
    for k in ('s1', 's2'):
        g.sparks(getattr(p, k, 0), 224, 118, 26, 62, 7, c='amber', w=11)


@icon('creative/server', dict(arrete=S(c='dim', on=0, bad=0), demarre=S(tile='green', on=1, bad=0), erreur=S(tile='red', on=1, bad=1, badge=KO)),
      dict(demarrer=A(1100, boot=lambda u: u, w=dict(c=(.2, .5), on=(.1, .4))), arreter=A(700, w=dict(on=(.1, .7))),
           planter=A(900, fx_x=osc(12, 6), boot=lambda u: u, w=dict(bad=(.05, .3)))))
def server(g, p):
    for i, y in enumerate((40, 140)):
        g.rect(32, y, 192, 76, 8)
        u = getattr(p, 'boot', 0)
        k = p.on if not u or u >= 1 else abs(math.sin(u * 17 + i * 1.6)) if u < .8 else 1
        color = 'red' if p.bad > .5 else 'green'
        g.dot(184, y + 38, 15, c='dim')
        g.dot(184, y + 38, 15, c=color, op=k)
        g.line(68, y + 38, 124, y + 38, w=16, op=.4 + .6 * p.on)


@icon('creative/deploy', dict(pret=S(tile='orange'), deploye=S(tile='green', badge=OK)),
      dict(deployer=A(1200, fly=lambda u: u, w=dict(c=(.5, .75), badge=(.7, .95))), reinit=A(500, fx_y=rise(12))))
def deploy(g, p):
    u = getattr(p, 'fly', 0)
    def body():
        g.ph('rocket', 1, 2, 3, 4)
        k = abs(math.sin(u * 50)) * hump(u) if u else 0
        g.path(f'M108,224Q{128},{224 + 60 * k:.0f},148,224', c='amber')
    g.group(lambda: fly(g, body, win(u, .22, .92) if u else 0, 0, -1),
            tf=mv(4 * math.sin(90 * u) * hump(u, 0, .35), 14 * hump(u, 0, .28)))
    if u:
        for i in range(4):
            v = (u * 2.6 + i * .27) % 1
            g.line((28, 228, 52, 206)[i], -10 + 270 * v, (28, 228, 52, 206)[i], 24 + 270 * v, w=9, op=hump(v) * hump(u) * .7)


@icon('creative/editor', dict(vide=S(c='dim', n=0), code=S(tile='indigo', n=1)),
      dict(ecrire=A(1300, w=dict(n=(.05, .95, linear), c=(.05, .3))), effacer=A(700, w=dict(n=(.05, .9, linear)))))
def editor(g, p):
    g.ph('code', 0, tf=mv(14 * hump(p.t, 0, .3), 0) if p.anim == 'ecrire' else '')
    g.ph('code', 2, tf=mv(-14 * hump(p.t, 0, .3), 0) if p.anim == 'ecrire' else '')
    g.ph('code', 1, op=.45 + .55 * p.n, trim=None if p.anim != 'ecrire' else (0, max(.02, win(p.n, .1, .5))))
    for i, (x, w) in enumerate(((20, 70), (108, 96))):
        g.line(x + 10, 232, x + w, 232, w=14, c=('sky', 'green')[i], trim=(0, clamp(p.n * 2.2 - .8 - .5 * i) if p.t else p.n))


@icon('creative/layers', dict(un=S(tile='indigo', n=0), trois=S(tile='indigo', n=1)),
      dict(ajouter=A(900, w=dict(n=(.02, .98, linear))), fusionner=A(800, w=dict(n=(.02, .98, linear)))))
def layers(g, p):
    a, b = win(p.n, 0, .6, back), win(p.n, .35, 1, back)
    base = 128 - 48 * win(p.n, 0, .9)
    g.path(f'M24,{base}L128,{base + 60}L232,{base}', op=0)
    for k, d in ((b, 96), (a, 48)):
        if k > .02:
            y = base + d * k
            g.path(f'M24,{y:.1f}L128,{y + 60:.1f}L232,{y:.1f}', op=clamp(k * 2))
    g.path(f'M24,{base:.1f}L128,{base + 60:.1f}L232,{base:.1f}L128,{base - 60:.1f}Z')


@icon('creative/undo-redo', dict(annuler=S(tile='indigo', m=0), retablir=S(tile='indigo', m=1)), dict(annule=FLIP, retablit=FLIP))
def undo_redo(g, p):
    flip(g, lambda: g.ph('arrow-u-up-left'), lambda: g.ph('arrow-u-up-right'), p.m)


@icon('creative/render', dict(attente=S(c='dim', k=0, chk=0), termine=S(c='green', tile='green', k=1, chk=1)),
      dict(rendre=A(1500, w=dict(k=(.02, .68, linear), chk=(.68, .96, out), c=(.6, .8)), spin=lambda u: 1), raz=A(700, w=dict(chk=(0, .4), k=(.2, .9)))))
def rendering(g, p):
    g.circle(128, 128, 96, c='dim' if not g.ios else 'track')
    if p.k > .01:
        g.circle(128, 128, 96, trim=(0, p.k), c='green' if g.ios else 'green')
    if p.chk > .02:
        g.path('M88,132L116,160L170,102', trim=(0, p.chk))
    if p.chk < .98:
        turnover = 180 * win(p.k, .3, .6) if p.t else 0
        g.group(lambda: g.ph('hourglass'), tf=rot(turnover) + ' ' + sc(.52), op=1 - clamp(p.chk * 2))


@icon('creative/eyedropper', dict(vide=S(tile='indigo', on=0), choisie=S(tile='indigo', on=1)),
      dict(choisir=A(1000, w=dict(on=(.4, .75)), dip=rise(1, .02, .6), drop=lambda u: win(u, .55, .95, linear)),
           lacher=A(800, w=dict(on=(.4, .8)), dip=rise(1, .05, .5), drop=lambda u: win(u, .3, .7, linear))))
def eyedropper(g, p):
    d = 16 * getattr(p, 'dip', 0)
    if p.on > .02:
        g.group(lambda: g.path('M40,216V150H150L88,216Z', w=0, fill='pink'), op=p.on, tf=mv(-d, d),
                clip='M112,96L160,144L92,212Q60,206,48,216Q42,206,52,164Z')
    g.ph('eyedropper', tf=mv(-d, d))
    k = getattr(p, 'drop', 0)
    if 0 < k < 1:
        g.dot(200, 150 + 76 * k * k, 13 * hump(k) + 3, c='pink')


@icon('creative/ruler-grid', dict(regle=S(tile='indigo', m=0), grille=S(tile='indigo', m=1)),
      {'grille-on': A(900, w=dict(m=(.02, .98, linear))), 'grille-off': A(900, w=dict(m=(.02, .98, linear)))})
def ruler_grid(g, p):
    k = win(p.m, 0, .55)
    # La règle se redresse, ses graduations s'allongent et forment la grille.
    if p.m < .5:
        g.group(lambda: g.ph('ruler'), tf=rot(45 * k) + ' ' + sc(1 - .1 * k, 128, 128), op=1 - win(p.m, .4, .5))
    q = win(p.m, .36, .98)
    if q > 0:
        h = 60 + 132 * q
        g.rect(32, 128 - h / 2, 192, h, 8)
        for i in (1, 2):
            g.line(32 + 64 * i, 128 - h / 2, 32 + 64 * i, 128 - h / 2 + h * clamp(.4 + .6 * q), w=18)
            g.line(32, 32 + 64 * i, 224, 32 + 64 * i, w=18, trim=(0, clamp(q * 2 - 1)))


@icon('creative/palette', dict(repos=S(tile='indigo', on=0), choisie=S(tile='indigo', on=1)),
      dict(choisir=A(1000, w=dict(on=(.5, .8)), pops=lambda u: u, fx_rot=osc(9, 2)), deselectionner=A(600, w=dict(on=(.1, .7)))))
def palette(g, p):
    g.ph('palette', 0)
    dots = (('blue', 84, 100), ('green', 128, 76), ('pink', 172, 100), ('amber', 84, 156))
    for i, (c, x, y) in enumerate(dots):
        k = hump(getattr(p, 'pops', 0), .04 + .14 * i, .34 + .14 * i)
        big = 8 * p.on if i == 2 else 0
        g.dot(x, y, 15 + 10 * k + big, c=c if p.on > .5 or k > .2 else 'ink', op=1)


@icon('creative/timeline', dict(debut=S(tile='indigo', x=0, mk=0), milieu=S(tile='indigo', x=1, mk=0), marque=S(tile='indigo', x=1, mk=1)),
      dict(deplacer=A(900, w=dict(x=(.05, .95))), marquer=A(700, w=dict(mk=(.05, .8, bounce))), effacer=A(500, w=dict(mk=(.05, .8)))))
def timeline(g, p):
    for y, a, b in ((104, 36, 120), (104, 152, 220), (148, 36, 92), (148, 124, 220), (192, 60, 180)):
        g.line(a, y, b, y, w=22, c='dim' if not g.ios else 'track')
    x = 56 + 88 * p.x
    g.line(x, 64, x, 216, w=16)
    g.path(f'M{x - 16:.1f},36H{x + 16:.1f}V56L{x:.1f},72L{x - 16:.1f},56Z', w=12, fill='ink')
    if p.mk > .02:
        y = 104 - 90 * (1 - p.mk)
        g.path('M200,%.1fl20,20l-20,20l-20,-20Z' % (y - 64), c='amber', fill='amber', w=10, op=clamp(p.mk * 3))


@icon('creative/save', dict(modifie=S(tile='indigo', badge='amber'), enregistre=S(tile='green', badge=OK)),
      dict(enregistrer=A(1000, w=dict(c=(.4, .7), badge=(.6, .9)), shut=lambda u: u, fx_y=lambda u: 14 * hump(u, .2, .5)),
           modifier=A(600, fx_rot=osc(6, 2))))
def save(g, p):
    u = getattr(p, 'shut', 0)
    g.ph('floppy-disk', 0)
    g.ph('floppy-disk', 2, trim=None if not u else (0, max(.02, win(u, .4, .8))))
    g.ph('floppy-disk', 1, tf=mv(-18 * hump(u, 0, .3) + 18 * hump(u, .3, .55)))
