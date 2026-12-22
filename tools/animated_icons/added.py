"""Icônes animées ajoutées en 0.23.5. Chacune porte aussi ses libellés et mots-clés."""
import math

from engine import (A, S, back, bounce, clamp, hump, inout, mv, osc, out, rise, rot, sc, turn, win)
from existing import CUT, UNCUT, fly, icon, linear, slide_through

# clé : (libellé fr, libellé en, mots-clés fr, mots-clés en)
LABELS = {}
OFF = dict(c='dim')
OK = ('green', '✓')


def new(key, fr, en, words_fr, words_en, states, anims):
    LABELS[key] = (fr, en, words_fr.split(', '), words_en.split(', '))
    return icon(key, states, anims)


# ---------------------------------------------------------------- Maison

@new('home/washer', 'Lave-linge', 'Washing machine', 'machine à laver, linge, tambour, lessive', 'washer, laundry, drum',
     dict(arret=S(**OFF, lv=0), lavage=S(tile='teal', lv=1, badge='green')),
     dict(lancer=A(1400, spin=lambda u: 900 * inout(u) if u < 1 else 0, w=dict(lv=(.05, .5)), fx_x=lambda u: 5 * math.sin(60 * u) * hump(u, .3, .9)),
          finir=A(900, spin=lambda u: 360 * out(u) if u < 1 else 0, w=dict(lv=(.2, .9)))))
def washer(g, p):
    g.rect(40, 28, 176, 200, 12, w=20)
    g.dot(76, 60, 10)
    g.line(148, 60, 184, 60, w=16)
    if p.lv > .02:
        a = p.t * 22
        wave = ' '.join(f'L{x},{150 + 34 * (1 - p.lv) + 7 * hump(p.t) * math.sin(x / 14 + a):.1f}' for x in range(72, 185, 8))
        g.group(lambda: g.path(f'M72,220{wave}L184,220Z', w=0, fill='sky'), clip='M128,96a50,50,0,0,1,0,100a50,50,0,0,1,0,-100Z', op=.9)
    g.circle(128, 146, 52, w=20)
    s = getattr(p, 'spin', 0)
    if p.t:
        for i in range(3):
            g.group(lambda: g.path('M128,112q18,6,20,22', w=11), tf=rot(s + 120 * i, 128, 146), op=hump(p.t))


@new('home/doorbell', 'Sonnette', 'Doorbell', "sonnette, porte, entrée, visiteur", 'doorbell, chime, visitor, entrance',
     dict(repos=S(**OFF), sonne=S(c='amber', tile='orange', badge='red')),
     dict(sonner=A(1100, press=lambda u: hump(u, .05, .3) + hump(u, .32, .55), w1=lambda u: win(u, .12, .55, linear), w2=lambda u: win(u, .4, .95, linear)),
          repondre=A(500, press=rise(1))))
def doorbell(g, p):
    g.rect(80, 28, 96, 200, 40, w=22)
    k = getattr(p, 'press', 0)
    g.dot(128, 152, 26 - 7 * k)
    g.dot(128, 76, 9)
    for key in ('w1', 'w2'):
        w = getattr(p, key, 0)
        for side in (-1, 1):
            if 0 < w < 1:
                x = 128 + side * (76 + 40 * w)
                g.path(f'M{x},{152 - 34 - 14 * w}q{side * 20},{34 + 14 * w},0,{68 + 28 * w}', c='amber', w=15, op=hump(w))


@new('home/tv', 'Télévision', 'Television', 'télé, tv, écran, salon', 'tv, television, screen, living room',
     dict(off=S(**OFF, on=0), on=S(tile='teal', on=1)),
     dict(allumer=A(800, w=dict(on=(.05, .95, linear), c=(.05, .3))), eteindre=A(700, w=dict(on=(.05, .95, linear), c=(.6, .95)))))
def tv(g, p):
    g.rect(24, 72, 208, 144, 10)
    ears = 10 * math.sin(p.t * 30) * hump(p.t)
    g.path(f'M80,24L128,72L176,24', tf=rot(ears * .4, 128, 72))
    # L'image s'ouvre comme sur un tube : point, ligne, plein écran.
    a, b = win(p.on, 0, .4), win(p.on, .35, .9)
    if p.on > .02:
        h = 5 + 87 * b
        g.group(lambda: g.rect(128 - 78 * a, 144 - h / 2, 156 * a, h, 3, w=0, fill='sky'), op=1 if not g.ios else .55 + .4 * (1 - b))
        g.cut(f'<path d="M112,{144 - 26 * b:.1f}L156,144L112,{144 + 26 * b:.1f}Z" fill="#000"/>' if b > .1 else '')


@new('home/coffee', 'Machine à café', 'Coffee maker', 'café, cafetière, tasse, matin', 'coffee, espresso, cup, morning',
     dict(froid=S(**OFF, lv=0), pret=S(tile='orange', lv=1, badge='green')),
     dict(preparer=A(1500, w=dict(lv=(.05, .6, linear), c=(.05, .4)), steam=lambda u: u), vider=A(700, w=dict(lv=(.05, .9)))))
def coffee(g, p):
    if p.lv > .02:
        g.group(lambda: g.path(f'M20,{176 - 76 * p.lv:.1f}H210V190H20Z', w=0, fill='amber'), clip='M32,88H208v32a88,88,0,0,1-60,88H92a88,88,0,0,1-60-88Z')
    g.ph('coffee', 0, 1, 2)
    if p.t and p.anim == 'preparer' and p.t < .6:
        g.line(120, 0, 120, 150 - 60 * p.lv, c='amber', w=13, op=hump(p.t, 0, .62) ** .4)
    for i, index in enumerate((3, 4, 5)):
        k = win(p.lv, .6, 1)
        drift = 12 * math.sin(p.t * 14 + i) * hump(p.t, .4, 1) if p.t else 0
        g.ph('coffee', index, op=k * (1 if p.t == 0 or p.t > .85 else .6 + .4 * math.sin(p.t * 16 + i * 2)), tf=mv(drift * .5, -abs(drift)))


@new('home/lamp', 'Lampe de chevet', 'Table lamp', 'lampe, chevet, abat-jour, lumière', 'lamp, bedside, light, shade',
     dict(off=S(**OFF, on=0), on=S(c='amber', tile='gold', on=1)),
     dict(allumer=A(700, w=dict(on=(.3, .8, back), c=(.25, .45)), pull=rise(18, 0, .45)), eteindre=A(600, w=dict(on=(.25, .6), c=(.25, .5)), pull=rise(18, 0, .5))))
def lamp(g, p):
    g.group(lambda: g.ph('lamp', 0, 1, 2), tf=mv(0, -14))
    g.ph('lamp', 3, tf=mv(0, -14 + getattr(p, 'pull', 0)))
    for x0, x1 in ((72, 52), (128, 128), (184, 204)):
        if x0 == 128:
            continue
        g.line(x0, 158, x0 + (x1 - x0) * p.on, 158 + 38 * p.on, op=clamp(p.on * 1.4), w=16)


@new('home/car', 'Voiture électrique', 'Electric car', 'voiture, recharge, borne, auto', 'car, ev, charging, vehicle',
     dict(garee=S(**OFF, on=0), charge=S(c='green', tile='green', on=1, badge='green')),
     dict(brancher=A(1100, w=dict(on=(.35, .7, back)), drive=lambda u: -240 * (1 - win(u, 0, .4, out)) * (u > 0), shake=lambda u: 1),
          partir=A(1000, w=dict(on=(0, .25)), go=lambda u: u)))
def car(g, p):
    x = getattr(p, 'drive', 0)
    body = lambda: g.group(lambda: g.ph('car'), tf=mv(x, 26 + 3 * math.sin(p.t * 60) * hump(p.t)), op=1 - clamp((abs(x) - 170) / 80))
    slide_through(g, body, win(getattr(p, 'go', 0), .15, .95) if p.t else 0, 1, 250)
    if p.on > .02:
        g.path('M136,4L108,38H146L120,68', w=15, tf=sc(p.on, 128, 34), c='amber')


# ---------------------------------------------------------------- Multimédia

@new('media/shuffle', 'Lecture aléatoire', 'Shuffle', 'aléatoire, mélanger, hasard', 'shuffle, random, mix',
     dict(off=S(**OFF), on=S(tile='pink', badge='green')), dict(activer=A(900, w_=lambda u: u), desactiver=A(600, w_=lambda u: u)))
def shuffle(g, p):
    u = getattr(p, 'w_', 0)
    # Chaque flèche se retrace en croisant l'autre.
    if u:
        g.ph('shuffle', op=.35 * (1 - win(u, .5, .75)))
    for lead, group in ((0, (0, 4)), (.22, (3, 2))):
        for index in group:
            g.ph('shuffle', index, trim=None if not u else (0, max(.02, win(u, lead, lead + .5))))
    slide = -26 * (1 - win(u, .3, .75, back)) if u else 0
    g.ph('shuffle', 1, tf=mv(slide))


@new('media/repeat', 'Répéter', 'Repeat', 'boucle, répéter, relire', 'repeat, loop, replay',
     {'off': S(**OFF, one=0), 'tout': S(tile='pink', one=0, badge='green'), 'un': S(tile='pink', one=1, badge=('green', '1'))},
     dict(activer=A(850, go=lambda u: u), titre=A(700, go=lambda u: u), couper=A(500, fx_sc=rise(-.1))))
def repeat(g, p):
    u = getattr(p, 'go', 0)
    push = 22 * hump(u, .1, .7)
    g.group(lambda: g.ph('repeat', 0, 1), tf=mv(push))
    g.group(lambda: g.ph('repeat', 2, 3), tf=mv(-push))
    if u:
        g.dot(24 + 208 * win(u, 0, .5), 128, 13, op=hump(u, 0, .5))


def bars(g, heights, x0=40, step=44, w=26, base=None):
    for i, h in enumerate(heights):
        x = x0 + step * i
        if base:
            g.line(x, base, x, base - h, w=w)
        else:
            g.line(x, 128 - h / 2, x, 128 + h / 2, w=w)


@new('media/equalizer', 'Égaliseur', 'Equalizer', 'spectre, musique, son, barres', 'equalizer, spectrum, music, bars',
     dict(arret=S(**OFF, on=0), joue=S(tile='pink', on=1)),
     dict(lancer=A(1400, beat=lambda u: u), stopper=A(700)))
def equalizer(g, p):
    rest = (70, 136, 176, 104, 60)
    k = hump(p.t) if hasattr(p, 'beat') else 0
    heights = []
    for i, h in enumerate(rest):
        dance = 90 + 80 * math.sin(p.t * (19 + 5 * i) + i * 2)
        still = 16 + (h - 16) * p.on
        heights.append(max(8, still + (dance - still) * k))
    bars(g, heights, base=None)


@new('media/spotify', 'Spotify', 'Spotify', 'spotify, musique, streaming', 'spotify, music, streaming',
     dict(pause=S(**OFF), lecture=S(c='green', tile='spotify')),
     dict(lancer=A(1200, air=lambda u: u, fx_sc=rise(.08, 0, .4)), pauser=A(500, fx_sc=rise(-.08))))
def spotify(g, p):
    g.circle(128, 128, 96)
    for i, (y, half, lift, w) in enumerate(((100, 58, 26, 20), (132, 46, 20, 17), (161, 35, 15, 14))):
        u = getattr(p, 'air', 0)
        bend = lift * (1 + .7 * math.sin(u * 26 - i) * hump(u, .3, 1)) if u else lift
        d = f'M{128 - half},{y + 6}Q128,{y + 6 - bend * 1.15:.1f},{128 + half},{y + 6 + 5}'
        g.path(d, w=w, trim=None if not u else (0, max(.02, win(u, .04 + .1 * i, .34 + .1 * i))))


@new('media/twitch', 'Twitch', 'Twitch', 'twitch, stream, chat, direct', 'twitch, stream, chat, live',
     {'hors-ligne': S(**OFF), 'en-direct': S(c='purple', tile='twitch', badge='red')},
     dict(lancer=A(1000, blink=lambda u: hump(u, .25, .4) + hump(u, .5, .65), fx_y=lambda u: -22 * hump(u, 0, .35) - 9 * hump(u, .35, .6)), couper=A(500, blink=rise(1))))
def twitch(g, p):
    g.ph('twitch-logo', 0)
    k = 1 - .85 * getattr(p, 'blink', 0)
    g.ph('twitch-logo', 1, 2, tf=sc(1, 136, 108, k))


@new('media/youtube', 'YouTube', 'YouTube', 'youtube, vidéo, chaîne', 'youtube, video, channel',
     dict(repos=S(c='red', tile='red')), dict(ouvrir=A(900, k=lambda u: u)))
def youtube(g, p):
    u = getattr(p, 'k', 0)
    g.ph('youtube-logo', 1, tf=sc(1 + .07 * hump(u, 0, .4), ky=1 - .05 * hump(u, 0, .4)))
    slide_through(g, lambda: g.ph('youtube-logo', 0), win(u, .1, .75) if u else 0, 1, 90)


@new('media/vinyl', 'Platine vinyle', 'Vinyl', 'vinyle, disque, platine, dj', 'vinyl, record, turntable, dj',
     dict(arret=S(**OFF, arm=0), joue=S(tile='pink', arm=1)),
     dict(lancer=A(1300, w=dict(arm=(.02, .35)), spin=lambda u: 540 * win(u, .2, 1, lambda x: x * x * (2 - x)) if u < 1 else 0),
          arreter=A(1000, w=dict(arm=(.5, .95)), spin=lambda u: 360 * out(u) if u < 1 else 0)))
def vinyl(g, p):
    g.group(lambda: (g.circle(112, 136, 88), g.dot(112, 136, 15),
                     g.group(lambda: (g.path('M112,96A40,40,0,0,0,72,136', w=16), g.path('M112,176A40,40,0,0,0,152,136', w=16)),
                             tf=rot(getattr(p, 'spin', 0), 112, 136))))
    g.group(lambda: (g.dot(224, 36, 17), g.path('M224,36V120L190,160', w=16)), tf=rot(-9 * (1 - p.arm), 224, 36))


@new('media/soundboard', 'Table de sons', 'Soundboard', 'soundboard, jingle, bruitage, effets', 'soundboard, jingle, sfx, effects',
     dict(repos=S(tile='pink')), dict(jouer=A(1000, k=lambda u: u)))
def soundboard(g, p):
    u = getattr(p, 'k', 0)
    order = (0, 4, 2, 6, 8, 5)
    for n in range(9):
        x, y = 56 + 72 * (n % 3), 56 + 72 * (n // 3)
        k = hump(u, .02 + .13 * order.index(n), .3 + .13 * order.index(n)) if n in order else 0
        s = 44 - 14 * k * 0
        g.rect(x - 22, y - 22, 44, 44, 8, w=18, tf=sc(1 + .16 * k, x, y))
        if k > .05:
            g.rect(x - 22, y - 22, 44, 44, 8, w=0, fill=('pink', 'sky', 'amber')[n % 3], op=k, tf=sc(1 + .16 * k, x, y))


# ---------------------------------------------------------------- Système

@new('system/settings', 'Réglages', 'Settings', 'réglages, engrenage, options, paramètres', 'settings, gear, options, preferences',
     dict(repos=S(tile='silver')), dict(ouvrir=A(1000, spin=lambda u: 120 * win(u, 0, .9, back) if u < 1 else 0)))
def settings(g, p):
    g.ph('gear-six', 1, tf=rot(getattr(p, 'spin', 0)))
    g.ph('gear-six', 0, tf=sc(1 - .2 * hump(p.t)))


@new('system/update', 'Mise à jour', 'Update', 'mise à jour, télécharger, installer', 'update, upgrade, install',
     {'disponible': S(tile='blue', badge='amber'), 'a-jour': S(tile='green', badge=OK)},
     dict(installer=A(1400, go=lambda u: u, w=dict(c=(.6, .8), badge=(.7, .95))), nouvelle=A(700, fx_y=lambda u: -16 * abs(math.sin(9 * u)) * (1 - u))))
def update(g, p):
    u = getattr(p, 'go', 0)
    if u:
        # La progression fait le tour pendant que la flèche descend.
        g.circle(128, 128, 96, op=.3)
        g.circle(128, 128, 96, trim=(0, win(u, .03, .7)))
    else:
        g.circle(128, 128, 96)
    bob = 14 * math.sin(p.t * 20) * hump(p.t) if p.t else 0
    g.path('M128,88V164M94,132L128,166L162,132', tf=mv(0, bob))


@new('system/download', 'Téléchargement', 'Download', 'télécharger, fichier, progression', 'download, file, progress',
     dict(pret=S(tile='blue'), fini=S(tile='green', badge=OK)),
     dict(telecharger=A(1400, go=lambda u: u, w=dict(c=(.7, .88), badge=(.74, .96))), nouveau=A(500, fx_y=rise(12))))
def download(g, p):
    u = getattr(p, 'go', 0)
    g.ph('cloud-arrow-down', *[i for i in range(4) if i in (0, 1)], tf=mv(6 * math.sin(p.t * 9) * hump(p.t)))
    k = (u * 2.99) % 1 if 0 < u < .999 else 0
    def arrow(y, op):
        g.group(lambda: g.path('M144,120V204M110,172L144,206L178,172'), tf=mv(0, y), op=op)
    if not k:
        arrow(0, 1)
    else:
        e = inout(k)
        arrow(70 * e, 1 - clamp(e * 1.6))
        arrow(-60 * (1 - e), clamp(e * 1.6 - .5))


@new('system/trash', 'Corbeille', 'Recycle bin', 'corbeille, supprimer, poubelle, vider', 'trash, delete, bin, empty',
     dict(repos=S(tile='silver')), dict(vider=A(1100, lid=lambda u: win(u, 0, .22, back) * (1 - win(u, .62, .84, bounce)), ball=lambda u: u, fx_rot=lambda u: 5 * math.sin(46 * u) * hump(u, .6, 1))))
def trash(g, p):
    g.ph('trash', 1, 2, 3)
    k = getattr(p, 'lid', 0)
    g.ph('trash', 0, 4, tf=rot(32 * k, 216, 56) + ' ' + mv(0, -10 * k))
    u = getattr(p, 'ball', 0)
    if .1 < u < .6:
        v = (u - .1) / .5
        g.dot(20 + 104 * v, 30 - 60 * math.sin(math.pi * min(v * 1.1, 1)) + 90 * v * v, 17 * (1 - .4 * v), c='amber')


@new('system/search', 'Rechercher', 'Search', 'recherche, loupe, trouver', 'search, find, magnifier',
     dict(repos=S(tile='blue')), dict(chercher=A(1100, k=lambda u: u)))
def search(g, p):
    u = getattr(p, 'k', 0)
    a = 2 * math.pi * inout(u)
    x, y = (26 * math.sin(a), 26 * (math.cos(a) - 1)) if u else (0, 0)
    g.group(lambda: g.ph('magnifying-glass'), tf=mv(x, y))
    if u:
        g.path('M78,96A44,44,0,0,1,104,72', w=13, tf=mv(x, y), op=hump(u))


@new('system/keyboard', 'Raccourci clavier', 'Keyboard shortcut', 'clavier, touche, raccourci, saisie', 'keyboard, hotkey, shortcut, typing',
     dict(repos=S(tile='indigo')), dict(taper=A(1000, k=lambda u: u)))
def keyboard(g, p):
    u = getattr(p, 'k', 0)
    g.rect(20, 56, 216, 144, 10, w=20)
    keys = [(60 + 34 * i, 92) for i in range(5)] + [(60 + 34 * i, 126) for i in range(5)]
    order = (1, 7, 3, 5, 9, 2)
    for n, (x, y) in enumerate(keys):
        k = hump(u, .02 + .1 * order.index(n), .24 + .1 * order.index(n)) if n in order else 0
        g.dot(x, y + 5 * k, 10 + 6 * k, c='sky' if k > .15 else 'ink')
    k = hump(u, .72, .96)
    g.line(94, 164 + 5 * k, 162, 164 + 5 * k, w=18 + 5 * k)


@new('system/copy', 'Copier', 'Copy', 'copier, dupliquer, double, sélection', 'copy, duplicate, clone, selection',
     dict(repos=S(tile='blue')), dict(copier=A(900, k=lambda u: u, spark=lambda u: win(u, .5, .98, linear))))
def copy(g, p):
    u = getattr(p, 'k', 0)
    k = 1 - win(u, .08, .6, back) if u else 0
    g.path('M176,168H216V40H88V80', op=1 - clamp(k * 1.6))
    g.rect(40, 80, 136, 136, 8, tf=mv(40 * k, -40 * k))
    g.sparks(getattr(p, 'spark', 0), 128, 128, 104, 140, 8, w=11)


@new('system/select-all', 'Tout sélectionner', 'Select all', 'sélection, tout, cadre', 'select, selection, all, marquee',
     dict(repos=S(tile='blue')), dict(selectionner=A(900, k=lambda u: u)))
def select_all(g, p):
    u = getattr(p, 'k', 0)
    spread = 14 * hump(u, .25, .8)
    for angle in (0, 90, 180, 270):
        g.group(lambda: (g.path('M40,76V48A8,8,0,0,1,48,40H76'), g.line(112, 40, 144, 40)),
                tf=rot(angle, 128, 128) + ' ' + mv(-spread, -spread))
    k = win(u, .05, .55, back) if u else 1
    g.rect(128 - 44 * k, 128 - 44 * k, 88 * k, 88 * k, 6, fill='sky' if not g.ios else None)


@new('system/tab-new', 'Nouvel onglet', 'New tab', 'onglet, nouveau, navigateur, ouvrir', 'tab, new, browser, open',
     dict(repos=S(tile='blue', badge=('green', '+'))), dict(ouvrir=A(800, k=lambda u: u, badge_pop=('green', '+'))))
def tab_new(g, p):
    u = getattr(p, 'k', 0)
    g.rect(28, 48, 200, 160, 8, tf=sc(1 + .06 * hump(u, .1, .6), 128, 128))
    # Un onglet se glisse dans la barre.
    k = win(u, .05, .55, back) if u else 1
    g.path(f'M28,100H{64 + 40 * k:.1f}V48')
    g.line(120, 100, 228, 100, op=clamp(k))


@new('system/close', 'Fermer la fenêtre', 'Close window', 'fermer, fenêtre, quitter, croix', 'close, window, quit, exit',
     dict(repos=S(tile='red')), dict(fermer=A(800, k=lambda u: u)))
def close(g, p):
    u = getattr(p, 'k', 0)
    g.group(lambda: (g.rect(36, 36, 184, 184, 8),
                     g.path('M96,96L160,160M160,96L96,160', c='red' if not g.ios else None, tf=rot(90 * inout(u), 128, 128))),
            tf=sc(1 - .22 * hump(u, .05, .8), 128, 128))


@new('media/sound', 'Couper le son', 'Mute sound', 'son, muet, volume, haut-parleur, silence', 'sound, mute, volume, speaker, silence',
     dict(actif=S(tile='pink', off=0), muet=S(tile='red', off=1)), dict(couper=CUT, retablir=UNCUT))
def sound(g, p):
    g.ph('speaker-simple-high', op=1)
    g.slash(p.off)


@new('media/volume', 'Volume', 'Volume', 'son, volume, monter, baisser, haut-parleur', 'sound, volume, raise, lower, speaker',
     dict(fort=S(tile='pink', wide=1), faible=S(tile='pink', wide=0)),
     dict(monter=A(750, up=lambda u: u, fx_sc=rise(.08, 0, .5)), baisser=A(750, down=lambda u: u, fx_sc=rise(-.08, 0, .5))))
def volume(g, p):
    up, down = getattr(p, 'up', 0), getattr(p, 'down', 0)
    x = 22 * (1 - p.wide)
    g.ph('speaker-simple-high', 0, tf=mv(x))
    # Les ondes partent du haut-parleur, ou s'y replient quand le son baisse.
    for i, arc in enumerate(('M190,102a38,38,0,0,1,0,52', 'M220,72a80,80,0,0,1,0,112')[:2 if p.wide > .5 else 1]):
        k = win(up, .1 + .22 * i, .5 + .22 * i, back) if up else 1
        k = 1 - .75 * hump(down, .05, .9) if down else k
        g.path(arc, tf=mv(x) + ' ' + sc(k, 164, 128), op=clamp(k * 2))


@new('media/stop', 'Arrêter la lecture', 'Stop playback', 'arrêter, stop, lecture, musique', 'stop, playback, music, end',
     dict(repos=S(tile='red')), dict(arreter=A(750, k=lambda u: u)))
def stop(g, p):
    u = getattr(p, 'k', 0)
    g.rect(48, 48, 160, 160, 8, tf=sc(1 - .3 * hump(u, 0, .6), 128, 128) if u else '',
           fill='red' if u and not g.ios and .12 < u < .7 else None)
    g.ripple(win(u, .3, .95, linear) if u else 0, 96, 142)


@new('system/window', 'Agrandir la fenêtre', 'Maximize window', 'fenêtre, agrandir, réduire, plein écran', 'window, maximize, minimize, full screen',
     dict(repos=S(tile='blue')), dict(agrandir=A(800, big=lambda u: u), reduire=A(800, small=lambda u: u)))
def window(g, p):
    big, small = getattr(p, 'big', 0), getattr(p, 'small', 0)
    k = 1 - .42 * hump(big, 0, .55) + .05 * hump(big, .55, .95) if big else 1 - .4 * hump(small, .05, .95) if small else 1
    y = 128 if not small else 208
    g.group(lambda: (g.rect(28, 44, 200, 168, 8), g.line(28, 96, 228, 96)), tf=sc(k, 128, y))


@new('system/window-pin', 'Toujours au premier plan', 'Always on top', 'fenêtre, épingler, premier plan, punaise', 'window, pin, always on top',
     dict(repos=S(tile='orange')), dict(epingler=A(800, k=lambda u: u, fx_sc=rise(-.2, 0, .55))))
def window_pin(g, p):
    u = getattr(p, 'k', 0)
    lift = 46 * (hump(u, 0, .5) if u < .25 else 1 - win(u, .25, .5, linear)) if u and u < .5 else 0
    g.group(lambda: g.ph('push-pin'), tf=mv(lift, -lift) + ' ' + rot(7 * math.sin(30 * u) * hump(u, .5, .95), 60, 196))
    g.sparks(win(u, .48, .95, linear) if u else 0, 52, 204, 26, 56, 7, c='amber', w=11)


@new('system/window-switch', 'Changer de fenêtre', 'Switch window', 'fenêtre, basculer, alt tab, suivante', 'window, switch, alt tab, next',
     dict(repos=S(tile='blue')), dict(changer=A(850, k=lambda u: u)))
def window_switch(g, p):
    u = getattr(p, 'k', 0)
    d = 40 * hump(u, 0, 1)
    # Les deux fenêtres s'écartent puis reprennent leur place, l'autre devant.
    g.path('M92,72V48a8,8,0,0,1,8,-8H208a8,8,0,0,1,8,8V140a8,8,0,0,1,-8,8H188', tf=mv(d * .5, -d * .3))
    g.group(lambda: (g.rect(40, 92, 128, 120, 8), g.line(40, 132, 168, 132, w=20)), tf=mv(-d * .5, d * .3))


@new('system/mouse-move', 'Déplacer la souris', 'Move mouse', 'souris, curseur, déplacer, position', 'mouse, cursor, move, position',
     dict(repos=S(tile='indigo')), dict(deplacer=A(950, k=lambda u: u, fx_sc=rise(-.22))))
def mouse_move(g, p):
    u = getattr(p, 'k', 0)
    a = 2 * math.pi * inout(u) if u else 0
    x, y = 34 * math.sin(a), 34 * (math.cos(a) - 1) * .8
    if u:
        for i in range(1, 4):
            b = 2 * math.pi * inout(clamp(u - .06 * i))
            g.dot(76 + 34 * math.sin(b), 76 + 27 * (math.cos(b) - 1), 11 - 2 * i, op=.7 * hump(u) * (1 - .22 * i))
    g.ph('cursor', tf=mv(x, y))


@new('system/scroll', 'Défilement', 'Scroll', 'souris, molette, défiler, page', 'mouse, wheel, scroll, page',
     dict(repos=S(tile='indigo')), dict(defiler=A(900, k=lambda u: u)))
def scroll(g, p):
    u = getattr(p, 'k', 0)
    g.ph('mouse-simple', 0)
    slide = 44 * ((u * 2) % 1) if u else 0
    fade = 1 - clamp((slide - 20) / 24) if u else 1
    g.line(128, 64 + slide, 128, 100 + slide, op=fade * (clamp(slide / 8) if u > .5 else 1))
    k = hump(u, .05, .95)
    g.path('M108,176L128,196L148,176', w=18, op=k, tf=mv(0, 6 * math.sin(18 * u)))


@new('system/text', 'Texte', 'Text', 'texte, écrire, majuscules, saisie', 'text, type, uppercase, typing',
     dict(repos=S(tile='indigo')), dict(ecrire=A(900, k=lambda u: u)))
def text(g, p):
    u = getattr(p, 'k', 0)
    g.ph('text-aa', 0, 3, trim=(0, .35 + .65 * win(u, .02, .45, linear)) if u else None)
    g.group(lambda: g.ph('text-aa', 1, 2), tf=sc(.4 + .6 * win(u, .4, .8, back) if u else 1, 200, 192))


@new('system/condition', 'Condition', 'Condition', 'si, sinon, condition, choix, branche', 'if, else, condition, choice, branch',
     dict(repos=S(tile='violet')), dict(choisir=A(1000, k=lambda u: u)))
def condition(g, p):
    u = getattr(p, 'k', 0)
    dim = 1 - .6 * hump(u, .4, 1)
    g.path('M128,176V140L64,108V84', op=dim)
    g.path('M128,140L192,108V84')
    g.circle(128, 200, 24)
    g.circle(64, 60, 24, op=dim)
    pop = hump(u, .5, .98)
    g.circle(192, 60, 24, tf=sc(1 + .35 * pop, 192, 60), fill='green' if pop > .05 else None)
    # Le test monte puis prend une branche.
    if 0 < u < .55:
        a, b = win(u, .05, .32, linear), win(u, .32, .55, linear)
        g.dot(128 + 64 * b, 200 - 60 * a - 80 * b, 20, c='green')


@new('system/loop', 'Boucle', 'Loop', 'boucle, répéter, cycle, blocs', 'loop, repeat, cycle, blocks',
     dict(repos=S(tile='violet')), dict(boucler=A(1000, spin=turn(360, .02, .95), fx_sc=rise(-.08))))
def loop(g, p):
    g.group(lambda: g.ph('arrows-clockwise'), tf=rot(getattr(p, 'spin', 0)))


@new('system/variable', 'Variable', 'Variable', 'variable, valeur, compteur, accolades', 'variable, value, counter, braces',
     dict(repos=S(tile='violet')), dict(definir=A(850, k=lambda u: u)))
def variable(g, p):
    u = getattr(p, 'k', 0)
    d = 16 * hump(u, 0, .7)
    brace = 'M84,40C36,40,84,128,28,128C84,128,36,216,84,216'
    g.path(brace, tf=mv(-d))
    g.path(brace, tf=mv(256 + d) + ' scale(-1 1)')
    g.group(lambda: g.path('M104,104L152,152M152,104L104,152'), tf=rot(180 * inout(u)) + ' ' + sc(1 + .3 * hump(u, .1, .8)))


@new('system/profile', 'Changer de profil', 'Switch profile', 'profil, utilisateur, changer, configuration', 'profile, user, switch, setup',
     dict(repos=S(tile='teal')), dict(changer=A(850, k=lambda u: u)))
def profile(g, p):
    u = getattr(p, 'k', 0)
    g.ph('user-circle', 0)
    # Un profil sort, le suivant entre.
    x = 0 if not u else -150 * win(u, .05, .45) if u < .48 else 150 * (1 - win(u, .48, .9, back))
    g.group(lambda: g.group(lambda: g.ph('user-circle', 1, 2), tf=mv(x)), clip='M128,44a84,84,0,0,1,0,168a84,84,0,0,1,0,-168Z')


@new('system/page-jump', 'Aller à une page', 'Go to page', 'page, aller, ouvrir, navigation', 'page, go to, open, navigation',
     dict(repos=S(tile='blue')), dict(aller=A(800, k=lambda u: u)))
def page_jump(g, p):
    u = getattr(p, 'k', 0)
    g.path('M120,40H200a8,8,0,0,1,8,8V208a8,8,0,0,1,-8,8H120')
    x = 0 if not u else 70 * win(u, .05, .4) if u < .42 else -70 * (1 - win(u, .42, .85, back))
    fade = 1 if not u else 1 - win(u, .2, .4) if u < .42 else win(u, .42, .6)
    g.group(lambda: (g.line(32, 128, 144, 128), g.path('M108,88L148,128L108,168')), tf=mv(x), op=fade)


@new('system/click', 'Clic de souris', 'Mouse click', 'souris, clic, curseur, pointeur', 'mouse, click, cursor, pointer',
     dict(repos=S(tile='indigo')), dict(cliquer=A(800, k=lambda u: u)))
def click(g, p):
    u = getattr(p, 'k', 0)
    d = hump(u, 0, .35)
    g.ph('cursor-click', 4, tf=mv(-10 * d, -10 * d) + ' ' + sc(1 - .1 * d, 96, 96))
    for i in range(4):
        g.ph('cursor-click', i, tf=sc(1 + .5 * hump(u, .15, .8), 108, 108), op=1 - .8 * hump(u, .3, .9))
    g.ripple(win(u, .15, .85, linear), 20, 90, x=76, y=76, w=14)


@new('system/plugin', 'Extension', 'Plugin', 'plugin, extension, module, puzzle', 'plugin, extension, addon, puzzle',
     dict(repos=S(tile='indigo')), dict(ajouter=A(900, k=lambda u: u, spark=lambda u: win(u, .45, .98, linear))))
def plugin(g, p):
    u = getattr(p, 'k', 0)
    far = 1 - win(u, 0, .5, back) if u else 0
    g.ph('puzzle-piece', tf=mv(130 * far, -130 * far) + ' ' + rot(60 * far), op=1 if not u else clamp(.25 + u * 4))
    g.sparks(getattr(p, 'spark', 0), 128, 128, 98, 146, 8, w=11)


@new('system/vpn', 'VPN', 'VPN', 'vpn, bouclier, sécurité, tunnel, réseau', 'vpn, shield, security, tunnel, network',
     dict(coupe=S(**OFF, chk=0, k=1), protege=S(c='green', tile='green', chk=1, k=1, badge='green')),
     dict(connecter=A(1100, draw=lambda u: u, w=dict(chk=(.55, .9, out), c=(.1, .5))), couper=A(600, w=dict(chk=(.05, .6)))))
def vpn(g, p):
    u = getattr(p, 'draw', 0)
    g.ph('shield-check', 0, op=.5 if u and u < .6 else 1)
    if u:
        g.ph('shield-check', 0, trim=(0, win(u, 0, .6)))
    if p.chk > .02:
        g.ph('shield-check', 1, trim=(0, p.chk))
    if p.chk < .98:
        g.group(lambda: (g.dot(128, 112, 17), g.line(128, 112, 128, 150, w=18)), op=1 - clamp(p.chk * 2))


@new('system/bluetooth', 'Bluetooth', 'Bluetooth', 'bluetooth, appairer, sans fil', 'bluetooth, pair, wireless',
     dict(off=S(**OFF, on=0), on=S(c='blue', tile='blue', on=1, badge='green')),
     dict(connecter=A(1100, k=lambda u: u, w=dict(on=(.5, .9, back), c=(.05, .3))), deconnecter=A(600, w=dict(on=(.05, .5)))))
def bluetooth(g, p):
    u = getattr(p, 'k', 0)
    g.ph('bluetooth', op=1 if not u else .55 + .45 * abs(math.cos(u * 12)))
    for x in (44, 212):
        side = -1 if x < 128 else 1
        g.dot(x + side * 26 * (1 - p.on), 128, 15 * p.on)
    g.ripple(win(u, .05, .6, linear), 40, 130)
    g.ripple(win(u, .35, .95, linear), 40, 130)


@new('system/airplane', 'Mode avion', 'Airplane mode', 'avion, hors ligne, voyage', 'airplane, offline, travel, flight',
     dict(off=S(**OFF), on=S(c='amber', tile='orange', badge='green')),
     dict(activer=A(1100, fly=lambda u: u), desactiver=A(700, fx_y=rise(18), fx_rot=osc(9, 1.5))))
def airplane(g, p):
    u = getattr(p, 'fly', 0)
    fly(g, lambda: g.ph('airplane-tilt'), win(u, .04, .95) if u else 0, 1, -1)
    if u:
        for i in range(3):
            v = win(u, .3 + .07 * i, .62 + .07 * i, linear)
            if 0 < v < 1:
                x = 60 + 50 * i
                g.line(x - 30 + 60 * v, 216 - 40 * i - 60 * v, x + 10 + 60 * v, 176 - 40 * i - 60 * v, w=10, op=hump(v) * .7)


@new('system/printer', 'Imprimante', 'Printer', 'imprimer, imprimante, papier, document', 'print, printer, paper, document',
     dict(repos=S(tile='silver')), dict(imprimer=A(1400, k=lambda u: u, fx_x=lambda u: 3 * math.sin(70 * u) * hump(u, 0, .7), badge_pop=OK)))
def printer(g, p):
    u = getattr(p, 'k', 0)
    g.ph('printer', 0, tf=mv(0, 22 * win(u, .05, .6) * (1 - win(u, .75, .98))))
    g.ph('printer', 2)
    g.dot(188, 116, 13, c='green' if u and math.sin(u * 40) > 0 else 'ink')
    feed = 1 if not u else win(u, .08, .7, linear)
    y = 216 if not u else 156 + 60 * feed
    g.path(f'M80,152H176V{y:.1f}H80Z')
    if feed > .7:
        g.line(104, 184, 152, 184, w=13, op=clamp((feed - .7) * 4) if u else 1)


@new('system/toggle', 'Interrupteur', 'Toggle switch', 'interrupteur, bascule, activer, on off', 'toggle, switch, on off, enable',
     dict(off=S(**OFF, on=0), on=S(c='green', tile='green', on=1)),
     dict(allumer=A(500, w=dict(on=(.02, .9, back))), eteindre=A(500, w=dict(on=(.02, .9, back)))))
def toggle(g, p):
    g.rect(16, 64, 224, 128, 64)
    x = 80 + 96 * p.on
    stretch = 16 * hump(p.t, 0, .7)
    if p.on > .02 and not g.ios:
        g.rect(28, 76, 200, 104, 52, w=0, fill='green', op=.28 * p.on)
    g.line(x - stretch, 128, x + stretch, 128, w=68)


@new('system/link', 'Lien web', 'Web link', 'lien, url, site, page web', 'link, url, website, web page',
     dict(repos=S(tile='blue')), dict(ouvrir=A(900, gap=lambda u: 30 * hump(u, 0, .4) - 10 * hump(u, .4, .65), spark=lambda u: win(u, .42, .95, linear))))
def link(g, p):
    d = getattr(p, 'gap', 0)
    g.ph('link', 0, tf=mv(-d, d))
    g.ph('link', 1, tf=mv(d, -d))
    g.sparks(getattr(p, 'spark', 0), 128, 128, 72, 118, 6, w=11, phase=.25)


@new('system/api', 'Requête API', 'API request', 'api, webhook, requête, http', 'api, webhook, request, http',
     dict(repos=S(tile='mint'), succes=S(tile='green', badge=OK), erreur=S(tile='red', badge=('red', '!'))),
     dict(envoyer=A(1200, k=lambda u: u, w=dict(c=(.7, .9), badge=(.72, .96))), echouer=A(1100, k=lambda u: u, w=dict(c=(.7, .9), badge=(.72, .96)), fx_x=lambda u: 12 * math.sin(60 * u) * hump(u, .65, 1))))
def api(g, p):
    u = getattr(p, 'k', 0)
    g.path('M88,48C48,48,72,128,24,128C72,128,48,208,88,208')
    g.path('M168,48C208,48,184,128,232,128C184,128,208,208,168,208')
    for i, x in enumerate((92, 128, 164)):
        k = hump((u * 2.4 - .18 * i) % 1, 0, .6) * hump(u) if u else 0
        g.dot(x, 128 - 22 * k, 13 + 4 * k)


# ---------------------------------------------------------------- Jeux

@new('gaming/dice', 'Dé', 'Dice', 'dé, hasard, lancer, jeu', 'dice, random, roll, luck',
     {str(n): S(tile='violet', n=float(n)) for n in (1, 5, 6)},
     {'lancer-5': A(1100, k=lambda u: u), 'lancer-6': A(1100, k=lambda u: u), 'lancer-1': A(1100, k=lambda u: u)})
def dice(g, p):
    u = getattr(p, 'k', 0)
    a, b = p.n_ends if p.t else (p.n, p.n)
    n = int(b if u > .55 or not u else (a, 3, 2, 4, 6)[min(4, int(u * 9))])
    faces = {1: (4,), 2: (0, 8), 3: (0, 4, 8), 4: (0, 2, 6, 8), 5: (0, 2, 4, 6, 8), 6: (0, 2, 3, 5, 6, 8)}
    hop = -44 * hump(u, 0, .5) - 22 * hump(u, .5, .78)
    def die():
        g.rect(40, 40, 176, 176, 18)
        for i in faces[n]:
            g.dot(88 + 40 * (i % 3), 88 + 40 * (i // 3), 16)
    g.group(die, tf=mv(0, hop) + ' ' + rot(360 * win(u, 0, .55, out) if u else 0) + ' ' + sc(1 - .12 * hump(u, 0, .5)))


@new('gaming/sword', 'Attaque', 'Attack', 'épée, attaque, combat, coup', 'sword, attack, fight, hit',
     dict(repos=S(tile='violet')), dict(frapper=A(800, k=lambda u: u)))
def sword(g, p):
    u = getattr(p, 'k', 0)
    a = -46 * hump(u, 0, .4) + 44 * hump(u, .28, .62) - 10 * hump(u, .6, .95)
    g.ph('sword', tf=rot(a, 60, 196))
    k = win(u, .3, .7, linear)
    if 0 < k < 1:
        g.path('M120,20A180,180,0,0,1,236,136', c='sky', w=16, trim=(clamp(k * 1.7 - .7), clamp(k * 1.7)), op=hump(k))


@new('gaming/potion', 'Potion', 'Potion', 'potion, soin, magie, objet', 'potion, heal, magic, item',
     dict(vide=S(**OFF, lv=0), pleine=S(tile='violet', lv=1)),
     dict(remplir=A(1200, w=dict(lv=(.05, .7)), bub=lambda u: u), boire=A(900, w=dict(lv=(.15, .8)), fx_rot=rise(-38, .05, .95))))
def potion(g, p):
    clip = 'M104,32V93L36,206a8,8,0,0,0,8,10H212a8,8,0,0,0,8,-10L152,93V32Z'
    if p.lv > .02:
        y = 216 - 84 * p.lv
        wave = ' '.join(f'L{x},{y + (3 + 8 * hump(p.t)) * math.sin(x / 22 + p.t * 18):.1f}' for x in range(20, 237, 8))
        g.group(lambda: g.path(f'M20,240{wave}L236,240Z', w=0, fill='purple', op=1 if not g.ios else .6), clip=clip)
    g.path('M104,32V93L36.6,204a8,8,0,0,0,6.9,12H212.500a8,8,0,0,0,6.9,-12L152,93V32M88,32H168')
    u = getattr(p, 'bub', 0)
    if u:
        for i, x in enumerate((112, 140, 126, 150)):
            v = win(u, .2 + .13 * i, .62 + .13 * i, linear)
            g.dot(x + 6 * math.sin(v * 9), 190 - 170 * v, 9 * hump(v))


@new('gaming/ghost', 'Fantôme', 'Ghost', 'fantôme, rétro, arcade, invisible', 'ghost, retro, arcade, invisible',
     dict(visible=S(tile='violet', off=1), invisible=S(**OFF, off=.6)),
     dict(cacher=A(900, k=lambda u: u), montrer=A(900, k=lambda u: u)))
def ghost(g, p):
    u = getattr(p, 'k', 0)
    y = -16 * math.sin(u * 12) * hump(u)
    look = 14 * math.sin(u * 2 * math.pi) if u else 0
    phase = u * 2 * math.pi * 2
    xs = range(40, 217, 8)
    hem = ' '.join(f'L{x},{204 + 12 * math.cos((x - 40) / 176 * 6 * math.pi + phase):.1f}' for x in reversed(xs))
    g.group(lambda: (g.path(f'M40,{216}V120a88,88,0,0,1,176,0V216{hem}Z'),
                     g.dot(100 + look, 116, 16), g.dot(156 + look, 116, 16)), tf=mv(0, y - 4), op=p.off)


# ---------------------------------------------------------------- Communication

@new('comms/send', 'Envoyer un message', 'Send message', 'envoyer, message, avion en papier', 'send, message, paper plane',
     dict(repos=S(tile='green')), dict(envoyer=A(1100, fly=lambda u: u, badge_pop=OK)))
def send(g, p):
    u = getattr(p, 'fly', 0)
    d = -14 * hump(u, 0, .22)
    g.group(lambda: fly(g, lambda: g.ph('paper-plane-tilt'), win(u, .14, .84) if u else 0, 1, -1), tf=mv(d, -d))


@new('comms/emoji', 'Humeur', 'Mood', 'emoji, sourire, humeur, réaction', 'emoji, smile, mood, reaction',
     dict(sourire=S(c='amber', tile='gold', m=1), neutre=S(**OFF, m=0), triste=S(c='blue', tile='blue', m=-1)),
     {'sourire-neutre': A(600), 'neutre-sourire': A(900, wink=rise(1, .45, .85), w=dict(m=(.05, .6, back)), fx_rot=osc(9, 2)),
      'neutre-triste': A(800, fx_y=rise(12)), 'clin-oeil': A(800, wink=rise(1, .15, .75), fx_rot=rise(12))})
def emoji(g, p):
    g.circle(128, 128, 96)
    g.dot(92, 104, 16)
    k = getattr(p, 'wink', 0)
    g.group(lambda: g.dot(164, 104, 16), tf=sc(1 + .3 * k, 164, 104, 1 - .75 * k))
    y = 158 - 8 * p.m
    g.path(f'M88,{y:.1f}Q128,{y + 44 * p.m:.1f},168,{y:.1f}')


@new('comms/confetti', 'Fête', 'Party', 'confettis, fête, bravo, célébrer', 'confetti, party, celebrate, tada',
     dict(repos=S(tile='green')), dict(lancer=A(1300, k=lambda u: u, fx_rot=lambda u: -12 * hump(u, 0, .25) + 8 * hump(u, .2, .5))))
def confetti(g, p):
    u = getattr(p, 'k', 0)
    g.ph('confetti', 0, 4, 5)
    for i in range(7):
        if i not in (0, 4, 5):
            g.ph('confetti', i, op=1 if not u else 1 - hump(u, 0, .4) if u < .2 else win(u, .72, .95), tf='')
    if 0 < u < .9:
        colors = ('red', 'sky', 'amber', 'green', 'pink', 'purple')
        for i in range(14):
            a = -.2 - 1.2 * ((i * 5) % 14) / 14
            v = win(u, .12 + .02 * (i % 4), .85, linear)
            if not 0 < v < 1:
                continue
            r = (90 + 24 * (i % 4)) * out(v)
            x, y = 120 + r * math.cos(a), 112 + r * math.sin(a) + 90 * v * v
            g.group(lambda: g.line(x - 7, y, x + 7, y, w=12, c=colors[i % 6]), tf=rot(400 * v + 40 * i, x, y), op=1 - v ** 3)


# ---------------------------------------------------------------- Création

@new('creative/brush', 'Pinceau', 'Paint brush', 'pinceau, peindre, dessin, couleur', 'brush, paint, draw, colour',
     dict(repos=S(tile='indigo')), dict(peindre=A(1200, k=lambda u: u)))
def brush(g, p):
    u = getattr(p, 'k', 0)
    x = 60 * math.sin(2 * math.pi * win(u, 0, .85, inout)) if u else 0
    if u:
        g.path('M40,226C80,196,90,240,128,222S196,232,220,214', c='pink', w=22, trim=(win(u, .6, 1, linear), win(u, .05, .6, linear)))
    g.ph('paint-brush', tf=mv(x * .5, -abs(x) * .16) + ' ' + rot(x * .2, 128, 128))


@new('creative/magic', 'Baguette magique', 'Magic wand', 'baguette, magie, ia, automatique, filtre', 'magic wand, ai, auto, filter',
     dict(repos=S(tile='indigo')), dict(appliquer=A(1200, k=lambda u: u, burst=lambda u: win(u, .3, .85, linear))))
def magic(g, p):
    u = getattr(p, 'k', 0)
    a = -20 * hump(u, 0, .3) + 16 * hump(u, .22, .55)
    g.ph('magic-wand', 6, 7, tf=rot(a, 80, 200))
    for i, (pair, (x, y)) in enumerate((((0, 1), (216, 152)), ((2, 3), (80, 60)), ((4, 5), (168, 200)))):
        k = 1 if not u else 1 - .9 * hump(u, .1 + .1 * i, .6) + .2 * hump(u, .5 + .1 * i, .85 + .05 * i)
        g.ph('magic-wand', *pair, tf=sc(k, x, y) + ' ' + rot(90 * inout(u), x, y))
    g.sparks(getattr(p, 'burst', 0), 188, 68, 22, 64, 8, c='amber', w=11)


@new('creative/crop', 'Recadrer', 'Crop', 'recadrer, rogner, cadre', 'crop, trim, frame',
     dict(repos=S(tile='indigo')), dict(recadrer=A(900, k=lambda u: 26 * hump(u, 0, .6) - 10 * hump(u, .55, .9))))
def crop(g, p):
    d = getattr(p, 'k', 0)
    # Les deux équerres se resserrent puis reprennent leur place.
    g.path('M64,24V184a8,8,0,0,0,8,8H232', tf=mv(d, -d))
    g.path('M192,232V72a8,8,0,0,0-8-8H24', tf=mv(-d, d))
    if d > 1:
        g.rect(92, 92, 72, 72, 4, w=0, fill='sky', op=clamp(d / 26))


@new('creative/cut', 'Couper', 'Cut', 'ciseaux, couper, montage', 'scissors, cut, edit, split',
     dict(repos=S(tile='indigo')), dict(couper=A(1000, k=lambda u: u)))
def cut(g, p):
    u = getattr(p, 'k', 0)
    a = 17 * abs(math.sin(2 * math.pi * 1.5 * u)) * hump(u) ** .4 if u else 0
    x = 24 * math.sin(2 * math.pi * u) if u else 0
    def blades():
        g.group(lambda: (g.circle(60, 76, 27), g.line(84, 92, 232, 192)), tf=rot(-a, 132, 124))
        g.group(lambda: (g.circle(60, 180, 27), g.line(84, 164, 232, 64)), tf=rot(a, 132, 132))
    g.group(blades, tf=mv(x))


@new('creative/pencil', 'Crayon', 'Pencil', 'crayon, écrire, modifier, note', 'pencil, write, edit, note',
     dict(repos=S(tile='indigo')), dict(ecrire=A(1200, k=lambda u: u)))
def pencil(g, p):
    u = getattr(p, 'k', 0)
    x = 96 * win(u, .02, .55) * (1 - win(u, .62, .95)) if u else 0
    shake = 7 * math.sin(u * 60) * hump(u, 0, .6)
    if u:
        g.line(52, 220, 52 + 150 * win(u, .02, .55), 220, w=18, c='sky', op=1 - win(u, .75, .98))
    g.ph('pencil-simple', tf=mv(x * .8, shake - 12 * hump(u, .5, 1)))


@new('creative/image', 'Image', 'Picture', 'image, photo, paysage, galerie', 'image, photo, landscape, gallery',
     dict(repos=S(tile='indigo')), dict(ouvrir=A(1200, k=lambda u: u)))
def image(g, p):
    u = getattr(p, 'k', 0)
    g.rect(32, 48, 192, 160, 8)
    def scene():
        if u:
            a = math.pi * (1.25 - 1.0 * win(u, .05, .8) - .0)
            y = 104 + 90 * (1 - win(u, .15, .7, back))
        else:
            y = 104
        g.dot(156, y, 17, c='amber')
        rise_ = 90 * (1 - win(u, .05, .5, back)) if u else 0
        g.path('M24,184L92,112L176,200', tf=mv(0, rise_))
        g.path('M146,164L176,136L240,196', tf=mv(0, 1.3 * rise_))
    g.group(scene, clip='M40,56H216V200H40Z')


@new('creative/cube', 'Objet 3D', '3D object', '3d, cube, objet, impression 3d, modèle', '3d, cube, object, 3d print, model',
     dict(repos=S(tile='indigo')), dict(tourner=A(1200, spin=lambda u: 90 * inout(u) if u < 1 else 0)))
def cube(g, p):
    a0 = math.radians(getattr(p, 'spin', 0))
    pts = [(128 + 100 * math.cos(a0 + math.pi / 2 * i), 40 * math.sin(a0 + math.pi / 2 * i)) for i in range(4)]
    top = 'M' + 'L'.join(f'{x:.1f},{72 + y:.1f}' for x, y in pts) + 'Z'
    g.path(top, w=20)
    for i in range(4):
        (x0, y0), (x1, y1) = pts[i], pts[(i + 1) % 4]
        if (y0 + y1) / 2 > .5:
            g.path(f'M{x0:.1f},{72 + y0:.1f}V{186 + y0:.1f}L{x1:.1f},{186 + y1:.1f}V{72 + y1:.1f}', w=20)


@new('creative/bug', 'Bogue', 'Bug', 'bug, insecte, débogage, erreur', 'bug, insect, debug, error',
     dict(present=S(c='red', tile='red', sq=0), corrige=S(tile='green', sq=0, badge=OK)),
     dict(corriger=A(1100, crawl=lambda u: u, w=dict(c=(.5, .7), badge=(.65, .92)), fx_sc=lambda u: -.35 * hump(u, .42, .6)), revenir=A(900, crawl=lambda u: u)))
def bug(g, p):
    u = getattr(p, 'crawl', 0)
    x = 16 * math.sin(u * 14) * hump(u, 0, .55)
    legs = 12 * math.sin(u * 70) * hump(u, 0, .6)
    def body():
        g.ph('bug', 0, 1, 2, 3, 4)
        for n, i in enumerate((5, 6, 7, 8)):
            g.ph('bug', i, tf=rot(legs * (-1) ** n, 128, 128))
    g.group(body, tf=mv(x) + ' ' + rot(x * .7))


# ---------------------------------------------------------------- Quotidien

@new('daily/sun', 'Soleil', 'Sunny', 'météo, soleil, beau temps', 'weather, sun, clear',
     dict(repos=S(c='amber', tile='blue')), dict(briller=A(1300, spin=turn(90), ray=lambda u: u)))
def sun(g, p):
    u = getattr(p, 'ray', 0)
    g.circle(128, 128, 56 + 5 * hump(u))
    for i in range(8):
        k = 1 + .9 * hump((u * 2 + i / 8) % 1) * hump(u) if u else 1
        g.group(lambda: g.line(128, 34, 128, 34 - 13 * k, w=22), tf=rot(45 * i + getattr(p, 'spin', 0)))


CLOUD = 'M76,152a44,44,0,0,1,3,-88a72,72,0,1,1,81,88Z'


def cloud(g, p, c=None):
    g.path('M80,164a48,48,0,1,1,11,-94.700A72,72,0,1,1,160,164Z', tf=mv(getattr(p, 'drift', 0)), c=c)


@new('daily/rain', 'Pluie', 'Rain', 'météo, pluie, averse', 'weather, rain, shower',
     dict(repos=S(tile='blue')), dict(pleuvoir=A(1300, k=lambda u: u, drift=lambda u: 9 * math.sin(2 * math.pi * u))))
def rain(g, p):
    cloud(g, p)
    u = getattr(p, 'k', 0)
    for i, x in enumerate((92, 132, 172)):
        k = (u * 3 + i / 3 * (hump(u) > 0) * 1) % 1 if 0 < u < .999 else 0
        k = (u * 3) % 1 if u and i == 0 else ((u * 3 + (.33 * i if .02 < u < .98 else 0)) % 1 if u else 0)
        g.line(x + 6 - 16 * k, 196 + 40 * k, x - 10 - 16 * k, 232 + 40 * k, w=18, c='sky', op=1 - clamp(k * 1.4 - .3) if u else 1)


@new('daily/storm', 'Orage', 'Storm', 'météo, orage, éclair, foudre', 'weather, storm, thunder, lightning',
     dict(repos=S(tile='indigo')), dict(gronder=A(1200, k=lambda u: u, flash=lambda u: .5 * hump(u, .3, .42) + .75 * hump(u, .5, .68), fx_x=lambda u: 7 * math.sin(70 * u) * hump(u, .3, .85))))
def storm(g, p):
    cloud(g, p)
    u = getattr(p, 'k', 0)
    on = 1 if not u or u > .74 else .15 if u < .3 else 1 if u < .42 else .15 if u < .5 else 1
    drop = -40 * (1 - win(u, .74, .9, back)) if u > .74 else 0
    g.path('M132,152L108,192H148L124,234', c='amber', op=on, w=20)


@new('daily/snow', 'Neige', 'Snow', 'météo, neige, flocon, froid', 'weather, snow, flake, cold',
     dict(repos=S(c='sky', tile='blue')), dict(neiger=A(1400, spin=turn(120), k=lambda u: u)))
def snow(g, p):
    u = getattr(p, 'k', 0)
    g.ph('snowflake', tf=rot(getattr(p, 'spin', 0) / 2 * 1) + ' ' + sc(1 - .22 * hump(u)))
    if u:
        for i in range(6):
            v = (u * 1.8 + i * .19) % 1
            g.dot((18, 60, 232, 196, 30, 244)[i] + 9 * math.sin(v * 7 + i), -10 + 280 * v, 9, op=hump(v) * hump(u))


@new('daily/alarm-clock', 'Réveil', 'Alarm clock', 'réveil, alarme, matin, heure', 'alarm, clock, wake up, morning',
     dict(off=S(**OFF), regle=S(tile='blue', badge='green'), sonne=S(c='amber', tile='orange', badge='red')),
     dict(regler=A(900, hand=lambda u: 360 * inout(u) if u < 1 else 0), sonner=A(1300, buzz=lambda u: math.sin(80 * u) * hump(u) ** .4), arreter=A(500, fx_sc=rise(-.1))))
def alarm_clock(g, p):
    b = getattr(p, 'buzz', 0)
    def clock():
        g.ph('alarm', 0)
        h = getattr(p, 'hand', 0)
        g.line(128, 136, 128, 88, tf=rot(h, 128, 136))
        g.line(128, 136, 164, 136, tf=rot(h / 12 if p.t else 0, 128, 136))
    g.group(clock, tf=rot(7 * b, 128, 200))
    g.ph('alarm', 1, tf=rot(-14 * b, 56, 56))
    g.ph('alarm', 2, tf=rot(14 * b, 200, 56))


@new('daily/stopwatch', 'Chronomètre', 'Stopwatch', 'chronomètre, chrono, temps, sport', 'stopwatch, chrono, time, sport',
     dict(repos=S(tile='orange'), court=S(tile='green', badge='green')),
     dict(demarrer=A(1300, press=rise(14, 0, .2), hand=lambda u: 360 * win(u, .12, 1, linear) if u < 1 else 0), arreter=A(700, press=rise(14, 0, .4), hand=lambda u: -90 * hump(u))))
def stopwatch(g, p):
    g.ph('timer', 0)
    g.line(104, 8, 152, 8, tf=mv(0, getattr(p, 'press', 0)))
    a = getattr(p, 'hand', 0)
    if p.t and p.anim == 'demarrer':
        g.circle(128, 128, 64, w=10, trim=(0, a / 360), c='green', op=hump(p.t) ** .5)
    g.line(128, 128, 128, 84, tf=rot(a + 45, 128, 128))


@new('daily/map-pin', 'Lieu', 'Location', 'carte, lieu, adresse, gps, trajet', 'map, location, address, gps, route',
     dict(repos=S(tile='green')), dict(situer=A(1000, k=lambda u: u)))
def map_pin(g, p):
    u = getattr(p, 'k', 0)
    y = -150 * (1 - win(u, 0, .55, bounce)) if u else 0
    k = win(u, .2, .95, linear)
    if 0 < k < 1:
        g._add(f'<ellipse cx="128" cy="232" rx="{20 + 90 * out(k):.1f}" ry="{6 + 20 * out(k):.1f}" fill="none"'
               f' stroke="{_hex(g)}" stroke-width="11"/>', '', 1 - k, g.body)
    g.ph('map-pin', tf=mv(0, y))


def _hex(g):
    from engine import hexa
    return hexa(g.color('green'))


@new('daily/cart', 'Courses', 'Shopping', 'courses, panier, achat, boutique', 'shopping, cart, buy, store',
     dict(vide=S(**OFF, n=0), plein=S(tile='orange', n=1, badge=OK)),
     dict(ajouter=A(1100, w=dict(n=(.05, .55, bounce), badge=(.65, .92)), roll=lambda u: 16 * hump(u, .5, .95)), vider=A(800, w=dict(n=(.4, .8)), roll=lambda u: u * 0 + 30 * hump(u))))
def cart(g, p):
    x = getattr(p, 'roll', 0)
    g.group(lambda: g.ph('shopping-cart'), tf=mv(x))
    if p.n > .01:
        g.rect(104 + x, 104 - 130 * (1 - p.n), 52, 34, 4, w=0, fill='amber', op=clamp(p.n * 5))


@new('daily/gift', 'Cadeau', 'Gift', 'cadeau, surprise, anniversaire', 'gift, present, surprise, birthday',
     dict(repos=S(c='red', tile='red')), dict(ouvrir=A(1300, k=lambda u: u, fx_rot=lambda u: 7 * math.sin(60 * u) * hump(u, 0, .3), spark=lambda u: win(u, .28, .8, linear))))
def gift(g, p):
    u = getattr(p, 'k', 0)
    k = win(u, .25, .45, back) * (1 - win(u, .74, .96, bounce))
    g.ph('gift', 1, 2)
    g.group(lambda: g.ph('gift', 0, 3, 4), tf=mv(0, -44 * k) + ' ' + rot(-10 * k))
    g.sparks(getattr(p, 'spark', 0), 128, 90, 40, 130, 10, c='amber', w=13)


@new('daily/heart', 'Favori', 'Favourite', 'cœur, favori, aimer, santé', 'heart, favourite, like, health',
     dict(vide=S(**OFF, on=0), aime=S(c='red', tile='red', on=1)),
     dict(aimer=A(1000, w=dict(on=(.2, .5, back), c=(.1, .3)), fx_sc=lambda u: -.22 * hump(u, 0, .25) + .2 * hump(u, .22, .55) + .1 * hump(u, .6, .9), spark=lambda u: win(u, .3, .95, linear)), retirer=A(500, fx_sc=rise(-.12))))
def heart(g, p):
    if p.on > .02:
        g.ph('heart', fill='red', tf=sc(p.on, 128, 132))
    g.ph('heart')
    g.sparks(getattr(p, 'spark', 0), 128, 128, 104, 150, 9, c='red', w=12)


@new('daily/star', 'Étoile', 'Star', 'étoile, favori, note, important', 'star, favourite, rating, important',
     dict(vide=S(**OFF, on=0), pleine=S(c='amber', tile='gold', on=1)),
     dict(noter=A(1000, w=dict(on=(.25, .6, back), c=(.15, .35)), spin=lambda u: 144 * win(u, 0, .7, back) if u < 1 else 0, spark=lambda u: win(u, .4, .98, linear)), retirer=A(600, spin=lambda u: -72 * inout(u) if u < 1 else 0)))
def star(g, p):
    a = getattr(p, 'spin', 0)
    if p.on > .02:
        g.ph('star', fill='amber', tf=rot(a, 128, 134) + ' ' + sc(p.on, 128, 134))
    g.ph('star', tf=rot(a, 128, 134))
    g.sparks(getattr(p, 'spark', 0), 128, 132, 100, 150, 5, c='amber', w=13, phase=.75)


@new('daily/fire', 'Feu', 'Fire', 'feu, flamme, série, calories', 'fire, flame, streak, calories',
     dict(eteint=S(**OFF, on=0), allume=S(c='orange', tile='orange', on=1)),
     dict(allumer=A(1300, w=dict(c=(.1, .35), on=(.1, .5)), k=lambda u: u), eteindre=A(700)))
def fire(g, p):
    u = getattr(p, 'k', 0)
    sway, tall = 7 * math.sin(u * 30) * hump(u), .1 * math.sin(u * 41) * hump(u) + .1 * hump(u, 0, .4)
    tf = f'translate(128 232) skewX({sway:.2f}) scale(1 {1 + tall:.3f}) translate(-128 -232)'
    g.ph('fire', 1, tf=tf)
    g.ph('fire', 0, tf=tf, op=.4 + .6 * p.on, c='amber')
    if u:
        for i, x in enumerate((92, 150, 118, 170)):
            v = win(u, .12 + .14 * i, .5 + .14 * i, linear)
            g.dot(x + 10 * math.sin(v * 8 + i), 80 - 100 * v, 9 * hump(v), c='amber')


@new('daily/dumbbell', 'Sport', 'Workout', 'sport, musculation, haltère, séance', 'workout, gym, dumbbell, fitness',
     dict(repos=S(tile='orange')), dict(soulever=A(1300, k=lambda u: u)))
def dumbbell(g, p):
    u = getattr(p, 'k', 0)
    y = 34 - 78 * abs(math.sin(2 * math.pi * u)) if u else 0
    y = -44 * abs(math.sin(2 * math.pi * u)) + 16 * hump(u, .4, .6) if u else 0
    g.ph('barbell', tf=mv(0, y) + ' ' + rot(5 * math.sin(u * 2 * math.pi), 128, 128))


@new('daily/robot', 'Assistant IA', 'AI assistant', 'robot, ia, assistant, chatbot', 'robot, ai, assistant, chatbot',
     dict(repos=S(tile='mint'), parle=S(tile='mint', badge='green')),
     dict(repondre=A(1300, blink=lambda u: hump(u, .05, .2) + hump(u, .6, .75), talk=lambda u: u, fx_rot=lambda u: 6 * math.sin(14 * u) * hump(u)), finir=A(600, blink=rise(1))))
def robot(g, p):
    u = getattr(p, 'talk', 0)
    bob = 9 * math.sin(u * 26) * hump(u)
    g.rect(32, 56, 192, 160, 24)
    g.line(128, 52, 128, 24 + bob * .6)
    if u:
        g.dot(128, 18 + bob * .6, 15, c='green', op=abs(math.sin(u * 18)))
    k = 1 - .85 * getattr(p, 'blink', 0)
    for x in (88, 168):
        g.group(lambda: g.dot(x, 108, 16), tf=sc(1, x, 108, k))
    h = 34 if not u else 18 + 24 * abs(math.sin(u * 22))
    g.rect(80, 164 - h / 2, 96, h, 17, w=18)
